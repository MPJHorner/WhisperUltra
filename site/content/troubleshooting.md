---
title: Troubleshooting
description: When Whisper Ultra misbehaves.
---

# Troubleshooting

Most issues are one of: a permission was denied, the Python sidecar didn't
start, or the Parakeet weights aren't on disk yet. Walk through these in order.

## "Nothing happens when I hold the hotkey"

1. Confirm the menu-bar icon is present. If not, the app didn't launch —
   open `/Applications/Whisper Ultra.app` again.
2. Confirm the hotkey isn't shadowed by another app (System Settings →
   Keyboard → Keyboard Shortcuts). ⌥Space is sometimes taken by an input
   method.
3. Reset the hotkey to `F13` in Preferences and try again — that's a key
   nothing else binds to by default.

## "It records, but nothing pastes"

This is the classic "Accessibility permission wasn't granted" failure.
Open **System Settings → Privacy & Security → Accessibility** and make sure
Whisper Ultra is checked. macOS sometimes adds the entry but leaves it
disabled.

In the meantime your transcript is on the clipboard — paste it manually
with ⌘V.

## "I see a banner that says 'transcriber failed to start'"

The Python sidecar didn't come up. Open the log:

```bash
open "$HOME/Library/Application Support/com.MPJHorner.WhisperUltra/logs/sidecar.log"
```

Common causes:

- **`uv: command not found`** when the runtime is being provisioned for the
  first time. Install uv:
  ```bash
  curl -LsSf https://astral.sh/uv/install.sh | sh
  ```
  Then quit and relaunch Whisper Ultra.
- **`no module named parakeet_mlx`** — the venv exists but the install failed.
  Nuke it:
  ```bash
  rm -rf "$HOME/Library/Application Support/com.MPJHorner.WhisperUltra/runtime"
  ```
  Whisper Ultra will provision it again on the next utterance.
- **`python3: command not found`** on a fresh macOS install. Install Xcode
  Command Line Tools: `xcode-select --install`.

## "Transcription is wrong / has homophones / drops punctuation"

Parakeet-TDT-0.6B is fast but not Whisper-large. Switch to the `large` model
in Preferences. If that's still not enough, this is a model limit, not a
Whisper Ultra bug — file a GitHub issue and we'll consider a Whisper backend.

## "The HUD is in the wrong place / I want it gone"

Toggle **Show HUD while recording** off in Preferences. There's no way to
reposition it (yet) — it shows up at a fixed corner so muscle memory works.

## Reset everything

```bash
osascript -e 'quit app "Whisper Ultra"'
rm -rf "$HOME/Library/Application Support/com.MPJHorner.WhisperUltra"
open /Applications/"Whisper Ultra.app"
```

This re-downloads the model on next use (~1.1 GB) and re-provisions the venv.
