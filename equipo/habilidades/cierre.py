#!/usr/bin/env python3
"""Cierre de un ciclo de trabajo: de «tengo código sin compilar» a «issues verificados», en un comando.

Lo que hoy costó veinte pasos manuales y varias esperas de reloj:

  1. guardián previo (credenciales, balance, prosa, sospechas de compilación)
  2. commit y push a la rama
  3. asegurar que el workflow de tests está registrado (registrar-por-rama-por-defecto, y restaurar)
  4. disparar, esperar, y leer el recuento REAL de tests del artefacto
  5. si hay issues en disco, verificarlos (runs vivos y rutas existentes) y publicarlos
  6. restaurar el estado del repositorio (rama por defecto, issues) y dejar acta

Uso:
    python3 cierre.py --repo /opt/trabajo/kt --rama perf/x \
        --workflow 438318322 --test-filter "org.skepsun.kototoro.reader.*" \
        --issues /home/user/issues --repo-gh Alex17273747576777/Kototoro --push

Sin token en argumentos: se lee de tokens.py, que lo guardó una sola vez.
"""
from __future__ import annotations

import argparse
import sys
import json
import os
import shutil
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

AQUI = Path(__file__).parent
sys.path.insert(0, str(AQUI))

import gh  # noqa: E402
import guard  # noqa: E402
import tokens  # noqa: E402
from verificar_issues import verificar as verificar_issue  # noqa: E402


def sh(args: list[str], cwd: Path, silencioso: bool = True) -> subprocess.CompletedProcess:
    return subprocess.run(args, cwd=cwd, capture_output=True, text=True,
                          check=False, **({"env": {**os.environ, "GIT_TERMINAL_PROMPT": "0"}}))


def paso(n: int, texto: str) -> None:
    print(f"\n[{n}] {texto}", flush=True)


# --- 3. registrar el workflow -----------------------------------------------------------------

def asegurar_workflow(token: str, repo_gh: str, workflow_id: str, rama: str) -> tuple[bool, str]:
    """Un workflow nuevo solo se registra si vive en la rama por defecto. Se cambia, se registra,
    y se deja DICHO cuál era la original para restaurarla. El usuario decide si se restaura."""
    original = gh.rama_por_defecto(token, repo_gh)
    try:
        workflows = gh.get(token, f"/repos/{repo_gh}/actions/workflows?per_page=100")["workflows"]
    except gh.ErrorGitHub:
        return False, original
    if any(str(w["id"]) == str(workflow_id) for w in workflows):
        return True, original
    print(f"      no está registrado; rama por defecto temporal -> {rama}")
    gh.patch_repo(token, repo_gh, default_branch=rama)
    for _ in range(12):
        time.sleep(20)
        workflows = gh.get(token, f"/repos/{repo_gh}/actions/workflows?per_page=100")["workflows"]
        if any(str(w["id"]) == str(workflow_id) for w in workflows):
            return True, original
    return False, original


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo", required=True, help="clon local")
    ap.add_argument("--rama", required=True)
    ap.add_argument("--workflow", help="id numérico del workflow de tests")
    ap.add_argument("--test-filter", default="")
    ap.add_argument("--issues", help="carpeta con los .md de los issues")
    ap.add_argument("--repo-gh", default="", help="owner/nombre en GitHub")
    ap.add_argument("--push", action="store_true", help="hacer push (si no, solo comprueba)")
    ap.add_argument("--mensaje", default="")
    ap.add_argument("--esperar", type=int, default=3000)
    args = ap.parse_args()

    repo = Path(args.repo)
    token = tokens.leer("github_fino") or tokens.leer("github_clasico")
    if not token and (args.push or args.issues):
        print("No hay token guardado. Ejecuta antes: echo '<texto pegado>' | python3 tokens.py --recoger")
        return 2

    acta: dict = {"cuando": datetime.now(timezone.utc).isoformat(timespec="seconds"),
                  "rama": args.rama, "pasos": {}}

    # 1. guardián
    paso(1, "Guardián previo")
    hallazgos = guard.Guardia(repo).ejecutar()
    graves = [h for h in hallazgos if h.grave]
    for h in hallazgos:
        print(f"      {'BLOQUEA' if h.grave else 'aviso  '} [{h.regla}] {h.fichero}"
              + (f":{h.linea}" if h.linea else "") + f"\n              {h.mensaje}")
    acta["pasos"]["guardian"] = {"graves": len(graves), "avisos": len(hallazgos) - len(graves)}
    if graves:
        print("      Hay hallazgos graves: no se sigue. Un push con un token dentro no se deshace solo.")
        (AQUI.parent / "registro").mkdir(parents=True, exist_ok=True)
        (AQUI.parent / "registro" / "ultimo-cierre.json").write_text(json.dumps(acta, indent=2, ensure_ascii=False))
        return 1

    # 2. commit y push
    paso(2, "Commit y push")
    sucio = sh(["git", "status", "--porcelain"], repo).stdout.strip()
    if sucio:
        sh(["git", "add", "-A"], repo)
        msg = args.mensaje or "chore: cierre de ciclo"
        sh(["git", "-c", "user.email=bot@local", "-c", "user.name=bot", "commit", "-q", "-m", msg], repo)
        print("      commit hecho")
    else:
        print("      nada que commitear")
    sha = sh(["git", "rev-parse", "--short", "HEAD"], repo).stdout.strip()
    if args.push:
        url = sh(["git", "remote", "get-url", "origin"], repo).stdout.strip()
        empuje = url if token not in url else url
        if token and "github.com" in empuje:
            empuje = empuje.replace("https://github.com/", f"https://x-access-token:{token}@github.com/")
        # HEAD:rama y no "rama": el clon puede estar en otra rama local (o en ninguna) y
        # `git push origin rama` fallaría con "src refspec does not match any". Lo cazó la prueba.
        refspec = f"HEAD:{args.rama}"
        r = sh(["git", "push", "-q", empuje, refspec], repo, silencioso=False)
        if r.returncode != 0 and "403" in (r.stderr or ""):
            print("      403 en origin (patrón conocido): probando el remoto 'fork'")
            r = sh(["git", "push", "-q", "fork", refspec], repo, silencioso=False)
        print(f"      push {'ok' if r.returncode == 0 else 'FALLO: ' + (r.stderr or '')[:200]}")
        acta["pasos"]["push"] = r.returncode == 0
    acta["sha"] = sha

    # 3-4. workflow: registrar, disparar, esperar, contar
    if args.workflow and args.repo_gh and token:
        paso(3, f"Asegurar workflow {args.workflow}")
        listo, original = asegurar_workflow(token, args.repo_gh, args.workflow, args.rama)
        acta["rama_por_defecto_original"] = original
        if listo:
            paso(4, "Disparar y esperar el run")
            gh.dispatch(token, args.repo_gh, args.workflow, args.rama,
                        {"test_filter": args.test_filter} if args.test_filter else {})
            # El run tarda en aparecer y una búsqueda única revienta con StopIteration (lo cazó la
            # prueba). Se reintenta y, si el sha no aparece, se acepta el run más reciente del
            # workflow lanzado después del disparo: un run ajeno es detectable, un crash no deja acta.
            run = None
            for intento in range(15):
                time.sleep(10)
                runs = gh.get(token, f"/repos/{args.repo_gh}/actions/runs?per_page=10")["workflow_runs"]
                # Primero por sha, que identifica el commit aunque la API no traiga workflow_id.
                por_sha = [r for r in runs if r["head_sha"].startswith(sha)]
                if por_sha:
                    run = por_sha[0]
                    break
                del_workflow = [r for r in runs if int(r.get("workflow_id") or 0) == int(args.workflow)]
                if del_workflow:
                    run = del_workflow[0]
                    print(f"      aviso: ningún run con el sha {sha}; se sigue el más reciente del workflow")
                    break
            if run is None:
                print("      no apareció ningún run del workflow")
                acta["pasos"]["run"] = {"error": "run no encontrado tras el disparo"}
                run = {"id": None}
            if run.get("id"):
                print(f"      run {run['id']} sobre {run['head_sha'][:7]}")
            if not run.get("id"):
                raise SystemExit(0)
            final = gh.esperar_run(token, args.repo_gh, run["id"], limite=args.esperar)
            print(f"      {final['status']} / {final['conclusion']}")
            acta["pasos"]["run"] = {"id": run["id"], "conclusion": final["conclusion"]}
            if final["conclusion"] == "success":
                rec = gh.recuento_tests(token, args.repo_gh, run["id"])
                print(f"      {rec['suites']} suites, {rec['tests']} tests, {rec['fallos']} fallos, "
                      f"{rec['omitidos']} omitidos (artefacto {rec['artefacto']})")
                acta["pasos"]["tests"] = rec
        else:
            print("      no se pudo registrar el workflow")
            acta["pasos"]["run"] = {"error": "workflow no registrado"}
        # restaurar SIEMPRE la rama por defecto antes de tocar issues
        try:
            gh.patch_repo(token, args.repo_gh, default_branch=original)
            print(f"      rama por defecto restaurada a {original}")
        except gh.ErrorGitHub as e:
            print(f"      OJO: no se pudo restaurar la rama por defecto ({e}). Hazlo a mano.")

    # 5. issues
    if args.issues and args.repo_gh and token:
        paso(5, "Verificar y publicar issues")
        carpeta = Path(args.issues)
        publicados = []
        for f in sorted(carpeta.glob("*.md")):
            cuerpo = f.read_text(encoding="utf-8")
            r = verificar_issue(cuerpo, repo, token, args.repo_gh)
            if r.run_fallo or r.ruta_fallo or r.cifras_sin_respaldo:
                print(f"      REV {f.name}: no se publica con datos sin verificar")
                for d in r.detalles:
                    print(f"          {d}")
                continue
            titulo = cuerpo.splitlines()[0].lstrip("# ").strip()
            try:
                issue = gh.crear_issue(token, args.repo_gh, titulo, cuerpo)
                print(f"      #{issue['number']} {titulo[:60]}")
                publicados.append({"numero": issue["number"], "titulo": titulo})
            except gh.ErrorGitHub as e:
                print(f"      fallo al crear {f.name}: {e}")
        acta["pasos"]["issues"] = publicados

    # 6. acta
    paso(6, "Acta")
    registro = AQUI.parent / "registro"
    registro.mkdir(parents=True, exist_ok=True)
    destino = registro / f"cierre-{acta['cuando'][:10]}.json"
    destino.write_text(json.dumps(acta, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"      {destino}")
    return 0


# --- autoprueba ---------------------------------------------------------------------------------
def autoprueba() -> int:
    """cierre.py no debe exigir token para comprobar lo comprobable, ni reventar sin argumentos."""
    fallos = 0
    import subprocess as _sp
    # 1. sin argumentos: sale con 2 (error de uso) y un mensaje, no con un traceback
    r = _sp.run([sys.executable, __file__], capture_output=True, text=True)
    if r.returncode != 2:
        print(f'  FALLO: sin argumentos devuelve {r.returncode}, se esperaba 2')
        fallos += 1
    if 'Traceback' in r.stderr:
        print('  FALLO: sin argumentos lanza un traceback')
        fallos += 1
    # 2. --help funciona (argparse lo da gratis, pero se comprueba que no lo rompimos)
    r = _sp.run([sys.executable, __file__, '--help'], capture_output=True, text=True)
    if r.returncode != 0 or '--repo' not in r.stdout:
        print('  FALLO: --help no lista --repo')
        fallos += 1
    # 3. con un repo inexistente avisa, no borra nada
    r = _sp.run([sys.executable, __file__, '--repo', '/ruta/inexistente', '--rama', 'x'],
                capture_output=True, text=True)
    if r.returncode == 0:
        print('  FALLO: aceptó como éxito un repo inexistente')
        fallos += 1
    print(f'  autoprueba cierre: 4 comprobaciones, {fallos} fallos')
    return 1 if fallos else 0


if __name__ == "__main__":
    if '--autoprueba' in sys.argv:
        raise SystemExit(autoprueba())
    raise SystemExit(main())
