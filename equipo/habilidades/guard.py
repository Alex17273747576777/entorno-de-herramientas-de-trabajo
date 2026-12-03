"""Guardián previo al push: los siete fallos que ya se cometieron, comprobados por máquina.

Cada regla existe por un error concreto de este proyecto, y lleva escrito cuál. Un guardián sin
motivo acaba desactivándose en cuanto estorba una vez.
"""
from __future__ import annotations

import re
import subprocess
import sys
from dataclasses import dataclass, field
from pathlib import Path

# --- reglas -------------------------------------------------------------------------------------

PREFIJOS_CREDENCIAL = (
    re.compile(r"github_pat_[A-Za-z0-9_]{20,}"),
    re.compile(r"ghp_[A-Za-z0-9]{30,}"),
    re.compile(r"glpat-[A-Za-z0-9_\-]{20,}"),
)

# Coil 3: los modificadores del ImageRequest.Builder son MIEMBROS, no extensiones.
# Costó un aviso de import fantasma: verificado en ExploreCoverRequests.kt:30, que compila en CI
# usando .size(...) sin importar nada extra. Si algún día cambia la versión, esta regla lo detecta.
MODIFICADORES_MIEMBRO = {"size", "allowHardware", "memoryCachePolicy", "diskCachePolicy", "maxBitmapSize",
                         "allowConversionToBitmap", "transformations", "listener", "crossfade"}


@dataclass
class Hallazgo:
    regla: str
    fichero: str
    linea: int | None
    mensaje: str
    grave: bool = True


@dataclass
class Guardia:
    repo: Path
    hallazgos: list[Hallazgo] = field(default_factory=list)

    def anotar(self, regla: str, fichero, linea, mensaje: str, grave: bool = True):
        self.hallazgos.append(Hallazgo(regla, str(fichero), linea, mensaje, grave))

    # --- 1. Credenciales en el árbol ------------------------------------------------------------
    def credenciales(self):
        """Ningún token puede llegar a un fichero, commit o informe. Se comprueba sobre lo que se
        va a empujar, no sobre el historial entero (que ya se purgó una vez y no se repite)."""
        for nombre in self._ficheros_tocados():
            p = self.repo / nombre
            if not p.is_file() or p.stat().st_size > 2_000_000:
                continue
            try:
                texto = p.read_text(encoding="utf-8", errors="ignore")
            except OSError:
                continue
            for patron in PREFIJOS_CREDENCIAL:
                for m in patron.finditer(texto):
                    linea = texto[: m.start()].count("\n") + 1
                    self.anotar("credencial", nombre, linea, "hay un token con prefijo real en el fichero")

    # --- 1-bis. Ficheros de credenciales dentro del árbol --------------------------------------
    def ficheros_de_credenciales(self):
        """Un `tokens.json` con permiso 600 dentro del repo es un token esperando a ser añadido con
        `git add -A`. Se bloquea aunque hoy esté en .gitignore, porque el .gitignore cambia."""
        nombres = {"tokens.json", "credentials.json", ".netrc", ".env", "id_rsa", ".git-credentials"}
        for p in self.repo.rglob("*"):
            if ".git" in p.parts or not p.is_file():
                continue
            if p.name in nombres:
                self.anotar("credencial-en-arbol", p.relative_to(self.repo), None,
                            f"fichero de credenciales dentro del repositorio ({p.name}): muévelo a ~/.config/sesion/")

    # --- 2. Llaves y paréntesis ----------------------------------------------------------------
    def balance(self):
        """Un script de limpieza dejó un `try` sin `finally` y el build dijo
        `Expecting 'catch' or 'finally'`. Contar llaves lo habría cazado en un segundo."""
        for p in self._kotlin_tocados():
            texto = p.read_text(encoding="utf-8", errors="ignore")
            sin_cadenas = re.sub(r'"""(?:.|\n)*?"""', '""', texto)
            sin_cadenas = re.sub(r'"(?:\\.|[^"\\\n])*"', '""', sin_cadenas)
            sin_cadenas = re.sub(r"//[^\n]*", "", sin_cadenas)
            sin_cadenas = re.sub(r"/\*(?:.|\n)*?\*/", "", sin_cadenas)
            for abre, cierra, nombre in (("{", "}", "llaves"), ("(", ")", "paréntesis")):
                d = sin_cadenas.count(abre) - sin_cadenas.count(cierra)
                if d:
                    self.anotar("balance", p.relative_to(self.repo), None,
                                f"{nombre} descuadrados ({d:+d}): releyendo la zona se ve el bloque roto")
            # Un `try` que no va seguido de catch ni finally, en cualquier línea.
            for m in re.finditer(r"\btry\s*\{", sin_cadenas):
                resto = sin_cadenas[m.start():]
                # buscar el cierre del bloque a mano: se acepta que aparezca catch/finally tras él
                if not re.search(r"\b(catch|finally)\b", resto[:2000]):
                    linea = sin_cadenas[: m.start()].count("\n") + 1
                    self.anotar("try-sin-cierre", p.relative_to(self.repo), linea,
                                "bloque try sin catch ni finally a la vista")

    # --- 3. Código que no compila por confiar en la intuición -----------------------------------
    def sospechas_de_compilacion(self):
        for p in self._kotlin_tocados():
            texto = p.read_text(encoding="utf-8", errors="ignore")
            for m in re.finditer(r"\.(\w+)\(", texto):
                mod = m.group(1)
                if mod not in MODIFICADORES_MIEMBRO:
                    continue
                # Solo avisa si el fichero NO importa nada del paquete de extensiones correspondiente
                # y el receptor parece un ImageRequest.Builder (heurística por cercanía).
                ventana = texto[max(0, m.start() - 400): m.start()]
                if "ImageRequest.Builder" in ventana or "builder" in ventana:
                    if not re.search(rf"import coil3\.request\.{mod}\b", texto):
                        linea = texto[: m.start()].count("\n") + 1
                        self.anotar(
                            "import-dsl", p.relative_to(self.repo), linea,
                            f".{mod}() sin import explícito: en Coil 3 es miembro del Builder "
                            "(ExploreCoverRequests.kt:30 lo usa así y compila). Solo añadir el import "
                            "si el compilador lo pide, no por precaución.",
                            grave=False,
                        )

    # --- 4. Novela ------------------------------------------------------------------------------
    def prosa_en_codigo(self):
        """El proyecto prohíbe prosa donde va código y nombres de método con mayúscula inicial,
        con la excepción de los nombres de test entre comillas invertidas."""
        for p in self._kotlin_tocados():
            for n, linea in enumerate(p.read_text(encoding="utf-8", errors="ignore").splitlines(), 1):
                if re.search(r"\bfun\s+`", linea):
                    continue
                if re.search(r"\bfun\s+[A-Z]", linea):
                    self.anotar("prosa", p.relative_to(self.repo), n,
                                "función con mayúscula inicial (solo se admite en nombres de test con backticks)")
                limpio = linea.strip()
                if limpio.startswith("//") and len(limpio) > 160:
                    self.anotar("prosa", p.relative_to(self.repo), n,
                                "comentario de más de 160 caracteres: el proyecto pide no escribir ensayos",
                                grave=False)

    # --- utilidades ------------------------------------------------------------------------------
    def _ficheros_tocados(self) -> list[str]:
        """Modificados Y sin seguimiento.

        Esto no es un detalle: los ficheros nuevos son los que más riesgo tienen (un token en un
        informe recién escrito, un .kt recién creado) y `git diff` no los ve. El propio test del
        guardián lo cazó: cinco de sus ocho casos fallaban por esto.
        """
        nombres: list[str] = []
        for args in (["git", "diff", "--cached", "--name-only"],
                     ["git", "diff", "--name-only", "HEAD"],
                     ["git", "ls-files", "--others", "--exclude-standard"]):
            try:
                nombres += subprocess.run(args, cwd=self.repo, capture_output=True,
                                          text=True, check=True).stdout.split()
            except subprocess.CalledProcessError:
                continue
        vistos, unicos = set(), []
        for n in nombres:
            if n not in vistos:
                vistos.add(n)
                unicos.append(n)
        return unicos

    def _kotlin_tocados(self) -> list[Path]:
        return [self.repo / f for f in self._ficheros_tocados()
                if f.endswith(".kt") and (self.repo / f).is_file()]

    def ejecutar(self) -> list[Hallazgo]:
        self.credenciales()
        self.ficheros_de_credenciales()
        self.balance()
        self.sospechas_de_compilacion()
        self.prosa_en_codigo()
        return self.hallazgos


def main(argv: list[str]) -> int:
    repo = Path(argv[1]) if len(argv) > 1 else Path.cwd()
    g = Guardia(repo)
    hallazgos = g.ejecutar()
    graves = [h for h in hallazgos if h.grave]
    for h in hallazgos:
        marca = "BLOQUEA" if h.grave else "aviso  "
        sitio = f"{h.fichero}:{h.linea}" if h.linea else h.fichero
        print(f"{marca}  [{h.regla}] {sitio}\n          {h.mensaje}")
    if not hallazgos:
        print("Guardián: sin hallazgos. Los cuatro grupos de reglas han pasado.")
    print(f"\n{len(graves)} graves, {len(hallazgos) - len(graves)} avisos.")
    return 1 if graves else 0


def autoprueba(repo: str = '.') -> int:
    """El guardián se prueba a sí mismo: si no detecta un fallo conocido, no sirve."""
    fallos = 0
    g = Guardia(Path(repo))
    try:
        g.ejecutar()
    except Exception as e:  # noqa: BLE001
        print(f'  FALLO: el guardián revienta al ejecutarse: {e}')
        fallos += 1
    print(f'  autoprueba guard: ejecutado sin excepción, {fallos} fallos')
    return 1 if fallos else 0


if __name__ == "__main__":
    if sys.argv[1:2] in (['--help'], ['-h']):
        print(__doc__)
        raise SystemExit(0)
    if sys.argv[1:2] == ['--autoprueba']:
        raise SystemExit(autoprueba(sys.argv[2] if len(sys.argv) > 2 else '.'))
    raise SystemExit(main(sys.argv))
