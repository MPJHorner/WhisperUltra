---
title: Preferences
description: Every Whisper Ultra setting, what it does, and what file it lives in.
---

# Preferences

Whisper Ultra stores its preferences in a single JSON file at
`~/Library/Application Support/com.MPJHorner.WhisperUltra/settings.json`. The GUI is a thin
wrapper over this file — every setting has a default, so deleting the file
returns you to a known-good state.

## Settings reference

### `hotkey.push_to_talk` &nbsp;(string, default `"Alt+Space"`)

The keystroke combo that triggers recording. See [Quick start]({{base}}/quick-start/)
for accepted formats.

### `hotkey.press_mode` &nbsp;(`"hold"` | `"toggle"`, default `"hold"`)

How the keystroke is interpreted.

- **`hold`** — press = start recording, release = stop + transcribe.
  This is the default and what most dictation flows want: explicit
  boundary, no risk of leaving the mic open by accident.
- **`toggle`** — first press starts recording, next press stops +
  transcribes. The release event is ignored. Useful for hands-free
  dictation where you want to pace yourself without holding the key down.

### `model` &nbsp;(`"standard"` | `"large"`, default `"standard"`)

Which Parakeet variant the sidecar loads. See [Models]({{base}}/models/).

### `auto_paste` &nbsp;(bool, default `true`)

Send a synthetic ⌘V to the focused app after copying. When `false`, the
transcript is on your clipboard only — paste it yourself.

### `show_hud` &nbsp;(bool, default `true`)

Show the floating HUD widget while recording. Disable if you prefer the
silent treatment.

### `trailing_space` &nbsp;(bool, default `true`)

Append a single space after each utterance. Saves you a thumb between
back-to-back dictations.

### `last_update_seen` &nbsp;(string | null, default `null`)

Internal — the last GitHub release tag we surfaced in the update banner.
Whisper Ultra writes this back when you dismiss the banner so we don't nag.

## Example file

```json
{
  "hotkey": {
    "push_to_talk": "F13",
    "press_mode": "hold"
  },
  "model": "standard",
  "auto_paste": true,
  "show_hud": true,
  "trailing_space": true,
  "last_update_seen": null
}
```

## Where things live on disk

| Path                                                                | Purpose                          |
|---------------------------------------------------------------------|----------------------------------|
| `~/Library/Application Support/com.MPJHorner.WhisperUltra/settings.json`          | this file                        |
| `~/Library/Application Support/com.MPJHorner.WhisperUltra/runtime/.venv/`         | managed Python venv              |
| `~/Library/Application Support/com.MPJHorner.WhisperUltra/models/`                | Parakeet weights cache           |
| `~/Library/Application Support/com.MPJHorner.WhisperUltra/logs/sidecar.log`       | Python sidecar stderr            |

To reset everything, quit Whisper Ultra and `rm -rf` the directory above.
