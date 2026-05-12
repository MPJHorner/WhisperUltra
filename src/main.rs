//! Whisper Ultra entry point.
//!
//! Owns the eframe event loop, the worker thread, and the cross-thread
//! channels that connect them. Everything interesting lives in `lib.rs`
//! and the modules under `src/`.

use std::process::ExitCode;
use std::thread;
use std::time::Duration;

use crossbeam_channel::{unbounded, Receiver, Sender};
use eframe::egui;

use whisper_ultra::{
    app::WhisperApp, audio, hotkey, paths, settings::PersistentSettings, transcriber::Transcriber,
    updater, WorkerCommand, WorkerEvent,
};

fn main() -> ExitCode {
    init_tracing();

    if let Err(e) = paths::ensure_dirs() {
        eprintln!("failed to create app support dirs: {e:#}");
        return ExitCode::FAILURE;
    }

    let settings = PersistentSettings::load();

    let (event_tx, event_rx) = unbounded::<WorkerEvent>();
    let (cmd_tx, cmd_rx) = unbounded::<WorkerCommand>();

    // Worker thread: owns audio capture + transcriber sidecar.
    let worker_settings = settings.clone();
    let worker_event_tx = event_tx.clone();
    thread::Builder::new()
        .name("whisper-ultra-worker".into())
        .spawn(move || worker_main(worker_settings, worker_event_tx, cmd_rx))
        .expect("spawn worker thread");

    // Hotkey listener: lives on its own thread so it stays responsive
    // independent of the GUI.
    let hotkey_cmd_tx = cmd_tx.clone();
    let hotkey_settings = settings.clone();
    thread::Builder::new()
        .name("whisper-ultra-hotkey".into())
        .spawn(move || hotkey::run(hotkey_settings, hotkey_cmd_tx))
        .expect("spawn hotkey thread");

    // Update checker: one-shot at startup, then once per day.
    let update_event_tx = event_tx.clone();
    thread::Builder::new()
        .name("whisper-ultra-updater".into())
        .spawn(move || updater::run(update_event_tx))
        .expect("spawn updater thread");

    // Settings window starts visible: with LSUIElement=true there's no Dock
    // icon and the menu-bar item isn't yet click-driven, so hiding the window
    // on launch means a first-time user sees nothing on screen. Close the
    // window to send the app to the background — relaunch (or open from
    // Spotlight) to bring it back. Real NSStatusItem menus are a v0.2 thing.
    let viewport = egui::ViewportBuilder::default()
        .with_title("Whisper Ultra")
        .with_inner_size([520.0, 360.0])
        .with_min_inner_size([420.0, 280.0])
        .with_resizable(true);
    let options = eframe::NativeOptions {
        viewport,
        persist_window: true,
        ..Default::default()
    };

    let result = eframe::run_native(
        "Whisper Ultra",
        options,
        Box::new(move |cc| {
            let app = WhisperApp::new(cc, settings, cmd_tx.clone(), event_rx.clone());
            Ok(Box::new(app))
        }),
    );

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("eframe error: {e:#}");
            ExitCode::FAILURE
        }
    }
}

fn worker_main(
    settings: PersistentSettings,
    event_tx: Sender<WorkerEvent>,
    cmd_rx: Receiver<WorkerCommand>,
) {
    let mut transcriber = match Transcriber::start(&settings, event_tx.clone()) {
        Ok(t) => t,
        Err(e) => {
            let _ = event_tx.send(WorkerEvent::Error(format!(
                "transcriber failed to start: {e:#}"
            )));
            return;
        }
    };
    let mut recorder = audio::Recorder::new();

    while let Ok(cmd) = cmd_rx.recv() {
        match cmd {
            WorkerCommand::StartRecording => {
                if let Err(e) = recorder.start() {
                    let _ = event_tx.send(WorkerEvent::Error(format!("mic error: {e:#}")));
                    continue;
                }
                let _ = event_tx.send(WorkerEvent::RecordingStarted);
            }
            WorkerCommand::StopRecording => {
                let pcm = recorder.stop();
                if pcm.is_empty() {
                    let _ = event_tx.send(WorkerEvent::RecordingCancelled);
                    continue;
                }
                if let Err(e) = transcriber.transcribe(&pcm) {
                    let _ =
                        event_tx.send(WorkerEvent::Error(format!("transcription failed: {e:#}")));
                }
            }
            WorkerCommand::CancelRecording => {
                let _ = recorder.stop();
                let _ = event_tx.send(WorkerEvent::RecordingCancelled);
            }
            WorkerCommand::SettingsChanged(new) => {
                transcriber.update_settings(&new);
            }
            WorkerCommand::PerformUpdate { dmg_url } => {
                let _ = event_tx.send(WorkerEvent::UpdateStage(
                    whisper_ultra::UpdateStage::Downloading,
                ));
                match updater::perform_update(&dmg_url) {
                    Ok(()) => {
                        let _ = event_tx
                            .send(WorkerEvent::UpdateStage(whisper_ultra::UpdateStage::Ready));
                        // Give the GUI a beat to render "Quitting to apply
                        // update…" before we tear down.
                        thread::sleep(Duration::from_millis(400));
                        break;
                    }
                    Err(e) => {
                        let _ = event_tx.send(WorkerEvent::Error(format!("update failed: {e:#}")));
                        let _ = event_tx
                            .send(WorkerEvent::UpdateStage(whisper_ultra::UpdateStage::Failed));
                    }
                }
            }
            WorkerCommand::Shutdown => break,
        }
    }

    drop(transcriber);
    // Give the GUI a beat to drain any final events.
    thread::sleep(Duration::from_millis(50));
}

fn init_tracing() {
    use tracing_subscriber::{fmt, EnvFilter};
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("warn,whisper_ultra=info"));
    let _ = fmt().with_env_filter(filter).with_target(false).try_init();
}
