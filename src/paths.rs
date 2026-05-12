//! Where Whisper Ultra stashes its state on disk.
//!
//! Everything goes under `~/Library/Application Support/WhisperUltra/` on
//! macOS. Layout:
//! ```text
//! WhisperUltra/
//!   settings.json     — user prefs (see [`crate::settings`])
//!   runtime/          — managed Python venv with parakeet-mlx
//!   models/           — Parakeet weight files
//!   logs/             — rolling sidecar stderr
//! ```

use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use directories::ProjectDirs;

fn project_dirs() -> Result<ProjectDirs> {
    ProjectDirs::from("com", "MPJHorner", "WhisperUltra")
        .context("could not resolve platform Application Support directory")
}

/// Root: `~/Library/Application Support/WhisperUltra/`.
pub fn root() -> Result<PathBuf> {
    Ok(project_dirs()?.data_dir().to_path_buf())
}

/// Managed Python venv directory. Created on first run.
pub fn runtime_dir() -> Result<PathBuf> {
    Ok(root()?.join("runtime"))
}

/// Where the Parakeet weights live.
pub fn models_dir() -> Result<PathBuf> {
    Ok(root()?.join("models"))
}

/// Where the sidecar stderr is appended.
pub fn logs_dir() -> Result<PathBuf> {
    Ok(root()?.join("logs"))
}

/// Persistent settings file path.
pub fn settings_file() -> Result<PathBuf> {
    Ok(root()?.join("settings.json"))
}

/// Make sure every directory above exists. Idempotent.
pub fn ensure_dirs() -> Result<()> {
    for dir in [root()?, runtime_dir()?, models_dir()?, logs_dir()?] {
        fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    }
    Ok(())
}
