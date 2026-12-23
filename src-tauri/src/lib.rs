//! macOS app of Lockapp vlv: watches the front app and covers the displays when it is protected.
//!
//! The rules live in `lockapp-core`. This crate calls AppKit, Keychain and ServiceManagement, so it
//! needs `unsafe`; every block states why it is sound.
//!
//! Windows and AppKit objects are only touched on the main thread. Keychain can wait for the user,
//! so it is always called from another one.
#![warn(clippy::undocumented_unsafe_blocks)]

mod appearance;
mod applications;
mod backup;
mod commands;
mod keychain;
mod links;
mod lock_screen;
mod login_item;
mod main_loop;
mod menu_panel;
mod model;
mod monitor;
#[cfg(test)]
mod parity;
mod preferences;
mod store;
mod tray;

use std::cell::Cell;

use lockapp_core::{Pid, Step};
use tauri::{AppHandle, Manager, RunEvent};

use model::Model;

/// Starts the app and blocks until it quits.
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_nspanel::init())
        .menu(preferences::menu)
        .invoke_handler(tauri::generate_handler![
            commands::state,
            commands::unlock_menu,
            commands::unlock_app,
            commands::close_menu,
            commands::add_applications,
            commands::remove_application,
            commands::open_preferences,
            commands::set_locking,
            commands::set_launch_at_login,
            commands::set_language,
            commands::set_theme,
            commands::set_menu_bar_icon,
            commands::save_password,
            commands::reset_password,
            commands::export_backup,
            commands::choose_backup,
            commands::open_backup,
            commands::cancel_backup,
            commands::restore_backup,
            commands::open_link,
            commands::quit,
        ])
        .setup(|app| {
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            app.manage(Model::load(&app.config().identifier));
            let handle = app.handle();
            // macOS may ask the user about the Keychain; the app keeps working meanwhile.
            let background = handle.clone();
            std::thread::spawn(move || background.state::<Model>().prepare_password());
            let background = handle.clone();
            std::thread::spawn(move || background.state::<Model>().sync_login_item());
            tray::build(handle)?;
            monitor::start(handle);
            check_front(handle);
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("the bundled configuration is valid");

    app.run(|_, event| {
        // Closing the last window leaves the app running in the menu bar.
        if let RunEvent::ExitRequested { code: None, api, .. } = event {
            api.prevent_exit();
        }
    });
}

/// Covers the front app if it has to be. Activation notices do the rest.
fn check_front(app: &AppHandle) {
    if let Some(front) = applications::front() {
        activated(app, &front);
    }
}

thread_local! {
    /// The last app the user could see in front.
    static PREVIOUS: Cell<Option<Pid>> = const { Cell::new(None) };
}

/// An app came to the front.
fn activated(app: &AppHandle, process: &applications::Process) {
    let model = app.state::<Model>();
    let step = match model.activated(process) {
        Step::Stay if model.covered().is_none() => {
            PREVIOUS.set(Some(process.pid));
            Step::Stay
        }
        // Another app came to the front, but the covers are still there: what the user types is
        // for them. Password prompts of macOS are the exception, because they appear above.
        Step::Stay if model.covered().is_some() && !process.is_system_prompt() => Step::Focus,
        step => step,
    };
    follow(app, step);
}

/// An app quit.
fn terminated(app: &AppHandle, pid: Pid) {
    let step = app.state::<Model>().terminated(pid);
    follow(app, step);
    // Without its windows this app would stay in front, and the keyboard would do nothing.
    if step == Step::Hide {
        applications::activate_or_finder(PREVIOUS.get());
    }
}

/// Shows or hides the lock screen.
fn follow(app: &AppHandle, step: Step) {
    match step {
        Step::Stay => {}
        Step::Show => lock_screen::show(app),
        Step::Focus => lock_screen::focus(app),
        Step::Hide => {
            lock_screen::hide(app);
            check_front(app);
        }
    }
}
