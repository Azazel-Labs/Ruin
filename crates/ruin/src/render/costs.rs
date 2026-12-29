//! What each element of a frame costs the GPU: the fragments its commands shade, the instances they take and the
//! layer textures they hold, from the renderer's own draws ([`DrawTable`]). A [`FrameReport`] keeps them by
//! element, by value: the inspector's Cost section shows one, and so can an overlay a shipped game turns on.
//! Nothing is counted until it's asked for ([`RenderCore::costs`]): a frame drawn with it off costs what it did.
//!
//! ```
//! use ruin::document::{Document, Viewport};
//! use ruin::render::FrameCosts;
//!
//! let mut doc = Document::from_html(
//!     "page.html",
//!     r#"<body style="margin: 0"><div id="glow" style="width: 40px; height: 40px; box-shadow: 0 0 30px red"></div></body>"#,
//! );
//! doc.update(Viewport { width: 128.0, height: 128.0, auto_height: false });
//! let list = doc.current().unwrap().display_list.clone();
//! let costs = FrameCosts::of_list(&list, doc.engine_mut());
//! let glow = doc.element_by_id("glow").unwrap();
//! let first = &costs.by_element(&doc.command_owners())[0];
//! assert_eq!((first.node, first.css()), (Some(glow), &["box-shadow"][..]));
//! ```

use super::capture::{DrawTable, LeftOut, NONE};
use super::*;
use crate::document::{Document, NodeId};
use ruin_css::sort::Sort as _;

/// What one command of a list costs a frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CommandCost {
    /// Its index in the list, or [`NONE`] for instances no command drew.
    pub cmd: u32,
    /// The instances it's drawn with, and the fragments they shade this frame.
    pub instances: u32,
    pub fragments: u64,
    /// The fragments of its instances in layers the renderer kept from the frame before: shaded only when what's
    /// in the layer changes.
    pub kept: u64,
    /// Its estimated cost, in plain fill fragments ([`Draw::cost`](super::capture::Draw::cost)).
    pub cost: f64,
    /// The layer textures it composites, and their pixels (device pixels, four bytes each).
    pub layers: u32,
    pub layer_pixels: u64,
    /// The kind of its costliest draw (a [`KIND_NAMES`] index).
    pub kind: u8,
}

/// What a frame's commands cost: each that draws, in list order, and all of them together.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FrameCosts {
    pub commands: Vec<CommandCost>,
    pub total: CommandCost,
}

/// What one element's commands cost together (see [`FrameCosts::by_element`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ElementCost {
    /// The element, or `None` for what no element drew (the canvas color).
    pub node: Option<NodeId>,
    pub commands: u32,
    pub instances: u32,
    pub fragments: u64,
    pub kept: u64,
    pub cost: f64,
    pub layers: u32,
    pub layer_pixels: u64,
    /// The kind of draw that costs it most (a [`KIND_NAMES`] index), and that kind's part of its cost.
    pub kind: u8,
    pub kind_cost: f64,
}

/// An element's part of a frame, each from 0 to 1 (see [`FrameCosts::share`] and [`FrameReport::share`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CostShare {
    pub cost: f64,
    pub fragments: f64,
    pub instances: f64,
    pub layer_pixels: f64,
}

impl RenderCore {
    /// What each command of `list` costs as this core draws it, `list` being what it was given last: the draws
    /// of the passes a backend draws, those in layers the last [`RenderCore::passes_changed`] found unchanged
    /// counted as kept. Counted when asked, from what the core has.
    pub fn costs(&self, list: &DisplayList) -> FrameCosts {
        let kept: Vec<bool> = self.last_passes_changed().iter().map(|&changed| !changed).collect();
        FrameCosts::of(&DrawTable::of(self, list, &kept))
    }
}

/// Counts frames' costs as a GPU would draw each afresh ([`FrameCosts::of_list`]), for a host with no core that drew
/// them, with one core kept from frame to frame: the glyphs it has aren't drawn again, which is most of a count.
#[derive(Default)]
pub(crate) struct CostCounter {
    pub(super) core: Option<Box<RenderCore>>,
    /// The document counted last: another's fonts have the same numbers, so its glyphs aren't this one's.
    page: u64,
}

impl CostCounter {
    /// What `page`'s live frame costs at `scale` device pixels per CSS pixel: `None` before its first update.
    pub(crate) fn count(&mut self, page: &mut Document, scale: f32) -> Option<FrameCosts> {
        profiling::scope!("ruin count costs");
        let list = page.current()?.display_list.scaled(scale);
        let core = self.core.get_or_insert_with(|| Box::new(RenderCore::new(8192)));
        let (id, _) = page.picture();
        if std::mem::replace(&mut self.page, id) != id {
            core.forget_glyphs();
        }
        Some(FrameCosts::of_list_with(core, &list, page.engine_mut()))
    }
}

impl FrameCosts {
    /// What `list` costs drawn afresh by a core of its own, every layer drawn: for a host that draws on the CPU,
    /// to see what the GPU would do. The core is new, so every glyph is drawn for it again: to count frame after
    /// frame, [`PerfOverlay::count_costs`] and the inspector keep theirs.
    pub fn of_list(list: &DisplayList, engine: &mut dyn GlyphSource) -> FrameCosts {
        FrameCosts::of_list_with(&mut RenderCore::new(8192), list, engine)
    }

    /// [`FrameCosts::of_list`] with a core kept for it, which has the glyphs of the last list counted.
    fn of_list_with(core: &mut RenderCore, list: &DisplayList, engine: &mut dyn GlyphSource) -> FrameCosts {
        FrameCosts::of(&FrameCosts::afresh(core, list, engine))
    }

    /// The draws of `list` drawn afresh, every layer drawn.
    pub(super) fn afresh(core: &mut RenderCore, list: &DisplayList, engine: &mut dyn GlyphSource) -> DrawTable {
        core.prepare(list, engine);
        // No backend takes what it has to upload, which would pile up frame after frame.
        core.clear_writes();
        DrawTable::of(core, list, &[])
    }

    /// What the draws of `table` cost, command by command.
    pub fn of(table: &DrawTable) -> FrameCosts {
        let n = table
            .draws
            .iter()
            .filter(|d| d.cmd != NONE)
            .map(|d| d.cmd as usize + 1)
            .max();
        // By command, then the instances no command drew; each with the cost of its costliest draw so far.
        let mut by: Vec<(CommandCost, f64)> = (0..n.unwrap_or(0) + 1)
            .map(|i| {
                (
                    CommandCost {
                        cmd: i as u32,
                        ..CommandCost::default()
                    },
                    -1.0,
                )
            })
            .collect();
        let none = by.len() - 1;
        by[none].0.cmd = NONE;
        let mut previous = None;
        for d in &table.draws {
            let (c, costliest) = &mut by[if d.cmd == NONE { none } else { d.cmd as usize }];
            // An instance partly hidden is drawn in pieces, one after another: a draw each.
            let instance = previous != Some(d.instance);
            previous = Some(d.instance);
            let cost = d.cost();
            c.cost += cost;
            match d.left_out {
                LeftOut::No => c.fragments += d.fragments,
                LeftOut::KeptLayer => c.kept += d.fragments,
                _ => {}
            }
            if cost > *costliest {
                (*costliest, c.kind) = (cost, d.kind);
            }
            if !instance {
                continue;
            }
            c.instances += 1;
            if matches!(u32::from(d.kind), LAYER | MASKED) && d.source != NONE {
                c.layers += 1;
                if let Some(p) = table.passes.iter().find(|p| p.index == d.source) {
                    let [x0, y0, x1, y1] = p.rect;
                    c.layer_pixels += ((x1 - x0).max(0.0) * (y1 - y0).max(0.0)) as u64;
                }
            }
        }
        let commands: Vec<CommandCost> = by.into_iter().map(|(c, _)| c).filter(|c| c.instances > 0).collect();
        let mut total = CommandCost {
            cmd: NONE,
            ..CommandCost::default()
        };
        for c in &commands {
            total.instances += c.instances;
            total.fragments += c.fragments;
            total.kept += c.kept;
            total.cost += c.cost;
            total.layers += c.layers;
            total.layer_pixels += c.layer_pixels;
        }
        FrameCosts { commands, total }
    }

    /// The costs by element, costliest first, `owners` naming the element each command draws for
    /// ([`Document::command_owners`](crate::document::Document::command_owners)).
    pub fn by_element(&self, owners: &[Option<NodeId>]) -> Vec<ElementCost> {
        let mut at: FastMap<Option<NodeId>, usize> = FastMap::default();
        let mut out: Vec<(ElementCost, [f64; KIND_NAMES.len()])> = Vec::new();
        for c in &self.commands {
            let node = owners.get(c.cmd as usize).copied().flatten();
            let i = *at.entry(node).or_insert_with(|| {
                out.push((
                    ElementCost {
                        node,
                        ..ElementCost::default()
                    },
                    [0.0; KIND_NAMES.len()],
                ));
                out.len() - 1
            });
            let (e, kinds) = &mut out[i];
            e.commands += 1;
            e.instances += c.instances;
            e.fragments += c.fragments;
            e.kept += c.kept;
            e.cost += c.cost;
            e.layers += c.layers;
            e.layer_pixels += c.layer_pixels;
            if let Some(k) = kinds.get_mut(c.kind as usize) {
                *k += c.cost;
            }
        }
        let mut elements: Vec<ElementCost> = out
            .into_iter()
            .map(|(mut e, kinds)| {
                let (kind, cost) = kinds
                    .iter()
                    .enumerate()
                    .fold((0, -1.0), |best, (k, &c)| if c > best.1 { (k, c) } else { best });
                (e.kind, e.kind_cost) = (kind as u8, cost.max(0.0));
                e
            })
            .collect();
        elements.order_by(|a, b| {
            b.cost
                .total_cmp(&a.cost)
                .then(b.layer_pixels.cmp(&a.layer_pixels))
                .then(b.instances.cmp(&a.instances))
        });
        elements
    }

    /// `e`'s part of the frame's cost, fragments, instances and layer textures.
    pub fn share(&self, e: &ElementCost) -> CostShare {
        CostShare::of(e, &self.total)
    }
}

impl ElementCost {
    /// The name of the kind of draw that costs it most.
    pub fn kind_name(&self) -> &'static str {
        KIND_NAMES.get(self.kind as usize).copied().unwrap_or("?")
    }

    /// The CSS properties that draw what costs it most, as the longhands they start: what to look at to make it
    /// cost less (see [`kind_css`]).
    pub fn css(&self) -> &'static [&'static str] {
        kind_css(self.kind)
    }
}

/// The CSS properties whose longhands start with these draw instances of kind `kind` (a [`KIND_NAMES`] index):
/// `box-shadow` for a shadow, `background` for a gradient, `opacity`, `filter` and blending for a layer.
pub fn kind_css(kind: u8) -> &'static [&'static str] {
    match u32::from(kind) {
        FILL | LINEAR | RADIAL | CONIC | IMAGE => &["background"],
        BORDER => &["border", "outline"],
        SHADOW | INSET => &["box-shadow"],
        GLYPH | FIELD => &["color", "text-shadow", "-webkit-text-stroke"],
        LAYER => &["opacity", "filter", "mix-blend-mode", "isolation", "transform"],
        MASKED => &["mask", "clip-path", "mix-blend-mode"],
        BLUR => &["filter", "backdrop-filter"],
        PATH => &["clip-path", "fill", "stroke"],
        HOST => &["effect"],
        _ => &[],
    }
}
