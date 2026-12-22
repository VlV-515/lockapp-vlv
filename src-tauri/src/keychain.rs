//! The master password in the macOS Keychain, in the same item as the Swift versions.

use lockapp_core::DEFAULT_PASSWORD;
use security_framework::passwords::{
    delete_generic_password, get_generic_password, set_generic_password,
};

const ACCOUNT: &str = "master";
/// Item of the first version, which had two passwords.
const OLD_ACCOUNT: &str = "menu";
/// `errSecItemNotFound`.
const NOT_FOUND: i32 = -25300;

/// Why the password is not available.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Denied(pub String);

/// Reads the password, and creates it when there is none.
///
/// Only a missing item gives the initial password. Any other failure is an error: treating it as a
/// fresh installation would open every protected app with a public password.
///
/// It can block while macOS asks the user, so call it outside the main thread.
pub fn read_or_create(service: &str) -> Result<String, Denied> {
    match get_generic_password(service, ACCOUNT) {
        Ok(data) => String::from_utf8(data).map_err(|error| Denied(error.to_string())),
        Err(error) if error.code() == NOT_FOUND => {
            write(service, DEFAULT_PASSWORD)?;
            Ok(DEFAULT_PASSWORD.into())
        }
        Err(error) => Err(Denied(error.to_string())),
    }
}

/// Replaces the password in one step: if it fails, the previous one stays.
pub fn write(service: &str, password: &str) -> Result<(), Denied> {
    set_generic_password(service, ACCOUNT, password.as_bytes())
        .map_err(|error| Denied(error.to_string()))
}

/// Removes the second password of the first version.
pub fn remove_old(service: &str) {
    let _ = delete_generic_password(service, OLD_ACCOUNT);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_replaces_and_keeps_the_password() {
        let service = format!("dev.vlv.lockappvlv.unit-{}", std::process::id());
        assert_eq!(read_or_create(&service).as_deref(), Ok(DEFAULT_PASSWORD));
        write(&service, "contraseña ñ 1").unwrap();
        assert_eq!(read_or_create(&service).as_deref(), Ok("contraseña ñ 1"));
        set_generic_password(&service, OLD_ACCOUNT, b"old").unwrap();
        remove_old(&service);
        assert!(get_generic_password(&service, OLD_ACCOUNT).is_err());
        // Broken data is not a reason to go back to the initial password.
        set_generic_password(&service, ACCOUNT, &[0xff, 0xfe]).unwrap();
        assert!(read_or_create(&service).is_err());
        delete_generic_password(&service, ACCOUNT).unwrap();
    }
}
