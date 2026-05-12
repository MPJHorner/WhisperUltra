# Whisper Ultra

> Local dictation for macOS. Hold a hotkey, speak, and your words land where the
> cursor is — powered by NVIDIA **Parakeet** running on-device via MLX.

[![release](https://img.shields.io/github/v/release/MPJHorner/WhisperUltra?display_name=tag&sort=semver)](https://github.com/MPJHorner/WhisperUltra/releases/latest)
[![ci](https://github.com/MPJHorner/WhisperUltra/actions/workflows/ci.yml/badge.svg)](https://github.com/MPJHorner/WhisperUltra/actions/workflows/ci.yml)
[![license](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A WhisperFlow / SuperWhisper alternative that:

- runs entirely **on your Mac** — no cloud, no API key, no telemetry,
- uses **Parakeet-TDT** (NVIDIA's streaming ASR, faster + more accurate than
  Whisper-large on English),
- ships a tiny **floating HUD** that shows the partial transcription as you
  speak,
- copies the final transcript to your clipboard **and pastes it at the cursor**,
- has a real **menu-bar app** with auto-update built in.

## Install

Download the latest `.dmg` from [Releases](https://github.com/MPJHorner/WhisperUltra/releases/latest)
and drag **Whisper Ultra.app** into `/Applications`.

The first launch will:

1. Prompt for **Microphone** and **Accessibility** permission (the latter is
   required to paste at the cursor).
2. Download the Parakeet weights (~1.1 GB) into `~/Library/Application Support/WhisperUltra/models/`.
3. Provision a managed Python venv at `~/Library/Application Support/WhisperUltra/runtime/`
   using [`uv`](https://docs.astral.sh/uv/) (installed automatically if missing).

See the [docs site](https://mpjhorner.github.io/WhisperUltra) for the long form.

## Use

| Action                        | Default keystroke |
|-------------------------------|-------------------|
| Push-to-talk dictation        | hold **⌥ Space** |
| Toggle dictation (hands-free) | double-tap **⌥**  |
| Open settings                 | menu bar → ⚙︎     |
| Quit                          | menu bar → Quit   |

Hold the hotkey, talk, release. The HUD shows the transcription building up
in real time; when you let go, the final text is pasted into whichever app
owns focus.

## Build from source

```bash
git clone https://github.com/MPJHorner/WhisperUltra
cd WhisperUltra
make icon      # rasterise icon/icon.svg -> icon/AppIcon.icns
make run       # debug build, no .app bundle
make app       # release .app for host arch
make dmg       # also wraps it in a .dmg
```

Requires Rust ≥ 1.85, Xcode CLT, and (at runtime) Python 3.11+.

## Architecture

```
┌──────────────────────────────────────────────────────────────┐
│ whisper-ultra (Rust, eframe)                                 │
│                                                              │
│  ┌──────────┐  hotkey   ┌──────────┐  PCM    ┌─────────────┐ │
│  │  menubar │ ───────▶  │ recorder │ ──────▶ │ transcriber │ │
│  └──────────┘  (cpal)   └──────────┘  jsonl  └──────┬──────┘ │
│        ▲                                            │        │
│        │ status                          partial /  │        │
│        │                                  final     ▼        │
│  ┌─────┴────┐                            ┌─────────────────┐ │
│  │ settings │                            │ HUD overlay     │ │
│  └──────────┘                            └─────────────────┘ │
│                                                  │           │
│                                          clipboard + ⌘V      │
└──────────────────────────────────────────────────┼───────────┘
                                                   ▼
                                          (focused app gets text)
```

The **transcriber** is a Python sidecar process in
`~/Library/Application Support/WhisperUltra/runtime/` that loads
`parakeet-mlx`, receives 16 kHz mono PCM frames on stdin, and emits
`{"partial": "..."}` / `{"final": "..."}` JSON lines on stdout. Rust owns
the lifecycle and restarts it if it dies.

## License

[MIT](LICENSE) © MPJHorner. Parakeet weights are CC-BY-4.0 from NVIDIA.

## Related

- [MailboxUltra](https://github.com/MPJHorner/MailboxUltra) — local SMTP fake inbox
- [ScreenshotUltra](https://github.com/MPJHorner/ScreenshotUltra) — annotated screenshots
