---
title: Install
description: How to install Whisper Ultra on macOS.
---

# Install

Whisper Ultra is a native macOS app. Two ways in:

## Drag-to-install (recommended)

1. Download `WhisperUltra-{{version}}-universal.dmg` from
   [the latest release]({{repo}}/releases/latest).
2. Open the DMG.
3. Drag **Whisper Ultra** into **Applications**.
4. Launch from Spotlight or `/Applications`.

If macOS refuses to open the app because it's from an unidentified developer,
right-click → **Open** the first time and confirm. Whisper Ultra is signed
ad-hoc until we have a paid Apple Developer ID; this is a one-time hurdle.

## Curl one-liner

For headless installs or scripted setup:

```bash
curl -fsSL https://mpjhorner.github.io/WhisperUltra/install.sh | sh
```

This downloads the latest universal DMG, mounts it, copies the `.app` into
`/Applications`, ejects the DMG, and exits.

## Build from source

```bash
git clone {{repo}}
cd WhisperUltra
make icon      # rasterise icon/icon.svg -> icon/AppIcon.icns
make app       # release .app for host arch (or `make app-universal`)
open target/$(rustc -vV | awk '/host:/ { print $$2 }')/release/WhisperUltra.app
```

You'll need:

- Rust ≥ 1.85 (`rustup` recommended)
- Xcode Command Line Tools
- Python 3.11+ (the app provisions its own venv, but it needs `python3`
  somewhere on `PATH` if `uv` is missing)

## First launch checklist

The first run does a few things that may need your permission:

1. **Microphone access** — required to record audio.
2. **Accessibility access** — required to paste at the cursor (we synthesize a
   ⌘V keystroke into the focused app).
3. **Parakeet weights download** — ~1.1 GB; pulled from Hugging Face the first
   time the model is invoked.
4. **Python runtime provisioning** — a managed venv under
   `~/Library/Application Support/com.MPJHorner.WhisperUltra/runtime/` with `parakeet-mlx`
   installed via `uv`.

After that you're done — see [Quick start]({{base}}/quick-start/).

## Uninstall

```bash
rm -rf /Applications/"Whisper Ultra.app"
rm -rf "$HOME/Library/Application Support/com.MPJHorner.WhisperUltra"
```

The second command also removes the Parakeet model weights (~1.1 GB) and the
Python runtime venv. Skip it if you plan to reinstall.
