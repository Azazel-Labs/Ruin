//! What an editor shows: its page, and what the plugin has to do with it.

use std::path::PathBuf;
use std::sync::Arc;

use nice_plug_core::context::gui::GuiContext;
use nice_plug_core::params::Param;
use ruin::Document;
use ruin::document::ElementDef;

use crate::params::{Bound, Control};

/// Moves what isn't a parameter, each frame: whether anything still moves.
pub(crate) type Animation<P> = Box<dyn FnMut(&mut Document, &P, f32) -> bool>;

type Animate<P> = Arc<dyn Fn(&mut Document) -> Animation<P> + Send + Sync>;

type Make<P> = Arc<dyn Fn(&Arc<P>, &GuiContext) -> Box<dyn Control> + Send + Sync>;

/// A page of HTML and CSS for an editor's window.
pub struct Page<P> {
    pub(crate) size: (f32, f32),
    html: &'static str,
    css: &'static str,
    live: Option<PathBuf>,
    pub(crate) knobs: Vec<(&'static str, ElementDef)>,
    pub(crate) controls: Vec<Make<P>>,
    pub(crate) animate: Option<Animate<P>>,
}

impl<P: Send + Sync + 'static> Page<P> {
    /// A page `size` CSS pixels big. A window bigger or smaller shows it bigger or smaller, in the same proportions.
    pub fn new(size: (f32, f32), html: &'static str, css: &'static str) -> Page<P> {
        Page {
            size,
            html,
            css,
            live: None,
            knobs: Vec::new(),
            controls: Vec::new(),
            animate: None,
        }
    }

    /// While you work on it, the page is `page.html` and `page.css` of `dir`, read again when they're saved, with the
    /// editor open in the host. A build without debug assertions has only what [`Page::new`] was given.
    #[must_use]
    pub fn live(mut self, dir: impl Into<PathBuf>) -> Page<P> {
        self.live = cfg!(debug_assertions).then(|| dir.into());
        self
    }

    /// A parameter, by the name the page has for it.
    #[must_use]
    pub fn param<T: Param + 'static>(
        mut self,
        name: &'static str,
        get: impl for<'a> Fn(&'a P) -> &'a T + Clone + Send + Sync + 'static,
    ) -> Page<P> {
        self.controls.push(Arc::new(move |params: &Arc<P>, host: &GuiContext| {
            Box::new(Bound {
                name,
                params: params.clone(),
                host: host.clone(),
                get: get.clone(),
            })
        }));
        self
    }

    /// Makes elements named `name` (`plug-knob`, say) knobs that turn the parameter of their `data-param`. `def` is
    /// what they look like.
    #[must_use]
    pub fn knob(mut self, name: &'static str, def: ElementDef) -> Page<P> {
        self.knobs.push((name, def));
        self
    }

    /// Runs as the page opens, and gives what then runs each frame, with the seconds since the last: for meters and
    /// curves. It returns whether they still move. While they don't, it runs 20 times a second, to see if they do again.
    #[must_use]
    pub fn animate<F>(mut self, start: impl Fn(&mut Document) -> F + Send + Sync + 'static) -> Page<P>
    where
        F: FnMut(&mut Document, &P, f32) -> bool + 'static,
    {
        self.animate = Some(Arc::new(move |doc| Box::new(start(doc))));
        self
    }

    /// The page's text as it is now: from its files, while they're worked on.
    pub(crate) fn text(&self) -> Text {
        let read = |name: &str, built_in: &str| {
            let file = self.live.as_ref().map(|dir| dir.join(name));
            // An editor that's writing a file may leave it empty for a moment.
            file.and_then(|f| std::fs::read_to_string(f).ok())
                .filter(|text| !text.is_empty())
                .unwrap_or_else(|| built_in.to_owned())
        };
        Text {
            html: read("page.html", self.html),
            css: read("page.css", self.css),
        }
    }

    pub(crate) fn is_live(&self) -> bool {
        self.live.is_some()
    }
}

/// A page's files.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Text {
    pub html: String,
    pub css: String,
}
