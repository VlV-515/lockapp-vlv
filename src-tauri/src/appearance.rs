//! Theme of the windows, so nothing flashes before the page paints.

use lockapp_core::Theme;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSApplication};
use objc2_foundation::NSArray;
use tauri::utils::config::Color;

/// The theme for window frames; `None` follows macOS.
pub fn window_theme(theme: Theme) -> Option<tauri::Theme> {
    match theme {
        Theme::Dark => Some(tauri::Theme::Dark),
        Theme::Light => Some(tauri::Theme::Light),
        Theme::System => None,
    }
}

/// `--bg` of the theme in `src/app.css`.
pub fn background(theme: Theme) -> Color {
    if is_dark(theme) { Color(0x0b, 0x0e, 0x14, 0xff) } else { Color(0xfc, 0xfc, 0xfc, 0xff) }
}

fn is_dark(theme: Theme) -> bool {
    match theme {
        Theme::Dark => true,
        Theme::Light => false,
        Theme::System => MainThreadMarker::new().is_none_or(|mtm| {
            // SAFETY: constants exported by AppKit.
            let (light, dark) = unsafe { (NSAppearanceNameAqua, NSAppearanceNameDarkAqua) };
            NSApplication::sharedApplication(mtm)
                .effectiveAppearance()
                .bestMatchFromAppearancesWithNames(&NSArray::from_slice(&[light, dark]))
                .is_some_and(|name| *name == *dark)
        }),
    }
}
