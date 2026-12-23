//! Rules of the app, seen from outside the crate.

use lockapp_core::*;
use proptest::prelude::*;

fn entry(bundle: Option<&str>, path: &str, name: &str) -> LockedApplication {
    LockedApplication::new(name.into(), bundle.map(Into::into), path.into())
}

#[test]
fn matches_by_identifier_or_place_and_by_name_only_without_identifier() {
    let app = entry(Some("com.a.Notes"), "/Applications/Notes.app", "Notes");
    let running = |b, n, p| Running { bundle_identifier: b, name: n, path: p };
    assert!(app.matches(&running(Some("com.a.Notes"), None, None)));
    assert!(app.matches(&running(None, None, Some("/Applications/Notes.app"))));
    assert!(!app.matches(&running(Some("com.b.Notes"), Some("Notes"), Some("/tmp/Notes.app"))));
    assert!(!app.matches(&running(None, None, None)));
    let loose = entry(None, "/a", "Tool");
    assert!(loose.matches(&running(Some("x"), Some("TOOL"), None)));
    assert!(!entry(None, "/a", "").matches(&running(None, Some(""), None)));
}

#[test]
fn reads_what_swift_wrote() {
    let data = br#"[{"path":"\/System\/Applications\/Calculator.app","id":"6F1E8A44-0B5C-4C0E-9A53-0123456789AB","displayName":"Calculator","bundleIdentifier":"com.apple.calculator"},{"id":"6F1E8A44-0B5C-4C0E-9A53-0123456789AC","displayName":"Loose"}]"#;
    let apps = decode_applications(data).unwrap();
    assert_eq!(apps[0].path.as_deref(), Some("/System/Applications/Calculator.app"));
    assert_eq!(apps[1].bundle_identifier, None);
    let text = String::from_utf8(encode_applications(&apps)).unwrap();
    assert!(text.contains("6F1E8A44-0B5C-4C0E-9A53-0123456789AB") && !text.contains("null"));
    for bad in ["", "{}", r#"[{"id":"x","displayName":"a"}]"#] {
        assert_eq!(decode_applications(bad.as_bytes()), None);
    }
}

#[test]
fn the_same_bundle_is_added_once() {
    let mut settings = Settings::default();
    settings.add(entry(Some("a"), "/a", "A"));
    settings.add(entry(Some("a"), "/a", "Other name"));
    settings.add(entry(Some("a"), "/copy/a", "A"));
    assert_eq!(settings.applications.len(), 2);
}

#[test]
fn closing_one_app_keeps_the_others_unlocked() {
    let mut guard = Guard::default();
    guard.activated(1, true);
    guard.unlock();
    assert_eq!(guard.activated(2, true), Step::Show);
    assert_eq!(guard.terminated(2), Step::Hide);
    assert_eq!(guard.activated(1, true), Step::Stay);
}

#[test]
fn a_reused_number_is_locked_again() {
    let mut guard = Guard::default();
    guard.activated(1, true);
    guard.unlock();
    assert_eq!(guard.terminated(1), Step::Stay);
    assert_eq!(guard.activated(1, true), Step::Show);
}

#[test]
fn the_covered_app_cannot_take_the_keyboard() {
    let mut guard = Guard::default();
    guard.activated(1, true);
    assert_eq!(guard.activated(1, true), Step::Focus);
    assert_eq!(guard.activated(5, false), Step::Stay);
    assert_eq!(guard.covered(), Some(1));
    assert_eq!(guard.activated(2, true), Step::Show);
    assert_eq!(Guard::default().unlock(), Step::Stay);
}

#[test]
fn new_passwords_need_two_equal_texts() {
    assert_eq!(check_new_password("", ""), Err(PasswordError::Empty));
    assert_eq!(check_new_password("ñ 1", "ñ 2").unwrap_err().text(), Text::Mismatch);
    assert_eq!(PasswordError::Empty.text(), Text::EmptyPassword);
    assert_eq!(check_new_password("ñ 1", "ñ 1"), Ok(()));
}

#[test]
fn stored_names_round_trip() {
    Theme::ALL.iter().for_each(|t| assert_eq!(Theme::from_raw(t.raw_value()), Some(*t)));
    Language::ALL.iter().for_each(|l| assert_eq!(Language::from_raw(l.raw_value()), Some(*l)));
    for icon in MenuBarIcon::ALL {
        assert_eq!(MenuBarIcon::from_raw(icon.raw_value()), Some(icon));
        assert!(!icon.symbol().is_empty() && !text(Language::English, icon.title()).is_empty());
    }
}

#[test]
fn the_interface_has_the_current_texts() {
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/lib/texts.json");
    let saved = std::fs::read_to_string(file).unwrap();
    assert!(
        saved == texts_json(),
        "run: cargo run -p lockapp-core --example texts > src/lib/texts.json"
    );
}

#[test]
fn a_backup_brings_everything_back_only_with_its_password() {
    let settings = Settings {
        locking: false,
        launch_at_login: true,
        language: Language::SpanishMexico,
        menu_bar_icon: MenuBarIcon::Gear,
        theme: Theme::Light,
        applications: vec![entry(Some("com.a.notes"), "/Applications/Notas ñ.app", "Notas ñ")],
    };
    let file = create_backup(&settings, "contraseña ñ 1").unwrap();
    // Neither the list nor the password can be read in the file.
    for secret in ["com.a.notes", "contraseña ñ 1"] {
        assert!(!file.windows(secret.len()).any(|w| w == secret.as_bytes()));
    }
    let backup = Backup::read(&file).unwrap();
    assert_eq!(backup.open("contraseña ñ 1"), Ok(settings.clone()));
    assert_eq!(backup.open("other"), Err(BackupError::Password));
    assert_ne!(create_backup(&settings, "contraseña ñ 1").unwrap(), file);
}

#[test]
fn other_files_are_not_backups() {
    let file = create_backup(&Settings::default(), "a").unwrap();
    for bad in [&b""[..], b"not a backup", &file[..30]] {
        assert_eq!(Backup::read(bad).unwrap_err(), BackupError::Invalid);
    }
    // Cut or changed after the header, it does not open.
    let cut = Backup::read(&file[..file.len() - 1]).unwrap();
    assert_eq!(cut.open("a"), Err(BackupError::Password));
    // The header of another version.
    let mut newer = file.clone();
    newer[11] = b'2';
    assert_eq!(Backup::read(&newer).unwrap_err(), BackupError::Invalid);
}

proptest! {
    /// Whatever happens, a protected app that is not unlocked ends up covered.
    #[test]
    fn protected_apps_are_never_left_open(events in prop::collection::vec((0..4, 0..5i32), 0..60)) {
        let mut guard = Guard::default();
        let mut open = std::collections::BTreeSet::new();
        for (kind, pid) in events {
            match kind {
                0 => {
                    guard.activated(pid, true);
                    prop_assert!(open.contains(&pid) || guard.covered() == Some(pid));
                }
                1 => {
                    let covered = guard.covered();
                    guard.unlock();
                    open.extend(covered);
                }
                2 => {
                    guard.terminated(pid);
                    open.remove(&pid);
                    prop_assert!(guard.covered() != Some(pid));
                }
                _ => prop_assert_eq!(guard.activated(pid, false), Step::Stay),
            }
        }
    }

    #[test]
    fn lists_survive_a_round_trip(items in prop::collection::vec((".*", prop::option::of(".*"), ".*"), 0..8)) {
        let apps: Vec<_> = items.iter().map(|(n, b, p)| entry(b.as_deref(), p, n)).collect();
        prop_assert_eq!(decode_applications(&encode_applications(&apps)), Some(apps));
    }
}
