//! Rules for the master password.

use crate::localization::Text;

/// The password of a fresh installation.
pub const DEFAULT_PASSWORD: &str = "vlv";

/// Why a new password was not accepted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PasswordError {
    /// Nothing was typed.
    Empty,
    /// The two fields differ.
    Mismatch,
}

impl PasswordError {
    /// Message for the user.
    pub fn text(self) -> Text {
        match self {
            Self::Empty => Text::EmptyPassword,
            Self::Mismatch => Text::Mismatch,
        }
    }
}

/// Checks a new password and its confirmation.
///
/// ```
/// use lockapp_core::{check_new_password, PasswordError};
/// assert_eq!(check_new_password("a", "b"), Err(PasswordError::Mismatch));
/// ```
pub fn check_new_password(password: &str, confirmation: &str) -> Result<(), PasswordError> {
    if password.is_empty() {
        Err(PasswordError::Empty)
    } else if password != confirmation {
        Err(PasswordError::Mismatch)
    } else {
        Ok(())
    }
}
