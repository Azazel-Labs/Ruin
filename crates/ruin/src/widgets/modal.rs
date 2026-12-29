//! Modal windows, which the page under them waits for.

use crate::bind::Var;
use crate::components::{self as c, name_modal, show_modal};
use crate::document::{Document, NodeId};

use super::Ui;
use super::basic::set_label;
use super::popups::contains;

/// A modal window the UI opens and closes as its value says.
pub(crate) struct Modal {
    scope: u32,
    node: NodeId,
    open: Var<bool>,
    /// Whether it was open after the last update.
    was: bool,
}

impl Ui {
    /// A window over the page that nothing under it can be used past, open while `open` is: a question to answer, or
    /// settings to be done with. Returns its body, to build its content in (it's built once, and shown while open).
    ///
    /// The focus goes to the first thing in it that can take it (or that has `autofocus`), stays in it, and goes back
    /// to where it was as it closes. Its close button and Escape set `open` to false, as a button of your own may.
    ///
    /// It can go into any `parent`: it's drawn over everything.
    ///
    /// ```
    /// # use ruin::widgets::{Ui, ui};
    /// # let mut doc = ruin::Document::new();
    /// # let mut ui = Ui::new(&mut doc);
    /// # let app = ui.root();
    /// let (asking, quit) = (ui.var(false), ui.var(false));
    /// ui! { &mut ui, &mut doc, app; [asking, quit]
    ///     button("Quit") => asking.set(true)
    ///     modal("Quit without saving?", asking) {
    ///         row() {
    ///             button("Quit now") => quit.set(true)
    ///             button("Stay") => asking.set(false)
    ///         }
    ///     }
    /// }
    /// # ui.update(&mut doc);
    /// ```
    #[track_caller]
    pub fn modal(&mut self, doc: &mut Document, parent: NodeId, title: &str, open: &Var<bool>) -> NodeId {
        let made = self.component(doc, parent, &c::MODAL);
        set_label(doc, &made, title);
        name_modal(doc, made.node, title);
        if let Some(close) = made.handle {
            let o = open.clone();
            self.on_click(close, move |_| o.set(false));
        }
        let modal = Modal {
            scope: self.place().scope,
            node: made.node,
            open: open.clone(),
            was: false,
        };
        self.modals.push(modal);
        self.scope_mut().extras = true;
        made.body.expect("a modal window has a body")
    }

    /// Before the events: writes down the modal windows the page closed at Escape.
    pub(crate) fn modals_closed(&mut self, doc: &Document) {
        for m in &mut self.modals {
            if m.was && !doc.is_modal(m.node) {
                m.was = false;
                m.open.set(false);
            }
        }
    }

    /// Once everything follows the values: closes the modal windows that are to be closed, the last first, then opens
    /// those that are to be open. One in another that's closed waits for it.
    #[track_caller]
    pub(crate) fn show_modals(&mut self, doc: &mut Document) {
        let user = self.user;
        for i in (0..self.modals.len()).rev() {
            if self.modals[i].was && !self.modal_wanted(doc, i) {
                self.modals[i].was = false;
                show_modal(doc, user, self.modals[i].node, false, false);
            }
        }
        for i in 0..self.modals.len() {
            if self.modal_wanted(doc, i) {
                let node = self.modals[i].node;
                let popup = self.popups.any_open_in(doc, node);
                show_modal(doc, user, node, true, popup);
                self.modals[i].was = doc.is_modal(node);
            }
        }
    }

    fn modal_wanted(&self, doc: &Document, i: usize) -> bool {
        let node = self.modals[i].node;
        self.modals[i].open.peek()
            && !self
                .modals
                .iter()
                .any(|m| m.node != node && !m.open.peek() && contains(doc, m.node, node))
    }

    /// Closes the open modal windows in `nodes`, which are about to go: the focus goes back to where it was.
    #[track_caller]
    pub(crate) fn close_modals_in(&mut self, doc: &mut Document, nodes: &[NodeId]) {
        for m in self.modals.iter_mut().rev() {
            if m.was && nodes.iter().any(|&n| contains(doc, n, m.node)) {
                m.was = false;
                show_modal(doc, self.user, m.node, false, false);
            }
        }
    }

    pub(crate) fn drop_modals(&mut self, scope: u32) {
        self.modals.retain(|m| m.scope != scope);
    }
}
