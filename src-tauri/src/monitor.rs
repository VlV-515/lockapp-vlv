//! What macOS reports: apps that come to the front or quit, and displays that change.
//!
//! There is no polling. The front app is only read again when something of ours changes.

use std::ptr::NonNull;

use block2::RcBlock;
use objc2_app_kit::{
    NSApplicationDidChangeScreenParametersNotification, NSRunningApplication, NSWorkspace,
    NSWorkspaceApplicationKey, NSWorkspaceDidActivateApplicationNotification,
    NSWorkspaceDidTerminateApplicationNotification, NSWorkspaceDidWakeNotification,
};
use objc2_foundation::{
    NSNotification, NSNotificationCenter, NSNotificationName, NSOperationQueue,
};
use tauri::{AppHandle, Manager};

use crate::applications::Process;
use crate::lock_screen;
use crate::model::Model;

/// Listens until the app quits. Must run on the main thread.
pub fn start(app: &AppHandle) {
    let workspace = NSWorkspace::sharedWorkspace().notificationCenter();
    // SAFETY: constants exported by AppKit.
    let (activated, terminated, woke, displays) = unsafe {
        (
            NSWorkspaceDidActivateApplicationNotification,
            NSWorkspaceDidTerminateApplicationNotification,
            NSWorkspaceDidWakeNotification,
            NSApplicationDidChangeScreenParametersNotification,
        )
    };
    let handle = app.clone();
    observe(&workspace, activated, move |notice| {
        if let Some(process) = subject(notice).filter(|process| !process.is_self()) {
            crate::activated(&handle, &process);
        }
    });
    let handle = app.clone();
    observe(&workspace, terminated, move |notice| {
        if let Some(process) = subject(notice) {
            let step = handle.state::<Model>().terminated(process.pid);
            crate::follow(&handle, step);
        }
    });
    let handle = app.clone();
    observe(&workspace, woke, move |_| crate::check_front(&handle));
    let handle = app.clone();
    observe(&NSNotificationCenter::defaultCenter(), displays, move |_| {
        lock_screen::fit_displays(&handle);
    });
}

fn subject(notice: &NSNotification) -> Option<Process> {
    // SAFETY: a constant exported by AppKit.
    let app = notice.userInfo()?.objectForKey(unsafe { NSWorkspaceApplicationKey })?;
    app.downcast::<NSRunningApplication>().ok().map(|app| Process::new(&app))
}

fn observe(
    center: &NSNotificationCenter,
    name: &NSNotificationName,
    action: impl Fn(&NSNotification) + 'static,
) {
    let block = RcBlock::new(move |notice: NonNull<NSNotification>| {
        // SAFETY: the notification is valid during the callback.
        action(unsafe { notice.as_ref() });
    });
    // SAFETY: the main queue runs the block on the main thread, where it was created.
    let token = unsafe {
        center.addObserverForName_object_queue_usingBlock(
            Some(name),
            None,
            Some(&NSOperationQueue::mainQueue()),
            &block,
        )
    };
    // It listens as long as the app runs.
    std::mem::forget(token);
}
