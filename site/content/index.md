---
title: Whisper Ultra
description: Local dictation for macOS, powered by Parakeet. No cloud, no API key, no telemetry.
slug: ""
layout: home
---

# Speak. It pastes.

**Whisper Ultra** is a local-first dictation app for macOS. Hold a hotkey, talk,
and your transcript lands where the cursor is — powered by NVIDIA **Parakeet**
running on-device via [MLX](https://github.com/ml-explore/mlx).

No cloud round-trip. No API key. No telemetry. Your microphone audio never
leaves your Mac.

<div class="cta-row">
  <a class="btn btn-primary" href="{{repo}}/releases/latest">Download for macOS</a>
  <a class="btn btn-secondary" href="{{base}}/quick-start/">Quick start →</a>
</div>

## Why Whisper Ultra

- **On-device.** Parakeet-TDT runs in MLX, so a Mac Studio finishes a 30-second
  utterance in under 800ms. Air models are real-time. Nothing leaves the machine.
- **Drop-in dictation.** A global push-to-talk hotkey, a clipboard write, and a
  synthetic ⌘V into whatever app owns focus. Works in iMessage, VS Code, browser
  fields, terminals — anywhere a keystroke pastes text.
- **Live HUD.** A small floating widget shows the partial transcript as you
  speak. You can see what's being captured without context-switching.
- **Sane defaults.** Sensible hotkey, sensible model, sensible paste behaviour.
  Settings live in a single JSON file you can read.

## How it stacks up

| | Whisper Ultra | WhisperFlow | SuperWhisper | Mac Dictation |
|-|-|-|-|-|
| **Runs locally**          | ✅ | ❌ cloud | ✅ | ✅ |
| **Open source**           | ✅ MIT | ❌ | ❌ | ❌ |
| **No subscription**       | ✅ | ❌ | ❌ | ✅ |
| **Parakeet model**        | ✅ | ❌ Whisper | ❌ Whisper | ❌ |
| **Custom hotkey + paste** | ✅ | ✅ | ✅ | ⚠ system only |
| **HUD**                   | ✅ | ✅ | ✅ | ❌ |

See [comparison]({{base}}/comparison/) for the long-form take.

## Install in 30 seconds

```bash
curl -fsSL https://mpjhorner.github.io/WhisperUltra/install.sh | sh
```

Or grab the [latest release]({{repo}}/releases/latest) directly. macOS 12 (Monterey)
or newer; Apple Silicon recommended.

## What you'll see

The HUD floats above your work while you talk:

```
┌────────────────────────────────────────┐
│ 🔴  Listening…                          │
│     hello world this is a test of      │
└────────────────────────────────────────┘
```

When you let go, the final transcript is copied to the clipboard and pasted at
the cursor:

```
┌────────────────────────────────────────┐
│ 🟢  Pasted                              │
│     Hello world. This is a test of     │
│     Whisper Ultra.                     │
└────────────────────────────────────────┘
```

That's the whole UI. The menu-bar icon is there if you want settings,
otherwise the app stays out of your way.

## Get started

- [Install]({{base}}/install/) — drag-to-install or curl one-liner
- [Quick start]({{base}}/quick-start/) — first launch, permissions, hotkey
- [Preferences]({{base}}/configuration/) — hotkey, model, paste behaviour
- [Models]({{base}}/models/) — Parakeet variants, accuracy/speed tradeoffs
- [Troubleshooting]({{base}}/troubleshooting/) — when things go sideways

Whisper Ultra is **v{{version}}** and MIT-licensed. Stars and bug reports both welcome
on [GitHub]({{repo}}).
