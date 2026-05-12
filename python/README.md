# Whisper Ultra · Python sidecar

The Rust app spawns `python __main__.py` against a managed venv at
`~/Library/Application Support/com.MPJHorner.WhisperUltra/runtime/.venv`. The Rust side
provisions that venv on first launch via `uv` (or `python3 -m venv` if
`uv` is missing) and installs the requirements below.

```
parakeet-mlx >= 0.3
numpy        >= 1.26
```

The script source is **embedded** in the Rust binary at compile time
(`include_str!` in `src/transcriber.rs`) and copied into the runtime dir
at start. To iterate on it directly:

```bash
uv venv .venv --python 3.11
.venv/bin/pip install parakeet-mlx numpy
.venv/bin/python -m whisperultra_transcriber <<< '{"cmd":"configure","model":"mlx-community/parakeet-tdt-0.6b-v2"}'
```
