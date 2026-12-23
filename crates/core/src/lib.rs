//! Platform-independent logic of Lockapp vlv.
//!
//! Everything here is pure and free of `unsafe`; the macOS integration lives in the `lockapp-vlv`
//! crate.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod application;
mod backup;
mod guard;
mod localization;
mod password;
mod settings;

pub use application::{LockedApplication, Running, decode_applications, encode_applications};
pub use backup::{Backup, BackupError, create_backup};
pub use guard::{Guard, Pid, Step};
pub use localization::{Language, Text, text, texts_json};
pub use password::{DEFAULT_PASSWORD, PasswordError, check_new_password};
pub use settings::{MenuBarIcon, Settings, Theme, keys};
