---
title: Privacy
description: What Whisper Ultra sends, what it stores, what it never touches.
---

# Privacy

Short version:

- **Your microphone audio never leaves your Mac.** Capture, transcription, and
  paste all happen locally.
- **No telemetry.** We don't ship a crash reporter, an analytics SDK, or a
  "phone home" anything.
- **One networked feature exists**: an update check that hits the GitHub
  Releases API (`api.github.com`) at startup and once a day after that. It
  sends a `User-Agent: WhisperUltra/<version>` header and your IP, the same as
  any HTTP request would. Disable in code by removing the updater thread; we
  don't expose a setting yet because we'd rather you stay on the latest.

## What's on disk

Whisper Ultra writes only to its app support directory:
`~/Library/Application Support/com.MPJHorner.WhisperUltra/`.

| File                          | Contents                                                           |
|-------------------------------|--------------------------------------------------------------------|
| `settings.json`               | Your preferences. Never contains audio or transcripts.             |
| `runtime/.venv/`              | A managed Python venv with `parakeet-mlx` installed.               |
| `models/`                     | Hugging Face cache of the Parakeet weights you've used.            |
| `logs/sidecar.log`            | Stderr from the Python process — debug output, no transcripts.     |

No utterance is logged. The transcript briefly hits your clipboard so it can
be pasted, and is then up to the rest of macOS to manage (i.e. clipboard
history apps like Paste or Raycast Clipboard will pick it up if you've
installed them — that's their behaviour, not ours).

## Internet permissions

The app needs network only for two things:

1. **First-time model download.** `parakeet-mlx` pulls weights from
   `huggingface.co`. After the first run for a given model, this is a no-op.
2. **Update check.** A single `GET https://api.github.com/repos/MPJHorner/WhisperUltra/releases/latest`
   per 24h.

If you run Whisper Ultra behind a firewall that blocks both of those, the app
still works for whatever model you've already cached — it just won't tell you
about new releases.

## Source

Everything above is verifiable in the [source]({{repo}}/tree/main/src). Pull
requests that tighten the privacy posture (or expose a "disable update check"
toggle) are very welcome.
