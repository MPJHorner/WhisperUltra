//! Compile-time version string sourced from `Cargo.toml`.

/// e.g. `"0.1.0"`. Used by the about box and the update checker.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// User-facing app name. Keep in sync with `mac/Info.plist`.
pub const NAME: &str = "Whisper Ultra";

/// GitHub `owner/repo` slug, used by the updater.
pub const REPO_SLUG: &str = "MPJHorner/WhisperUltra";
