//! Menu bar icon.

use lockapp_core::MenuBarIcon;
use objc2::rc::Retained;
use objc2::{AnyThread, MainThreadMarker};
use objc2_app_kit::NSImage;
use objc2_foundation::{NSData, NSRect, NSSize, NSString};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

use crate::menu_panel;
use crate::model::Model;

const ID: &str = "main";
const NAME: &str = "Lockapp vlv";
const LOCK: &[u8] = include_bytes!("../icons/tray.png");

/// Adds the icon to the menu bar.
pub fn build(app: &AppHandle) -> tauri::Result<()> {
    TrayIconBuilder::with_id(ID)
        .icon_templated(tauri::include_image!("icons/tray.png"))
        .tooltip(NAME)
        .on_tray_icon_event(|tray, event| {
            // On press: by the release, the panel would already have closed on its own.
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Down,
                ..
            } = event
            {
                menu_panel::toggle(tray.app_handle());
            }
        })
        .build(app)?;
    update(app)
}

/// Shows the icon of the settings.
pub fn update(app: &AppHandle) -> tauri::Result<()> {
    let icon = app.state::<Model>().settings().menu_bar_icon;
    let Some(tray) = app.tray_by_id(ID) else { return Ok(()) };
    tray.with_inner_tray_icon(move |tray| {
        let button = MainThreadMarker::new()
            .and_then(|mtm| tray.ns_status_item().and_then(|item| item.button(mtm)));
        if let (Some(button), Some(image)) = (button, image(icon)) {
            image.setTemplate(true);
            button.setImage(Some(&image));
        }
    })
}

/// The lock is our own drawing. The discreet ones are the symbols other apps use.
fn image(icon: MenuBarIcon) -> Option<Retained<NSImage>> {
    if icon == MenuBarIcon::Lock {
        let image = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(LOCK))?;
        image.setSize(NSSize::new(18.0, 18.0));
        return Some(image);
    }
    NSImage::imageWithSystemSymbolName_accessibilityDescription(
        &NSString::from_str(icon.symbol()),
        Some(&NSString::from_str(NAME)),
    )
}

/// Where the icon is, in AppKit coordinates.
pub fn frame(app: &AppHandle) -> Option<NSRect> {
    app.tray_by_id(ID)?
        .with_inner_tray_icon(|tray| {
            let button = tray.ns_status_item()?.button(MainThreadMarker::new()?)?;
            Some(button.window()?.frame())
        })
        .ok()?
}
