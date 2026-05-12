# Changelog

All notable changes are documented here. Format adapted from Keep a Changelog;
versions follow SemVer.

## [0.1.0] - 2026-05-12

### Added
- First public scaffold.
- Hotkey (default ⌥Space) drives an on-device Parakeet pipeline.
- **Press mode** setting: `hold` (default — push-to-talk, release to
  transcribe) or `toggle` (press once to start, press again to stop).
- HUD widget shows the live transcription as you speak.
- Transcript is copied to the clipboard and pasted at the cursor when the
  utterance finishes.
- Menu-bar icon with quick toggles (mute, settings, quit).
- **In-app auto-update**: polls GitHub Releases once a day; click **Update
  now** in the banner and the app downloads the universal `.dmg`, hands off
  to a detached helper that swaps the bundle in `/Applications` after the
  running process exits, and relaunches.
- Universal (Apple Silicon + Intel) `.app` and `.dmg` build pipeline.
- Docs site under `site/`, published to GitHub Pages.
