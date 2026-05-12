<p align="center">
  <img src="docs/assets/icon-512.png" alt="Whisper Ultra app icon — four white sound-wave bars of varying height on a violet→indigo macOS squircle" width="180" height="180"/>
</p>

# Whisper Ultra

A snappy, hotkey-first macOS dictation app. Hold a key, talk, and your words land where the cursor is — powered by NVIDIA **Parakeet** running on-device via [MLX](https://github.com/ml-explore/mlx). Built in Rust + native AppKit, runs entirely on your machine, no telemetry, no cloud account, no API key.

[![CI](https://github.com/MPJHorner/WhisperUltra/actions/workflows/ci.yml/badge.svg)](https://github.com/MPJHorner/WhisperUltra/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/MPJHorner/WhisperUltra?display_name=tag&sort=semver)](https://github.com/MPJHorner/WhisperUltra/releases/latest)
[![Docs](https://img.shields.io/badge/docs-mpjhorner.github.io-8b5cf6)](https://mpjhorner.github.io/WhisperUltra/)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.85%2B-orange.svg)](https://www.rust-lang.org)
[![Platform](https://img.shields.io/badge/platform-macOS%2012%2B-lightgrey.svg)](https://github.com/MPJHorner/WhisperUltra/releases/latest)

> **Full documentation: [mpjhorner.github.io/WhisperUltra](https://mpjhorner.github.io/WhisperUltra/)** · [Install](https://mpjhorner.github.io/WhisperUltra/install/) · [Quick start](https://mpjhorner.github.io/WhisperUltra/quick-start/) · [Preferences](https://mpjhorner.github.io/WhisperUltra/configuration/) · [Models](https://mpjhorner.github.io/WhisperUltra/models/) · [Changelog](https://mpjhorner.github.io/WhisperUltra/changelog/)

![Whisper Ultra HUD shown in two states: the listening state with a red recording dot and the partial transcript 'hello world this is a test of whisper ult' with a typing cursor; below, the pasted state with a green dot and the final transcript 'Hello world. This is a test of Whisper Ultra.'](docs/screenshot-hud.png)

## Why

WhisperFlow needs an internet round-trip and $15/month. SuperWhisper is closed-source and still pulls Whisper. macOS Dictation is inline-only and won't paste into half the apps you actually use. Whisper Ultra is the local-first alternative: a real Mac menu-bar app that runs **Parakeet-TDT** on the GPU via MLX, shows the partial transcription in a tiny floating HUD as you speak, copies the final text to your clipboard, and synthesises a ⌘V into whichever app owns focus. Your microphone audio never leaves the machine.

## Install

> ### 🚀 macOS — one line
>
> ```sh
> curl -fsSL https://mpjhorner.github.io/WhisperUltra/install.sh | sh
> ```
>
> Detects the latest universal `.dmg` from the [latest release](https://github.com/MPJHorner/WhisperUltra/releases/latest), mounts it, drops **Whisper Ultra.app** into `/Applications`, clears the Gatekeeper quarantine flag, and ejects. Launch it from Spotlight or `open "/Applications/Whisper Ultra.app"` and grant Microphone + Accessibility on first run.

Prefer the manual route? Download the `.dmg` from the [latest release](https://github.com/MPJHorner/WhisperUltra/releases/latest), drag **Whisper Ultra.app** into `/Applications`, right-click → **Open** the first time. Build-from-source instructions are on the [install page](https://mpjhorner.github.io/WhisperUltra/install/).

## Quick start

Launch the app — a small 🎙 icon appears in your menu bar, no Dock icon. Then:

```
⌥Space (hold)  →  speak  →  release  →  text pastes at the cursor
```

While you hold, a small HUD floats above your work with the partial
transcription building up in real time. When you let go, the final text is on
your clipboard *and* in whichever app had focus.

| Action                        | Default keystroke |
|-------------------------------|-------------------|
| Push-to-talk dictation        | hold **⌥ Space** |
| Open settings                 | menu bar → ⚙︎     |
| Quit                          | menu bar → Quit   |

Every binding is rebindable in **Preferences** (settings persist at
`~/Library/Application Support/com.MPJHorner.WhisperUltra/settings.json`).

## What it does

- **On-device Parakeet** — the sidecar loads `parakeet-tdt-0.6b-v2` via
  `parakeet-mlx`. End-to-end ~140 ms per second of audio on an M1 Air, ~70 ms
  on a Studio.
- **Live HUD** — a borderless, always-on-top widget that pops up while you
  hold the hotkey and shows the partial transcript streaming in. Goes away as
  soon as you release.
- **Clipboard + paste-at-cursor** — final text lands on the clipboard, then a
  synthetic ⌘V is sent to the focused app. Works in iMessage, Slack, VS Code,
  any browser field, your shell. No app integration needed.
- **Self-provisioning runtime** — first launch creates a managed Python venv
  under `~/Library/Application Support/com.MPJHorner.WhisperUltra/runtime/` using
  [`uv`](https://docs.astral.sh/uv/) and installs `parakeet-mlx`. You do not
  manage pip dependencies.
- **In-app auto-update** — once a day Whisper Ultra polls the GitHub Releases
  API. When a newer release exists you get a banner with **Update now**;
  click it and the app downloads the universal `.dmg`, hands control to a
  detached helper script that waits for the running process to exit, swaps
  the bundle in `/Applications`, strips quarantine, and relaunches. One
  networked feature, no telemetry.
- **Menu-bar only** — `LSUIElement` app, no Dock noise. The menu-bar icon is
  the entire UI surface when you're not dictating.

## Models

| Setting     | HF model                                  | Size on disk | Latency / sec audio (M1 Air) |
|-------------|-------------------------------------------|--------------|------------------------------|
| `standard`  | `mlx-community/parakeet-tdt-0.6b-v2`      | ~1.1 GB      | ~140 ms                      |
| `large`     | `mlx-community/parakeet-tdt-1.1b-v2`      | ~2.3 GB      | ~250 ms                      |

The model downloads on first use under
`~/Library/Application Support/com.MPJHorner.WhisperUltra/models/`. Switching variants in
**Preferences** reloads the sidecar in place — no app restart.

Full reference: [Models](https://mpjhorner.github.io/WhisperUltra/models/).

## Configuration

`~/Library/Application Support/com.MPJHorner.WhisperUltra/settings.json` is auto-created on
first run. Open **Preferences** to edit through the GUI, or hand-edit:

```json
{
  "hotkey": {
    "push_to_talk": "Alt+Space",
    "press_mode": "hold"
  },
  "model": "standard",
  "auto_paste": true,
  "show_hud": true,
  "trailing_space": true
}
```

`press_mode` is `"hold"` by default (push-to-talk: hold the key, release to
transcribe). Switch to `"toggle"` in Preferences for press-once-to-start,
press-again-to-stop hands-free dictation.

Every field is documented at
[mpjhorner.github.io/WhisperUltra/configuration/](https://mpjhorner.github.io/WhisperUltra/configuration/).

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

The **transcriber** is a Python sidecar embedded in the Rust binary that runs
under the managed venv and speaks JSON-RPC over stdio. Rust owns the
lifecycle and restarts it if it dies. The whole pipeline never crosses a
network socket — capture, transcription, and paste are all in-process or
in-OS.

## Development

```sh
# Iterate without a bundle (logs to stderr; useful during debugging)
make run

# Build a release .app bundle and launch it
make app
open "target/$(rustc -vV | awk '/host:/ { print $2 }')/release/WhisperUltra.app"

# Pre-commit gate: fmt + clippy -D warnings + tests
make check

# Universal .app + .dmg (Apple Silicon + Intel, signed if APPLE_CERT_ID is set)
make dmg-universal
```

CI runs `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test`, and a site build on every push. Tags `v*.*.*` fan out to the [release workflow](.github/workflows/release.yml) which builds per-arch + universal `.app` bundles, lipos them together, wraps each in a `.dmg`, computes SHA-256, and attaches everything to a GitHub release. The docs site rebuilds on every push to `main`.

## Documentation

The [docs site](https://mpjhorner.github.io/WhisperUltra/) is the canonical user-facing reference:

- **[Install](https://mpjhorner.github.io/WhisperUltra/install/)** — DMG, Gatekeeper, build-from-source, uninstall
- **[Quick start](https://mpjhorner.github.io/WhisperUltra/quick-start/)** — first transcription in 30 seconds
- **[Preferences](https://mpjhorner.github.io/WhisperUltra/configuration/)** — every settings field, every default
- **[Models](https://mpjhorner.github.io/WhisperUltra/models/)** — Parakeet variants, accuracy/speed tradeoffs
- **[Privacy](https://mpjhorner.github.io/WhisperUltra/privacy/)** — exactly what touches the network, and what doesn't
- **[Comparison](https://mpjhorner.github.io/WhisperUltra/comparison/)** — vs WhisperFlow, SuperWhisper, macOS Dictation
- **[Troubleshooting](https://mpjhorner.github.io/WhisperUltra/troubleshooting/)** — permission gotchas, sidecar bootstrap failures
- **[Changelog](https://mpjhorner.github.io/WhisperUltra/changelog/)** — every release

## Sister projects

Part of the **Ultra** family of local-first developer tools:

- **[MailBox Ultra](https://github.com/MPJHorner/MailboxUltra)** — local SMTP fake inbox with native WebKit HTML preview.
- **[Screenshot Ultra](https://github.com/MPJHorner/ScreenshotUltra)** — snappy hotkey-first screenshot + screen recorder with native annotation editor.
- **[Postbin Ultra](https://github.com/MPJHorner/PostbinUltra)** — local HTTP request inspector with JSON tree view, forward + replay.
- **[IDE Ultra](https://github.com/MPJHorner/IdeUltra)** — local-first native code IDE in pure Rust + egui.

Same posture across all four: native, snappy, local-first, no telemetry, MIT.

## Contributing

Issues and pull requests welcome. `make check` before submitting; if you're adding a feature, add a test alongside (the `audio`, `hotkey`, `settings`, and `updater` modules all have working examples). `src/app.rs` and `src/main.rs` are coverage-exempt — egui is immediate-mode and the data structures it consumes are tested independently.

## License

[MIT](LICENSE) © 2026 Matt Horner. Parakeet weights are CC-BY-4.0 from NVIDIA.
