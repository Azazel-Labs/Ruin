//! The layers scene: what a host with a backend of its own does before it draws a page of layers, up to asking which of them
//! it may keep. Ruin's own GPU renderer asks as it draws, which the scenes leave out of their time.

use ruin::paint::DisplayList;
use ruin::render::RenderCore;
use ruin::{Damage, Document, NodeId, Viewport};

use crate::ruin_scenes::elements;
use crate::scenes::{LAYERS, five_digits};

pub const HEIGHT: f32 = 1400.0;

pub struct Host {
    list: DisplayList,
    core: RenderCore,
    clock: NodeId,
    values: Vec<NodeId>,
    text: String,
}

impl Host {
    /// The page, drawn once.
    pub fn new(doc: &mut Document, at: Viewport) -> Host {
        doc.update(at);
        // The clock, then each card's label and value.
        let lines = elements(doc, "p");
        let text_of = |&n: &NodeId| doc.tree().children(n).next().expect("its text");
        let clock = text_of(&lines[0]);
        let values = lines[2..].iter().step_by(2).map(text_of).collect();
        let (frame, engine) = doc.current_with_engine().expect("a frame");
        let (list, mut core) = (frame.display_list.scaled(1.0), RenderCore::new(8192));
        core.prepare(&list, engine);
        core.clear_writes();
        core.passes_changed();
        assert_eq!(core.passes().len(), LAYERS + 1, "a layer a card");
        Host {
            list,
            core,
            clock,
            values,
            text: String::new(),
        }
    }

    /// Frame `i`: the clock and a card's number change. Returns the bytes written.
    pub fn frame(&mut self, doc: &mut Document, at: Viewport, i: usize) -> u64 {
        for (n, text) in [(0, self.clock), (1, self.values[i * 97 % self.values.len()])] {
            five_digits(n, i + 1, &mut self.text);
            doc.set_text(text, &self.text);
        }
        let damage = doc.update(at);
        let (frame, engine) = doc.current_with_engine().expect("a frame");
        let patched = match &damage {
            Damage::Paint(ranges) => {
                self.list.patch_scaled(&frame.display_list, ranges, 1.0);
                self.core.patch(&self.list, ranges, engine)
            }
            _ => false,
        };
        if !patched {
            self.list = frame.display_list.scaled(1.0);
            self.core.prepare(&self.list, engine);
        }
        doc.give_back_damage(damage);
        self.core.clear_writes();
        self.core.passes_changed();
        self.core.uploaded()
    }
}
