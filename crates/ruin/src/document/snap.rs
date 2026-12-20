//! CSS Scroll Snap: where a scroll container with `scroll-snap-type` comes to rest.
//!
//! A scroll that jumps (a key, a scrollbar's page, [`Document::scroll_to`] and [`Document::scroll_by`]) lands on
//! its snap position at once. One that moves a little at a time (a wheel, a touchpad, a gamepad's stick) snaps
//! once it has been still for [`SETTLE`]; a touch that lets go glides there, as a fling would; a dragged thumb
//! snaps when it's dropped. Each axis snaps on its own.

mod pick;

use crate::document::Document;
use crate::dom::NodeId;
use crate::style::computed::{ComputedStyle, SnapAlign};
use pick::{Intent, Position};

pub(crate) use pick::Intent as SnapIntent;

/// Seconds a scroll container a wheel, a touchpad or a stick scrolled waits still before it snaps.
const SETTLE: f32 = 0.1;
/// Seconds a glide to a snap position takes to come most of the way (as a fling slows, in a fraction of it).
pub(crate) const GLIDE_TAU: f32 = 0.1;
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
}

/// A scroll container scrolled bit by bit from `from`, which snaps once it's been still for [`SETTLE`].
#[derive(Clone, Copy, Debug)]
struct Settle {
    node: NodeId,
    from: (f32, f32),
    still: f32,
}

/// A scroll container gliding to `to`, most of the way in `tau` seconds.
#[derive(Clone, Copy, Debug)]
struct Glide {
    node: NodeId,
    to: (f32, f32),
    tau: f32,
}

/// What a scroll container snaps to along each axis, from its layout.
struct Snaps {
    mandatory: bool,
    /// Along x and y: the positions, or `None` where it doesn't snap that way.
    axes: [Option<Vec<Position>>; 2],
    /// How near a position `proximity` snaps, along each axis.
    reach: [f32; 2],
}

impl Document {
    /// Whether scroll container `node` snaps (`scroll-snap-type` isn't `none`).
    pub(crate) fn snaps(&self, node: NodeId) -> bool {
        self.current
            .as_ref()
            .and_then(|(f, _)| f.styles.get(node))
            .is_some_and(|s| s.snap().axis != crate::style::computed::SnapAxis::None)
    }

    /// Where scroll container `node`'s snap areas let it snap, in the live frame's layout.
    fn snap_positions(&mut self, node: NodeId) -> Option<Snaps> {
        let (w, h) = self.kept_scroll_range(node)?;
        let (frame, _) = self.current.as_ref()?;
        let style = frame.styles.get(node)?;
        let snap = style.snap();
        let port = frame.layout.box_of(node)?.padding_box();
        let viewport = (frame.viewport.width, frame.viewport.height);
        let ctx = |s: &ComputedStyle| s.length_ctx(frame.styles.root, viewport);
        let c = ctx(style);
        // The snapport: the padding box less `scroll-padding`, in the content's coordinates at offset 0.
        let pad = |i: usize, of: f32| snap.padding[i].map_or(0.0, |l| l.resolve(of, &c));
        let ports = [
            [pad(3, port.w), port.w - pad(1, port.w)],
            [pad(0, port.h), port.h - pad(2, port.h)],
        ];
        let ranges = [w, h];
        let mut axes: [Option<Vec<Position>>; 2] = [0, 1].map(|a| snap.axis.has(a).then(Vec::new));
        // Its snap areas: the boxes it scrolls with no scroll container between, and their own boxes.
        let mut stack: Vec<NodeId> = self.tree.children(node).collect();
        while let Some(n) = stack.pop() {
            let Some(s) = frame.styles.get(n) else { continue };
            let inner = crate::paint::scrolls(s);
            if !inner {
                stack.extend(self.tree.children(n));
            }
            let area = s.snap();
            if area.align == [SnapAlign::None; 2] {
                continue;
            }
            let Some(b) = frame.layout.box_of(n) else { continue };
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
            }
        }
        Some(Snaps {
            mandatory: snap.mandatory,
            axes,
            reach: ports.map(|[a, b]| PROXIMITY * (b - a).max(0.0)),
        })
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
        let (from, end) = ([from.0, from.1], [end.0, end.1]);
        let mut to = end;
        for a in 0..2 {
            if let Some(positions) = &snaps.axes[a]
                && let Some(p) = pick::pick(positions, from[a], end[a], intent, !snaps.mandatory, snaps.reach[a])
            {
                to[a] = p;
            }
        }
        Some((to[0], to[1]))
    }

    /// Scrolls scroll container `node`, which snaps, toward `end`, landing where it snaps. Returns whether it
    /// moved.
    pub(crate) fn scroll_snapped(&mut self, node: NodeId, end: (f32, f32), intent: Intent) -> bool {
        self.stop_snapping(node);
        let Some((w, h)) = self.kept_scroll_range(node) else {
            return false;
        };
        let from = self.media.scroll_offset(node);
        let end = (end.0.clamp(0.0, w), end.1.clamp(0.0, h));
        let to = self.snap_end(node, from, end, intent).unwrap_or(end);
        self.scroll_set(node, to)
    }

    /// Notes that a wheel, a touchpad or a stick scrolled `node` from `from`: it snaps once it's still.
    pub(crate) fn settle_later(&mut self, node: NodeId, from: (f32, f32)) {
        if !self.snaps(node) {
            return;
        }
        let s = &mut self.input.snapping;
        s.glides.retain(|g| g.node != node);
        match s.settling.iter_mut().find(|t| t.node == node) {
            Some(t) => t.still = 0.0,
            None => s.settling.push(Settle { node, from, still: 0.0 }),
        }
    }

    /// Glides scroll container `node` from where it is to where a scroll that started at `from` and would end at
    /// `end` snaps, most of the way in `tau` seconds. Returns whether it snaps (and so glides, or is there).
    pub(crate) fn glide_to_snap(
        &mut self,
        node: NodeId,
        from: (f32, f32),
        end: (f32, f32),
        intent: Intent,
        tau: f32,
    ) -> bool {
        let Some((w, h)) = self.kept_scroll_range(node) else {
            return false;
        };
        let end = (end.0.clamp(0.0, w), end.1.clamp(0.0, h));
        let Some(to) = self.snap_end(node, from, end, intent) else {
            return false;
        };
        self.stop_snapping(node);
        if to != self.media.scroll_offset(node) {
            self.input.snapping.glides.push(Glide { node, to, tau });
        }
        true
    }

    /// Stops `node` settling or gliding to a snap position: something else scrolls it now.
    pub(crate) fn stop_snapping(&mut self, node: NodeId) {
        let s = &mut self.input.snapping;
        s.settling.retain(|t| t.node != node);
        s.glides.retain(|g| g.node != node);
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
            self.glide_to_snap(node, from, end, Intent::Onward, GLIDE_TAU);
        }
        let mut k = 0;
        while k < self.input.snapping.glides.len() {
            let Glide { node, to, tau } = self.input.snapping.glides[k];
            let (x, y) = self.media.scroll_offset(node);
            let gone = 1.0 - (-dt / tau).exp();
            let next = (x + (to.0 - x) * gone, y + (to.1 - y) * gone);
            let there = (next.0 - to.0).abs() < 0.5 && (next.1 - to.1).abs() < 0.5;
            self.scroll_set(node, if there { to } else { next });
            if there {
                self.input.snapping.glides.remove(k);
            } else {
                k += 1;
            }
        }
    }
}
