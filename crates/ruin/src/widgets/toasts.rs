//! Toasts: short messages over the page's corner that go away by themselves.

use std::panic::Location;

use crate::bind::Var;
use crate::components::{self as c, ToastClock, Toasts, write_toast};
use crate::document::{Document, NodeId};
use crate::widgets::Ui;

impl Ui {
    /// Shows `toasts` over the page's bottom right corner, the newest last, and takes away those whose time is up or
    /// that the user closed. Their time stops while the pointer is over them or the focus is in them. It goes
    /// anywhere in the UI, once.
    ///
    /// ```
    /// # use ruin::document::Document;
    /// # use ruin::widgets::{Toasts, Ui};
    /// # let mut doc = Document::new();
    /// # let mut ui = Ui::new(&mut doc);
    /// # let app = ui.root();
    /// let toasts = ui.var(Toasts::new());
    /// ui.toasts(&mut doc, app, &toasts);
    /// ui.button(&mut doc, app, "Save", move |_| {
    ///     toasts.update(|t| t.show("Saved"));
    /// });
    /// ```
    #[track_caller]
    pub fn toasts(&mut self, doc: &mut Document, parent: NodeId, toasts: &Var<Toasts>) -> NodeId {
        let built = Location::caller();
        let node = self.component(doc, parent, &c::TOASTS).node;
        let shown = self.var(toasts.with(|t| t.list.clone()));
        let (list, rows) = (toasts.clone(), shown.clone());
        self.effect(doc, move |_| rows.set(list.with(|t| t.list.clone())));
        let list = toasts.clone();
        self.each(
            doc,
            node,
            &shown,
            |(id, _)| *id,
            move |ui, doc, at, row| {
                let made = ui.parts_at(built, |ui| ui.component(doc, at, &c::TOAST));
                let (id, toast) = row.peek();
                write_toast(doc, made.node, made.label.expect("a toast has a label"), &toast);
                let list = list.clone();
                ui.on_click(made.handle.expect("a toast has a button"), move |_| {
                    list.update(|t| t.dismiss(id));
                });
            },
        );
        let (list, mut clock) = (toasts.clone(), ToastClock::default());
        self.tick(move |doc| {
            let up = list.with(|t| clock.step(doc, node, t));
            if !up.is_empty() {
                list.update(|t| t.list.retain(|(id, _)| !up.contains(id)));
            }
        });
        node
    }
}
