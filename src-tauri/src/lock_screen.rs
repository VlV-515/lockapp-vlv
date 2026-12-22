//! The lock screen: a native cover on every display, and the password form over the main one.
//!
//! The covers appear at once and do not depend on the web view. If the form fails to load, the app
//! stays covered and the shortcut to close it still works. This app is active while it covers, so
//! nothing typed reaches another one, and unlocking brings the protected app back to the front.

use std::cell::{Cell, RefCell};
use std::ptr::{self, NonNull};

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSBackingStoreType, NSColor, NSEvent, NSEventMask, NSEventModifierFlags, NSPanel, NSScreen,
    NSScreenSaverWindowLevel, NSWindowAnimationBehavior, NSWindowCollectionBehavior,
    NSWindowStyleMask,
};
use objc2_foundation::{NSRect, NSTimer};
use objc2_quartz_core::CATransaction;
use tauri::utils::config::Color;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl};
use tauri_nspanel::{ManagerExt, PanelBuilder, PanelLevel, StyleMask};

use crate::main_loop::later;
use crate::model::Model;
use crate::{appearance, applications};

/// Label of the form window.
pub const LABEL: &str = "lock";
const ESCAPE: u16 = 53;
/// Seconds an app has to quit before the form says that it is still open.
const PATIENCE: f64 = 2.0;

define_class!(
    // SAFETY: NSPanel allows subclassing and the class does not implement Drop.
    #[unsafe(super(NSPanel))]
    #[thread_kind = MainThreadOnly]
    struct Cover;

    impl Cover {
        /// Borderless windows refuse the keyboard, which would leave it with the app below.
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key_window(&self) -> bool {
            true
        }

        /// Keys pressed before the form is ready go nowhere, without a beep.
        #[unsafe(method(keyDown:))]
        fn key_down(&self, _event: &NSEvent) {}
    }
);

/// Apart, because the macro brings its own imports.
mod class {
    tauri_nspanel::tauri_panel! {
        panel!(FormPanel {
            config: {
                can_become_key_window: true,
                can_become_main_window: false,
                is_floating_panel: true
            }
        })
    }
}
use class::FormPanel;

thread_local! {
    static COVERS: RefCell<Vec<Retained<Cover>>> = const { RefCell::new(Vec::new()) };
    static KEYS: RefCell<Option<Retained<AnyObject>>> = const { RefCell::new(None) };
    /// Counts requests to quit, so an old timer cannot answer for a newer one.
    static REQUEST: Cell<u64> = const { Cell::new(0) };
}

fn behavior() -> NSWindowCollectionBehavior {
    NSWindowCollectionBehavior::CanJoinAllSpaces
        | NSWindowCollectionBehavior::FullScreenAuxiliary
        | NSWindowCollectionBehavior::Stationary
        | NSWindowCollectionBehavior::IgnoresCycle
}

/// Covers every display and then opens the form.
pub fn show(app: &AppHandle) {
    let Some(mtm) = MainThreadMarker::new() else { return };
    crate::menu_panel::close(app);
    if !COVERS.with_borrow(Vec::is_empty) {
        // Another protected app came to the front: the form starts again.
        let _ = app.emit_to(LABEL, "lock-reset", ());
        return focus(app);
    }
    cover(app, mtm);
    watch_keys(app);
    // The covers are already on screen while the form loads.
    let handle = app.clone();
    later(move || {
        if handle.state::<Model>().covered().is_some()
            && let Err(error) = open_form(&handle, mtm)
        {
            eprintln!("lock screen: {error}");
        }
    });
}

fn cover(app: &AppHandle, mtm: MainThreadMarker) {
    let Color(r, g, b, _) = appearance::background(app.state::<Model>().settings().theme);
    let part = |value: u8| f64::from(value) / 255.0;
    let color = NSColor::colorWithSRGBRed_green_blue_alpha(part(r), part(g), part(b), 1.0);
    let covers: Vec<_> = NSScreen::screens(mtm)
        .iter()
        .map(|screen| {
            let cover = new_cover(mtm, screen.frame());
            cover.setBackgroundColor(Some(&color));
            cover.orderFrontRegardless();
            cover
        })
        .collect();
    if let Some(first) = covers.first() {
        first.makeKeyWindow();
    }
    // Without this macOS would draw them after the form is built, 0.2 s later.
    CATransaction::flush();
    // The old ones go after the new ones, so nothing shows in between.
    COVERS.replace(covers).iter().for_each(|cover| cover.close());
}

fn new_cover(mtm: MainThreadMarker, frame: NSRect) -> Retained<Cover> {
    let style = NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel;
    // SAFETY: designated initializer of NSPanel.
    let cover: Retained<Cover> = unsafe {
        msg_send![
            Cover::alloc(mtm),
            initWithContentRect: frame,
            styleMask: style,
            backing: NSBackingStoreType::Buffered,
            defer: false
        ]
    };
    // SAFETY: `Retained` owns the panel, so AppKit must not release it on close.
    unsafe { cover.setReleasedWhenClosed(false) };
    cover.setAnimationBehavior(NSWindowAnimationBehavior::None);
    cover.setHasShadow(false);
    cover.setHidesOnDeactivate(false);
    cover.setLevel(NSScreenSaverWindowLevel);
    cover.setCollectionBehavior(behavior());
    cover
}

fn open_form(app: &AppHandle, mtm: MainThreadMarker) -> tauri::Result<()> {
    let theme = app.state::<Model>().settings().theme;
    let panel = PanelBuilder::<_, FormPanel>::new(app, LABEL)
        .url(WebviewUrl::App("index.html#lock".into()))
        .title("Lockapp vlv")
        .level(PanelLevel::ScreenSaver)
        .style_mask(StyleMask::empty().borderless().nonactivating_panel())
        .hides_on_deactivate(false)
        .has_shadow(false)
        .with_window(move |window| {
            window
                .decorations(false)
                .incognito(true)
                .visible(false)
                .focused(false)
                .resizable(false)
                .accept_first_mouse(true)
                .theme(appearance::window_theme(theme))
                .background_color(appearance::background(theme))
        })
        .build()?;
    panel.as_panel().setCollectionBehavior(behavior());
    if let Some(screen) = NSScreen::mainScreen(mtm) {
        panel.as_panel().setFrame_display(screen.frame(), true);
    }
    focus(app);
    Ok(())
}

/// Shows a panel and gives the keyboard to its page.
pub fn focus_page(app: &AppHandle, label: &str) -> bool {
    let Ok(panel) = app.get_webview_panel(label) else { return false };
    panel.show_and_make_key();
    // The panel leaves the keyboard in the view that contains the page.
    let page = panel.as_panel().contentView().and_then(|view| view.subviews().firstObject());
    if let Some(page) = page {
        panel.as_panel().makeFirstResponder(Some(&page));
    }
    true
}

/// Takes the keyboard back. Only the active app is sure to have it.
pub fn focus(app: &AppHandle) {
    if let Some(mtm) = MainThreadMarker::new() {
        applications::activate_self(mtm);
    }
    if focus_page(app, LABEL) {
        return;
    }
    if let Some(cover) = COVERS.with_borrow(|covers| covers.first().cloned()) {
        cover.makeKeyWindow();
    }
}

/// Uncovers the displays and frees the web view.
pub fn hide(app: &AppHandle) {
    REQUEST.set(REQUEST.get() + 1);
    if let Some(monitor) = KEYS.take() {
        // SAFETY: it came from `addLocalMonitor…` and is removed once.
        unsafe { NSEvent::removeMonitor(&monitor) };
    }
    destroy(app, LABEL);
    COVERS.take().iter().for_each(|cover| cover.close());
}

/// Hides a panel at once and destroys its window later, because the order may come from its page.
pub fn destroy(app: &AppHandle, label: &'static str) {
    if let Ok(panel) = app.get_webview_panel(label) {
        panel.hide();
        if let Some(window) = panel.to_window() {
            later(move || {
                if let Err(error) = window.destroy() {
                    eprintln!("{label}: {error}");
                }
            });
        }
    }
}

/// Covers the displays again when one is connected, removed or resized.
pub fn fit_displays(app: &AppHandle) {
    let Some(mtm) = MainThreadMarker::new() else { return };
    if COVERS.with_borrow(Vec::is_empty) {
        return;
    }
    cover(app, mtm);
    if let Ok(panel) = app.get_webview_panel(LABEL) {
        if let Some(screen) = NSScreen::screens(mtm).iter().next() {
            panel.as_panel().setFrame_display(screen.frame(), true);
        }
        focus_page(app, LABEL);
    }
}

/// Listens to Shift + Option + Command + Esc, before the page sees it.
fn watch_keys(app: &AppHandle) {
    let app = app.clone();
    let block = RcBlock::new(move |event: NonNull<NSEvent>| -> *mut NSEvent {
        // SAFETY: the event is valid during the callback.
        let key = unsafe { event.as_ref() };
        let shortcut = NSEventModifierFlags::Shift
            | NSEventModifierFlags::Option
            | NSEventModifierFlags::Command;
        if key.keyCode() == ESCAPE && key.modifierFlags().contains(shortcut) {
            if !key.isARepeat() {
                close_application(&app);
            }
            return ptr::null_mut();
        }
        event.as_ptr()
    });
    // SAFETY: the block returns the same event or null, which AppKit documents as "drop it".
    let monitor = unsafe {
        NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::KeyDown, &block)
    };
    KEYS.set(monitor);
}

/// Asks the protected app to quit. The displays stay covered until it does.
fn close_application(app: &AppHandle) {
    let Some(pid) = app.state::<Model>().covered() else { return };
    applications::terminate(pid);
    let request = REQUEST.get() + 1;
    REQUEST.set(request);
    let app = app.clone();
    let block = RcBlock::new(move |_: NonNull<NSTimer>| {
        if REQUEST.get() == request {
            let _ = app.emit_to(LABEL, "still-open", ());
        }
    });
    // SAFETY: scheduled on the main run loop, the thread that owns the block.
    unsafe { NSTimer::scheduledTimerWithTimeInterval_repeats_block(PATIENCE, false, &block) };
}
