//! The panel under the menu bar icon. It exists only while it is open.

use std::cell::{Cell, RefCell};
use std::ptr::NonNull;
use std::time::{Duration, Instant};

use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{NSEvent, NSEventMask, NSScreen};
use objc2_foundation::{NSPoint, NSRect, NSSize};
use tauri::{AppHandle, Manager, WebviewUrl, WindowEvent};
use tauri_nspanel::{CollectionBehavior, ManagerExt, PanelBuilder, PanelLevel, StyleMask};

use crate::commands::Answer;
use crate::main_loop::later;
use crate::model::Model;
use crate::{appearance, lock_screen, tray};

/// Label of the window.
pub const LABEL: &str = "menu";
const WIDTH: f64 = 340.0;
/// Height with the list. While locked the panel only holds the password field.
const HEIGHT: f64 = 440.0;
const LOCKED_HEIGHT: f64 = 58.0;
/// Height with the field and the reason why macOS did not give the password.
const DENIED_HEIGHT: f64 = 112.0;
const GAP: f64 = 6.0;
/// Longest time between both notices of one click.
const SAME_CLICK: Duration = Duration::from_millis(250);

mod class {
    tauri_nspanel::tauri_panel! {
        panel!(MenuPanel {
            config: {
                can_become_key_window: true,
                can_become_main_window: false,
                is_floating_panel: true
            }
        })
    }
}
use class::MenuPanel;

thread_local! {
    static CLICKS: RefCell<Option<Retained<AnyObject>>> = const { RefCell::new(None) };
    /// When the panel last closed because the user clicked elsewhere.
    static DISMISSED: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// Opens the panel, or closes it.
pub fn toggle(app: &AppHandle) {
    if app.get_webview_panel(LABEL).is_ok() {
        close(app);
    } else if DISMISSED.take().is_some_and(|time| time.elapsed() < SAME_CLICK) {
        // A click on the icon is also a click outside, which already closed the panel.
    } else if let Err(error) = open(app) {
        eprintln!("menu: {error}");
    }
}

fn open(app: &AppHandle) -> tauri::Result<()> {
    let theme = app.state::<Model>().settings().theme;
    let panel = PanelBuilder::<_, MenuPanel>::new(app, LABEL)
        .url(WebviewUrl::App("index.html#menu".into()))
        .title("Lockapp vlv")
        .level(PanelLevel::Floating)
        .style_mask(StyleMask::empty().borderless().nonactivating_panel())
        .collection_behavior(
            CollectionBehavior::new().can_join_all_spaces().full_screen_auxiliary(),
        )
        .hides_on_deactivate(false)
        .has_shadow(true)
        .with_window(move |window| {
            window
                .decorations(false)
                .incognito(true)
                .visible(false)
                .focused(false)
                .resizable(false)
                .transparent(true)
                .accept_first_mouse(true)
                .theme(appearance::window_theme(theme))
        })
        .build()?;
    if let Some(frame) = tray::frame(app).and_then(|icon| place(icon, LOCKED_HEIGHT)) {
        panel.as_panel().setFrame_display(frame, true);
    }
    if let Some(window) = app.get_webview_window(LABEL) {
        let app = app.clone();
        window.on_window_event(move |event| {
            if matches!(event, WindowEvent::Focused(false)) {
                dismiss(&app);
            }
        });
    }
    close_on_outside_click(app);
    focus(app);
    Ok(())
}

/// Gives the panel the height of what it shows after an answer.
pub fn fit(app: &AppHandle, answer: Answer) {
    let height = match answer {
        Answer::Right => HEIGHT,
        Answer::Wrong => LOCKED_HEIGHT,
        Answer::Denied => DENIED_HEIGHT,
    };
    let Ok(panel) = app.get_webview_panel(LABEL) else { return };
    if let Some(frame) = tray::frame(app).and_then(|icon| place(icon, height)) {
        panel.as_panel().setFrame_display(frame, true);
        // The window is transparent, so its shadow follows what it draws.
        panel.as_panel().invalidateShadow();
    }
}

/// Centers the panel under the icon, inside its display.
fn place(icon: NSRect, height: f64) -> Option<NSRect> {
    let middle = icon.origin.x + icon.size.width / 2.0;
    let area = NSScreen::screens(MainThreadMarker::new()?)
        .iter()
        .map(|screen| screen.frame())
        .find(|f| f.origin.x <= middle && middle < f.origin.x + f.size.width)?;
    let last = area.origin.x + area.size.width - WIDTH - GAP;
    let x = (middle - WIDTH / 2.0).min(last).max(area.origin.x + GAP);
    let y = icon.origin.y - GAP - height;
    Some(NSRect::new(NSPoint::new(x, y), NSSize::new(WIDTH, height)))
}

/// Closes the panel unless it waits for another window.
fn dismiss(app: &AppHandle) {
    if !app.state::<Model>().menu_busy() && app.get_webview_panel(LABEL).is_ok() {
        close(app);
        DISMISSED.set(Some(Instant::now()));
    }
}

/// Closes the panel and hides the list again.
pub fn close(app: &AppHandle) {
    if let Some(monitor) = CLICKS.take() {
        // SAFETY: it came from `addGlobalMonitor…` and is removed once.
        unsafe { NSEvent::removeMonitor(&monitor) };
    }
    app.state::<Model>().set_menu_unlocked(false);
    lock_screen::destroy(app, LABEL);
}

/// Takes the keyboard back after another window closed.
pub fn focus(app: &AppHandle) {
    lock_screen::focus_page(app, LABEL);
}

/// A global monitor only sees clicks that go to other apps.
fn close_on_outside_click(app: &AppHandle) {
    let mask = NSEventMask::LeftMouseDown | NSEventMask::RightMouseDown;
    let app = app.clone();
    let block = RcBlock::new(move |_: NonNull<NSEvent>| {
        let app = app.clone();
        // Closing removes the monitor that is calling us.
        later(move || dismiss(&app));
    });
    CLICKS.set(NSEvent::addGlobalMonitorForEventsMatchingMask_handler(mask, &block));
}
