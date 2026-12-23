//! Installed and running apps, as macOS describes them.

use lockapp_core::{LockedApplication, Running};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{AnyThread, MainThreadMarker};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationOptions, NSBitmapImageFileType, NSBitmapImageRep,
    NSImage, NSModalResponseOK, NSOpenPanel, NSRunningApplication, NSWorkspace,
};
use objc2_foundation::{NSArray, NSBundle, NSDictionary, NSPoint, NSRect, NSSize, NSString, NSURL};
use objc2_uniform_type_identifiers::UTTypeApplicationBundle;

/// A running app.
#[derive(Clone, Debug)]
pub struct Process {
    pub pid: i32,
    bundle_identifier: Option<String>,
    name: Option<String>,
    path: Option<String>,
}

impl Process {
    pub fn new(app: &NSRunningApplication) -> Self {
        Self {
            pid: app.processIdentifier(),
            bundle_identifier: app.bundleIdentifier().map(|s| s.to_string()),
            name: app.localizedName().map(|s| s.to_string()),
            path: app.bundleURL().and_then(|url| url.path()).map(|s| s.to_string()),
        }
    }

    /// Whether it is this app.
    pub fn is_self(&self) -> bool {
        u32::try_from(self.pid).is_ok_and(|pid| pid == std::process::id())
    }

    /// Whether it is one of the processes that ask for the password of the Mac.
    pub fn is_system_prompt(&self) -> bool {
        matches!(
            self.bundle_identifier.as_deref(),
            Some("com.apple.SecurityAgent" | "com.apple.LocalAuthentication.UIAgent")
        )
    }

    pub fn running(&self) -> Running<'_> {
        Running {
            bundle_identifier: self.bundle_identifier.as_deref(),
            name: self.name.as_deref(),
            path: self.path.as_deref(),
        }
    }
}

/// The app in front, unless it is this one.
pub fn front() -> Option<Process> {
    let front = NSWorkspace::sharedWorkspace().frontmostApplication()?;
    Some(Process::new(&front)).filter(|process| !process.is_self())
}

/// Brings this app to the front.
pub fn activate_self(mtm: MainThreadMarker) {
    #[allow(deprecated)] // The replacement needs macOS 14.
    NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
}

/// Brings another app to the front. Says whether it is still running.
pub fn activate(pid: i32) -> bool {
    NSRunningApplication::runningApplicationWithProcessIdentifier(pid)
        .is_some_and(|app| app.activateWithOptions(NSApplicationActivationOptions::empty()))
}

/// Brings that app to the front, or Finder if it already quit.
pub fn activate_or_finder(pid: Option<i32>) {
    if pid.is_some_and(activate) {
        return;
    }
    let finder = NSString::from_str("com.apple.finder");
    if let Some(app) =
        NSRunningApplication::runningApplicationsWithBundleIdentifier(&finder).firstObject()
    {
        app.activateWithOptions(NSApplicationActivationOptions::empty());
    }
}

/// Asks an app to quit. It can refuse, for example to save changes.
pub fn terminate(pid: i32) {
    if let Some(app) = NSRunningApplication::runningApplicationWithProcessIdentifier(pid) {
        app.terminate();
    }
}

/// Reads the bundle at `url` as a new entry for the list.
pub fn describe(url: &NSURL) -> Option<LockedApplication> {
    let path = url.path()?.to_string();
    let bundle = NSBundle::bundleWithURL(url);
    let info = |key: &str| {
        let value = bundle.as_ref()?.objectForInfoDictionaryKey(&NSString::from_str(key))?;
        value.downcast::<NSString>().ok().map(|s| s.to_string())
    };
    let name = info("CFBundleDisplayName")
        .or_else(|| info("CFBundleName"))
        .or_else(|| Some(url.URLByDeletingPathExtension()?.lastPathComponent()?.to_string()))?;
    let identifier = bundle.as_ref().and_then(|b| b.bundleIdentifier()).map(|s| s.to_string());
    Some(LockedApplication::new(name, identifier, path))
}

/// Where a listed app is on this Mac: its stored location, or another one with the same identifier.
pub fn locate(application: &LockedApplication) -> Option<String> {
    let identifier = application.bundle_identifier.as_deref();
    let stored = application.path.as_deref().filter(|path| {
        let found = NSBundle::bundleWithPath(&NSString::from_str(path));
        // Another app can be in the same place.
        found.is_some_and(|bundle| {
            identifier.is_none()
                || bundle.bundleIdentifier().map(|s| s.to_string()).as_deref() == identifier
        })
    });
    if let Some(path) = stored {
        return Some(path.to_owned());
    }
    let url = NSWorkspace::sharedWorkspace()
        .URLForApplicationWithBundleIdentifier(&NSString::from_str(identifier?))?;
    Some(url.path()?.to_string())
}

/// Lets the user choose apps, starting in the Applications folder.
pub fn pick(title: &str, mtm: MainThreadMarker) -> Vec<LockedApplication> {
    let panel = NSOpenPanel::openPanel(mtm);
    let folder = NSURL::fileURLWithPath(&NSString::from_str("/Applications"));
    panel.setTitle(Some(&NSString::from_str(title)));
    panel.setMessage(Some(&NSString::from_str(title)));
    panel.setDirectoryURL(Some(&folder));
    panel.setAllowsMultipleSelection(true);
    panel.setCanChooseFiles(true);
    panel.setCanChooseDirectories(false);
    // SAFETY: a constant exported by the framework.
    panel.setAllowedContentTypes(&NSArray::from_slice(&[unsafe { UTTypeApplicationBundle }]));
    activate_self(mtm);
    if panel.runModal() != NSModalResponseOK {
        return Vec::new();
    }
    panel.URLs().iter().filter_map(|url| describe(&url)).collect()
}

/// PNG of the icon Finder shows, or of the generic app when there is no path.
pub fn icon(path: Option<&str>) -> Option<Vec<u8>> {
    let workspace = NSWorkspace::sharedWorkspace();
    let image = match path {
        Some(path) => workspace.iconForFile(&NSString::from_str(path)),
        // SAFETY: a constant exported by the framework.
        None => workspace.iconForContentType(unsafe { UTTypeApplicationBundle }),
    };
    png(&image, 64.0)
}

fn png(image: &NSImage, size: f64) -> Option<Vec<u8>> {
    let mut frame = NSRect::new(NSPoint::ZERO, NSSize::new(size, size));
    // SAFETY: `frame` outlives the call and no hints are passed.
    let image = unsafe { image.CGImageForProposedRect_context_hints(&mut frame, None, None) }?;
    let bitmap = NSBitmapImageRep::initWithCGImage(NSBitmapImageRep::alloc(), &image);
    let options: Retained<NSDictionary<NSString, AnyObject>> = NSDictionary::new();
    // SAFETY: an empty dictionary is valid for every format.
    let data =
        unsafe { bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &options) }?;
    Some(data.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_installed_apps_even_if_they_moved() {
        let finder = "/System/Library/CoreServices/Finder.app";
        let app = |bundle: Option<&str>, path: &str| {
            locate(&LockedApplication::new("App".into(), bundle.map(Into::into), path.into()))
        };
        assert_eq!(app(Some("com.apple.finder"), finder).as_deref(), Some(finder));
        assert_eq!(app(Some("com.apple.finder"), "/moved/Finder.app").as_deref(), Some(finder));
        assert_eq!(app(None, finder).as_deref(), Some(finder));
        assert_eq!(app(Some("dev.vlv.not-installed"), finder), None);
        assert_eq!(app(None, "/missing/App.app"), None);
    }
}
