//! Where a scripting engine plugs into a [`super::Browser`]: Sprig runs no scripts itself.

use sprig_document::{Document, NodeId};

/// A page's `<script>`: its code inline, or fetched from its `src`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Script {
    /// The `script` element.
    pub node: NodeId,
    /// Where its code came from: its `src`, resolved against the page's address, or `None` for an inline script.
    pub url: Option<String>,
    /// Its code.
    pub text: String,
    /// Its `type`, lowercase, empty when it has none: `module`, `text/javascript`, or data such as
    /// `application/ld+json` that isn't code at all. Which to run is the engine's to say.
    pub kind: String,
}

/// A scripting engine for a [`super::Browser`]'s pages. Without one, a page's scripts aren't run: what it shows
/// is its markup and style sheets, as a browser with scripts turned off shows it. An engine runs them against
/// the page's [`Document`], changing it through the same calls the rest of Sprig makes.
pub trait Scripting: Send {
    /// Runs one of the page's scripts, in the order they're in the page, once its style sheets and images are
    /// loaded.
    fn run(&mut self, doc: &mut Document, script: &Script);

    /// Called by [`super::Browser::poll`] each frame, after input and before the host updates the page: timers,
    /// and handlers for the frame's [`Document::events`].
    fn poll(&mut self, doc: &mut Document) {
        let _ = doc;
    }

    /// The page is going: another is being loaded in its place.
    fn unload(&mut self, doc: &mut Document) {
        let _ = doc;
    }
}
