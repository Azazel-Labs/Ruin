//! CSS anchor positioning in layout (see docs/anchor.md): the boxes other boxes are placed against by name, and
//! the anchor functions in an absolutely positioned box's insets, sizes and margins, resolved as `ruin::flow` places
//! the box in its containing block.

use std::sync::Mutex;

use crate::flow::{AnchoredArea, AxisStaticEdge, Line};
use crate::style::anchor::{AnchorName, AnchorRef, AnchorScope, AnchorSize, AnchorWhat, PositionArea};
use crate::style::computed::{Aligned, ItemAlign};

use super::anchored::DefaultAnchor;
use super::*;

/// The boxes with anchor names, and where the boxes positioned against them were last placed.
#[derive(Default)]
pub(crate) struct Anchors {
    /// Each name a box has, with the box, in tree order.
    pub(super) named: Vec<(AnchorName, NodeId)>,
    /// The boxes with an `anchor-scope`, and it.
    scopes: Vec<(NodeId, AnchorScope)>,
    /// By DOM index, how the positioned boxes with a `position-area` or `anchor-center` are placed against their
    /// default anchors.
    areas: Vec<Option<Area>>,
    /// Whether a name was given that a box already had since [`Boxes::take_anchor_clash`]: a splice adds boxes
    /// at the end of `named`, out of tree order, which only matters between boxes of the same name.
    clash: bool,
    /// By DOM index, for the boxes whose styles have anchor functions: their containing block's geometry owner,
    /// their box, and the inset-resolution area there, as `ruin::flow` last placed them (see
    /// [`View::placing_oof_box`](crate::flow::LayoutContainingBlock::placing_oof_box)). Written while laying out
    /// through `&self`.
    placed: Mutex<Vec<(usize, Placed)>>,
    /// By box, while any box has an anchor name: the geometry owner of the containing block each out-of-flow box
    /// was last placed in ([`NONE`] for none), to find where an anchor in one is. Its hoisted list isn't kept
    /// until its containing block has placed all of them.
    owners: Mutex<Vec<u32>>,
    /// The positioned boxes with `position-try-fallbacks`.
    pub(super) tries: Vec<Tries>,
    /// The positioned boxes with a default anchor.
    pub(super) defaults: Vec<DefaultAnchor>,
}

/// What a positioned box's style says about where it goes around its default anchor, beyond anchor functions.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Area {
    pub default: AnchorName,
    pub area: Option<PositionArea>,
    /// `justify-self` and `align-self`, where they're `anchor-center` (`Some(true)`) or `normal` (`None`).
    pub justify: Option<bool>,
    pub align: Option<bool>,
}

impl Area {
    /// What `style`, an absolutely positioned box's, says, if anything.
    pub(crate) fn of(style: &crate::style::ComputedStyle) -> Option<Area> {
        let default = style.position_anchor()?;
        let _ = default;
        Area::with(style, style.position_area())
    }

    /// What `style` says with `position-area: area` in place of its own.
    pub(crate) fn with(style: &crate::style::ComputedStyle, area: Option<PositionArea>) -> Option<Area> {
        let center = |a: Option<Aligned<ItemAlign>>| a.map(|a| a.keyword == ItemAlign::AnchorCenter);
        let area = Area {
            default: style.position_anchor()?,
            area,
            justify: center(style.justify_self),
            align: center(style.align_self),
        };
        (area.area.is_some() || area.justify == Some(true) || area.align == Some(true)).then_some(area)
    }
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
        self.scopes.clear();
        self.areas.clear();
        self.tries.clear();
        self.defaults.clear();
        self.clash = false;
        self.placed.get_mut().unwrap_or_else(|e| e.into_inner()).clear();
        self.owners.get_mut().unwrap_or_else(|e| e.into_inner()).clear();
    }
}

impl Boxes {
    /// Whether no element's box has any of what few do: columns or breaks, a shape for text to go around, a role in a ruby or a custom layout, an
    /// anchor's name or scope, or an anchor of its own. Then nothing is written for one that has none.
    pub(crate) fn all_ordinary(&self) -> bool {
        self.frags.is_empty()
            && self.float_shapes.is_empty()
            && self.rubies.is_empty()
            && self.customs.is_empty()
            && self.anchors.named.is_empty()
            && self.anchors.scopes.is_empty()
            && self.anchors.areas.is_empty()
            && self.anchors.defaults.is_empty()
    }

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

    /// Forgets the anchor names box `n` had, and its `anchor-scope`.
    pub(crate) fn forget_anchor(&mut self, n: NodeId) {
        self.anchors.named.retain(|&(_, m)| m != n);
        self.anchors.scopes.retain(|(m, _)| *m != n);
        self.forget_default_anchor(n);
    }

    /// Notes box `n`'s `anchor-scope`.
    pub(crate) fn scope_anchors(&mut self, n: NodeId, scope: &AnchorScope) {
        let scopes = &mut self.anchors.scopes;
        match (scopes.iter().position(|(m, _)| *m == n), scope) {
            (Some(i), AnchorScope::None) => {
                scopes.swap_remove(i);
            }
            (Some(i), scope) => scopes[i].1 = scope.clone(),
            (None, AnchorScope::None) => {}
            (None, scope) => scopes.push((n, scope.clone())),
        }
    }

    /// Whether box `n`'s `anchor-scope` is `scope`.
    pub(crate) fn anchor_scope_is(&self, n: NodeId, scope: &AnchorScope) -> bool {
        match self.anchors.scopes.iter().find(|(m, _)| *m == n) {
            Some((_, s)) => s == scope,
            None => *scope == AnchorScope::None,
        }
    }

    /// Notes how the element at DOM index `dom` is placed around its default anchor, beyond anchor functions.
    pub(crate) fn set_anchor_area(&mut self, dom: usize, area: Option<Area>) {
        let areas = &mut self.anchors.areas;
        if area.is_none() && areas.len() <= dom {
            return;
        }
        if areas.len() <= dom {
            areas.resize(dom + 1, None);
        }
        areas[dom] = area;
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

    /// Notes where `ruin::flow` is placing the out-of-flow box `node`, when its style has anchor functions, and
    /// returns where it goes instead, for a `position-area` or `anchor-center`, in a containing block that's
    /// right-to-left (`rtl`) or not.
    pub(crate) fn placing(
        &self,
        owner: NodeId,
        node: NodeId,
        offset: Point<f32>,
        size: Size<f32>,
        rtl: bool,
    ) -> Option<AnchoredArea> {
        if !self.has_anchors() {
            return None;
        }
        {
            let mut owners = self.anchors.owners.lock().unwrap_or_else(|e| e.into_inner());
            if owners.len() <= index(node) {
                owners.resize(self.nodes.len().max(index(node) + 1), NONE);
            }
            owners[index(node)] = u64::from(owner) as u32;
        }
        let (Kind::Element(e) | Kind::TextBox(e, _)) = self.kind(node) else {
            return None;
        };
        let dom = e.index();
        let (area, flips) = match self.active_try(dom) {
            Some(t) => (t.area, t.flips),
            None => (self.anchors.areas.get(dom).copied().flatten(), tries::Flips::default()),
        };
        let moved = area.and_then(|a| self.around_anchor(a, flips, owner, node, offset, size, rtl));
        if !self.calcs.get(dom).is_some_and(|c| c.anchored) {
            return moved;
        }
        // Anchor functions resolve against the area it goes in.
        let (offset, size) = moved.map_or((offset, size), |m| (m.offset, m.size));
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
        moved
    }

    /// Where the positioned box `node` goes when `a` says it goes around its default anchor, in the area `offset`
    /// and `size` of its containing block in `owner`: `position-area`'s cells, narrowed to center it on the anchor
    /// in an axis it's `anchor-center` in. `None` without such an anchor, where `position-area` does nothing and
    /// `anchor-center` is `center`.
    #[allow(clippy::too_many_arguments)]
    fn around_anchor(
        &self,
        a: Area,
        flips: tries::Flips,
        owner: NodeId,
        node: NodeId,
        offset: Point<f32>,
        size: Size<f32>,
        rtl: bool,
    ) -> Option<AnchoredArea> {
        let (x, y, w, h) = self.find_anchor(a.default, owner, node)?;
        // One axis: the cells' start and end, and the alignment `normal` is there, given the containing block's
        // start and end, the anchor's, the cells (if any) and whether the box is `anchor-center` (`Some(true)`)
        // or `normal` (`None`) there.
        let axis = |start: f32, end: f32, at: f32, len: f32, cells: Option<(u8, u8)>, center: Option<bool>| {
            let a0 = at.clamp(start, end);
            let a1 = (at + len).clamp(a0, end);
            let lines = [start, a0, a1, end];
            let (mut s, mut e, mut normal) = match cells {
                None => (start, end, None),
                Some((first, last)) => {
                    let normal = match (first, last) {
                        (0, 0 | 1) => AxisStaticEdge::End,
                        (1 | 2, 2) if first != 0 => AxisStaticEdge::Start,
                        _ => AxisStaticEdge::Center,
                    };
                    (lines[first as usize], lines[last as usize + 1], Some(normal))
                }
            };
            // `anchor-center`, or `normal` across all three cells: narrowed to be centered on the anchor.
            let all = cells == Some((0, 2));
            let centered = center == Some(true) || (center.is_none() && all);
            let room = centered.then_some(Line { start: s, end: e });
            if centered {
                let c = at + len / 2.0;
                let half = (c - s).min(e - c).max(0.0);
                (s, e) = (c - half, c + half);
                normal = Some(AxisStaticEdge::Center);
            }
            (s, e, normal, cells.is_some() || centered, room)
        };
        let ((cx, cy), (justify, align)) = flips.area(
            (a.area.map(|p| p.x.physical(rtl)), a.area.map(|p| p.y.physical(false))),
            (a.justify, a.align),
        );
        let (left, right, nx, zx, rx) = axis(offset.x, offset.x + size.width, x, w, cx, justify);
        let (top, bottom, ny, zy, ry) = axis(offset.y, offset.y + size.height, y, h, cy, align);
        if !zx && !zy {
            return None;
        }
        Some(AnchoredArea {
            offset: Point { x: left, y: top },
            size: Size {
                width: right - left,
                height: bottom - top,
            },
            zero_auto_insets: Point { x: zx, y: zy },
            normal: Point { x: nx, y: ny },
            room: Point { x: rx, y: ry },
        })
    }

    /// The border box of the box named `name` that positioned box `node` is placed against in the containing block
    /// `owner` holds, relative to `owner`'s border box, as `(x, y, width, height)`: the last in tree order that's
    /// inside `owner`, outside `node` and not scoped away from it by an `anchor-scope`.
    fn find_anchor(&self, name: AnchorName, owner: NodeId, node: NodeId) -> Option<(f32, f32, f32, f32)> {
        self.anchors
            .named
            .iter()
            .rev()
            .filter(|&&(m, n)| m == name && self.in_scope(name, n, node))
            .find_map(|&(_, n)| self.anchor_rect(n, owner, node))
    }

    /// Whether `positioned` may be placed against `anchor` by `name`: inside every box around the anchor (or the
    /// anchor) whose `anchor-scope` keeps the name to it.
    pub(super) fn in_scope(&self, name: AnchorName, anchor: NodeId, positioned: NodeId) -> bool {
        if self.anchors.scopes.is_empty() {
            return true;
        }
        let mut at = Some(anchor);
        while let Some(s) = at {
            if self
                .anchors
                .scopes
                .iter()
                .any(|(m, scope)| *m == s && scope.covers(name))
                && !self.within(positioned, s)
            {
                return false;
            }
            at = self.parent(s);
        }
        true
    }

    /// Whether box `n` is `of` or inside it.
    fn within(&self, mut n: NodeId, of: NodeId) -> bool {
        loop {
            if n == of {
                return true;
            }
            match self.parent(n) {
                Some(p) => n = p,
                None => return false,
            }
        }
    }

    /// What the anchor function `a` in the style of the element at DOM index `dom` comes to, with `default` its
    /// `position-anchor`: `None` when there's no such anchor, for its fallback. An `anchor-size()` with no
    /// anchor and no fallback is 0 rather than the property's initial value (see design.md).
    pub(super) fn anchor_value(&self, dom: usize, default: Option<AnchorName>, a: AnchorRef) -> Option<f32> {
        let mut f = a.get();
        // A fallback moves the function with the inset or size it's in, and may have another default anchor.
        let default = match self.active_try(dom) {
            Some(t) => {
                f.what = t.flips.what(f.what);
                t.default
            }
            None => default,
        };
        let value = (|| {
            let name = f.name.or(default)?;
            let placed = {
                let all = self.anchors.placed.lock().unwrap_or_else(|e| e.into_inner());
                all.iter().find(|(d, _)| *d == dom)?.1
            };
            let (x, y, w, h) = self.find_anchor(name, placed.owner, placed.node)?;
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
    pub(super) fn anchor_rect(&self, n: NodeId, owner: NodeId, positioned: NodeId) -> Option<(f32, f32, f32, f32)> {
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
            at = self.next_out(at)?;
        }
        Some((x, y, size.width, size.height))
    }

    /// The box box `at` is placed in: an out-of-flow box's containing block, or its parent.
    pub(super) fn next_out(&self, at: NodeId) -> Option<NodeId> {
        match self.style_at(at).position {
            p if p.is_out_of_flow() => self.hoisted_by(at),
            _ => self.parent(at),
        }
    }

    /// The geometry owner of the containing block the out-of-flow box `n` was last placed in.
    pub(super) fn hoisted_by(&self, n: NodeId) -> Option<NodeId> {
        let owners = self.anchors.owners.lock().unwrap_or_else(|e| e.into_inner());
        match owners.get(index(n)).copied() {
            None | Some(NONE) => None,
            Some(o) => Some(NodeId::from(o as usize)),
        }
    }
}
