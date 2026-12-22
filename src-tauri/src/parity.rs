//! The Rust side of `scripts/parity/run.sh`. Answers start with a unit separator, so the script can
//! tell them from what the test runner prints.

use lockapp_core::{Language, LockedApplication, MenuBarIcon, Running, Settings};
use lockapp_core::{decode_applications, encode_applications};
use objc2_foundation::{NSString, NSURL};
use serde::Deserialize;

use crate::applications;
use crate::store::Store;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Active {
    bundle_identifier: Option<String>,
    name: Option<String>,
    path: Option<String>,
}

#[derive(Deserialize)]
struct Cases {
    applications: Vec<LockedApplication>,
    running: Vec<Active>,
}

fn variable(name: &str) -> String {
    std::env::var(name).unwrap()
}

fn answer(text: &str) {
    println!("\n\x1f{text}");
}

fn print(settings: &Settings) {
    let list = encode_applications(&settings.applications);
    // Reading back what is written also covers the decoder.
    assert_eq!(decode_applications(&list).as_ref(), Some(&settings.applications));
    answer(&format!(
        "{}\t{}\t{}\t{}\t{}",
        settings.locking,
        settings.launch_at_login,
        settings.language.raw_value(),
        settings.menu_bar_icon.raw_value(),
        String::from_utf8(list).unwrap()
    ));
}

#[test]
#[ignore = "run by scripts/parity/run.sh"]
fn matching() {
    let cases: Cases =
        serde_json::from_slice(&std::fs::read(variable("PARITY_CASES")).unwrap()).unwrap();
    for (i, application) in cases.applications.iter().enumerate() {
        for (j, active) in cases.running.iter().enumerate() {
            let running = Running {
                bundle_identifier: active.bundle_identifier.as_deref(),
                name: active.name.as_deref(),
                path: active.path.as_deref(),
            };
            answer(&format!("{i} {j} {}", application.matches(&running)));
        }
    }
}

#[test]
#[ignore = "run by scripts/parity/run.sh"]
fn describe() {
    let paths = std::fs::read_to_string(variable("PARITY_APPS")).unwrap();
    for path in paths.split_terminator('\0') {
        let url = NSURL::fileURLWithPath(&NSString::from_str(path));
        let a = applications::describe(&url).unwrap();
        let or_dash = |value: Option<String>| value.unwrap_or_else(|| "-".into());
        let (bundle, path) = (or_dash(a.bundle_identifier), or_dash(a.path));
        answer(&format!("{}\t{bundle}\t{path}", a.display_name));
    }
}

#[test]
#[ignore = "run by scripts/parity/run.sh"]
fn read() {
    print(&Store::suite(&variable("PARITY_DOMAIN")).load());
}

#[test]
#[ignore = "run by scripts/parity/run.sh"]
fn write() {
    let store = Store::suite(&variable("PARITY_DOMAIN"));
    let before = store.load();
    let after = Settings {
        locking: true,
        launch_at_login: false,
        language: Language::English,
        menu_bar_icon: MenuBarIcon::Calendar,
        applications: before.applications[3..].to_vec(),
        ..before.clone()
    };
    store.save_changes(&before, &after);
    print(&store.load());
}
