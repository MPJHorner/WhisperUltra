---
title: Comparison
description: How Whisper Ultra stacks up against WhisperFlow, SuperWhisper, and the built-in macOS dictation.
---

# Comparison

The dictation space on macOS has three serious players plus the OS itself.
Whisper Ultra is built specifically because none of them hits the spot for a
developer who wants on-device, scriptable, and free.

|                              | **Whisper Ultra** | WhisperFlow | SuperWhisper | macOS Dictation |
|------------------------------|-------------------|-------------|--------------|-----------------|
| Runs locally                 | ✅                 | ❌ cloud     | ✅            | ✅               |
| Open source                  | ✅ MIT             | ❌           | ❌            | ❌               |
| Free                         | ✅                 | ❌ $15/mo    | ❌ one-time   | ✅               |
| Parakeet (vs Whisper)        | ✅ TDT 0.6B / 1.1B | ❌ Whisper   | ❌ Whisper    | ❌ Apple's       |
| Custom hotkey                | ✅                 | ✅           | ✅            | ⚠ system        |
| Paste at cursor              | ✅                 | ✅           | ✅            | ⚠ inline only   |
| Live HUD                     | ✅                 | ✅           | ✅            | ❌               |
| Real-time partial transcript | ✅ streaming       | ✅           | ⚠ batch       | ⚠ system        |
| Auto-update                  | ✅ GH Releases     | ✅           | ✅            | ⚠ via OS update |
| No subscription              | ✅                 | ❌           | ✅            | ✅               |
| Apple Silicon native         | ✅ MLX             | ✅           | ✅            | ✅               |

## When Whisper Ultra is the right call

- You want **dictation that works without an internet connection**.
- You're comfortable on macOS but not paying $15/month for what's effectively
  a model + a hotkey + a paste.
- You want the source on your disk; you might want to patch it.
- You speak English. (Parakeet is English-only at v0.1.)

## When you'd pick something else

- **WhisperFlow** — multi-language, polish, custom vocabularies, you don't
  mind cloud.
- **SuperWhisper** — closed-source but more featureful: multi-language,
  formatting rules, voice commands.
- **macOS Dictation** — already installed. Inline only, no clipboard, no
  cross-app paste, but zero setup.

We genuinely don't think Whisper Ultra is for everyone. It's for the
intersection of "wants Parakeet quality" + "doesn't want a subscription" +
"comfortable with a JSON config file".
