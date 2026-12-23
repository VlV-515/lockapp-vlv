//! The state shared by the monitor, the menu bar and the windows.

use std::sync::{Mutex, MutexGuard, PoisonError};

use lockapp_core::{Backup, DEFAULT_PASSWORD, Guard, Pid, Settings, Step};

use crate::applications::Process;
use crate::keychain::{self, Denied};
use crate::login_item;
use crate::store::Store;

/// Settings plus what is only known while the app runs.
pub struct Model {
    /// Keychain service: the identifier of the app, so test builds have their own password.
    service: String,
    inner: Mutex<Inner>,
}

struct Inner {
    settings: Settings,
    guard: Guard,
    password: Option<String>,
    menu_unlocked: bool,
    menu_busy: bool,
    login_error: Option<String>,
    /// The backup the user chose, until its password is typed.
    backup: Option<Backup>,
    /// What it contains and its password, until the user accepts.
    opened: Option<(Settings, String)>,
}

impl Model {
    /// Reads the stored preferences.
    pub fn load(service: &str) -> Self {
        Self {
            service: service.to_owned(),
            inner: Mutex::new(Inner {
                settings: Store::standard().load(),
                guard: Guard::default(),
                password: None,
                menu_unlocked: false,
                menu_busy: false,
                login_error: None,
                backup: None,
                opened: None,
            }),
        }
    }

    fn inner(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A copy of the settings.
    pub fn settings(&self) -> Settings {
        self.inner().settings.clone()
    }

    /// Changes the settings and saves what changed.
    pub fn update(&self, change: impl FnOnce(&mut Settings)) {
        let mut inner = self.inner();
        let before = inner.settings.clone();
        change(&mut inner.settings);
        Store::standard().save_changes(&before, &inner.settings);
    }

    /// Reads the password before it is needed. Blocks while macOS asks the user.
    pub fn prepare_password(&self) {
        if let Err(Denied(error)) = self.password() {
            eprintln!("keychain: {error}");
        }
        keychain::remove_old(&self.service);
    }

    /// The stored password. Blocks if macOS still has to ask for it.
    pub fn password(&self) -> Result<String, Denied> {
        if let Some(password) = self.inner().password.clone() {
            return Ok(password);
        }
        let password = keychain::read_or_create(&self.service)?;
        self.inner().password = Some(password.clone());
        Ok(password)
    }

    /// Checks a password. Blocks if macOS still has to ask for the stored one.
    pub fn verify(&self, typed: &str) -> Result<bool, Denied> {
        Ok(self.password()? == typed)
    }

    /// Stores a new password.
    pub fn set_password(&self, password: &str) -> Result<(), Denied> {
        keychain::write(&self.service, password)?;
        self.inner().password = Some(password.to_owned());
        Ok(())
    }

    /// Goes back to the initial password.
    pub fn reset_password(&self) -> Result<(), Denied> {
        self.set_password(DEFAULT_PASSWORD)
    }

    /// The backup waiting for its password.
    pub fn backup(&self) -> Option<Backup> {
        self.inner().backup.clone()
    }

    /// See [`Self::backup`].
    pub fn set_backup(&self, backup: Option<Backup>) {
        let mut inner = self.inner();
        inner.backup = backup;
        inner.opened = None;
    }

    /// The contents the user is reviewing.
    pub fn opened(&self) -> Option<(Settings, String)> {
        self.inner().opened.clone()
    }

    /// See [`Self::opened`].
    pub fn set_opened(&self, settings: Settings, password: String) {
        self.inner().opened = Some((settings, password));
    }

    /// An app came to the front.
    pub fn activated(&self, process: &Process) -> Step {
        let mut inner = self.inner();
        let running = process.running();
        let locked = inner.settings.locking
            && inner.settings.applications.iter().any(|app| app.matches(&running));
        inner.guard.activated(process.pid, locked)
    }

    /// An app quit.
    pub fn terminated(&self, pid: Pid) -> Step {
        self.inner().guard.terminated(pid)
    }

    /// Unlocks the covered app.
    pub fn unlock(&self) -> Step {
        self.inner().guard.unlock()
    }

    /// The app behind the lock screen.
    pub fn covered(&self) -> Option<Pid> {
        self.inner().guard.covered()
    }

    /// Whether the menu shows the list.
    pub fn menu_unlocked(&self) -> bool {
        self.inner().menu_unlocked
    }

    /// Opens or closes the list of the menu.
    pub fn set_menu_unlocked(&self, unlocked: bool) {
        self.inner().menu_unlocked = unlocked;
    }

    /// Whether the menu waits for another window and must not close when it loses focus.
    pub fn menu_busy(&self) -> bool {
        self.inner().menu_busy
    }

    /// See [`Self::menu_busy`].
    pub fn set_menu_busy(&self, busy: bool) {
        self.inner().menu_busy = busy;
    }

    /// Why the last change of the login item failed.
    pub fn login_error(&self) -> Option<String> {
        self.inner().login_error.clone()
    }

    /// Makes macOS match the "start at login" preference.
    pub fn sync_login_item(&self) {
        // macOS takes a while to answer, so nothing else waits for it.
        let wanted = self.settings().launch_at_login;
        let error = login_item::set(wanted).err();
        self.inner().login_error = error;
    }
}
