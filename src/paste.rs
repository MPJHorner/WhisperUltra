//! Clipboard set + paste-at-cursor.
//!
//! `set_clipboard` is portable via `arboard`. `paste_at_cursor` is a macOS
//! synthetic-keystroke that injects ⌘V into whichever app currently has
//! focus. The user must have granted **Accessibility** permission for this
//! to work (System Settings → Privacy & Security → Accessibility).

use anyhow::{Context, Result};

pub fn set_clipboard(text: &str) -> Result<()> {
    let mut cb = arboard::Clipboard::new().context("opening system clipboard")?;
    cb.set_text(text.to_string())
        .context("writing to system clipboard")?;
    Ok(())
}

#[cfg(target_os = "macos")]
pub fn paste_at_cursor() -> Result<()> {
    use objc2_core_graphics::{CGEvent, CGEventFlags, CGEventTapLocation};

    // Virtual keycode for 'V' on a US layout (Mac uses kVK_ANSI_V = 9).
    const KEY_V: u16 = 9;

    let down = CGEvent::new_keyboard_event(None, KEY_V, true)
        .ok_or_else(|| anyhow::anyhow!("CGEvent::new_keyboard_event returned NULL (keydown)"))?;
    let up = CGEvent::new_keyboard_event(None, KEY_V, false)
        .ok_or_else(|| anyhow::anyhow!("CGEvent::new_keyboard_event returned NULL (keyup)"))?;
    CGEvent::set_flags(Some(&down), CGEventFlags::MaskCommand);
    CGEvent::set_flags(Some(&up), CGEventFlags::MaskCommand);
    CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&down));
    CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&up));
    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn paste_at_cursor() -> Result<()> {
    Err(anyhow::anyhow!("paste-at-cursor is macOS-only"))
}
