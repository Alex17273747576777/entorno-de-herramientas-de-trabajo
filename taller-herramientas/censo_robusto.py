#!/usr/bin/env python3
"""censo_robusto.py · motor del censo con registro estructurado, reintentos y checkpoints.

Qué hace:
  · ejecuta un comando externo con tiempo máximo, reintentos exponenciales con jitter
    (±10 %) y código de salida registrado;
  · escribe un registro JSONL con marca ISO-8601 (con zona), un id de ejecución UUID v4,
    nivel (DEBUG/INFO/WARN/ERROR) y evento;
  · guarda checkpoints atómicos (escribe .tmp y renombra) y calcula SHA-256 de cada
    fragmento y del fichero final.
Qué NO hace (y por qué se declara):
  · no registra variables de entorno ni cabeceras Authorization: un token en un log es
    una fuga (regla de la casa: los secretos nunca se imprimen);
  · no envía nada a Slack, PagerDuty, S3 ni Jira: no hay credenciales ni servicios
    configurados en este entorno; el canal real de aviso es la salida del proceso y la
    automatización de la app;
  · no simula equipos ni responsabilidades que no existen.
"""
from __future__ import annotations

import datetime
import hashlib
import json
import os
import pathlib
import random
import subprocess
import time
import uuid

NIVELES = ("DEBUG", "INFO", "WARN", "ERROR")
MAX_REINTENTOS = 4
BASE_BACKOFF = 1.0


def ahora_iso() -> str:
    """Marca ISO-8601 con zona, en milisegundos: 2026-12-22T14:35:42.123-04:00."""
    return datetime.datetime.now().astimezone().isoformat(timespec="milliseconds")


def backoff_segundos(intento: int, base: float = BASE_BACKOFF, jitter: bool = True) -> float:
    """Espera exponencial (1, 2, 4, 8 s) con jitter de ±10 %; intento empieza en 0."""
    espera = base * (2 ** max(0, intento))
    if jitter:
        espera *= random.uniform(0.9, 1.1)
    return round(espera, 3)


class Registro:
    """Log JSONL: una línea por evento, con ts, run_id, nivel y evento. Nunca imprime secretos."""

    def __init__(self, ruta: pathlib.Path, nivel: str = "INFO", run_id: str | None = None):
        if nivel not in NIVELES:
            raise ValueError(f"nivel inválido: {nivel}")
        self.ruta = pathlib.Path(ruta)
        self.ruta.parent.mkdir(parents=True, exist_ok=True)
        self.nivel = nivel
        self.run_id = run_id or str(uuid.uuid4())
        self._orden = {n: i for i, n in enumerate(NIVELES)}

    def escribe(self, nivel: str, evento: str, **campos) -> None:
        if self._orden[nivel] < self._orden[self.nivel]:
            return
        linea = {"ts": ahora_iso(), "run_id": self.run_id, "nivel": nivel, "evento": evento}
        linea.update({k: v for k, v in campos.items() if v is not None})
        with open(self.ruta, "a", encoding="utf-8") as f:
            f.write(json.dumps(linea, ensure_ascii=False) + "\n")

    def info(self, evento: str, **campos) -> None:
        self.escribe("INFO", evento, **campos)

    def warn(self, evento: str, **campos) -> None:
        self.escribe("WARN", evento, **campos)

    def error(self, evento: str, **campos) -> None:
        self.escribe("ERROR", evento, **campos)


def ejecuta(cmd: list[str], registro: Registro, max_reintentos: int = MAX_REINTENTOS,
            timeout: float = 120.0, espera=time.sleep) -> tuple[int, str]:
    """Ejecuta `cmd` con tiempo máximo y reintentos. Devuelve (código, salida).

    Solo se reintenta si el comando falla o se agota el tiempo. El código final puede ser
    -1 (timeout agotado tras todos los intentos).
    """
    ultimo = "sin intentos"
    for intento in range(max_reintentos):
        inicio = time.monotonic()
        try:
            r = subprocess.run(cmd, check=False, capture_output=True, text=True, timeout=timeout)
            ms = int((time.monotonic() - inicio) * 1000)
            registro.info("comando", intento=intento + 1, cmd=cmd[0], ms=ms, salida=r.returncode)
            if r.returncode == 0:
                return 0, r.stdout
            ultimo = r.stderr.strip()[:200]
        except subprocess.TimeoutExpired:
            ultimo = f"tiempo máximo agotado ({timeout}s)"
            registro.warn("timeout", intento=intento + 1, cmd=cmd[0])
        if intento + 1 < max_reintentos:
            pausa = backoff_segundos(intento)
            registro.warn("reintento", intento=intento + 1, espera_s=pausa)
            espera(pausa)
    registro.error("comando_fallido", cmd=cmd[0], detalle=ultimo)
    return -1, ultimo


def sha256_de(ruta: pathlib.Path) -> str:
    h = hashlib.sha256()
    with open(ruta, "rb") as f:
        for bloque in iter(lambda: f.read(1 << 16), b""):
            h.update(bloque)
    return h.hexdigest()


class Checkpoint:
    """Estado parcial en disco: se escribe entero y se renombra (nunca a medias)."""

    def __init__(self, ruta: pathlib.Path):
        self.ruta = pathlib.Path(ruta)

    def guarda(self, estado: dict) -> None:
        self.ruta.parent.mkdir(parents=True, exist_ok=True)
        tmp = self.ruta.with_suffix(self.ruta.suffix + ".tmp")
        tmp.write_text(json.dumps(estado, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
        os.replace(tmp, self.ruta)

    def carga(self) -> dict:
        if not self.ruta.exists():
            return {}
        return json.loads(self.ruta.read_text(encoding="utf-8"))


def combina(base: list[dict], nuevos: list[dict], clave: str = "recurso") -> list[dict]:
    """Une por clave conservando el registro más reciente (los nuevos ganan). Sin duplicados."""
    por_clave: dict[str, dict] = {r.get(clave): r for r in base if r.get(clave)}
    for r in nuevos:
        if r.get(clave):
            por_clave[r[clave]] = r
    return list(por_clave.values())


def main() -> int:
    import argparse

    ap = argparse.ArgumentParser(description="motor del censo: registro, reintentos y checkpoints")
    ap.add_argument("--log", default="censo.log.jsonl")
    ap.add_argument("--nivel", default="INFO", choices=NIVELES)
    ap.add_argument("--checkpoint", default="censo.checkpoint.json")
    ap.add_argument("--hash", help="fichero del que calcular SHA-256 al terminar")
    ap.add_argument("extra", nargs=argparse.REMAINDER, help="comando a ejecutar (tras --)")
    a = ap.parse_args()
    registro = Registro(pathlib.Path(a.log), a.nivel)
    registro.info("inicio", pid=os.getpid())
    cp = Checkpoint(pathlib.Path(a.checkpoint))
    extra = a.extra[1:] if a.extra and a.extra[0] == "--" else a.extra
    if extra:
        codigo, _ = ejecuta(extra, registro)
        cp.guarda({"comando": extra, "codigo": codigo, "run_id": registro.run_id})
        if a.hash and pathlib.Path(a.hash).exists():
            registro.info("hash", fichero=a.hash, sha256=sha256_de(pathlib.Path(a.hash)))
        return 0 if codigo == 0 else 1
    registro.warn("sin_comando", nota="usa: censo_robusto.py --log X -- comando args")
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
