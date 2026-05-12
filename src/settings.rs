//! Persistent user settings (`~/Library/Application Support/WhisperUltra/settings.json`).
//!
//! Loaded once at startup. Mutations go through [`PersistentSettings::save`]
//! so the on-disk copy and the in-memory copy never diverge.

use std::fs;

use serde::{Deserialize, Serialize};

use crate::paths;

/// Tracks which Parakeet variant the sidecar should load. Smaller = faster but
/// less accurate. Names match the upstream HF model IDs (`mlx-community/...`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ModelSize {
    /// `parakeet-tdt-0.6b-v2` — recommended default. ~1.1 GB on disk.
    Standard,
    /// `parakeet-tdt-1.1b-v2` — slower, slightly more accurate. ~2.3 GB.
    Large,
}

impl ModelSize {
    pub fn hf_id(self) -> &'static str {
        match self {
            ModelSize::Standard => "mlx-community/parakeet-tdt-0.6b-v2",
            ModelSize::Large => "mlx-community/parakeet-tdt-1.1b-v2",
        }
    }
}

/// How the global hotkey behaves.
///
/// `Hold` is the default — press = start, release = stop and transcribe.
/// Most dictation flows want this because it makes the boundary explicit
/// and avoids leaving the mic open by accident.
///
/// `Toggle` treats each press as a flip: first press starts recording,
/// next press stops + transcribes. The release event is ignored. Useful
/// for hands-free dictation where you want to pace yourself without
/// physically holding the key down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum PressMode {
    #[default]
    Hold,
    Toggle,
}

/// What the global hotkey watcher should be listening for. Stored as a
/// portable string (e.g. `"Alt+Space"`) and parsed at registration time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HotkeyBinding {
    /// The keystroke that drives dictation.
    pub push_to_talk: String,
    /// How the keystroke is interpreted. See [`PressMode`].
    #[serde(default)]
    pub press_mode: PressMode,
}

impl Default for HotkeyBinding {
    fn default() -> Self {
        Self {
            push_to_talk: "Alt+Space".into(),
            press_mode: PressMode::Hold,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistentSettings {
    #[serde(default)]
    pub hotkey: HotkeyBinding,
    #[serde(default = "default_model_size")]
    pub model: ModelSize,
    /// Paste the final transcript with Cmd+V after copying.
    #[serde(default = "default_true")]
    pub auto_paste: bool,
    /// Show the floating HUD while recording.
    #[serde(default = "default_true")]
    pub show_hud: bool,
    /// Add a trailing space after each utterance.
    #[serde(default = "default_true")]
    pub trailing_space: bool,
    /// Last GitHub release we surfaced to the user. Stored so we don't nag.
    #[serde(default)]
    pub last_update_seen: Option<String>,
}

fn default_model_size() -> ModelSize {
    ModelSize::Standard
}
fn default_true() -> bool {
    true
}

impl Default for PersistentSettings {
    fn default() -> Self {
        Self {
            hotkey: HotkeyBinding::default(),
            model: ModelSize::Standard,
            auto_paste: true,
            show_hud: true,
            trailing_space: true,
            last_update_seen: None,
        }
    }
}

impl PersistentSettings {
    /// Load from disk; falls back to defaults if the file is missing or
    /// unreadable. Never panics — the app should still launch when the user
    /// has corrupted their settings JSON.
    pub fn load() -> Self {
        let path = match paths::settings_file() {
            Ok(p) => p,
            Err(e) => {
                tracing::warn!("settings path resolution failed, using defaults: {e:#}");
                return Self::default();
            }
        };
        let raw = match fs::read_to_string(&path) {
            Ok(s) => s,
            Err(_) => return Self::default(),
        };
        match serde_json::from_str(&raw) {
            Ok(s) => s,
            Err(e) => {
                tracing::warn!("settings parse failed ({e}); rewriting with defaults");
                Self::default()
            }
        }
    }

    /// Atomically rewrite the settings JSON.
    pub fn save(&self) -> anyhow::Result<()> {
        let path = paths::settings_file()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("json.tmp");
        let body = serde_json::to_string_pretty(self)?;
        fs::write(&tmp, body)?;
        fs::rename(tmp, path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_round_trip_through_json() {
        let original = PersistentSettings::default();
        let encoded = serde_json::to_string(&original).unwrap();
        let decoded: PersistentSettings = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded.hotkey, original.hotkey);
        assert_eq!(decoded.model, original.model);
        assert_eq!(decoded.auto_paste, original.auto_paste);
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        // A user who edited settings.json by hand and dropped a field.
        let partial = r#"{ "hotkey": { "push_to_talk": "F13" } }"#;
        let s: PersistentSettings = serde_json::from_str(partial).unwrap();
        assert_eq!(s.hotkey.push_to_talk, "F13");
        assert_eq!(s.hotkey.press_mode, PressMode::Hold);
        assert!(s.auto_paste, "auto_paste defaults to true");
        assert!(matches!(s.model, ModelSize::Standard));
    }

    #[test]
    fn press_mode_round_trips() {
        let mut s = PersistentSettings::default();
        s.hotkey.press_mode = PressMode::Toggle;
        let encoded = serde_json::to_string(&s).unwrap();
        let decoded: PersistentSettings = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded.hotkey.press_mode, PressMode::Toggle);
    }
}
