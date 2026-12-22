//! The apps the user protects, in the JSON format of the Swift versions.

use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;
use uuid::Uuid;

/// An app on the protected list.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LockedApplication {
    /// Identifies the entry in the list.
    #[serde(serialize_with = "uppercase")]
    pub id: Uuid,
    /// Name shown in the list.
    pub display_name: String,
    /// Bundle identifier, which some apps do not have.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bundle_identifier: Option<String>,
    /// Location of the bundle when it was added.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

/// Swift writes UUIDs in capitals.
fn uppercase<S: serde::Serializer>(id: &Uuid, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(&format_args!("{:X}", id.hyphenated()))
}

/// What macOS reports about a running app.
#[derive(Clone, Copy, Debug, Default)]
pub struct Running<'a> {
    /// Bundle identifier.
    pub bundle_identifier: Option<&'a str>,
    /// Name in the language of the system.
    pub name: Option<&'a str>,
    /// Location of the bundle.
    pub path: Option<&'a str>,
}

impl LockedApplication {
    /// Creates an entry with a new identifier.
    pub fn new(display_name: String, bundle_identifier: Option<String>, path: String) -> Self {
        Self { id: Uuid::new_v4(), display_name, bundle_identifier, path: Some(path) }
    }

    /// Whether a running app is this one: same bundle identifier or same location.
    ///
    /// The name only counts for entries without a bundle identifier, because unrelated apps can
    /// share a name.
    ///
    /// ```
    /// use lockapp_core::{LockedApplication, Running};
    /// let notes = LockedApplication::new("Notes".into(), Some("com.a.notes".into()), "/a".into());
    /// let other = Running { bundle_identifier: Some("com.b.notes"), name: Some("Notes"), path: None };
    /// assert!(!notes.matches(&other));
    /// ```
    pub fn matches(&self, running: &Running) -> bool {
        let same = |a: &Option<String>, b: Option<&str>| a.is_some() && a.as_deref() == b;
        same(&self.bundle_identifier, running.bundle_identifier)
            || same(&self.path, running.path)
            || (self.bundle_identifier.is_none()
                && !self.display_name.is_empty()
                && running.name.is_some_and(|name| same_text(name, &self.display_name)))
    }

    /// Whether both entries point to the same bundle in the same place.
    pub fn is_same_bundle(&self, other: &Self) -> bool {
        self.bundle_identifier == other.bundle_identifier && self.path == other.path
    }
}

/// Compares like `caseInsensitiveCompare` in Foundation, where "Straße" is "STRASSE" and an accent
/// can be its own character.
fn same_text(a: &str, b: &str) -> bool {
    let fold = |text: &str| text.nfd().collect::<String>().to_uppercase().to_lowercase();
    a == b || fold(a) == fold(b)
}

/// Reads the stored list; `None` when the data is not a valid list.
pub fn decode_applications(data: &[u8]) -> Option<Vec<LockedApplication>> {
    serde_json::from_slice(data).ok()
}

/// Writes the list in the stored format.
pub fn encode_applications(applications: &[LockedApplication]) -> Vec<u8> {
    serde_json::to_vec(applications).expect("plain strings always serialize")
}
