//! The settings window. It exists only while it is open, to keep the background app light.

use lockapp_core::{Text, text};
use tauri::menu::{Menu, MenuBuilder, SubmenuBuilder};
use tauri::{AppHandle, Emitter, Manager, TitleBarStyle, WebviewUrl, WebviewWindowBuilder};

use crate::appearance;
use crate::model::Model;

/// Label of the window.
pub const LABEL: &str = "preferences";

/// Opens the window at a section, or brings it to the front.
pub fn show(app: &AppHandle, pane: &str) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(LABEL) {
        window.emit("pane", pane)?;
        window.unminimize()?;
        window.show()?;
        return window.set_focus();
    }
    let settings = app.state::<Model>().settings();
    WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App(format!("index.html#{pane}").into()))
        .title(text(settings.language, Text::Settings))
        .inner_size(760.0, 600.0)
        .resizable(false)
        .incognito(true)
        .maximizable(false)
        .center()
        .title_bar_style(TitleBarStyle::Overlay)
        .hidden_title(true)
        .theme(appearance::window_theme(settings.theme))
        .background_color(appearance::background(settings.theme))
        .build()?
        .set_focus()
}

/// Applies the title and theme of the settings to the window, if it is open.
pub fn update(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let settings = app.state::<Model>().settings();
        let result = window
            .set_title(text(settings.language, Text::Settings))
            .and_then(|()| window.set_theme(appearance::window_theme(settings.theme)));
        if let Err(error) = result {
            eprintln!("settings: {error}");
        }
    }
}

/// Never visible in a menu bar app, but it gives the window ⌘W and the text fields copy and paste.
pub fn menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let window = SubmenuBuilder::new(app, "Window").close_window().minimize().build()?;
    let edit = SubmenuBuilder::new(app, "Edit")
        .undo()
        .redo()
        .separator()
        .cut()
        .copy()
        .paste()
        .select_all()
        .build()?;
    MenuBuilder::new(app).items(&[&window, &edit]).build()
}
