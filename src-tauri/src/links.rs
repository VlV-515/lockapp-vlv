//! The only web pages the app can open.

use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSString, NSURL};
use serde::Deserialize;

/// A link of the About pane.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Link {
    Profile,
    Project,
    License,
}

impl Link {
    fn url(self) -> &'static str {
        match self {
            Self::Profile => "https://github.com/VlV-515",
            Self::Project => "https://github.com/VlV-515/lockapp-vlv",
            Self::License => "https://github.com/VlV-515/lockapp-vlv/blob/main/LICENSE",
        }
    }

    /// Opens the page in the default browser.
    pub fn open(self) {
        if let Some(url) = NSURL::URLWithString(&NSString::from_str(self.url())) {
            NSWorkspace::sharedWorkspace().openURL(&url);
        }
    }
}
