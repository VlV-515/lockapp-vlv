//! What the interface can ask for. Every change goes through here and comes back as `state`.
//!
//! The list and every change need the menu to be unlocked, or the settings window, which only
//! opens from it. The check is here and not in the page.

use std::sync::mpsc;

use lockapp_core::{
    Backup, BackupError, Language, LockedApplication, MenuBarIcon, Running, Settings, Text, Theme,
    check_new_password, create_backup, text,
};
use objc2::MainThreadMarker;
use objc2_foundation::{NSData, NSDataBase64EncodingOptions};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
use uuid::Uuid;

use crate::links::Link;
use crate::login_item::{self, LoginItem};
use crate::main_loop::later;
use crate::model::Model;
use crate::{applications, backup, lock_screen, menu_panel, preferences, tray};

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

/// What importing the open backup would do. Mirrored in `src/lib/types.ts`.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    applications: Vec<Found>,
    /// Names on the current list that the backup does not have.
    removed: Vec<String>,
    before: Values,
    after: Values,
    password_changes: bool,
}

#[derive(Clone, Debug, Serialize)]
struct Found {
    #[serde(flatten)]
    application: Application,
    installed: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Values {
    language: &'static str,
    theme: &'static str,
    locking: bool,
    launch_at_login: bool,
    menu_bar_icon: &'static str,
}

impl From<&Settings> for Values {
    fn from(settings: &Settings) -> Self {
        Self {
            language: settings.language.raw_value(),
            theme: settings.theme.raw_value(),
            locking: settings.locking,
            launch_at_login: settings.launch_at_login,
            menu_bar_icon: settings.menu_bar_icon.raw_value(),
        }
    }
}

/// Compares the settings of a backup with the current ones, and corrects the location of the apps
/// that are in another place on this Mac.
fn preview(current: &Settings, backup: &mut Settings, password_changes: bool) -> Preview {
    let applications = backup.applications.iter_mut().map(|a| {
        let place = applications::locate(a);
        let installed = place.is_some();
        if installed {
            a.path = place;
        }
        Found { application: describe(a.clone()), installed }
    });
    Preview {
        applications: applications.collect(),
        removed: dropped(current, backup),
        before: current.into(),
        after: (&*backup).into(),
        password_changes,
    }
}

/// Names of the current apps that the backup would leave without protection.
fn dropped(current: &Settings, backup: &Settings) -> Vec<String> {
    let kept = |app: &LockedApplication| {
        let running = Running {
            bundle_identifier: app.bundle_identifier.as_deref(),
            name: Some(&app.display_name),
            path: app.path.as_deref(),
        };
        backup.applications.iter().any(|a| a.matches(&running))
    };
    let gone = current.applications.iter().filter(|a| !kept(a));
    gone.map(|a| a.display_name.clone()).collect()
}

fn describe(application: LockedApplication) -> Application {
    Application {
        id: application.id.to_string(),
        icon: applications::icon(application.path.as_deref()).map(|png| base64(&png)),
        name: application.display_name,
        bundle: application.bundle_identifier,
    }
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
        applications: listed.into_iter().map(describe).collect(),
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

fn explain(model: &Model, error: BackupError) -> String {
    text(model.settings().language, error.text()).to_owned()
}

/// Saves a backup in Downloads and answers with its name. Asynchronous, because of the Keychain
/// and because macOS may ask the user about the folder.
#[tauri::command(async)]
pub fn export_backup(window: WebviewWindow) -> Result<String, String> {
    require_access(&window)?;
    let model = window.state::<Model>();
    let password = model.password().map_err(|error| error.0)?;
    let data =
        create_backup(&model.settings(), &password).map_err(|error| explain(&model, error))?;
    let folder = window.path().download_dir().map_err(|error| error.to_string())?;
    backup::save(&folder, &data).map_err(|error| error.to_string())
}

/// Lets the user choose a backup and answers with its name, or nothing if they cancel.
#[tauri::command(async)]
pub fn choose_backup(window: WebviewWindow) -> Result<Option<String>, String> {
    require_access(&window)?;
    let model = window.state::<Model>();
    model.set_backup(None);
    let title = text(model.settings().language, Text::ImportBackup);
    let folder = window.path().download_dir().ok();
    let (sender, receiver) = mpsc::channel();
    let settings = window.clone();
    on_main(&window, move |_| {
        // The file panel runs its own loop, as in `add_applications`.
        later(move || {
            let chosen =
                MainThreadMarker::new().and_then(|mtm| backup::pick(title, folder.as_deref(), mtm));
            // The password is typed next.
            if let Err(error) = settings.set_focus() {
                eprintln!("settings: {error}");
            }
            // Nobody waits if the window is gone.
            let _ = sender.send(chosen);
        });
    });
    // Without an answer nothing was chosen.
    let Some(path) = receiver.recv().ok().flatten() else { return Ok(None) };
    let data = backup::load(&path).map_err(|error| error.to_string())?;
    model.set_backup(Some(Backup::read(&data).map_err(|error| explain(&model, error))?));
    Ok(path.file_name().map(|name| name.to_string_lossy().into_owned()))
}

/// Opens the chosen backup and answers with what importing it would do. Nothing changes yet.
#[tauri::command(async)]
pub fn open_backup(window: WebviewWindow, password: String) -> Result<Preview, String> {
    require_access(&window)?;
    let model = window.state::<Model>();
    let mut settings = model
        .backup()
        .ok_or(BackupError::Invalid)
        .and_then(|backup| backup.open(&password))
        .map_err(|error| explain(&model, error))?;
    let password_changes = !model.verify(&password).map_err(|error| error.0)?;
    let (sender, receiver) = mpsc::channel();
    on_main(&window, move |app| {
        let model = app.state::<Model>();
        let preview = preview(&model.settings(), &mut settings, password_changes);
        model.set_opened(settings, password);
        // Nobody waits if the window is gone.
        let _ = sender.send(preview);
    });
    receiver.recv().map_err(|error| error.to_string())
}

/// Forgets the chosen backup.
#[tauri::command]
pub fn cancel_backup(window: WebviewWindow) -> Result<(), String> {
    require_access(&window)?;
    window.state::<Model>().set_backup(None);
    Ok(())
}

/// Replaces everything with the backup that `open_backup` showed. Its password becomes the master
/// password.
#[tauri::command(async)]
pub fn restore_backup(window: WebviewWindow) -> Result<(), String> {
    require_access(&window)?;
    let model = window.state::<Model>();
    let (settings, password) =
        model.opened().ok_or_else(|| explain(&model, BackupError::Invalid))?;
    // First what can fail: if macOS refuses, nothing changes.
    model.set_password(&password).map_err(|error| error.0)?;
    model.update(|s| *s = settings);
    model.set_backup(None);
    model.sync_login_item();
    on_main(&window, |app| {
        preferences::update(app);
        if let Err(error) = tray::update(app) {
            eprintln!("menu bar: {error}");
        }
        emit_state(app);
        crate::check_front(app);
    });
    Ok(())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_preview_says_what_is_missing_and_what_is_lost() {
        let app = |name: &str, bundle: &str, path: &str| {
            LockedApplication::new(name.into(), Some(bundle.into()), path.into())
        };
        let finder = app("Finder", "com.apple.finder", "/old/Finder.app");
        let current = Settings {
            applications: vec![finder.clone(), app("Diary", "com.example.diary", "/a/Diary.app")],
            ..Settings::default()
        };
        let mut backup = Settings {
            theme: Theme::Light,
            applications: vec![finder, app("Ledger", "com.example.ledger", "/a/Ledger.app")],
            ..Settings::default()
        };
        let preview = preview(&current, &mut backup, true);
        let installed: Vec<_> = preview.applications.iter().map(|a| a.installed).collect();
        assert_eq!(installed, [true, false]);
        assert_eq!(preview.removed, ["Diary"]);
        assert_eq!((preview.before.theme, preview.after.theme), ("system", "light"));
        let place = backup.applications[0].path.as_deref();
        assert_eq!(place, Some("/System/Library/CoreServices/Finder.app"));
        // Not installed: it keeps its place, to protect it later.
        assert_eq!(backup.applications[1].path.as_deref(), Some("/a/Ledger.app"));
    }
}
