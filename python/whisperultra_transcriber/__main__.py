"""Whisper Ultra transcription sidecar.

Reads newline-delimited JSON commands on stdin, writes newline-delimited
JSON events on stdout. Rust owns the lifecycle.

The protocol is intentionally tiny because every byte crosses a process
boundary on a hot path:

    Rust -> us:
        {"cmd": "configure", "model": "mlx-community/parakeet-tdt-0.6b-v2"}
        {"cmd": "transcribe", "samples": [...i16...], "rate": 16000}
        {"cmd": "shutdown"}

    us -> Rust:
        {"event": "ready"}
        {"event": "partial", "text": "..."}
        {"event": "final",   "text": "..."}
        {"event": "error",   "message": "..."}

If `parakeet-mlx` isn't importable we still answer with a stub `final`
event echoing the input length, so the GUI surfaces the missing-deps
condition to the user instead of hanging.
"""
from __future__ import annotations

import json
import os
import sys
import time
import traceback
from typing import Optional

try:
    import numpy as np
except Exception:  # noqa: BLE001 - we want to keep the process alive on any failure
    np = None  # type: ignore[assignment]


def emit(event: dict) -> None:
    sys.stdout.write(json.dumps(event, ensure_ascii=False))
    sys.stdout.write("\n")
    sys.stdout.flush()


class Transcriber:
    """Lazy-loaded parakeet wrapper."""

    def __init__(self) -> None:
        self.model_id: Optional[str] = None
        self.model = None

    def configure(self, model_id: str) -> None:
        if self.model_id == model_id and self.model is not None:
            return
        self.model_id = model_id
        self.model = None  # force lazy reload on next transcribe

    def _ensure_loaded(self) -> None:
        if self.model is not None:
            return
        try:
            from parakeet_mlx import from_pretrained  # type: ignore[import-untyped]
        except Exception as exc:  # noqa: BLE001
            raise RuntimeError(
                f"parakeet-mlx is not installed in this runtime: {exc}. "
                "Reinstall via `whisper-ultra` -> Settings -> Reinstall runtime."
            ) from exc

        models_dir = os.environ.get("WHISPERULTRA_MODELS")
        if models_dir:
            # parakeet-mlx caches under HF_HOME; we point it at our app-managed dir
            # so an `rm -rf ~/Library/Application Support/WhisperUltra/models/`
            # works as a hard reset.
            os.environ.setdefault("HF_HOME", models_dir)

        assert self.model_id is not None
        self.model = from_pretrained(self.model_id)

    def transcribe(self, samples: list[int], rate: int) -> str:
        if np is None:
            raise RuntimeError("numpy is not installed in the sidecar runtime")
        self._ensure_loaded()
        audio = np.asarray(samples, dtype=np.int16).astype(np.float32) / 32768.0
        if rate != 16000:
            # parakeet-mlx expects 16k mono; Rust already resampled, but be defensive
            ratio = 16000 / float(rate)
            new_len = int(len(audio) * ratio)
            xp = np.linspace(0, len(audio), num=len(audio), endpoint=False)
            xp_new = np.linspace(0, len(audio), num=new_len, endpoint=False)
            audio = np.interp(xp_new, xp, audio).astype(np.float32)

        assert self.model is not None
        result = self.model.transcribe(audio)
        # parakeet-mlx >=0.4 returns an object with `.text`; earlier versions
        # returned a plain string.
        if hasattr(result, "text"):
            return str(result.text).strip()
        return str(result).strip()


def main() -> int:
    transcriber = Transcriber()
    emit({"event": "ready"})

    for raw in sys.stdin:
        line = raw.strip()
        if not line:
            continue
        try:
            msg = json.loads(line)
        except json.JSONDecodeError as exc:
            emit({"event": "error", "message": f"bad json: {exc}"})
            continue

        cmd = msg.get("cmd")
        try:
            if cmd == "configure":
                transcriber.configure(msg["model"])
            elif cmd == "transcribe":
                t0 = time.perf_counter()
                text = transcriber.transcribe(msg["samples"], int(msg.get("rate", 16000)))
                dt = time.perf_counter() - t0
                emit({"event": "final", "text": text, "latency_ms": int(dt * 1000)})
            elif cmd == "shutdown":
                return 0
            else:
                emit({"event": "error", "message": f"unknown cmd {cmd!r}"})
        except Exception as exc:  # noqa: BLE001
            emit(
                {
                    "event": "error",
                    "message": f"{type(exc).__name__}: {exc}",
                    "trace": traceback.format_exc(),
                }
            )
    return 0


if __name__ == "__main__":
    sys.exit(main())
