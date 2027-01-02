//! Captions: what's said and heard, written over the page's bottom.

use crate::components::{Captions, write_caption};
use crate::im::{Kind, Ui};

impl Ui<'_> {
    /// Shows `captions` over the page's bottom, the newest last, as big and as dark as the player wants them, and takes
    /// away those whose time is up. Call it in every frame, wherever in the UI, even with none to show.
    ///
    /// ```
    /// # use ruin::document::Document;
    /// # use ruin::im::{Caption, Captions, Context};
    /// # let mut doc = Document::new();
    /// # let mut im = Context::new(&mut doc);
    /// let mut captions = Captions::new();
    /// captions.show(Caption::new("The bridge is out.").speaker("Mara"));
    /// im.frame(&mut doc, |ui| ui.captions(&mut captions));
    /// ```
    #[track_caller]
    pub fn captions(&mut self, captions: &mut Captions) {
        let s = self.widget(Kind::Captions, None);
        let (id, node) = (self.slot(s).id, self.slot(s).node);
        let signs = self.slot(s).icon.expect("captions have an image");
        let drawn = self.cx.captions.entry(id).or_default();
        for up in drawn.step(self.doc, node, signs, captions) {
            captions.dismiss(up);
        }
        self.parts(|ui| {
            ui.inside(s, |ui| {
                for (id, caption) in &captions.list {
                    ui.id(id.0);
                    let c = ui.widget(Kind::Caption, None);
                    if ui.slot(c).shown_hash != id.0 {
                        ui.cx.slots[c as usize].shown_hash = id.0;
                        let (node, speaker, label) = (ui.slot(c).node, ui.slot(c).value, ui.slot(c).label);
                        let (speaker, label) = speaker.zip(label).expect("a caption has a speaker and a label");
                        write_caption(ui.doc, node, speaker, label, caption);
                    }
                }
            });
        });
    }
}
