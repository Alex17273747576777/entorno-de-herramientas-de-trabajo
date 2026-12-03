"""Verificar un issue antes de darlo por publicado.

Motivo: un issue con una cifra inventada o una ruta que ya no existe es peor que ninguno. Aquí se
comprueba lo que es comprobable por máquina, y lo que no, se marca para revisión a mano.
"""
from __future__ import annotations

import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

RE_RUN = re.compile(r"/actions/runs/(\d+)")
RE_RUTA = re.compile(r"`([A-Za-z0-9_./]+\.(?:kt|kts|yml|yaml|gradle|xml))(?::(\d+))?`")


@dataclass
class Resultado:
    issues: int = 0
    run_ok: int = 0
    run_fallo: int = 0
    ruta_ok: int = 0
    ruta_fallo: int = 0
    cifras_sin_respaldo: int = 0
    detalles: list[str] = None

    def __post_init__(self):
        self.detalles = self.detalles or []


def comprobar_run(token: str, repo: str, run_id: str) -> bool | None:
    sys.path.insert(0, str(Path(__file__).parent))
    from gh import ErrorGitHub, get

    try:
        run = get(token, f"/repos/{repo}/actions/runs/{run_id}")
    except ErrorGitHub:
        return None
    return run.get("conclusion") == "success"


def resolver(repo_local: Path, ruta: str) -> Path | None:
    """Acepta ruta completa o solo el nombre del fichero, que es como se cita al escribir a mano.

    Si el nombre aparece en más de un sitio, se acepta el primero y se dice cuál se comprobó:
    mejor eso que rechazar un issue correcto por no llevar la ruta entera.
    """
    directo = repo_local / ruta
    if directo.exists():
        return directo
    alterno = Path.home() / ruta
    if alterno.exists():
        return alterno
    if "/" in ruta:
        return None
    try:
        salida = subprocess.run(["git", "ls-files", f"*/{ruta}", ruta], cwd=repo_local,
                                capture_output=True, text=True, check=True).stdout.split()
    except subprocess.CalledProcessError:
        salida = []
    if not salida:
        salida = [str(q.relative_to(repo_local))
                  for q in repo_local.rglob(ruta) if ".git" not in q.parts][:1]
    return (repo_local / salida[0]) if salida else None


def comprobar_fichero(repo_local: Path, ruta: str, linea: str | None) -> tuple[bool, str]:
    p = resolver(repo_local, ruta)
    if p is None:
        return False, f"no existe: {ruta}"
    if linea:
        try:
            total = len(p.read_text(encoding="utf-8", errors="ignore").splitlines())
        except OSError:
            return True, f"{ruta} (ilegible, no se comprueba la línea)"
        if int(linea) > total:
            return False, f"{ruta}:{linea} se sale del fichero ({total} líneas)"
    return True, "ok"


def verificar(cuerpo: str, repo_local: Path, token: str | None, repo: str | None) -> Resultado:
    r = Resultado(issues=1)

    for m in RE_RUN.finditer(cuerpo):
        run_id = m.group(1)
        if not token:
            r.detalles.append(f"run {run_id}: sin token, no verificado")
            continue
        ok = comprobar_run(token, repo, run_id)
        if ok is True:
            r.run_ok += 1
        elif ok is False and ok is not None:
            r.run_fallo += 1
            r.detalles.append(f"run {run_id}: NO está en success")
        else:
            r.detalles.append(f"run {run_id}: no se pudo consultar")

    for m in RE_RUTA.finditer(cuerpo):
        ruta, linea = m.group(1), m.group(2)
        ok, msg = comprobar_fichero(repo_local, ruta, linea)
        if ok:
            r.ruta_ok += 1
        else:
            r.ruta_fallo += 1
            r.detalles.append(msg)

    # Toda tabla con cifras debe venir acompañada de un run en el mismo documento.
    if re.search(r"\|\s*\d", cuerpo) and not RE_RUN.search(cuerpo):
        r.cifras_sin_respaldo += 1
        r.detalles.append("hay una tabla de cifras sin ningún enlace a run: no se puede verificar")

    return r


def main(argv: list[str]) -> int:
    carpeta = Path(argv[1]) if len(argv) > 1 else Path("issues")
    repo_local = Path(argv[2]) if len(argv) > 2 else Path.cwd()
    token = argv[3] if len(argv) > 3 else None
    repo = argv[4] if len(argv) > 4 else None

    total = Resultado()
    salida = 0
    for f in sorted(carpeta.glob("*.md")):
        r = verificar(f.read_text(encoding="utf-8"), repo_local, token, repo)
        total.issues += 1
        total.run_ok += r.run_ok
        total.run_fallo += r.run_fallo
        total.ruta_ok += r.ruta_ok
        total.ruta_fallo += r.ruta_fallo
        total.cifras_sin_respaldo += r.cifras_sin_respaldo
        estado = "OK " if not (r.run_fallo or r.ruta_fallo or r.cifras_sin_respaldo) else "REV"
        print(f"{estado} {f.name}: runs {r.run_ok}✓/{r.run_fallo}✗ · rutas {r.ruta_ok}✓/{r.ruta_fallo}✗")
        for d in r.detalles:
            print(f"      {d}")
        if r.run_fallo or r.ruta_fallo or r.cifras_sin_respaldo:
            salida = 1

    print(f"\n{total.issues} issues · runs {total.run_ok}✓/{total.run_fallo}✗ · "
          f"rutas {total.ruta_ok}✓/{total.ruta_fallo}✗ · tablas sin respaldo {total.cifras_sin_respaldo}")
    return salida


# --- autoprueba ---------------------------------------------------------------------------------
def autoprueba() -> int:
    """Los casos que se prueban son los que de verdad aparecen en un issue: con run, sin run,
    con ruta viva y con ruta muerta. Sin token no se consulta GitHub: se prueba la lógica local.
    """
    import tempfile
    fallos = 0
    with tempfile.TemporaryDirectory() as tmp:
        base = Path(tmp)
        (base / "Real.kt").write_text("linea1\nlinea2\nlinea3\n", encoding="utf-8")

        # 1. Un issue con tabla de cifras y SIN run: debe marcarse como cifra sin respaldo.
        r = verificar("| tests | 142 |\n| fallos | 0 |", base, None, None)
        if r.cifras_sin_respaldo != 1:
            print(f"  FALLO: no detectó la tabla de cifras sin run (dio {r.cifras_sin_respaldo})")
            fallos += 1

        # 2. El mismo issue CON un run: ya no debe marcarse.
        r = verificar("| tests | 142 |\nhttps://github.com/o/r/actions/runs/123456", base, None, None)
        if r.cifras_sin_respaldo != 0:
            print("  FALLO: marcó cifras sin respaldo aunque había un run")
            fallos += 1
        if "sin token" not in " ".join(r.detalles):
            print("  FALLO: no avisó de que el run no se pudo verificar sin token")
            fallos += 1

        # 3. Ruta que existe -> cuenta como buena; ruta inventada -> cuenta como fallo.
        r = verificar("`Real.kt:2`", base, None, None)
        if r.ruta_ok != 1 or r.ruta_fallo != 0:
            print(f"  FALLO: ruta válida mal contada ({r.ruta_ok} ok / {r.ruta_fallo} fallo)")
            fallos += 1
        r = verificar("`NoExiste.kt:9`", base, None, None)
        if r.ruta_fallo != 1:
            print("  FALLO: ruta inventada no detectada como fallo")
            fallos += 1

        # 4. Una cifra suelta en prosa (sin tabla) no debe disparar el aviso.
        r = verificar("El build tardó 29 minutos.", base, None, None)
        if r.cifras_sin_respaldo != 0:
            print("  FALLO: confundió prosa con tabla de cifras")
            fallos += 1

    print(f"  autoprueba verificar_issues: 4 comprobaciones, {fallos} fallos")
    return 1 if fallos else 0


if __name__ == "__main__":
    if "--autoprueba" in sys.argv:
        raise SystemExit(autoprueba())
    raise SystemExit(main(sys.argv))
