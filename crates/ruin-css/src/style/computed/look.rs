//! `appearance: host(<name>)`: an element the app draws itself, in a look it knows by name (see
//! `ruin::document::Document::claim_look`).

use super::*;

/// The look an element asks the app for, kept only by the elements that ask.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostLook {
    /// The name in its `appearance: host(<name>)`.
    pub name: Arc<str>,
}

impl ComputedStyle {
    /// The look it asks the app to draw it in: the name in its `appearance: host(<name>)`. `None` for one Ruin
    /// draws, whatever the app draws.
    pub fn look(&self) -> Option<&Arc<str>> {
        self.host_look.as_deref().map(|l| &l.name)
    }

    /// Sets the look it asks the app to draw it in.
    pub fn set_look(&mut self, name: Option<Arc<str>>) {
        if name.as_ref() != self.look() {
            self.host_look = name.map(|name| Arc::new(HostLook { name }));
        }
    }
}
