//! macOS menu-bar (NSStatusBar) integration.
//!
//! On non-Mac targets every function is a no-op so the rest of the crate
//! still compiles under `cargo check` on CI runners that aren't Macs.

#[cfg(target_os = "macos")]
mod imp {
    use objc2::rc::Retained;
    use objc2_app_kit::{NSStatusBar, NSStatusItem, NSVariableStatusItemLength};
    use objc2_foundation::{MainThreadMarker, NSString};

    pub struct MenuBar {
        _item: Retained<NSStatusItem>,
    }

    impl MenuBar {
        /// Install the menu-bar item. Must be called on the main thread.
        pub fn install(mtm: MainThreadMarker, label: &str) -> Self {
            let bar = NSStatusBar::systemStatusBar();
            let item = bar.statusItemWithLength(NSVariableStatusItemLength);
            if let Some(btn) = item.button(mtm) {
                btn.setTitle(&NSString::from_str(label));
            }
            MenuBar { _item: item }
        }
    }

    // Trick the borrow checker — Retained<NSStatusItem> is !Send by default,
    // but the eframe creation_context lives entirely on the main thread, so
    // we drop the MenuBar value on the same thread we created it. We
    // intentionally don't try to share it cross-thread.
    unsafe impl Send for MenuBar {}
}

#[cfg(target_os = "macos")]
pub use imp::MenuBar;

#[cfg(not(target_os = "macos"))]
pub struct MenuBar;

#[cfg(not(target_os = "macos"))]
impl MenuBar {
    pub fn install<T>(_mtm: T, _label: &str) -> Self {
        MenuBar
    }
}
