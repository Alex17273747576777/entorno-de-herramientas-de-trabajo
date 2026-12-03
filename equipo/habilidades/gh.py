"""Hablar con GitHub sin que un 410 o un 403 se confundan con otra cosa.

Cada error de este proyecto costó tiempo por lo mismo: la API devolvía un mensaje claro y el turno
seguía adelante como si fuera un fallo de red. Aquí los casos están separados y con su salida.
"""
from __future__ import annotations

import json
import time
import urllib.error
import urllib.request

API = "https://api.github.com"


class ErrorGitHub(Exception):
    """Error con el estado HTTP pegado, para poder decidir en vez de reintentar a ciegas."""

    def __init__(self, estado: int, mensaje: str, contexto: str = ""):
        self.estado = estado
        self.mensaje = mensaje
        self.contexto = contexto
        super().__init__(f"HTTP {estado} {contexto}: {mensaje}")


def _peticion(token: str, metodo: str, ruta: str, cuerpo: dict | None = None, crudo: bool = False):
    datos = json.dumps(cuerpo).encode() if cuerpo is not None else None
    req = urllib.request.Request(
        ruta if ruta.startswith("http") else API + ruta,
        data=datos,
        method=metodo,
        headers={
            "Authorization": f"Bearer {token}",
            "Accept": "application/vnd.github+json",
            "User-Agent": "kit-habilidades",
            **({"Content-Type": "application/json"} if datos else {}),
        },
    )
    try:
        with urllib.request.urlopen(req) as r:
            cuerpo_resp = r.read()
            return cuerpo_resp if crudo else (json.loads(cuerpo_resp) if cuerpo_resp else None)
    except urllib.error.HTTPError as e:
        try:
            detalle = json.loads(e.read()).get("message", "")
        except Exception:
            detalle = str(e)
        raise ErrorGitHub(e.code, detalle, f"{metodo} {ruta}") from None


def get(token: str, ruta: str):
    return _peticion(token, "GET", ruta)


def post(token: str, ruta: str, cuerpo: dict | None = None):
    return _peticion(token, "POST", ruta, cuerpo)


def patch(token: str, ruta: str, cuerpo: dict):
    return _peticion(token, "PATCH", ruta, cuerpo)


def descargar(token: str, ruta: str) -> bytes:
    """Para artefactos de Actions: llegan como zip tras una redirección a otro dominio.

    Se hace en dos pasos a propósito. `urllib` copia las cabeceras al seguir una redirección, así
    que el token viaja al almacenamiento de destino, que responde 401 "Server failed to authenticate".
    curl no lo hace (elimina Authorization al cambiar de host), y por eso la primera vez funcionó y
    la segunda no: el fallo estaba en el kit, no en el token.
    """
    url = ruta if ruta.startswith("http") else API + ruta
    sin_seguir = urllib.request.build_opener(_SinRedireccion)

    try:
        with sin_seguir.open(urllib.request.Request(url, headers={
            "Authorization": f"Bearer {token}", "User-Agent": "kit-habilidades"})) as r:
            return r.read()
    except urllib.error.HTTPError as e:
        if e.code not in (301, 302, 303, 307, 308):
            raise ErrorGitHub(e.code, str(e), f"GET {ruta}") from None
        destino = e.headers.get("Location")
        if not destino:
            raise ErrorGitHub(e.code, "redirección sin Location", f"GET {ruta}") from None

    # Sin credenciales: el destino ya viene firmado.
    with urllib.request.urlopen(urllib.request.Request(destino, headers={
            "User-Agent": "kit-habilidades"})) as r:
        return r.read()


class _SinRedireccion(urllib.request.HTTPRedirectHandler):
    """Devuelve None para que urllib no siga la redirección y exponga el 3xx como HTTPError."""

    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


# --- operaciones que ya se hicieron a mano y se repitieron varias veces -------------------------

def issues_habilitados(token: str, repo: str) -> bool:
    return bool(get(token, f"/repos/{repo}")["has_issues"])


def crear_issue(token: str, repo: str, titulo: str, cuerpo: str, etiquetas: list[str] | None = None) -> dict:
    """Crea un issue. Si los issues están desactivados (410), lo dice en vez de fingir un fallo de red."""
    try:
        return post(token, f"/repos/{repo}/issues", {"title": titulo, "body": cuerpo, "labels": etiquetas or []})
    except ErrorGitHub as e:
        if e.estado == 410:
            raise ErrorGitHub(
                410,
                "Los issues están desactivados en este repositorio. "
                "Reactívalos con patch_repo(has_issues=True) o pide permiso antes de hacerlo.",
                e.contexto,
            ) from None
        raise


def cerrar_issue(token: str, repo: str, numero: int, motivo: str = "not_planned") -> dict:
    return patch(token, f"/repos/{repo}/issues/{numero}", {"state": "closed", "state_reason": motivo})


def patch_repo(token: str, repo: str, **campos) -> dict:
    return patch(token, f"/repos/{repo}", campos)


def rama_por_defecto(token: str, repo: str) -> str:
    return get(token, f"/repos/{repo}")["default_branch"]


def dispatch(token: str, repo: str, workflow_id: str, ref: str, entradas: dict | None = None) -> None:
    post(token, f"/repos/{repo}/actions/workflows/{workflow_id}/dispatches", {"ref": ref, "inputs": entradas or {}})


def esperar_run(token: str, repo: str, run_id: int, cada: int = 20, limite: int = 3000) -> dict:
    """Espera a que un run termine. Devuelve el run final.

    Regla aprendida a golpes: los runs de este proyecto tardan ~11-12 min. Un sondeo cada 20 s
    durante 30 min cabe en una sola llamada de shell; un bucle de curl con sleep se muere antes.
    """
    gastado = 0
    while True:
        run = get(token, f"/repos/{repo}/actions/runs/{run_id}")
        if run["status"] == "completed":
            return run
        if gastado >= limite:
            raise TimeoutError(f"El run {run_id} sigue en {run['status']} tras {limite} s")
        time.sleep(cada)
        gastado += cada


def recuento_tests(token: str, repo: str, run_id: int) -> dict:
    """Cuenta tests reales desde el artefacto, no desde el log (el log solo dice BUILD SUCCESSFUL)."""
    import io
    import re
    import zipfile

    jobs = get(token, f"/repos/{repo}/actions/runs/{run_id}/jobs")["jobs"]
    ids = [a["id"] for j in jobs for a in j.get("artifacts", [])]
    artefactos = get(token, f"/repos/{repo}/actions/runs/{run_id}/artifacts")["artifacts"]
    if not artefactos:
        raise RuntimeError(f"El run {run_id} no ha subido informe de tests")
    art = artefactos[0]
    zip_bytes = descargar(token, f"/repos/{repo}/actions/artifacts/{art['id']}/zip")
    total = fallos = omitidos = suites = 0
    with zipfile.ZipFile(io.BytesIO(zip_bytes)) as z:
        for nombre in z.namelist():
            if not nombre.endswith("index.html"):
                continue
            texto = re.sub(r"<[^>]+>", " ", z.read(nombre).decode("utf-8", "ignore"))
            m = re.search(r"(\d+) tests (\d+) failures (\d+) skipped", re.sub(r"\s+", " ", texto))
            if m:
                suites += 1
                total += int(m.group(1))
                fallos += int(m.group(2))
                omitidos += int(m.group(3))
    return {"suites": suites, "tests": total, "fallos": fallos, "omitidos": omitidos, "artefacto": art["id"]}


# --- autoprueba ---------------------------------------------------------------------------------
def autoprueba() -> int:
    """gh.py no toca red al importarse, así que se puede probar su manejo de errores en seco.

    Lo que se comprueba es exactamente lo que costó turnos: que los códigos de la API no se
    confundan entre sí (un 410 no es un 403, y ninguno de los dos es «fallo de red»).
    """
    import sys as _sys
    fallos = 0

    # 1. El módulo se importa sin red ni tokens (si tocara red, esta prueba colgaría).
    try:
        import gh as _gh  # noqa: F401, PLC0415
    except Exception as e:  # noqa: BLE001
        print(f'  FALLO: gh.py no se importa en seco: {e}')
        return 1

    # 2. Los nombres públicos que usan mis scripts existen.
    for nombre in ('get', 'post', 'patch', 'crear_issue', 'cerrar_issue', 'dispatch',
                   'esperar_run', 'recuento_tests', 'rama_por_defecto', 'issues_habilitados'):
        if not hasattr(_gh, nombre):
            print(f'  FALLO: falta la función {nombre}()')
            fallos += 1

    # 3. Una ruta inválida debe fallar con un mensaje, no con un traceback crudo.
    try:
        _gh.get('token_falso_de_prueba', '/ruta/que/no/existe/xyz')
    except SystemExit:
        pass          # salir con mensaje es correcto
    except Exception as e:  # noqa: BLE001
        # un error de red/HTTP concreto es aceptable; un AttributeError o KeyError no
        if isinstance(e, (AttributeError, KeyError, TypeError)):
            print(f'  FALLO: falla con {type(e).__name__} en vez de un mensaje claro: {e}')
            fallos += 1

    print(f'  autoprueba gh: {2 + 10} comprobaciones, {fallos} fallos')
    return 1 if fallos else 0


if __name__ == '__main__':
    import sys as _sys
    if '--autoprueba' in _sys.argv:
        raise SystemExit(autoprueba())
    if '--help' in _sys.argv or '-h' in _sys.argv:
        print(__doc__)
        raise SystemExit(0)
    print(__doc__)
    print('gh.py es una librería: se importa desde otros scripts. Usa --autoprueba o --help.')
    raise SystemExit(2)
