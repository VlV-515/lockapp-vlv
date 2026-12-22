//! Preferences in `NSUserDefaults`, with the keys and formats of the Swift versions.
//!
//! Only known keys are read or written; anything else in the domain is left alone.

use lockapp_core::{
    Language, MenuBarIcon, Settings, Theme, decode_applications, encode_applications, keys,
};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_foundation::{NSData, NSNumber, NSString, NSUserDefaults};

/// A preferences domain.
pub struct Store(Retained<NSUserDefaults>);

impl Store {
    /// Another domain, for tests.
    #[cfg(test)]
    pub fn suite(name: &str) -> Self {
        use objc2::AnyThread;
        let name = NSString::from_str(name);
        Self(NSUserDefaults::initWithSuiteName(NSUserDefaults::alloc(), Some(&name)).unwrap())
    }

    /// The domain of the app.
    pub fn standard() -> Self {
        Self(NSUserDefaults::standardUserDefaults())
    }

    /// Reads every preference; missing or invalid values take their default.
    pub fn load(&self) -> Settings {
        let default = Settings::default();
        let applications = self.0.dataForKey(&NSString::from_str(keys::APPLICATIONS));
        Settings {
            locking: self.bool(keys::LOCKING).unwrap_or(default.locking),
            launch_at_login: self.bool(keys::LAUNCH_AT_LOGIN).unwrap_or(default.launch_at_login),
            language: self.string(keys::LANGUAGE, Language::from_raw).unwrap_or(default.language),
            menu_bar_icon: self
                .string(keys::MENU_BAR_ICON, MenuBarIcon::from_raw)
                .unwrap_or(default.menu_bar_icon),
            theme: self.string(keys::THEME, Theme::from_raw).unwrap_or(default.theme),
            applications: applications
                .and_then(|data| decode_applications(&data.to_vec()))
                .unwrap_or_default(),
        }
    }

    /// Writes the values that differ.
    pub fn save_changes(&self, before: &Settings, after: &Settings) {
        if before.locking != after.locking {
            self.set(keys::LOCKING, &NSNumber::new_bool(after.locking));
        }
        if before.launch_at_login != after.launch_at_login {
            self.set(keys::LAUNCH_AT_LOGIN, &NSNumber::new_bool(after.launch_at_login));
        }
        if before.language != after.language {
            self.set(keys::LANGUAGE, &NSString::from_str(after.language.raw_value()));
        }
        if before.menu_bar_icon != after.menu_bar_icon {
            self.set(keys::MENU_BAR_ICON, &NSString::from_str(after.menu_bar_icon.raw_value()));
        }
        if before.theme != after.theme {
            self.set(keys::THEME, &NSString::from_str(after.theme.raw_value()));
        }
        if before.applications != after.applications {
            let data = encode_applications(&after.applications);
            self.set(keys::APPLICATIONS, &NSData::with_bytes(&data));
        }
    }

    fn string<T>(&self, key: &str, parse: fn(&str) -> Option<T>) -> Option<T> {
        parse(&self.0.stringForKey(&NSString::from_str(key))?.to_string())
    }

    fn bool(&self, key: &str) -> Option<bool> {
        let value = self.0.objectForKey(&NSString::from_str(key))?;
        value.downcast::<NSNumber>().ok().map(|number| number.boolValue())
    }

    fn set(&self, key: &str, value: &AnyObject) {
        // SAFETY: callers only pass NSString, NSNumber and NSData, which are property list types.
        unsafe { self.0.setObject_forKey(Some(value), &NSString::from_str(key)) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lockapp_core::LockedApplication;

    /// A throwaway domain, removed on drop.
    struct Domain(Store, Retained<NSString>);

    impl Domain {
        fn new(name: &str) -> Self {
            let name = format!("lockapp-test-{name}-{}", std::process::id());
            Self(Store::suite(&name), NSString::from_str(&name))
        }
    }

    impl Drop for Domain {
        fn drop(&mut self) {
            self.0.0.removePersistentDomainForName(&self.1);
        }
    }

    fn changed() -> Settings {
        Settings {
            locking: false,
            launch_at_login: true,
            language: Language::SpanishMexico,
            menu_bar_icon: MenuBarIcon::Calendar,
            theme: Theme::Light,
            applications: vec![LockedApplication::new("Añadida".into(), None, "/a".into())],
        }
    }

    #[test]
    fn an_empty_domain_gives_the_defaults() {
        assert_eq!(Domain::new("empty").0.load(), Settings::default());
    }

    #[test]
    fn every_change_survives_a_reload() {
        let domain = Domain::new("reload");
        let after = changed();
        domain.0.save_changes(&Settings::default(), &after);
        assert_eq!(domain.0.load(), after);
    }

    #[test]
    fn unknown_keys_and_invalid_values_are_left_alone() {
        let domain = Domain::new("foreign");
        domain.0.set("other", &NSData::with_bytes(b"[1]"));
        domain.0.set(keys::LANGUAGE, &NSString::from_str("fr"));
        domain.0.set(keys::APPLICATIONS, &NSData::with_bytes(b"broken"));
        assert_eq!(domain.0.load(), Settings::default());
        let after = Settings { theme: Theme::Dark, ..Settings::default() };
        domain.0.save_changes(&Settings::default(), &after);
        for (key, value) in [("other", &b"[1]"[..]), (keys::APPLICATIONS, b"broken")] {
            assert_eq!(domain.0.0.dataForKey(&NSString::from_str(key)).unwrap().to_vec(), value);
        }
    }
}
