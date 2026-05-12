---
title: Models
description: The Parakeet variants Whisper Ultra ships with, their size and accuracy tradeoffs.
---

# Models

Whisper Ultra ships with two Parakeet variants from
[`mlx-community`](https://huggingface.co/mlx-community) on Hugging Face.
The first time you switch to a variant the weights stream in and cache under
`~/Library/Application Support/com.MPJHorner.WhisperUltra/models/`. Subsequent runs are
instant.

| Setting     | HF model                                       | Size on disk | First-load time (M1 Air) | Latency per second of audio (M1 Air) |
|-------------|------------------------------------------------|--------------|--------------------------|--------------------------------------|
| `standard`  | `mlx-community/parakeet-tdt-0.6b-v2`           | ~1.1 GB      | ~7 s                     | ~140 ms                              |
| `large`     | `mlx-community/parakeet-tdt-1.1b-v2`           | ~2.3 GB      | ~13 s                    | ~250 ms                              |

Numbers above are end-to-end including the JSON round-trip into the sidecar.
On a Mac Studio everything is roughly 2× faster.

## Why Parakeet, not Whisper?

- **Speed.** Parakeet-TDT uses a token-and-duration head that finishes ~3× faster
  than equivalent Whisper-medium for English on the same hardware.
- **Accuracy.** Parakeet-TDT-1.1B beats Whisper-large-v3 by ~0.5 WER on
  LibriSpeech clean. For dictation it's a wash, but it's not worse.
- **MLX-native.** parakeet-mlx is a direct port — no CoreML conversion step,
  no quantisation surprises. Apple Silicon GPUs are first-class.

The catch: Parakeet is **English only**. If you need multilingual, Whisper is
still your option (and we'd take a PR adding a `whisper-mlx` backend).

## Switching models

**Preferences → Model**. The change takes effect on the next utterance — the
sidecar reloads the weights in the background and the old model is freed.

## Disk hygiene

The models are downloaded via Hugging Face's standard cache layout. To clear
both variants:

```bash
rm -rf "$HOME/Library/Application Support/com.MPJHorner.WhisperUltra/models"
```

Whisper Ultra will re-download whichever model is selected on the next run.
