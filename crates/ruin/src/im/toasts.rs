//! Toasts: short messages over the page's corner that go away by themselves.

use crate::components::{ToastId, Toasts, write_toast};
use crate::im::{Kind, Ui};

impl Ui<'_> {
    /// Shows `toasts` over the page's bottom right corner, the newest last, and takes away those whose time is up or
    /// that the user closed. Their time stops while the pointer is over them or the focus is in them. Call it in
    /// every frame, wherever in the UI, even with none to show.
    ///
    /// ```
    /// # use ruin::document::Document;
    /// # use ruin::im::{Context, Toasts};
    /// # let mut doc = Document::new();
    /// # let mut im = Context::new(&mut doc);
    /// let mut toasts = Toasts::new();
    /// im.frame(&mut doc, |ui| {
    ///     if ui.button("Save").clicked() {
    ///         toasts.show("Saved");
    ///     }
    ///     ui.toasts(&mut toasts);
    /// });
    /// ```
    #[track_caller]
    pub fn toasts(&mut self, toasts: &mut Toasts) {
        let s = self.widget(Kind::Toasts, None);
        let (id, node) = (self.slot(s).id, self.slot(s).node);
        // The ones drawn last frame that were closed since.
        for &t in &self.slot(s).children {
            let t = self.slot(t);
            if t.input.clicks > 0 {
                toasts.dismiss(ToastId(t.shown_hash));
            }
        }
        for up in self.cx.toasts.entry(id).or_default().step(self.doc, node, toasts) {
            toasts.dismiss(up);
        }
        self.parts(|ui| {
            ui.inside(s, |ui| {
                for (id, toast) in &toasts.list {
                    ui.id(id.0);
                    let t = ui.widget(Kind::Toast, None);
                    if ui.slot(t).shown_hash != id.0 {
                        ui.cx.slots[t as usize].shown_hash = id.0;
                        let (node, label) = (ui.slot(t).node, ui.slot(t).label);
                        write_toast(ui.doc, node, label.expect("a toast has a label"), toast);
                    }
                }
            });
        });
    }
}
