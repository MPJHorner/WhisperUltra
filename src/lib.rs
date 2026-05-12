//! Whisper Ultra — local dictation core.
//!
//! Crate layout:
//! - [`app`]: the eframe application that owns the HUD and settings windows.
//! - [`audio`]: cpal capture, push-to-talk lifecycle, 16 kHz mono resample.
//! - [`hotkey`]: global hotkey registration + push-to-talk state machine.
//! - [`transcriber`]: Python sidecar manager (parakeet-mlx).
//! - [`paste`]: clipboard set + Cmd+V CGEvent injection.
//! - [`settings`]: persistent user prefs.
//! - [`updater`]: GitHub Releases API poll.
//! - [`menubar`]: macOS NSStatusItem integration.
//! - [`paths`]: where the app stashes models, runtime, settings.
//! - [`version`]: build-time version string.

pub mod app;
pub mod audio;
pub mod hotkey;
pub mod menubar;
pub mod paste;
pub mod paths;
pub mod settings;
pub mod transcriber;
pub mod updater;
pub mod version;

/// One event sent from the worker side (audio + transcriber) to the GUI.
#[derive(Debug, Clone)]
pub enum WorkerEvent {
    /// Push-to-talk started. The HUD should appear in "listening" state.
    RecordingStarted,
    /// Partial transcription update (low latency, may change).
    Partial(String),
    /// Final transcription for the current utterance.
    Final(String),
    /// Recording stopped without a transcript (e.g. cancelled).
    RecordingCancelled,
    /// Transcriber failed; HUD should show the error briefly.
    Error(String),
    /// Update checker found a newer release.
    UpdateAvailable(updater::ReleaseInfo),
    /// Self-update progressed to a stage worth surfacing in the UI.
    UpdateStage(UpdateStage),
}

/// Progress states the GUI surfaces while a self-update is in flight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateStage {
    /// Downloading the .dmg.
    Downloading,
    /// Helper script spawned; the app should exit so the swap can happen.
    Ready,
    /// Update flow failed; banner returns to "Update now" so user can retry.
    Failed,
}

/// One command sent from the GUI to the worker side.
#[derive(Debug, Clone)]
pub enum WorkerCommand {
    /// Begin recording (push-to-talk down or toggle on).
    StartRecording,
    /// Stop recording and transcribe whatever has been captured.
    StopRecording,
    /// Stop recording and throw away whatever has been captured.
    CancelRecording,
    /// Reload settings (e.g. hotkey changed).
    SettingsChanged(settings::PersistentSettings),
    /// Download the universal .dmg from the given URL and stage the
    /// swap-and-relaunch helper. The worker sends `Ready` back to the GUI
    /// when the helper is detached and the app should now exit.
    PerformUpdate { dmg_url: String },
    /// Shut down the worker thread.
    Shutdown,
}
