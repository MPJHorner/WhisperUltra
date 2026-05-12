---
title: Quick start
description: Five minutes from install to dictating.
---

# Quick start

You've [installed]({{base}}/install/) Whisper Ultra and granted the permissions.
Now:

## 1 · Find the menu-bar icon

Whisper Ultra is an `LSUIElement` — it runs in the menu bar, not the Dock.
Look for the 🎙 icon near the right-hand side of your menu bar. Click it to
open settings and confirm the hotkey.

## 2 · Hold the hotkey, talk

The default hotkey is **⌥ Space** (Option + Space). Hold it down, say
something, release.

While you hold:

- The mic captures audio at 16 kHz mono.
- A floating HUD appears showing the partial transcript as Parakeet streams it.

When you release:

- Recording stops.
- The final transcript is sent through Parakeet for a clean pass.
- The result is written to your clipboard.
- A synthetic ⌘V keystroke pastes it into the focused app.

## 3 · Try it in different apps

- **Browser address bar / search field** — text appears at the caret.
- **iMessage / Slack** — composes a message you can edit before sending.
- **VS Code / your terminal** — pasted as if you typed it.
- **A PDF or a sandboxed app that disables paste** — you'll get the text on
  the clipboard but the auto-paste step will fail silently. Just ⌘V yourself.

## 4 · Tweak the hotkey

Some keyboards already use ⌥Space for input switching. Pick something else in
**Preferences** → **Push-to-talk hotkey**. Valid formats include:

- Single keys: `F13`, `F14`, …, `F24`
- Combos: `Ctrl+Shift+D`, `Cmd+Alt+P`
- The constant `Space`, `Tab`, `Enter`, `Escape`, arrow keys

`F13`–`F24` are particularly nice — they don't collide with anything macOS
ships with by default, and a programmable keyboard can map a single physical
key to one of them.

## 5 · Pick a model

`mlx-community/parakeet-tdt-0.6b-v2` is the default — 1.1 GB, real-time on
Apple Silicon, accurate enough for dictation. Switch to the 1.1B variant in
Preferences if you want a couple more accuracy points and you don't mind a
slower first transcription.

That's the whole tour. Everything else is in [Preferences]({{base}}/configuration/)
or [Troubleshooting]({{base}}/troubleshooting/).
