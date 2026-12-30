//! Modal windows, which the page under them waits for.

use super::*;
use crate::components::{name_modal, show_modal};

impl Ui<'_> {
    /// A window over the page that nothing under it can be used past, while `open` is true: a question to answer, or
    /// settings to be done with. `build` runs while it's open. Returns what `build` did, if it ran.
    ///
    /// The focus goes to the first thing in it that can take it (or that has `autofocus`), stays in it, and goes back
    /// to where it was as it closes. Its close button and Escape set `open` to false; a button of your own does when
    /// you act on what `build` returns:
    ///
    /// ```
    /// # let mut doc = ruin::Document::new();
    /// # let mut cx = ruin::im::Context::new(&mut doc);
    /// # let (mut asking, mut quit) = (true, false);
    /// # cx.frame(&mut doc, |ui| {
    /// if ui.button("Quit").clicked() {
    ///     asking = true;
    /// }
    /// let sure = ui.modal("Quit without saving?", &mut asking, |ui| {
    ///     ui.row(|ui| (ui.button("Quit now").clicked(), ui.button("Stay").clicked()))
    /// });
    /// if let Some((yes, no)) = sure {
    ///     quit = yes;
    ///     asking &= !yes && !no;
    /// }
    /// # });
    /// ```
    ///
    /// It can be called anywhere, whatever it's in: it's drawn over everything.
    #[track_caller]
    pub fn modal<R>(&mut self, title: &str, open: &mut bool, build: impl FnOnce(&mut Self) -> R) -> Option<R> {
        self.modal_with(title, std::cell::Cell::from_mut(open), build)
    }

    /// [`Ui::modal`] with a flag that `build` may write too, as a C program's callback does.
    #[doc(hidden)]
    #[track_caller]
    pub fn modal_with<R>(
        &mut self,
        title: &str,
        open: &std::cell::Cell<bool>,
        build: impl FnOnce(&mut Self) -> R,
    ) -> Option<R> {
        let s = self.widget(Kind::Modal, Some(title));
        self.set_label(s, shown_part(title));
        let slot = self.slot(s);
        let (node, closed) = (slot.node, slot.input.clicks > 0);
        name_modal(self.doc, node, shown_part(title));
        let was = self.cx.modals.contains(&node);
        // The page closes it at Escape.
        if closed || (was && !self.doc.is_modal(node)) {
            open.set(false);
        }
        // Closed while what's in it is still there, so that the focus goes back from it.
        if !open.get() {
            show_modal(self.doc, self.cx.user, node, false, false);
        }
        let over = std::mem::take(&mut self.cx.popup_open);
        let r = self.inside(s, |ui| open.get().then(|| build(ui)));
        let popup = std::mem::replace(&mut self.cx.popup_open, over);
        let shown = open.get();
        show_modal(self.doc, self.cx.user, node, shown, popup);
        if shown && !was {
            self.cx.modals.push(node);
        } else if !shown && was {
            self.cx.modals.retain(|&n| n != node);
        }
        r
    }
}

impl Context {
    /// Closes the modal windows in `node`, which is about to go, the last opened first: the focus goes back to where
    /// it was.
    pub(super) fn close_modals_in(&mut self, doc: &mut Document, node: NodeId) {
        for i in (0..self.modals.len()).rev() {
            let modal = self.modals[i];
            if doc.tree().is_inside(modal, node) {
                self.modals.remove(i);
                show_modal(doc, self.user, modal, false, false);
            }
        }
    }
}
