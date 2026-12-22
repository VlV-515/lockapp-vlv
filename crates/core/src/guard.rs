//! Decides when the lock screen appears and when it goes away.

use std::collections::BTreeSet;

/// Process identifier.
pub type Pid = i32;

/// What the lock screen has to do after an event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// Nothing changes.
    Stay,
    /// Cover the displays.
    Show,
    /// Already covered: take the keyboard back from the app below.
    Focus,
    /// Uncover the displays.
    Hide,
}

/// Which app is covered and which ones the user already unlocked.
///
/// ```
/// use lockapp_core::{Guard, Step};
/// let mut guard = Guard::default();
/// assert_eq!(guard.activated(7, true), Step::Show);
/// guard.unlock();
/// assert_eq!(guard.activated(7, true), Step::Stay);
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Guard {
    unlocked: BTreeSet<Pid>,
    covered: Option<Pid>,
}

impl Guard {
    /// The app behind the lock screen.
    pub fn covered(&self) -> Option<Pid> {
        self.covered
    }

    /// An app came to the front. `locked` says whether it is on the list and locking is on.
    pub fn activated(&mut self, pid: Pid, locked: bool) -> Step {
        if !locked || self.unlocked.contains(&pid) {
            return Step::Stay;
        }
        if self.covered.replace(pid) == Some(pid) { Step::Focus } else { Step::Show }
    }

    /// The password was right: that app stays open until it quits.
    pub fn unlock(&mut self) -> Step {
        match self.covered.take() {
            Some(pid) => {
                self.unlocked.insert(pid);
                Step::Hide
            }
            None => Step::Stay,
        }
    }

    /// An app quit, so macOS can give its number to another one.
    pub fn terminated(&mut self, pid: Pid) -> Step {
        self.unlocked.remove(&pid);
        if self.covered == Some(pid) {
            self.covered = None;
            return Step::Hide;
        }
        Step::Stay
    }
}
