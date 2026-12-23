//! Backups: one file with every setting, encrypted with the master password.
//!
//! The password itself is not in the file. Whoever opens the backup has just typed it, so the app
//! can store it again.

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{Key, XChaCha20Poly1305, XNonce};
use serde::{Deserialize, Serialize};

use crate::application::LockedApplication;
use crate::localization::{Language, Text};
use crate::settings::{MenuBarIcon, Settings, Theme};

/// Start of the file; the salt, the nonce and the encrypted JSON follow. Identifies the format.
/// Another cipher or other key parameters need another number.
const HEADER: &[u8] = b"LOCKAPPVLV-1";
const SALT: usize = 16;
const NONCE: usize = 24;

/// Why a backup was not made or opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackupError {
    /// The file is not a backup, or it is from a version this one does not know.
    Invalid,
    /// The password does not open it. A damaged file looks the same.
    Password,
    /// The system could not create it.
    Failed,
}

impl BackupError {
    /// Message for the user.
    pub fn text(self) -> Text {
        match self {
            Self::Invalid => Text::BackupInvalid,
            Self::Password => Text::WrongPassword,
            Self::Failed => Text::BackupFailed,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Contents {
    locking: bool,
    launch_at_login: bool,
    language: String,
    menu_bar_icon: String,
    theme: String,
    applications: Vec<LockedApplication>,
}

impl From<&Settings> for Contents {
    fn from(settings: &Settings) -> Self {
        Self {
            locking: settings.locking,
            launch_at_login: settings.launch_at_login,
            language: settings.language.raw_value().into(),
            menu_bar_icon: settings.menu_bar_icon.raw_value().into(),
            theme: settings.theme.raw_value().into(),
            applications: settings.applications.clone(),
        }
    }
}

impl Contents {
    fn settings(self) -> Option<Settings> {
        Some(Settings {
            locking: self.locking,
            launch_at_login: self.launch_at_login,
            language: Language::from_raw(&self.language)?,
            menu_bar_icon: MenuBarIcon::from_raw(&self.menu_bar_icon)?,
            theme: Theme::from_raw(&self.theme)?,
            applications: self.applications,
        })
    }
}

/// Slow on purpose, so nobody can try many passwords on a copied file.
fn cipher(password: &str, salt: &[u8]) -> Option<XChaCha20Poly1305> {
    let params = Params::new(64 * 1024, 3, 1, Some(32)).ok()?;
    let mut key = [0; 32];
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
        .hash_password_into(password.as_bytes(), salt, &mut key)
        .ok()?;
    Some(XChaCha20Poly1305::new(&Key::from(key)))
}

/// Creates the contents of the file.
pub fn create_backup(settings: &Settings, password: &str) -> Result<Vec<u8>, BackupError> {
    seal(settings, password).ok_or(BackupError::Failed)
}

fn seal(settings: &Settings, password: &str) -> Option<Vec<u8>> {
    let mut salt = [0; SALT];
    let mut nonce = [0; NONCE];
    getrandom::fill(&mut salt).ok()?;
    getrandom::fill(&mut nonce).ok()?;
    let json = serde_json::to_vec(&Contents::from(settings)).ok()?;
    let sealed = cipher(password, &salt)?
        .encrypt(&XNonce::from(nonce), Payload { msg: &json, aad: HEADER })
        .ok()?;
    Some([HEADER, &salt, &nonce, &sealed].concat())
}

/// A file that looks like a backup, still encrypted.
#[derive(Clone, Debug)]
pub struct Backup {
    salt: [u8; SALT],
    nonce: [u8; NONCE],
    sealed: Vec<u8>,
}

impl Backup {
    /// Largest file worth reading, far more than any real list needs.
    pub const MAX_FILE: u64 = 8 * 1024 * 1024;

    /// Extension of the file.
    pub const EXTENSION: &str = "lockappvlv";

    /// Reads the file, without needing the password yet.
    pub fn read(file: &[u8]) -> Result<Self, BackupError> {
        Self::parse(file).ok_or(BackupError::Invalid)
    }

    fn parse(file: &[u8]) -> Option<Self> {
        let rest = file.strip_prefix(HEADER)?;
        let (salt, rest) = rest.split_first_chunk()?;
        let (nonce, sealed) = rest.split_first_chunk()?;
        Some(Self { salt: *salt, nonce: *nonce, sealed: sealed.to_vec() })
    }

    /// Decrypts the settings.
    pub fn open(&self, password: &str) -> Result<Settings, BackupError> {
        let json = cipher(password, &self.salt)
            .ok_or(BackupError::Failed)?
            .decrypt(&XNonce::from(self.nonce), Payload { msg: &self.sealed, aad: HEADER })
            .map_err(|_| BackupError::Password)?;
        serde_json::from_slice::<Contents>(&json)
            .ok()
            .and_then(Contents::settings)
            .ok_or(BackupError::Invalid)
    }
}
