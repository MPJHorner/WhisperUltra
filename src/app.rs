//! Eframe app: settings window + floating HUD + event pump.
//!
//! Wiring at a glance:
//! - `WhisperApp::ui` runs once per frame (eframe 0.34 trait shape).
//! - We drain worker events first so the UI reacts in the same frame the
//!   audio thread published them.
//! - The settings UI renders into the root viewport via `CentralPanel`.
//! - The HUD is a separate egui viewport — borderless, transparent, always
//!   on top — re-shown each frame via `show_viewport_immediate`.

use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, Sender};
use eframe::egui;
use egui::CornerRadius;

use crate::menubar::MenuBar;
use crate::paste;
use crate::settings::PersistentSettings;
use crate::updater::ReleaseInfo;
use crate::version::{NAME, VERSION};
use crate::{UpdateStage, WorkerCommand, WorkerEvent};

/// How long the HUD stays visible after a final transcription before
/// fading out.
const HUD_LINGER: Duration = Duration::from_millis(700);

#[derive(Clone)]
struct Banner {
    text: String,
    kind: BannerKind,
}

#[derive(Clone)]
enum BannerKind {
    /// Generic notice/error. Has an optional URL the user can open and a Dismiss button.
    Notice { href: Option<String>, dismiss: bool },
    /// Update is available. Carries the [`ReleaseInfo`] so we can fire the
    /// download when the user clicks Update now.
    UpdateAvailable(ReleaseInfo),
    /// Self-update in flight; banner shows a non-dismissible spinner.
    UpdateInFlight,
    /// Helper has been spawned; the app is about to exit.
    UpdateReady,
}

pub struct WhisperApp {
    settings: PersistentSettings,
    cmd_tx: Sender<WorkerCommand>,
    event_rx: Receiver<WorkerEvent>,

    // HUD state
    hud_visible: bool,
    hud_state: HudState,
    last_final_at: Option<Instant>,

    banner: Option<Banner>,

    _menubar: Option<MenuBar>,
}

#[derive(Default)]
struct HudState {
    is_recording: bool,
    partial: String,
    final_text: String,
    error: Option<String>,
}

impl WhisperApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        settings: PersistentSettings,
        cmd_tx: Sender<WorkerCommand>,
        event_rx: Receiver<WorkerEvent>,
    ) -> Self {
        configure_visuals(&cc.egui_ctx);

        let menubar = install_menubar(cc);

        Self {
            settings,
            cmd_tx,
            event_rx,
            hud_visible: false,
            hud_state: HudState::default(),
            last_final_at: None,
            banner: None,
            _menubar: menubar,
        }
    }

    fn drain_events(&mut self) {
        while let Ok(event) = self.event_rx.try_recv() {
            match event {
                WorkerEvent::RecordingStarted => {
                    self.hud_state = HudState {
                        is_recording: true,
                        ..Default::default()
                    };
                    self.hud_visible = self.settings.show_hud;
                    self.last_final_at = None;
                }
                WorkerEvent::Partial(text) => {
                    self.hud_state.partial = text;
                }
                WorkerEvent::Final(text) => {
                    self.hud_state.final_text = text.clone();
                    self.hud_state.is_recording = false;
                    self.last_final_at = Some(Instant::now());

                    let mut payload = text;
                    if self.settings.trailing_space {
                        payload.push(' ');
                    }
                    if let Err(e) = paste::set_clipboard(&payload) {
                        tracing::warn!("clipboard set failed: {e}");
                    }
                    if self.settings.auto_paste {
                        if let Err(e) = paste::paste_at_cursor() {
                            self.banner = Some(Banner {
                                text: format!(
                                    "Could not paste: {e}. Grant Accessibility permission?"
                                ),
                                kind: BannerKind::Notice {
                                    href: None,
                                    dismiss: true,
                                },
                            });
                        }
                    }
                }
                WorkerEvent::RecordingCancelled => {
                    self.hud_state.is_recording = false;
                    self.hud_visible = false;
                }
                WorkerEvent::Error(message) => {
                    self.hud_state.error = Some(message.clone());
                    self.banner = Some(Banner {
                        text: message,
                        kind: BannerKind::Notice {
                            href: None,
                            dismiss: true,
                        },
                    });
                }
                WorkerEvent::UpdateAvailable(info) => {
                    self.banner = Some(Banner {
                        text: format!("Whisper Ultra {} is available.", info.version),
                        kind: BannerKind::UpdateAvailable(info),
                    });
                }
                WorkerEvent::UpdateStage(stage) => match stage {
                    UpdateStage::Downloading => {
                        self.banner = Some(Banner {
                            text: "Downloading update…".into(),
                            kind: BannerKind::UpdateInFlight,
                        });
                    }
                    UpdateStage::Ready => {
                        self.banner = Some(Banner {
                            text: "Quitting to apply update…".into(),
                            kind: BannerKind::UpdateReady,
                        });
                    }
                    UpdateStage::Failed => {
                        // Error event already arrived; nothing to do.
                    }
                },
            }
        }

        if let Some(at) = self.last_final_at {
            if at.elapsed() > HUD_LINGER {
                self.hud_visible = false;
                self.last_final_at = None;
            }
        }
    }

    fn settings_ui(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default().show_inside(ui, |ui| {
            ui.heading(NAME);
            ui.label(format!("v{VERSION} · local dictation"));
            ui.add_space(8.0);

            if let Some(banner) = self.banner.clone() {
                self.render_banner(ui, banner);
                ui.add_space(8.0);
            }

            ui.separator();
            ui.add_space(8.0);

            egui::Grid::new("prefs")
                .num_columns(2)
                .spacing([14.0, 10.0])
                .show(ui, |ui| {
                    ui.label("Hotkey");
                    let mut hk = self.settings.hotkey.push_to_talk.clone();
                    if ui.text_edit_singleline(&mut hk).changed() {
                        self.settings.hotkey.push_to_talk = hk;
                    }
                    ui.end_row();

                    ui.label("Press mode");
                    egui::ComboBox::from_id_salt("press_mode")
                        .selected_text(match self.settings.hotkey.press_mode {
                            crate::settings::PressMode::Hold => "Hold to record (push-to-talk)",
                            crate::settings::PressMode::Toggle => "Press to toggle",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.settings.hotkey.press_mode,
                                crate::settings::PressMode::Hold,
                                "Hold to record — release to transcribe (default)",
                            );
                            ui.selectable_value(
                                &mut self.settings.hotkey.press_mode,
                                crate::settings::PressMode::Toggle,
                                "Press once to start, press again to stop",
                            );
                        });
                    ui.end_row();

                    ui.label("Model");
                    egui::ComboBox::from_id_salt("model")
                        .selected_text(match self.settings.model {
                            crate::settings::ModelSize::Standard => "Standard (0.6B)",
                            crate::settings::ModelSize::Large => "Large (1.1B)",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.settings.model,
                                crate::settings::ModelSize::Standard,
                                "Standard (0.6B) — fast, accurate enough for most dictation",
                            );
                            ui.selectable_value(
                                &mut self.settings.model,
                                crate::settings::ModelSize::Large,
                                "Large (1.1B) — slower, ~1 point more WER",
                            );
                        });
                    ui.end_row();

                    ui.label("Paste at cursor");
                    ui.checkbox(&mut self.settings.auto_paste, "");
                    ui.end_row();

                    ui.label("Show HUD while recording");
                    ui.checkbox(&mut self.settings.show_hud, "");
                    ui.end_row();

                    ui.label("Append trailing space");
                    ui.checkbox(&mut self.settings.trailing_space, "");
                    ui.end_row();
                });

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if ui.button("Save").clicked() {
                    if let Err(e) = self.settings.save() {
                        self.banner = Some(Banner {
                            text: format!("Could not save settings: {e}"),
                            kind: BannerKind::Notice {
                                href: None,
                                dismiss: true,
                            },
                        });
                    } else {
                        let _ = self
                            .cmd_tx
                            .send(WorkerCommand::SettingsChanged(self.settings.clone()));
                    }
                }
                if ui.button("Open logs").clicked() {
                    if let Ok(dir) = crate::paths::logs_dir() {
                        let _ = std::process::Command::new("open").arg(dir).spawn();
                    }
                }
            });
        });
    }

    fn render_banner(&mut self, ui: &mut egui::Ui, banner: Banner) {
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(&banner.text);
                match &banner.kind {
                    BannerKind::Notice { href, dismiss } => {
                        if let Some(href) = href {
                            if ui.link("Open").clicked() {
                                let _ = std::process::Command::new("open").arg(href).spawn();
                            }
                        }
                        if *dismiss && ui.button("Dismiss").clicked() {
                            self.banner = None;
                        }
                    }
                    BannerKind::UpdateAvailable(info) => {
                        let info_clone = info.clone();
                        if let Some(dmg_url) = info.dmg_url.clone() {
                            if ui.button("Update now").clicked() {
                                let _ = self.cmd_tx.send(WorkerCommand::PerformUpdate { dmg_url });
                            }
                        }
                        if ui.link("Release notes").clicked() {
                            let _ = std::process::Command::new("open")
                                .arg(&info_clone.notes_url)
                                .spawn();
                        }
                        if ui.button("Later").clicked() {
                            self.settings.last_update_seen = Some(info_clone.version);
                            let _ = self.settings.save();
                            self.banner = None;
                        }
                    }
                    BannerKind::UpdateInFlight => {
                        ui.spinner();
                    }
                    BannerKind::UpdateReady => {
                        ui.spinner();
                    }
                }
            });
        });
    }

    fn hud_viewport(&mut self, ctx: &egui::Context) {
        let id = egui::ViewportId::from_hash_of("whisper-ultra-hud");
        let visible = self.hud_visible;
        let recording = self.hud_state.is_recording;
        let partial = self.hud_state.partial.clone();
        let final_text = self.hud_state.final_text.clone();

        ctx.show_viewport_immediate(
            id,
            egui::ViewportBuilder::default()
                .with_title("Whisper Ultra")
                .with_inner_size([520.0, 90.0])
                .with_position([60.0, 60.0])
                .with_decorations(false)
                .with_resizable(false)
                .with_transparent(true)
                .with_always_on_top()
                .with_visible(visible),
            |ctx, _class| {
                let frame = egui::Frame::new()
                    .fill(egui::Color32::from_rgba_premultiplied(8, 10, 14, 230))
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(14);
                #[allow(deprecated)]
                egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        let color = if recording {
                            egui::Color32::from_rgb(220, 60, 60)
                        } else {
                            egui::Color32::from_rgb(48, 200, 120)
                        };
                        ui.painter().circle_filled(
                            ui.cursor().min + egui::vec2(6.0, 10.0),
                            5.0,
                            color,
                        );
                        ui.add_space(18.0);
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new(if recording {
                                    "Listening…"
                                } else if !final_text.is_empty() {
                                    "Pasted"
                                } else {
                                    "Ready"
                                })
                                .color(egui::Color32::from_gray(180))
                                .small(),
                            );
                            let text = if !partial.is_empty() {
                                partial.as_str()
                            } else {
                                final_text.as_str()
                            };
                            ui.label(
                                egui::RichText::new(if text.is_empty() {
                                    "(speak into the mic)".into()
                                } else {
                                    text.to_string()
                                })
                                .color(egui::Color32::WHITE)
                                .size(16.0),
                            );
                        });
                    });
                });
            },
        );
    }
}

impl eframe::App for WhisperApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        ctx.request_repaint_after(Duration::from_millis(80));
        self.drain_events();
        self.settings_ui(ui);
        self.hud_viewport(&ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        let _ = self.cmd_tx.send(WorkerCommand::Shutdown);
    }
}

fn configure_visuals(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_corner_radius = CornerRadius::same(10);
    visuals.window_shadow = egui::epaint::Shadow::NONE;
    ctx.set_visuals(visuals);
}

#[cfg(target_os = "macos")]
fn install_menubar(_cc: &eframe::CreationContext<'_>) -> Option<MenuBar> {
    use objc2_foundation::MainThreadMarker;
    let mtm = MainThreadMarker::new()?;
    Some(MenuBar::install(mtm, "🎙"))
}

#[cfg(not(target_os = "macos"))]
fn install_menubar(_cc: &eframe::CreationContext<'_>) -> Option<MenuBar> {
    None
}
