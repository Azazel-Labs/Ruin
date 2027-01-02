//! CSS Scroll Snap: where a scroll container with `scroll-snap-type` comes to rest; and the glides that take a
//! scroll container there, or anywhere a scroll sends one with `scroll-behavior: smooth`.
//!
//! A scroll that jumps (a key, a scrollbar's page, [`Document::scroll_to`] and [`Document::scroll_by`]) lands on
//! its snap position at once, or glides there with `scroll-behavior: smooth`. One that moves a little at a time (a
//! wheel, a touchpad, a gamepad's stick) snaps once it has been still for [`SETTLE`]; a touch that lets go glides
//! there from the speed it had, and one that lands on the way holds it; a dragged thumb snaps when it's dropped.
//! Each axis snaps on its own.

pub(crate) mod pick;

use crate::document::Document;
use crate::dom::{NodeId, Tree};
use crate::layout::LayoutResult;
use crate::style::cascade::Styles;
use crate::style::computed::{ComputedStyle, SnapAlign};
use pick::{Intent, Position};

pub(crate) use pick::Intent as SnapIntent;

/// Seconds a scroll container a wheel, a touchpad or a stick scrolled waits still before it snaps.
const SETTLE: f32 = 0.1;
/// How quickly a glide comes to where it's going, per second: a critically damped spring's rate. One from rest is
/// quick, and one a touch threw eases in as it slows.
const GLIDE_RATE: f32 = 12.0;
const THROW_RATE: f32 = 6.0;
/// Seconds of its speed a touch let go carries on for, to pick the snap position it goes to.
pub(crate) const SNAP_THROW: f32 = 0.25;
/// How fast a touch must be let go, in pixels a second, to go on to the next snap position the way it goes; a
/// slower one goes to the nearest.
pub(crate) const SNAP_FLICK: f32 = 300.0;
/// A glide this near where it's going, in pixels, and this slow, in pixels a second, is there.
const THERE: f32 = 0.5;
const SLOW: f32 = 60.0;
/// Of the snapport, how near a snap position a scroll must end for `proximity` to snap it.
const PROXIMITY: f32 = 0.3;

/// The scroll containers on their way to a snap position.
#[derive(Debug, Default)]
pub(crate) struct Snapping {
    settling: Vec<Settle>,
    glides: Vec<Glide>,
}

impl Snapping {
    pub(crate) fn moving(&self) -> bool {
        !self.settling.is_empty() || !self.glides.is_empty()
    }

    /// Where each glide goes.
    pub(crate) fn headings(&self) -> Vec<(NodeId, [f32; 2])> {
        self.glides.iter().map(|g| (g.node, g.to)).collect()
    }

    /// Has `node`'s glide, while it has one, end `by` further down: what it glides over moved so.
    pub(crate) fn shift(&mut self, node: NodeId, by: f32) {
        if let Some(g) = self.glides.iter_mut().find(|g| g.node == node) {
            g.to[1] += by;
        }
    }

    /// `node`'s glide, while it has one.
    pub(crate) fn glide(&self, node: NodeId) -> Option<Glide> {
        self.glides.iter().find(|g| g.node == node).copied()
    }
}

/// A scroll container scrolled bit by bit from `from`, which snaps once it's been still for [`SETTLE`].
#[derive(Clone, Copy, Debug)]
struct Settle {
    node: NodeId,
    from: (f32, f32),
    still: f32,
}

/// A scroll container gliding to `to`: along each axis a critically damped spring from the speed `v` (pixels a
/// second), at its `rate`, so it starts as fast as it was going and never passes where it stops.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Glide {
    node: NodeId,
    pub to: [f32; 2],
    v: [f32; 2],
    rate: [f32; 2],
}

/// What a scroll container snaps to along each axis, from its layout.
struct Snaps {
    mandatory: bool,
    /// Along x and y: the positions, or `None` where it doesn't snap that way.
    axes: [Option<Vec<Position>>; 2],
    /// The snap areas those are of.
    areas: [Vec<NodeId>; 2],
    /// How near a position `proximity` snaps, along each axis.
    reach: [f32; 2],
}

impl Snaps {
    /// Where scroll container `node`'s snap areas let it snap, in a layout that has it scroll as far as `range`.
    fn of(
        tree: &Tree,
        styles: &Styles,
        layout: &LayoutResult,
        viewport: (f32, f32),
        node: NodeId,
        range: (f32, f32),
    ) -> Option<Snaps> {
        let style = styles.get(node)?;
        let snap = style.snap();
        let port = layout.box_of(node)?.padding_box();
        let ctx = |s: &ComputedStyle| s.length_ctx(styles.root, viewport);
        let c = ctx(style);
        // The snapport: the padding box less `scroll-padding`, in the content's coordinates at offset 0.
        let pad = |i: usize, of: f32| snap.padding[i].map_or(0.0, |l| l.resolve(of, &c));
        let ports = [
            [pad(3, port.w), port.w - pad(1, port.w)],
            [pad(0, port.h), port.h - pad(2, port.h)],
        ];
        let ranges = [range.0, range.1];
        let mut axes: [Option<Vec<Position>>; 2] = [0, 1].map(|a| snap.axis.has(a).then(Vec::new));
        let mut areas = [Vec::new(), Vec::new()];
        // Its snap areas: the boxes it scrolls with no scroll container between, and their own boxes.
        let mut stack: Vec<NodeId> = tree.children(node).collect();
        while let Some(n) = stack.pop() {
            let Some(s) = styles.get(n) else { continue };
            let inner = crate::paint::scrolls(s);
            if !inner {
                stack.extend(tree.children(n));
            }
            let area = s.snap();
            if area.align == [SnapAlign::None; 2] {
                continue;
            }
            let Some(b) = layout.box_of(n) else { continue };
            let m = ctx(s);
            let margin = |i: usize| area.margin[i].resolve(0.0, &m);
            let spans = [
                [b.rect.x - port.x - margin(3), b.rect.right() - port.x + margin(1)],
                [b.rect.y - port.y - margin(0), b.rect.bottom() - port.y + margin(2)],
            ];
            for (a, positions) in axes.iter_mut().enumerate() {
                let Some(positions) = positions else { continue };
                let align = match area.align[a] {
                    SnapAlign::None => continue,
                    SnapAlign::Start => 0,
                    SnapAlign::End => 1,
                    SnapAlign::Center => 2,
                };
                positions.push(Position {
                    offset: pick::align(align, spans[a], ports[a], ranges[a]),
                    always: area.always,
                });
                areas[a].push(n);
            }
        }
        Some(Snaps {
            mandatory: snap.mandatory,
            axes,
            areas,
            reach: ports.map(|[a, b]| PROXIMITY * (b - a).max(0.0)),
        })
    }

    /// Where a scroll from `from` that ends at `end` snaps to, along each axis it does.
    fn end(&self, from: (f32, f32), end: (f32, f32), intent: Intent) -> [Option<f32>; 2] {
        let (from, end) = ([from.0, from.1], [end.0, end.1]);
        [0, 1].map(|a| {
            let positions = self.axes[a].as_ref()?;
            pick::pick(positions, from[a], end[a], intent, !self.mandatory, self.reach[a])
        })
    }
}

/// The snap areas scroll container `node`, scrolled or on its way to `at`, is snapped to or would be, across and down:
/// the first of those that snap in the same place.
pub(crate) fn targets(
    tree: &Tree,
    styles: &Styles,
    layout: &LayoutResult,
    viewport: (f32, f32),
    node: NodeId,
    range: (f32, f32),
    at: (f32, f32),
) -> [Option<NodeId>; 2] {
    let Some(snaps) = Snaps::of(tree, styles, layout, viewport, node, range) else {
        return [None; 2];
    };
    let to = snaps.end(at, at, Intent::Nearest);
    [0, 1].map(|a| {
        // They're found last to first, what's in an area after it.
        let i = snaps.axes[a].as_ref()?.iter().rposition(|p| Some(p.offset) == to[a])?;
        Some(snaps.areas[a][i])
    })
}

impl Document {
    /// Whether scroll container `node` snaps (`scroll-snap-type` isn't `none`).
    pub(crate) fn snaps(&self, node: NodeId) -> bool {
        self.current
            .as_ref()
            .and_then(|(f, _)| f.styles.get(node))
            .is_some_and(|s| s.snap().axis != crate::style::computed::SnapAxis::None)
    }

    /// How much of the window's top and bottom the page's own `scroll-padding` (its `html`'s) says is covered, as fixed
    /// bars do.
    #[cfg(any(feature = "window", feature = "window-software"))]
    pub(crate) fn page_scroll_padding(&self) -> (f32, f32) {
        let html = self
            .tree
            .children(self.tree.root())
            .find(|&n| self.tag_name(n) == Some("html"));
        let Some((frame, _)) = self.current.as_ref() else {
            return (0.0, 0.0);
        };
        let Some(style) = html.and_then(|n| frame.styles.get(n)) else {
            return (0.0, 0.0);
        };
        let viewport = (frame.viewport.width, frame.viewport.height);
        let c = style.length_ctx(frame.styles.root, viewport);
        let pad = |i: usize| style.snap().padding[i].map_or(0.0, |l| l.resolve(viewport.1, &c));
        (pad(0), pad(2))
    }

    /// Where scroll container `node`'s snap areas let it snap, in the live frame's layout.
    fn snap_positions(&mut self, node: NodeId) -> Option<Snaps> {
        let range = self.kept_scroll_range(node)?;
        let (frame, _) = self.current.as_ref()?;
        let viewport = (frame.viewport.width, frame.viewport.height);
        Snaps::of(&self.tree, &frame.styles, &frame.layout, viewport, node, range)
    }

    /// Where scroll container `node` snaps to after a scroll from `from` that ends at `end`, each axis on its
    /// own: `end` along an axis it doesn't snap in. `None` when it doesn't snap.
    pub(crate) fn snap_end(
        &mut self,
        node: NodeId,
        from: (f32, f32),
        end: (f32, f32),
        intent: Intent,
    ) -> Option<(f32, f32)> {
        if !self.snaps(node) {
            return None;
        }
        let snaps = self.snap_positions(node)?;
        let [x, y] = snaps.end(from, end, intent);
        Some((x.unwrap_or(end.0), y.unwrap_or(end.1)))
    }

    /// Scrolls scroll container `node` toward `end`, landing where it snaps if it does: at once, or gliding there
    /// with `scroll-behavior: smooth`. Returns whether it moved, or will.
    pub(crate) fn scroll_snapped(&mut self, node: NodeId, end: (f32, f32), intent: Intent) -> bool {
        let Some((w, h)) = self.kept_scroll_range(node) else {
            return false;
        };
        let from = self.scroll_aim(node);
        let end = (end.0.clamp(0.0, w), end.1.clamp(0.0, h));
        let to = self.snap_end(node, from, end, intent).unwrap_or(end);
        self.send_scroll(node, to)
    }

    /// Scrolls scroll container `node` on to `end`, as from `from` rather than from where it is.
    pub(super) fn scroll_onward_from(&mut self, node: NodeId, from: (f32, f32), end: (f32, f32)) {
        let Some((w, h)) = self.kept_scroll_range(node) else {
            return;
        };
        let end = (end.0.clamp(0.0, w), end.1.clamp(0.0, h));
        let to = self.snap_end(node, from, end, Intent::Onward).unwrap_or(end);
        if to != self.scroll_aim(node) {
            self.send_scroll(node, to);
        }
    }

    /// Scrolls scroll container `node` to `to`, a place in its range: at once, or gliding there with `scroll-behavior:
    /// smooth`. Returns whether it moved, or will.
    pub(super) fn send_scroll(&mut self, node: NodeId, to: (f32, f32)) -> bool {
        if self.scrolls_smoothly(node) {
            // One already on its way there or elsewhere goes on from the speed it has.
            let v = self.input.snapping.glide(node).map_or([0.0; 2], |g| g.v);
            self.glide(node, to, v, GLIDE_RATE);
            return to != self.media.scroll_offset(node);
        }
        self.stop_snapping(node);
        self.scroll_set(node, to)
    }

    /// Whether scroll container `node` glides where it's sent (`scroll-behavior: smooth`).
    fn scrolls_smoothly(&self, node: NodeId) -> bool {
        self.current
            .as_ref()
            .and_then(|(f, _)| f.styles.get(node))
            .is_some_and(|s| s.snap().smooth)
    }

    /// How far scroll container `node` will be scrolled once it's where it was sent: its offset, but for one with
    /// `scroll-behavior: smooth` that's still gliding.
    pub(crate) fn scroll_aim(&self, node: NodeId) -> (f32, f32) {
        match self.input.snapping.glide(node) {
            Some(g) if self.scrolls_smoothly(node) => (g.to[0], g.to[1]),
            _ => self.media.scroll_offset(node),
        }
    }

    /// Where scroll container `node` is gliding to, while it is.
    pub(crate) fn gliding_to(&self, node: NodeId) -> Option<(f32, f32)> {
        self.input.snapping.glide(node).map(|g| (g.to[0], g.to[1]))
    }

    /// Glides scroll container `node` to `to`, from the speed `v`, at `rate` or as much faster as a throw at
    /// that speed needs to stop there without passing it.
    fn glide(&mut self, node: NodeId, to: (f32, f32), v: [f32; 2], rate: f32) {
        self.stop_snapping(node);
        let at = self.media.scroll_offset(node);
        if to == at {
            return;
        }
        let (at, to) = ([at.0, at.1], [to.0, to.1]);
        let mut g = Glide {
            node,
            to,
            v,
            rate: [rate; 2],
        };
        for a in 0..2 {
            let left = to[a] - at[a];
            if left == 0.0 {
                g.v[a] = 0.0;
            } else {
                g.rate[a] = rate.max(v[a] / left);
            }
        }
        self.input.snapping.glides.push(g);
        self.carousels.stale = true;
    }

    /// Glides scroll container `node`, if it snaps, to the snap position nearest where it is: a touch that held it
    /// was let go.
    pub(crate) fn come_to_rest(&mut self, node: NodeId) {
        let at = self.media.scroll_offset(node);
        self.glide_to_snap(node, at, at, Intent::Nearest, (0.0, 0.0));
    }

    /// Stops the innermost scroll container from `node` out that's gliding, where it is; returns it, and how
    /// fast it was going.
    pub(crate) fn catch_glide(&mut self, node: Option<NodeId>) -> Option<(NodeId, (f32, f32))> {
        let mut at = node;
        while let Some(n) = at {
            if let Some(g) = self.input.snapping.glide(n) {
                self.stop_snapping(n);
                return Some((n, (g.v[0], g.v[1])));
            }
            at = self.tree.node(n).parent();
        }
        None
    }

    /// Notes that a wheel, a touchpad or a stick scrolled `node` from `from`: it snaps once it's still.
    pub(crate) fn settle_later(&mut self, node: NodeId, from: (f32, f32)) {
        self.input.snapping.glides.retain(|g| g.node != node);
        if !self.snaps(node) {
            return;
        }
        let s = &mut self.input.snapping;
        match s.settling.iter_mut().find(|t| t.node == node) {
            Some(t) => t.still = 0.0,
            None => s.settling.push(Settle { node, from, still: 0.0 }),
        }
    }

    /// Glides scroll container `node` from where it is, and the speed `v` a touch threw it at (or from rest), to
    /// where a scroll that started at `from` and would end at `end` snaps. Returns whether it snaps (and so
    /// glides, or is there).
    pub(crate) fn glide_to_snap(
        &mut self,
        node: NodeId,
        from: (f32, f32),
        end: (f32, f32),
        intent: Intent,
        v: (f32, f32),
    ) -> bool {
        let Some((w, h)) = self.kept_scroll_range(node) else {
            return false;
        };
        let end = (end.0.clamp(0.0, w), end.1.clamp(0.0, h));
        let Some(to) = self.snap_end(node, from, end, intent) else {
            return false;
        };
        let rate = if v == (0.0, 0.0) { GLIDE_RATE } else { THROW_RATE };
        self.glide(node, to, [v.0, v.1], rate);
        true
    }

    /// Stops `node` settling or gliding to a snap position: something else scrolls it now.
    pub(crate) fn stop_snapping(&mut self, node: NodeId) {
        let s = &mut self.input.snapping;
        s.settling.retain(|t| t.node != node);
        let gliding = s.glides.len();
        s.glides.retain(|g| g.node != node);
        // It's headed nowhere now but where it is, which its scroll buttons and markers show.
        self.carousels.stale |= s.glides.len() != gliding;
    }

    /// Moves the scroll containers on their way to a snap position on by `dt` seconds: those still for long
    /// enough start gliding, and the glides go on.
    pub(crate) fn advance_snaps(&mut self, dt: f32) {
        let mut k = 0;
        while k < self.input.snapping.settling.len() {
            let t = &mut self.input.snapping.settling[k];
            t.still += dt;
            if t.still < SETTLE {
                k += 1;
                continue;
            }
            let Settle { node, from, .. } = self.input.snapping.settling.remove(k);
            let end = self.media.scroll_offset(node);
            self.glide_to_snap(node, from, end, Intent::Onward, (0.0, 0.0));
        }
        let mut k = 0;
        while k < self.input.snapping.glides.len() {
            let mut g = self.input.snapping.glides[k];
            // Content that shrank or went away stops it sooner.
            let Some((w, h)) = self.kept_scroll_range(g.node) else {
                self.input.snapping.glides.remove(k);
                continue;
            };
            // How far that is, the next layout says: it sets off then.
            if self.anchoring.beyond.contains(&g.node) {
                k += 1;
                continue;
            }
            g.to = [g.to[0].clamp(0.0, w), g.to[1].clamp(0.0, h)];
            let (x, y) = self.media.scroll_offset(g.node);
            let mut next = [x, y];
            for a in 0..2 {
                let (off, rate) = (next[a] - g.to[a], g.rate[a]);
                let push = g.v[a] + rate * off;
                let gone = (-rate * dt).exp();
                next[a] = g.to[a] + (off + push * dt) * gone;
                g.v[a] = (push - rate * (off + push * dt)) * gone;
            }
            let there = (0..2).all(|a| (next[a] - g.to[a]).abs() < THERE && g.v[a].abs() < SLOW);
            let at = if there { g.to } else { next };
            self.scroll_set(g.node, (at[0], at[1]));
            if there {
                self.input.snapping.glides.remove(k);
            } else {
                self.input.snapping.glides[k] = g;
                k += 1;
            }
        }
    }
}
