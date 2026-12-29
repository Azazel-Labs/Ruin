//! Captions: what's said and heard, written over the page's bottom.

use std::panic::Location;

use crate::bind::Var;
use crate::components::{self as c, Captions, CaptionsDrawn, write_caption};
use crate::document::{Document, NodeId};
use crate::widgets::Ui;

impl Ui {
    /// Shows `captions` over the page's bottom, the newest last, as big and as dark as the player wants them, and takes
    /// away those whose time is up. It goes anywhere in the UI, once.
    ///
    /// ```
    /// # use ruin::document::Document;
    /// # use ruin::widgets::{Caption, Captions, Ui};
    /// # let mut doc = Document::new();
    /// # let mut ui = Ui::new(&mut doc);
    /// # let app = ui.root();
    /// let captions = ui.var(Captions::new());
    /// ui.captions(&mut doc, app, &captions);
    /// captions.update(|c| c.show(Caption::new("The bridge is out.").speaker("Mara")));
    /// ```
    #[track_caller]
    pub fn captions(&mut self, doc: &mut Document, parent: NodeId, captions: &Var<Captions>) -> NodeId {
        let built = Location::caller();
        let made = self.component(doc, parent, &c::CAPTIONS);
        let (node, body) = (made.node, made.body.expect("captions have a body"));
        let signs = made.icon.expect("captions have an image");
        let shown = self.var(captions.with(|c| c.list.clone()));
        let (list, rows) = (captions.clone(), shown.clone());
        self.effect(doc, move |_| rows.set(list.with(|c| c.list.clone())));
        self.each(
            doc,
            body,
            &shown,
            |(id, _)| *id,
            move |ui, doc, at, row| {
                let made = ui.parts_at(built, |ui| ui.component(doc, at, &c::CAPTION));
                let (speaker, label) = made.value.zip(made.label).expect("a caption has a speaker and a label");
                write_caption(doc, made.node, speaker, label, &row.peek().1);
            },
        );
        let (list, mut drawn) = (captions.clone(), CaptionsDrawn::default());
        self.tick(move |doc| {
            let up = list.with(|c| drawn.step(doc, node, signs, c));
            if !up.is_empty() {
                list.update(|c| c.list.retain(|(id, _)| !up.contains(id)));
            }
        });
        node
    }
}
