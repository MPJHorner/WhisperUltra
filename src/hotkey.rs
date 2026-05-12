//! Global push-to-talk hotkey loop.
//!
//! We use the `global-hotkey` crate which wraps Carbon's RegisterEventHotKey
//! on macOS. The crate only surfaces a `Pressed` / `Released` distinction —
//! perfect for our push-to-talk semantics. The thread spawned here owns
//! the GlobalHotKeyManager and forwards each event to the worker queue.

use std::time::Duration;

use anyhow::{anyhow, Result};
use crossbeam_channel::Sender;
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

use crate::settings::{PersistentSettings, PressMode};
use crate::WorkerCommand;

/// Entry point for the hotkey thread. Returns only on fatal error.
///
/// Honours [`PressMode`]:
/// - `Hold` (default): press = start, release = stop + transcribe.
/// - `Toggle`: each press flips between start and stop; release ignored.
///
/// Toggle is implemented in-thread (we just keep a `recording: bool` flag)
/// rather than via a second hotkey, so the user keeps a single keybind.
pub fn run(settings: PersistentSettings, tx: Sender<WorkerCommand>) {
    let manager = match GlobalHotKeyManager::new() {
        Ok(m) => m,
        Err(e) => {
            tracing::error!("could not create hotkey manager: {e}");
            return;
        }
    };

    let hotkey = match parse_hotkey(&settings.hotkey.push_to_talk) {
        Ok(h) => h,
        Err(e) => {
            tracing::error!(
                "could not parse hotkey {:?}: {e}",
                settings.hotkey.push_to_talk
            );
            return;
        }
    };
    if let Err(e) = manager.register(hotkey) {
        tracing::error!("hotkey registration failed: {e}");
        return;
    }

    let press_mode = settings.hotkey.press_mode;
    let mut recording = false;
    let rx = GlobalHotKeyEvent::receiver();
    loop {
        match rx.recv_timeout(Duration::from_millis(100)) {
            Ok(event) => match (press_mode, event.state) {
                (PressMode::Hold, HotKeyState::Pressed) => {
                    let _ = tx.send(WorkerCommand::StartRecording);
                }
                (PressMode::Hold, HotKeyState::Released) => {
                    let _ = tx.send(WorkerCommand::StopRecording);
                }
                (PressMode::Toggle, HotKeyState::Pressed) => {
                    if recording {
                        let _ = tx.send(WorkerCommand::StopRecording);
                    } else {
                        let _ = tx.send(WorkerCommand::StartRecording);
                    }
                    recording = !recording;
                }
                (PressMode::Toggle, HotKeyState::Released) => {
                    // Ignore release events in toggle mode — the next press
                    // is what stops the recording.
                }
            },
            Err(crossbeam_channel::RecvTimeoutError::Timeout) => continue,
            Err(_) => break,
        }
    }
}

/// Parse a portable `"Alt+Space"` style binding into a `global-hotkey` `HotKey`.
///
/// Supported modifiers: `Cmd`/`Meta`/`Super`, `Ctrl`, `Alt`/`Option`, `Shift`.
/// Keys: letters `A-Z`, digits `0-9`, `Space`, `Tab`, `Enter`, `Escape`,
/// `F1-F24`, and the arrow keys.
pub fn parse_hotkey(spec: &str) -> Result<HotKey> {
    let mut modifiers = Modifiers::empty();
    let mut code: Option<Code> = None;

    for raw in spec.split('+').map(|p| p.trim()) {
        if raw.is_empty() {
            continue;
        }
        match raw.to_ascii_lowercase().as_str() {
            "cmd" | "command" | "meta" | "super" => modifiers |= Modifiers::META,
            "ctrl" | "control" => modifiers |= Modifiers::CONTROL,
            "alt" | "option" | "opt" => modifiers |= Modifiers::ALT,
            "shift" => modifiers |= Modifiers::SHIFT,
            other => {
                if code.is_some() {
                    return Err(anyhow!("multiple non-modifier keys in {spec:?}"));
                }
                code = Some(parse_code(other)?);
            }
        }
    }

    let code = code.ok_or_else(|| anyhow!("no non-modifier key in {spec:?}"))?;
    Ok(HotKey::new(Some(modifiers), code))
}

fn parse_code(s: &str) -> Result<Code> {
    Ok(match s {
        "space" => Code::Space,
        "tab" => Code::Tab,
        "enter" | "return" => Code::Enter,
        "escape" | "esc" => Code::Escape,
        "left" => Code::ArrowLeft,
        "right" => Code::ArrowRight,
        "up" => Code::ArrowUp,
        "down" => Code::ArrowDown,
        s if s.starts_with('f') && s[1..].chars().all(|c| c.is_ascii_digit()) => {
            match s[1..].parse::<u32>().unwrap_or(0) {
                1 => Code::F1,
                2 => Code::F2,
                3 => Code::F3,
                4 => Code::F4,
                5 => Code::F5,
                6 => Code::F6,
                7 => Code::F7,
                8 => Code::F8,
                9 => Code::F9,
                10 => Code::F10,
                11 => Code::F11,
                12 => Code::F12,
                13 => Code::F13,
                14 => Code::F14,
                15 => Code::F15,
                16 => Code::F16,
                17 => Code::F17,
                18 => Code::F18,
                19 => Code::F19,
                20 => Code::F20,
                21 => Code::F21,
                22 => Code::F22,
                23 => Code::F23,
                24 => Code::F24,
                n => return Err(anyhow!("unsupported function key F{n}")),
            }
        }
        s if s.len() == 1 && s.chars().next().unwrap().is_ascii_alphabetic() => {
            match s.chars().next().unwrap().to_ascii_uppercase() {
                'A' => Code::KeyA,
                'B' => Code::KeyB,
                'C' => Code::KeyC,
                'D' => Code::KeyD,
                'E' => Code::KeyE,
                'F' => Code::KeyF,
                'G' => Code::KeyG,
                'H' => Code::KeyH,
                'I' => Code::KeyI,
                'J' => Code::KeyJ,
                'K' => Code::KeyK,
                'L' => Code::KeyL,
                'M' => Code::KeyM,
                'N' => Code::KeyN,
                'O' => Code::KeyO,
                'P' => Code::KeyP,
                'Q' => Code::KeyQ,
                'R' => Code::KeyR,
                'S' => Code::KeyS,
                'T' => Code::KeyT,
                'U' => Code::KeyU,
                'V' => Code::KeyV,
                'W' => Code::KeyW,
                'X' => Code::KeyX,
                'Y' => Code::KeyY,
                'Z' => Code::KeyZ,
                _ => unreachable!(),
            }
        }
        s if s.len() == 1 && s.chars().next().unwrap().is_ascii_digit() => {
            match s.chars().next().unwrap() {
                '0' => Code::Digit0,
                '1' => Code::Digit1,
                '2' => Code::Digit2,
                '3' => Code::Digit3,
                '4' => Code::Digit4,
                '5' => Code::Digit5,
                '6' => Code::Digit6,
                '7' => Code::Digit7,
                '8' => Code::Digit8,
                '9' => Code::Digit9,
                _ => unreachable!(),
            }
        }
        other => return Err(anyhow!("unrecognised key {other:?}")),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_alt_space() {
        let hk = parse_hotkey("Alt+Space").unwrap();
        assert_eq!(hk.mods, Modifiers::ALT);
        assert_eq!(hk.key, Code::Space);
    }

    #[test]
    fn parses_function_keys() {
        let hk = parse_hotkey("F13").unwrap();
        assert_eq!(hk.key, Code::F13);
        assert!(hk.mods.is_empty());
    }

    #[test]
    fn rejects_double_key() {
        assert!(parse_hotkey("A+B").is_err());
    }
}
