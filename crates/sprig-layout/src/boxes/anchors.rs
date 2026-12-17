//! CSS anchor positioning in layout (see docs/anchor.md): the boxes other boxes are placed against by name, and
//! the anchor functions in an absolutely positioned box's insets, sizes and margins, resolved as sprig-flow places
//! the box in its containing block.

use std::sync::Mutex;

use sprig_style::anchor::{AnchorName, AnchorRef, AnchorSize, AnchorWhat};

use super::*;

/// The boxes with anchor names, and where the boxes positioned against them were last placed.
#[derive(Default)]
pub(crate) struct Anchors {
    /// Each name a box has, with the box, in tree order.
    named: Vec<(AnchorName, NodeId)>,
    /// Whether a name was given that a box already had since [`Boxes::take_anchor_clash`]: a splice adds boxes
    /// at the end of `named`, out of tree order, which only matters between boxes of the same name.
    clash: bool,
    /// By DOM index, for the boxes whose styles have anchor functions: their containing block's geometry owner,
    /// their box, and the inset-resolution area there, as sprig-flow last placed them (see
    /// [`View::placing_oof_box`](sprig_flow::LayoutContainingBlock::placing_oof_box)). Written while laying out
    /// through `&self`.
    placed: Mutex<Vec<(usize, Placed)>>,
    /// By box, while any box has an anchor name: the geometry owner of the containing block each out-of-flow box
    /// was last placed in ([`NONE`] for none), to find where an anchor in one is. Its hoisted list isn't kept
    /// until its containing block has placed all of them.
    owners: Mutex<Vec<u32>>,
}

#[derive(Clone, Copy)]
struct Placed {
    owner: NodeId,
    node: NodeId,
    offset: Point<f32>,
    size: Size<f32>,
}

impl Anchors {
    pub(super) fn clear(&mut self) {
        self.named.clear();
        self.clash = false;
        self.placed.get_mut().unwrap_or_else(|e| e.into_inner()).clear();
        self.owners.get_mut().unwrap_or_else(|e| e.into_inner()).clear();
    }
}

impl Boxes {
    /// Where the anchor names of the next box to start being built go (see [`Boxes::name_anchor`]).
    pub(crate) fn anchor_mark(&self) -> usize {
        self.anchors.named.len()
    }

    /// Notes that box `n` has the anchor names `names`, at `mark`, which [`Boxes::anchor_mark`] gave as it started
    /// being built: before the names of the boxes in it, which were built first.
    pub(crate) fn name_anchor(&mut self, mark: usize, n: NodeId, names: &[AnchorName]) {
        if names.is_empty() {
            return;
        }
        let named = &mut self.anchors.named;
        self.anchors.clash |= names.iter().any(|&name| named.iter().any(|&(m, _)| m == name));
        let mark = mark.min(named.len());
        named.splice(mark..mark, names.iter().map(|&name| (name, n)));
    }

    /// Forgets the anchor names box `n` had.
    pub(crate) fn forget_anchor(&mut self, n: NodeId) {
        self.anchors.named.retain(|&(_, m)| m != n);
    }

    /// Whether box `n`'s anchor names are `names`.
    pub(crate) fn anchor_names_are(&self, n: NodeId, names: &[AnchorName]) -> bool {
        let mut had = self
            .anchors
            .named
            .iter()
            .filter(|&&(_, m)| m == n)
            .map(|&(name, _)| name);
        names.iter().all(|&name| had.next() == Some(name)) && had.next().is_none()
    }

    /// Whether a name was given since the last call that a box already had (see [`Anchors::clash`]).
    pub(crate) fn take_anchor_clash(&mut self) -> bool {
        std::mem::take(&mut self.anchors.clash)
    }

    /// Whether any box has an anchor name.
    pub(crate) fn has_anchors(&self) -> bool {
        !self.anchors.named.is_empty()
    }

    /// Whether box `n` is an anchor or holds one: laid out on its own, it may move a box placed against it.
    pub(crate) fn holds_anchor(&self, n: NodeId) -> bool {
        self.anchors.named.iter().any(|&(_, mut m)| {
            loop {
                if m == n {
                    break true;
                }
                match self.holder(m) {
                    Some(p) => m = p,
                    None => break false,
                }
            }
        })
    }

    /// Notes where sprig-flow is placing the out-of-flow box `node`, when its style has anchor functions.
    pub(crate) fn placing(&self, owner: NodeId, node: NodeId, offset: Point<f32>, size: Size<f32>) {
        if !self.has_anchors() {
            return;
        }
        {
            let mut owners = self.anchors.owners.lock().unwrap_or_else(|e| e.into_inner());
            if owners.len() <= index(node) {
                owners.resize(self.nodes.len().max(index(node) + 1), NONE);
            }
            owners[index(node)] = u64::from(owner) as u32;
        }
        let (Kind::Element(e) | Kind::TextBox(e, _)) = self.kind(node) else {
            return;
        };
        let dom = e.index();
        if !self.calcs.get(dom).is_some_and(|c| c.anchored) {
            return;
        }
        let placed = Placed {
            owner,
            node,
            offset,
            size,
        };
        let mut all = self.anchors.placed.lock().unwrap_or_else(|e| e.into_inner());
        match all.iter_mut().find(|(d, _)| *d == dom) {
            Some((_, p)) => *p = placed,
            None => all.push((dom, placed)),
        }
    }

    /// What the anchor function `a` in the style of the element at DOM index `dom` comes to, with `default` its
    /// `position-anchor`: `None` when there's no such anchor, for its fallback. An `anchor-size()` with no
    /// anchor and no fallback is 0 rather than the property's initial value (see design.md).
    pub(super) fn anchor_value(&self, dom: usize, default: Option<AnchorName>, a: AnchorRef) -> Option<f32> {
        let f = a.get();
        let value = (|| {
            let name = f.name.or(default)?;
            let placed = {
                let all = self.anchors.placed.lock().unwrap_or_else(|e| e.into_inner());
                all.iter().find(|(d, _)| *d == dom)?.1
            };
            let (x, y, w, h) = self
                .anchors
                .named
                .iter()
                .rev()
                .filter(|&&(m, _)| m == name)
                .find_map(|&(_, n)| self.anchor_rect(n, placed.owner, placed.node))?;
            Some(match f.what {
                AnchorWhat::At { vertical, at, from_end } => {
                    let (start, len, area) = if vertical {
                        (y - placed.offset.y, h, placed.size.height)
                    } else {
                        (x - placed.offset.x, w, placed.size.width)
                    };
                    let pos = start + at * len;
                    if from_end { area - pos } else { pos }
                }
                AnchorWhat::Size(AnchorSize::Height) => h,
                AnchorWhat::Size(_) => w,
                AnchorWhat::Side(_) => return None,
            })
        })();
        match (value, f.what) {
            (None, AnchorWhat::Size(_)) if f.fallback.is_none() => Some(0.0),
            (v, _) => v,
        }
    }

    /// Box `n`'s border box relative to `owner`'s, as `(x, y, width, height)`: `None` when it isn't inside `owner`,
    /// or is in `positioned` (or is it), and so can't be its anchor.
    fn anchor_rect(&self, n: NodeId, owner: NodeId, positioned: NodeId) -> Option<(f32, f32, f32, f32)> {
        let size = self.layouts[index(n)].size;
        let (mut x, mut y) = (0.0, 0.0);
        let mut at = n;
        while at != owner {
            if at == positioned {
                return None;
            }
            let l = &self.layouts[index(at)];
            x += l.location.x;
            y += l.location.y;
            // An out-of-flow box is placed in its containing block, not its parent.
            at = match self.style_at(at).position {
                sprig_flow::Position::Absolute | sprig_flow::Position::Fixed => self.hoisted_by(at)?,
                _ => self.parent(at)?,
            };
        }
        Some((x, y, size.width, size.height))
    }

    /// The geometry owner of the containing block the out-of-flow box `n` was last placed in.
    fn hoisted_by(&self, n: NodeId) -> Option<NodeId> {
        let owners = self.anchors.owners.lock().unwrap_or_else(|e| e.into_inner());
        match owners.get(index(n)).copied() {
            None | Some(NONE) => None,
            Some(o) => Some(NodeId::from(o as usize)),
        }
    }
}
