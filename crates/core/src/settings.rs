//! User preferences.

use crate::application::LockedApplication;
use crate::localization::{Language, Text};

/// Names of the stored values. All but the theme come from the Swift versions.
#[allow(missing_docs)]
pub mod keys {
    pub const LOCKING: &str = "isLockingEnabled";
    pub const LAUNCH_AT_LOGIN: &str = "launchAtLoginEnabled";
    pub const LANGUAGE: &str = "appLanguage";
    pub const MENU_BAR_ICON: &str = "menuBarIcon";
    pub const APPLICATIONS: &str = "lockedApplications";
    pub const THEME: &str = "theme";
}

/// Interface theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    /// Ayu dark.
    Dark,
    /// Ayu light.
    Light,
    /// Follows macOS, as the Swift versions did.
    System,
}

impl Theme {
    /// Every theme.
    pub const ALL: [Self; 3] = [Self::Dark, Self::Light, Self::System];

    /// Stable name used in the stored preferences.
    pub fn raw_value(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::System => "system",
        }
    }

    /// Parses a stored name.
    pub fn from_raw(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.raw_value() == raw)
    }
}

/// The menu bar icon; all but the first are discreet on purpose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum MenuBarIcon {
    Lock,
    Document,
    Folder,
    Calendar,
    Grid,
    Gear,
}

impl MenuBarIcon {
    /// Every icon, in menu order.
    pub const ALL: [Self; 6] =
        [Self::Lock, Self::Document, Self::Folder, Self::Calendar, Self::Grid, Self::Gear];

    /// Stable name used in the stored preferences.
    pub fn raw_value(self) -> &'static str {
        match self {
            Self::Lock => "lock",
            Self::Document => "document",
            Self::Folder => "folder",
            Self::Calendar => "calendar",
            Self::Grid => "grid",
            Self::Gear => "gear",
        }
    }

    /// Parses a stored name.
    pub fn from_raw(raw: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|i| i.raw_value() == raw)
    }

    /// The SF Symbol with this icon.
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Lock => "lock.fill",
            Self::Document => "doc.text.fill",
            Self::Folder => "folder.fill",
            Self::Calendar => "calendar",
            Self::Grid => "square.grid.2x2.fill",
            Self::Gear => "gearshape.fill",
        }
    }

    /// Name for the user.
    pub fn title(self) -> Text {
        match self {
            Self::Lock => Text::IconLock,
            Self::Document => Text::IconDocument,
            Self::Folder => Text::IconFolder,
            Self::Calendar => Text::IconCalendar,
            Self::Grid => Text::IconGrid,
            Self::Gear => Text::IconGear,
        }
    }
}

/// All preferences, with the app defaults as [`Default`].
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// Whether protected apps are covered.
    pub locking: bool,
    /// Whether macOS opens the app at login.
    pub launch_at_login: bool,
    /// Interface language.
    pub language: Language,
    /// Menu bar icon.
    pub menu_bar_icon: MenuBarIcon,
    /// Interface theme.
    pub theme: Theme,
    /// Protected apps, in the order they were added.
    pub applications: Vec<LockedApplication>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            locking: true,
            launch_at_login: false,
            language: Language::English,
            menu_bar_icon: MenuBarIcon::Lock,
            theme: Theme::System,
            applications: Vec::new(),
        }
    }
}

impl Settings {
    /// Adds an app unless the same bundle is already on the list.
    pub fn add(&mut self, application: LockedApplication) {
        if !self.applications.iter().any(|a| a.is_same_bundle(&application)) {
            self.applications.push(application);
        }
    }
}
