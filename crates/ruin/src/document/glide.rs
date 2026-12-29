//! Transitions of `-ruin-layout`: a box whose element has one, that a change moved or resized, is drawn from where it was
//! to where it's laid out now. A restyle, an element added, taken out or moved, a text that changed: whatever the
//! change was, the layout is made once, at its end, and nothing is laid out again on the way. Each is a [`Track`] of
//! [`Animatable::Place`], how far the box is from its place, which paint samples as it samples the host's translates.
//!
//! What starts one is where the box is *seen*: in what holds it, scrolled as that is and on the way itself. So a
//! box turned back on its way goes from where it is, one moved into another list goes across to it, and one that only
//! goes along with what holds it has no transition of its own.
//!
//! A frame the clock or a new viewport lays out (a `width` transition beside it, a window being resized) starts none:
//! those move boxes a little each frame, and are to be followed as they are.

use super::*;
use ruin_css::sort::Sort as _;

/// How far, in pixels, boxes may be apart and be where they were.
const STILL: f32 = 0.01;

/// The elements with a transition of `-ruin-layout`, in order.
#[derive(Default)]
pub(crate) struct Gliders {
    nodes: Vec<NodeId>,
}

fn glides(tree: &Tree, styles: &Styles, node: NodeId) -> bool {
    tree.get(node).is_some() && styles.get(node).is_some_and(glide)
}

/// Whether an element with `style` glides.
fn glide(style: &ComputedStyle) -> bool {
    let transitions = style.transitions.as_ref();
    transitions.is_some_and(|t| t.covers(Animatable::Place))
}

impl Gliders {
    /// Takes in the elements restyled, `changed`.
    pub(crate) fn sync(&mut self, tree: &Tree, styles: &Styles, changed: impl Iterator<Item = NodeId>) {
        if !self.nodes.is_empty() {
            self.nodes.retain(|&n| glides(tree, styles, n));
        }
        if styles.none_of_many(&changed, glide) {
            return;
        }
        for n in changed.filter(|&n| glides(tree, styles, n)) {
            if let Err(at) = self.nodes.binary_search(&n) {
                self.nodes.insert(at, n);
            }
        }
    }

    /// Finds them all, for a frame made from scratch.
    pub(crate) fn find(&mut self, tree: &Tree, styles: &Styles, layout: &LayoutResult) {
        let nodes = layout.boxes.iter().map(|b| b.node);
        self.nodes = nodes.filter(|&n| glides(tree, styles, n)).collect();
        self.nodes.sort_unstable();
    }

    /// Where they are in `layout`.
    pub(crate) fn places(&self, layout: &LayoutResult, media: &Media) -> Places {
        if self.nodes.is_empty() {
            return Places::default();
        }
        // The box each box is drawn in: its containing block, or its stacking context. The tree won't tell: it's as
        // the change left it already.
        let mut holders = vec![u32::MAX; layout.boxes.len()];
        for (i, b) in layout.boxes.iter().enumerate() {
            for item in layout.children(b) {
                if let Item::Box(j) = *item {
                    holders[j] = i as u32;
                }
            }
        }
        let place = |&node: &NodeId| {
            let i = layout.box_index(node)?;
            let mut rect = layout.boxes[i].rect;
            let (mut held, mut depth) = (Vec::new(), 0);
            let mut at = holders[i];
            while at != u32::MAX {
                let holder = layout.boxes[at as usize].node;
                let (x, y) = media.scroll_offset(holder);
                rect.x -= x;
                rect.y -= y;
                if self.nodes.binary_search(&holder).is_ok() || media.track(holder, Animatable::Place).is_some() {
                    held.push(holder);
                }
                depth += 1;
                at = holders[at as usize];
            }
            Some(Place {
                node,
                rect,
                held,
                depth,
            })
        };
        Places(self.nodes.iter().filter_map(place).collect())
    }

    /// Starts, turns and stops the transitions of boxes a change moved from `before` to where they are in `layout`, and
    /// adds those boxes to `repaint`.
    pub(crate) fn start(
        &self,
        before: Option<Places>,
        media: &mut Media,
        styles: &Styles,
        layout: &LayoutResult,
        repaint: &mut Vec<NodeId>,
    ) {
        let Some(before) = before.filter(|b| !b.0.is_empty()) else {
            return;
        };
        let after = self.places(layout, media);
        profiling::scope!("ruin layout transitions");
        let time = media.time;
        let zero = [0.0; 4];
        // From the outside in: a box goes along with those that hold it.
        let mut order: Vec<&Place> = after.0.iter().collect();
        order.order_by_key(|p| p.depth);
        let mut now: FastMap<NodeId, [f32; 4]> = FastMap::default();
        let mut started: Vec<Track> = Vec::new();
        let mut gone: Vec<NodeId> = Vec::new();
        for p in order {
            let running = media.track(p.node, Animatable::Place).map(|k| &media.tracks[k]);
            let at = media.place(p.node).unwrap_or(zero);
            // One that wasn't there comes in where it is.
            let Some(was) = before.of(p.node) else {
                if running.is_some() {
                    gone.push(p.node);
                }
                continue;
            };
            let mut from = [
                was.rect.x + at[0] - p.rect.x,
                was.rect.y + at[1] - p.rect.y,
                was.rect.w + at[2] - p.rect.w,
                was.rect.h + at[3] - p.rect.h,
            ];
            for h in &was.held {
                let [x, y, ..] = media.place(*h).unwrap_or(zero);
                (from[0], from[1]) = (from[0] + x, from[1] + y);
            }
            for h in &p.held {
                let [x, y, ..] = now.get(h).copied().unwrap_or(zero);
                (from[0], from[1]) = (from[0] - x, from[1] - y);
            }
            let near = |a: [f32; 4], b: [f32; 4]| a.iter().zip(b).all(|(a, b)| (a - b).abs() <= STILL);
            // As far from its place as it was: on the way it was on, or still.
            if near(from, at) {
                now.insert(p.node, at);
                continue;
            }
            let timing = styles
                .get(p.node)
                .and_then(|s| s.transitions.as_ref())
                .and_then(|t| t.of(Animatable::Place))
                .filter(|_| !near(from, zero));
            let Some(tm) = timing else {
                if running.is_some() {
                    gone.push(p.node);
                }
                continue;
            };
            // Going back to where it set out from takes as long as it took to get here, as for any transition.
            let back = [
                p.rect.x - was.rect.x,
                p.rect.y - was.rect.y,
                p.rect.w - was.rect.w,
                p.rect.h - was.rect.h,
            ];
            let factor = match running {
                Some(t) if time >= t.start && matches!(t.from, AnimatedValue::Place(f) if near(f, back)) => {
                    t.progress(time).clamp(0.0, 1.0)
                }
                _ => 1.0,
            };
            let delay = if tm.delay < 0.0 { tm.delay * factor } else { tm.delay };
            now.insert(p.node, from);
            started.push(Track {
                node: p.node,
                property: Animatable::Place,
                from: AnimatedValue::Place(from),
                to: AnimatedValue::Place(zero),
                start: time + f64::from(delay),
                duration: tm.duration * factor,
                easing: tm.easing,
                pivot: [0.0; 4],
                perspective: [0.0; 3],
                radii_mask: 15,
                scale: 1.0,
                animation: None,
            });
        }
        if started.is_empty() && gone.is_empty() {
            return;
        }
        repaint.extend(started.iter().map(|t| t.node));
        repaint.extend_from_slice(&gone);
        gone.extend(started.iter().map(|t| t.node));
        gone.sort_unstable();
        media
            .tracks
            .retain(|t| t.property != Animatable::Place || gone.binary_search(&t.node).is_err());
        media.tracks.append(&mut started);
        media.tracks.order_by_key(|t| (t.node, t.property));
    }
}

/// Where a box is laid out.
struct Place {
    node: NodeId,
    /// Its border box, scrolled as what holds it is.
    rect: Rect,
    /// Those of the boxes holding it that may be on their way too, the innermost first.
    held: Vec<NodeId>,
    depth: u32,
}

/// Where the boxes of [`Gliders`] are in a layout, in order.
#[derive(Default)]
pub(crate) struct Places(Vec<Place>);

impl Places {
    fn of(&self, node: NodeId) -> Option<&Place> {
        let at = self.0.binary_search_by_key(&node, |p| p.node).ok()?;
        Some(&self.0[at])
    }
}
