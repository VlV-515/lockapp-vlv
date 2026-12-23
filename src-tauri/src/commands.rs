//! What the interface can ask for. Every change goes through here and comes back as `state`.
//!
//! The list and every change need the menu to be unlocked, or the settings window, which only
//! opens from it. The check is here and not in the page.

use lockapp_core::{Language, MenuBarIcon, Settings, Text, Theme, check_new_password, text};
use objc2::MainThreadMarker;
use objc2_foundation::{NSData, NSDataBase64EncodingOptions};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use uuid::Uuid;

use crate::links::Link;
use crate::login_item::{self, LoginItem};
use crate::main_loop::later;
use crate::model::Model;
use crate::{applications, lock_screen, menu_panel, preferences, tray};

/// Everything the interface shows. Mirrored in `src/lib/types.ts`.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    language: &'static str,
    theme: &'static str,
    locking: bool,
    launch_at_login: bool,
    menu_bar_icon: &'static str,
    unlocked: bool,
    /// Empty while the menu is locked.
    applications: Vec<Application>,
    /// `off` while the settings window is closed: nothing else shows it.
    login_item: LoginItem,
    login_error: Option<String>,
    version: String,
}

#[derive(Clone, Debug, Serialize)]
struct Application {
    id: String,
    name: String,
    bundle: Option<String>,
    /// PNG bytes in base 64.
    icon: Option<String>,
}

/// Result of typing a password.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Answer {
    Right,
    Wrong,
    /// macOS did not let the app read the stored password.
    Denied,
}

fn snapshot(app: &AppHandle) -> State {
    let model = app.state::<Model>();
    let settings = model.settings();
    let unlocked = model.menu_unlocked();
    // Asking macOS takes 0.2 s, which the lock screen would add to its form.
    let settings_open = app.get_webview_window(preferences::LABEL).is_some();
    let listed = if unlocked { settings.applications } else { Vec::new() };
    State {
        language: settings.language.raw_value(),
        theme: settings.theme.raw_value(),
        locking: settings.locking,
        launch_at_login: settings.launch_at_login,
        menu_bar_icon: settings.menu_bar_icon.raw_value(),
        unlocked,
        applications: listed
            .into_iter()
            .map(|a| Application {
                id: a.id.to_string(),
                icon: applications::icon(a.path.as_deref()).map(|png| base64(&png)),
                name: a.display_name,
                bundle: a.bundle_identifier,
            })
            .collect(),
        login_item: if settings_open { login_item::status() } else { LoginItem::Off },
        login_error: model.login_error(),
        version: app.package_info().version.to_string(),
    }
}

fn base64(bytes: &[u8]) -> String {
    NSData::with_bytes(bytes)
        .base64EncodedStringWithOptions(NSDataBase64EncodingOptions::empty())
        .to_string()
}

/// Sends the state to the open windows.
fn emit_state(app: &AppHandle) {
    if let Err(error) = app.emit("state", snapshot(app)) {
        eprintln!("state: {error}");
    }
}

fn require_access(window: &WebviewWindow) -> Result<(), String> {
    let open = match window.label() {
        preferences::LABEL => true,
        menu_panel::LABEL => window.state::<Model>().menu_unlocked(),
        _ => false,
    };
    if open { Ok(()) } else { Err("locked".into()) }
}

fn update(window: &WebviewWindow, change: impl FnOnce(&mut Settings)) -> Result<(), String> {
    require_access(window)?;
    window.state::<Model>().update(change);
    emit_state(window.app_handle());
    Ok(())
}

fn known<T>(value: Option<T>, name: &str) -> Result<T, String> {
    value.ok_or_else(|| format!("unknown value: {name}"))
}

#[tauri::command]
pub fn state(app: AppHandle) -> State {
    snapshot(&app)
}

/// Asynchronous, because macOS may ask the user about the Keychain.
#[tauri::command(async)]
pub fn unlock_menu(window: WebviewWindow, password: String) -> Answer {
    if window.label() != menu_panel::LABEL {
        return Answer::Wrong;
    }
    let model = window.state::<Model>();
    model.set_menu_busy(true);
    let answer = verify(&model, &password);
    model.set_menu_busy(false);
    on_main(&window, move |app| {
        menu_panel::fit(app, answer);
        if answer == Answer::Right {
            app.state::<Model>().set_menu_unlocked(true);
            emit_state(app);
        }
        menu_panel::focus(app);
    });
    answer
}

/// Asynchronous for the same reason: macOS shows its question over the lock screen.
#[tauri::command(async)]
pub fn unlock_app(window: WebviewWindow, password: String) -> Answer {
    let model = window.state::<Model>();
    // Another protected app can come to the front while macOS asks.
    let covered = model.covered();
    let answer = verify(&model, &password);
    on_main(&window, move |app| {
        let model = app.state::<Model>();
        if answer == Answer::Right && model.covered() == covered {
            let covered = model.covered();
            crate::follow(app, model.unlock());
            if let Some(pid) = covered {
                applications::activate(pid);
            }
        } else if model.covered().is_some() {
            lock_screen::focus(app);
        }
    });
    answer
}

fn verify(model: &Model, password: &str) -> Answer {
    match model.verify(password) {
        Ok(true) => Answer::Right,
        Ok(false) => Answer::Wrong,
        Err(_) => Answer::Denied,
    }
}

fn on_main(window: &WebviewWindow, action: impl FnOnce(&AppHandle) + Send + 'static) {
    let app = window.app_handle().clone();
    if let Err(error) = window.run_on_main_thread(move || action(&app)) {
        eprintln!("main thread: {error}");
    }
}

#[tauri::command]
pub fn close_menu(app: AppHandle) {
    menu_panel::close(&app);
}

#[tauri::command]
pub fn add_applications(window: WebviewWindow) -> Result<(), String> {
    require_access(&window)?;
    let app = window.app_handle().clone();
    if app.state::<Model>().menu_busy() {
        return Ok(());
    }
    app.state::<Model>().set_menu_busy(true);
    // The file panel runs its own loop, so it starts after this command answers.
    later(move || {
        let Some(mtm) = MainThreadMarker::new() else { return };
        let model = app.state::<Model>();
        let title = text(model.settings().language, Text::AddApp);
        let chosen = applications::pick(title, mtm);
        model.update(|s| chosen.into_iter().for_each(|a| s.add(a)));
        model.set_menu_busy(false);
        menu_panel::focus(&app);
        emit_state(&app);
        crate::check_front(&app);
    });
    Ok(())
}

#[tauri::command]
pub fn remove_application(window: WebviewWindow, id: &str) -> Result<(), String> {
    let id = Uuid::parse_str(id).map_err(|error| error.to_string())?;
    update(&window, |s| s.applications.retain(|a| a.id != id))
}

#[tauri::command]
pub fn open_preferences(window: WebviewWindow, pane: &str) -> Result<(), String> {
    require_access(&window)?;
    let pane = if pane == "about" { "about" } else { "general" };
    let app = window.app_handle();
    menu_panel::close(app);
    preferences::show(app, pane).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn set_locking(window: WebviewWindow, on: bool) -> Result<(), String> {
    update(&window, |s| s.locking = on)?;
    crate::check_front(window.app_handle());
    Ok(())
}

#[tauri::command]
pub fn set_launch_at_login(window: WebviewWindow, on: bool) -> Result<(), String> {
    update(&window, |s| s.launch_at_login = on)?;
    window.state::<Model>().sync_login_item();
    emit_state(window.app_handle());
    Ok(())
}

#[tauri::command]
pub fn set_language(window: WebviewWindow, language: &str) -> Result<(), String> {
    let language = known(Language::from_raw(language), language)?;
    update(&window, |s| s.language = language)?;
    preferences::update(window.app_handle());
    Ok(())
}

#[tauri::command]
pub fn set_theme(window: WebviewWindow, theme: &str) -> Result<(), String> {
    let theme = known(Theme::from_raw(theme), theme)?;
    update(&window, |s| s.theme = theme)?;
    preferences::update(window.app_handle());
    Ok(())
}

#[tauri::command]
pub fn set_menu_bar_icon(window: WebviewWindow, icon: &str) -> Result<(), String> {
    let icon = known(MenuBarIcon::from_raw(icon), icon)?;
    update(&window, |s| s.menu_bar_icon = icon)?;
    tray::update(window.app_handle()).map_err(|error| error.to_string())
}

#[tauri::command(async)]
pub fn save_password(
    window: WebviewWindow,
    password: String,
    confirmation: String,
) -> Result<(), String> {
    require_access(&window)?;
    let model = window.state::<Model>();
    let language = model.settings().language;
    check_new_password(&password, &confirmation)
        .map_err(|error| text(language, error.text()).to_owned())?;
    model.set_password(&password).map_err(|error| error.0)
}

#[tauri::command(async)]
pub fn reset_password(window: WebviewWindow) -> Result<(), String> {
    require_access(&window)?;
    window.state::<Model>().reset_password().map_err(|error| error.0)
}

#[tauri::command]
pub fn open_link(window: WebviewWindow, link: Link) -> Result<(), String> {
    require_access(&window)?;
    link.open();
    Ok(())
}

#[tauri::command]
pub fn quit(window: WebviewWindow) -> Result<(), String> {
    require_access(&window)?;
    window.app_handle().exit(0);
    Ok(())
}
