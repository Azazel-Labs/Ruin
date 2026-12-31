//! View transitions: [`Document::start_view_transition`] keeps a picture of the page as it's drawn, and the next
//! update, with whatever the host changed in between, shows the way from that to the page as it is now.
//!
//! The page itself is changed at once: it's styled, laid out, hit and read as what it has become. What runs is only
//! how it's drawn: a tree of boxes over it (see [`crate::style::view_transition`]), laid out and animated as any
//! are, by the page's own rules for `::view-transition-group()` and the rest. The pictures of what was are the
//! commands that drew it ([`Snapshot`]), and those of what is are the page's own boxes, drawn there and not in
//! place, so they stay alive: a hovered button in one still lights up.
//!
//! An element travels by three tracks and no layout: its group moves as a transition of `-ruin-move` does
//! ([`Animatable::Place`]), and both its pictures grow through a transform.

use super::*;
use crate::paint::{Fading, Snapshot, ViewPicture, ViewTransition};
use crate::style::transition::{Ops, transform_pair};
use crate::style::values::TransformFn;
use crate::style::view_transition::{ACTIVE, BOTH, NAME, PARTS, PICTURE, ViewName};
use ruin_css::sort::Sort as _;

/// The animation the user agent's sheet gives a group: its way from where its element was.
const TRAVEL: &str = "-ua-view-transition-group-anim";

/// What a view transition shows apart from the page: an element by its name, or by itself.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Key {
    Page,
    Name(Arc<str>),
    Element(NodeId),
}

/// An element with a name, and the classes its boxes in a transition are known by.
struct Named {
    key: Key,
    node: NodeId,
    classes: Arc<[Arc<str>]>,
}

/// Something as it was.
pub(crate) struct Was {
    key: Key,
    classes: Arc<[Arc<str>]>,
    /// Where it was seen, in the window.
    rect: Rect,
    picture: Arc<Snapshot>,
}

/// Something a running transition shows.
pub(crate) struct Group {
    key: Key,
    node: NodeId,
    /// Its new picture's element: `None` for the page's, or when it's gone.
    shows: Option<NodeId>,
    rect: Rect,
    /// Its old picture's boxes and how big it was, and the new one's.
    old: Option<([NodeId; 2], (f32, f32))>,
    new: Option<[NodeId; 2]>,
}

/// A document's view transition.
pub(crate) enum View {
    /// Waiting for the update that has the page as it's to be.
    Starting {
        was: Vec<Was>,
        types: String,
    },
    Running {
        overlay: NodeId,
        groups: Vec<Group>,
    },
}

fn px(v: f32) -> String {
    format!("{v}px")
}

impl Document {
    /// Shows what the host changes in the page next as a view transition: CSS View Transitions' `startViewTransition()`,
    /// without a callback. Call it, change the page (put another screen in it, sort a list, set a class), and update as
    /// ever; the page as it's drawn now fades into the page as the update has it, over a quarter of a second.
    ///
    /// Elements with a `view-transition-name` are shown apart from the page, each going from where the element with
    /// its name was, and how big it was, to where the one with it is now, the same element or not. The page's rules for
    /// `::view-transition-group(name)`, `::view-transition-old(name)` and `::view-transition-new(name)` say how, with
    /// `types` for `:active-view-transition-type()` to tell one kind of change from another (`forwards`, `backwards`).
    ///
    /// The page is what it has become from the next update on: input goes to it as it is now, and nothing waits for
    /// the transition's end. One started while another runs goes on from what's drawn then. Returns `false`, with
    /// nothing started, before the first update: there's nothing to go from.
    pub fn start_view_transition(&mut self, types: &[&str]) -> bool {
        profiling::scope!("ruin view transition starts");
        // A second before an update has the first's old pictures: nothing else has been drawn.
        if let Some(View::Starting { types: old, .. }) = &mut self.view_transition {
            *old = types.join(" ");
            return true;
        }
        let Some(was) = self.views_drawn() else {
            return false;
        };
        self.end_view_transition();
        self.view_transition = Some(View::Starting {
            was,
            types: types.join(" "),
        });
        true
    }

    /// Ends the view transition that's starting or running: the page is drawn as it is from the next update on. Returns
    /// whether there was one.
    pub fn skip_view_transition(&mut self) -> bool {
        self.end_view_transition()
    }

    /// Whether a view transition is starting or running.
    pub fn in_view_transition(&self) -> bool {
        self.view_transition.is_some()
    }

    /// Everything named that's drawn, in the order it's painted, the page first.
    fn views_drawn(&self) -> Option<Vec<Was>> {
        let (frame, index) = self.current.as_ref()?;
        let list = &frame.display_list;
        // What a running transition shows goes on from there, its pictures as they're drawn.
        let mut found = self.views_named();
        if let Some(View::Running { groups, .. }) = &self.view_transition {
            for f in &mut found {
                if let Some(g) = groups.iter().find(|g| g.key == f.key) {
                    f.node = g.node;
                }
            }
        }
        let nodes: Vec<NodeId> = found.iter().map(|f| f.node).collect();
        let view = self.media.view_transition.as_deref();
        let end = self.view_end();
        let picture = |of: Option<NodeId>, at: (f32, f32)| match view {
            Some(v) => Snapshot::during(list, index, &frame.layout, of, &nodes, at, v, end),
            None => Snapshot::of(list, index, &frame.layout, of, &nodes, at),
        };
        let mut out = Vec::new();
        if let Some(key) = self.page_view() {
            let rect = self.page_rect();
            let whole = picture(None, (rect.x, rect.y))?;
            out.push(Was {
                key,
                classes: Arc::from([]),
                rect: Rect::new(0.0, 0.0, rect.w, rect.h),
                picture: Arc::new(whole.over(list.canvas, rect)),
            });
        }
        for Named { key, node, classes } in found {
            let Some(mut rect) = self.view_rect(node) else {
                continue;
            };
            // One on its way is where it's drawn: its picture is of the way it's come.
            let mut way = (0.0, 0.0);
            if view.is_some_and(|v| v.drives(node))
                && let Some(seen) = self.drawn_rect(node)
            {
                let (sx, sy) = self.page_scroll;
                way = (seen.x - sx - rect.x, seen.y - sy - rect.y);
                rect = Rect::new(seen.x - sx, seen.y - sy, seen.w, seen.h);
            }
            let Some(picture) = picture(Some(node), way).map(Arc::new) else {
                continue;
            };
            out.push(Was {
                key,
                classes,
                rect,
                picture,
            });
        }
        Some(out)
    }

    /// When the running transition is over, left alone: infinity for one that isn't.
    fn view_end(&self) -> f64 {
        let Some(View::Running { overlay, .. }) = &self.view_transition else {
            return f64::INFINITY;
        };
        let inside = |n: NodeId| self.tree.get(n).is_some() && self.tree.is_inside(n, *overlay);
        let ends = self
            .media
            .tracks
            .iter()
            .filter(|t| inside(t.node))
            .map(|t| match &t.animation {
                Some(a) if a.held.is_some() => f64::INFINITY,
                Some(a) => t.start + a.length(t.duration),
                None => t.end(),
            });
        ends.fold(self.media.time, f64::max)
    }

    /// What the page is known by in a transition: `None` when its root has `view-transition-name: none`, and stays as
    /// it is under what is shown.
    fn page_view(&self) -> Option<Key> {
        let (frame, _) = self.current.as_ref()?;
        let html = crate::paint::root_element(&self.tree).filter(|&n| self.tag_name(n) == Some("html"));
        match html.and_then(|n| frame.styles.get(n)) {
            Some(s) if *s.view_transition_name() == ViewName::None => None,
            _ => Some(Key::Page),
        }
    }

    /// The elements that are named and drawn, but the root, in the order they're painted. One of two with a name.
    fn views_named(&self) -> Vec<Named> {
        let mut out: Vec<Named> = Vec::new();
        let Some((frame, index)) = &self.current else {
            return out;
        };
        let root = crate::paint::root_element(&self.tree);
        for (i, b) in frame.layout.boxes.iter().enumerate() {
            let Some(names) = frame.styles.get(b.node).and_then(|s| s.view_transition.as_deref()) else {
                continue;
            };
            let key = match &names.name {
                ViewName::None => continue,
                ViewName::Element => Key::Element(b.node),
                ViewName::Named(n) => Key::Name(n.clone()),
            };
            if Some(b.node) == root || !index.draws(i) || out.iter().any(|n| n.key == key) {
                continue;
            }
            out.push(Named {
                key,
                node: b.node,
                classes: names.classes.clone(),
            });
        }
        out
    }

    /// How big the page is, from where the host scrolled it to.
    fn page_rect(&self) -> Rect {
        let (sx, sy) = self.page_scroll;
        let Some((frame, _)) = &self.current else {
            return Rect::default();
        };
        let (w, h) = frame.layout.size;
        Rect::new(sx, sy, w.max(frame.viewport.width), h.max(frame.viewport.height))
    }

    /// Where `node`'s box is seen in the window, but for its own transforms: they're in its picture.
    fn view_rect(&self, node: NodeId) -> Option<Rect> {
        let (frame, _) = self.current.as_ref()?;
        let r = self.drawn_around(node, frame.layout.box_of(node)?.rect)?;
        let (sx, sy) = self.page_scroll;
        Some(Rect::new(r.x - sx, r.y - sy, r.w, r.h))
    }

    /// Ends a transition that's over: everything in it is where it's to be.
    pub(crate) fn finish_view_transition(&mut self) {
        let Some(View::Running { overlay, .. }) = &self.view_transition else {
            return;
        };
        let time = self.media.time;
        let running = |t: &Track| match t.animation {
            Some(_) => t.moving(time),
            None => time < t.end(),
        };
        let inside = |n: NodeId| self.tree.get(n).is_some() && self.tree.is_inside(n, *overlay);
        if !self.media.tracks.iter().any(|t| running(t) && inside(t.node)) {
            self.end_view_transition();
        }
    }

    fn end_view_transition(&mut self) -> bool {
        let Some(view) = self.view_transition.take() else {
            return false;
        };
        if let View::Running { overlay, .. } = view {
            self.media.view_transition = None;
            if self.tree.get(overlay).is_some() {
                let parent = self.tree.node(overlay).parent();
                self.remove(overlay).expect("the transition's own box");
                if let Some(p) = parent.filter(|&p| p != self.tree.root()) {
                    self.set_attr(p, ACTIVE, None);
                }
            }
        }
        true
    }

    /// Puts a starting transition over the page an update has just made, and keeps a running one where the page has
    /// its elements. Returns whether there's anything for another pass to take in.
    pub(crate) fn place_view_transition(&mut self) -> bool {
        match &self.view_transition {
            None => return false,
            Some(View::Running { .. }) => return self.follow_views(),
            Some(View::Starting { .. }) => {}
        }
        let Some(View::Starting { was, types }) = self.view_transition.take() else {
            return false;
        };
        profiling::scope!("ruin view transition");
        // What's named now, with where it is; what was and isn't any more comes first, under it.
        type Now = (Key, Arc<[Arc<str>]>, Option<NodeId>, Rect);
        let page = self.page_view();
        let mut now: Vec<Now> = Vec::new();
        if let Some(key) = page.clone() {
            let r = self.page_rect();
            now.push((key, Arc::from([]), None, Rect::new(0.0, 0.0, r.w, r.h)));
        }
        for Named { key, node, classes } in self.views_named() {
            if let Some(rect) = self.view_rect(node) {
                now.push((key, classes, Some(node), rect));
            }
        }
        let root = crate::paint::root_element(&self.tree).filter(|&n| self.tag_name(n) == Some("html"));
        let parent = root.unwrap_or(self.tree.root());
        let overlay = self.view_box(parent, 0, "", "", String::new());
        let mut groups = Vec::new();
        let (mut pictures, mut pairs) = (crate::hash::FastMap::default(), Vec::new());
        let mut add = |doc: &mut Document, was: Option<&Was>, now: Option<&Now>| {
            let key = was.map(|w| &w.key).or(now.map(|n| &n.0)).expect("one of them").clone();
            let classes = now.map(|n| &n.1).or(was.map(|w| &w.classes)).expect("one of them");
            let classes = classes.join(" ");
            let rect = now.map(|n| n.3).or(was.map(|w| w.rect)).expect("one of them");
            let name = match &key {
                Key::Page => "root".to_owned(),
                Key::Name(n) => n.to_string(),
                Key::Element(n) => format!("(element {})", n.index()),
            };
            let node = doc.view_box(overlay, 1, &name, &classes, group_style(rect));
            let pair = doc.view_box(node, 2, &name, &classes, String::new());
            if was.is_some() && now.is_some() {
                doc.set_attr(pair, BOTH, Some(""));
                pairs.push(pair);
            }
            let old = was.map(|w| {
                let size = (w.rect.w, w.rect.h);
                let (outer, inner) = old_styles(rect, size);
                let old = doc.view_box(pair, 3, &name, &classes, outer);
                let picture = doc.view_box(old, 5, "", "", inner);
                pictures.insert(picture, ViewPicture::Old(w.picture.clone()));
                ([old, picture], size)
            });
            let new = now.map(|n| {
                let new = doc.view_box(pair, 4, &name, &classes, new_style(rect));
                let picture = doc.view_box(new, 5, "", "", String::new());
                let shows = match n.2 {
                    Some(node) => ViewPicture::New(node),
                    None => ViewPicture::Page(doc.page_rect()),
                };
                pictures.insert(picture, shows);
                [new, picture]
            });
            groups.push((
                Group {
                    key,
                    node,
                    shows: now.and_then(|n| n.2),
                    rect,
                    old,
                    new,
                },
                was.map(|w| w.rect).filter(|_| now.is_some()),
            ));
        };
        for w in &was {
            add(self, Some(w), now.iter().find(|n| n.0 == w.key));
        }
        for n in now.iter().filter(|n| !was.iter().any(|w| w.key == n.0)) {
            add(self, None, Some(n));
        }
        if groups.is_empty() {
            self.remove(overlay).expect("the transition's own box");
            return true;
        }
        if root.is_some() {
            self.set_attr(parent, ACTIVE, Some(&types));
        }
        let mut driven: Vec<NodeId> = groups
            .iter()
            .flat_map(|(g, _)| {
                let pictures = [g.old.map(|o| o.0[1]), g.new.map(|n| n[1])];
                std::iter::once(g.node).chain(pictures.into_iter().flatten())
            })
            .collect();
        driven.sort_unstable();
        let mut shown: Vec<NodeId> = groups.iter().filter_map(|(g, _)| g.shows).collect();
        shown.sort_unstable();
        let fading = groups.iter().filter_map(|(g, _)| {
            let ([old, picture], _) = g.old?;
            let new = g.new.map(|n| n[0]);
            Some(Fading { old, picture, new })
        });
        let fading = fading.collect();
        self.media.view_transition = Some(Arc::new(ViewTransition {
            overlay,
            fading,
            driven,
            pairs,
            pictures,
            shown,
            page: page.is_some(),
        }));
        // The rules for them say how long they take to get there, and are read before anything is drawn.
        let viewport = self.current.as_ref().expect("the page as it is").0.viewport;
        self.update_pass(viewport);
        for (g, from) in &groups {
            if let Some(from) = from {
                self.send_view(g, *from);
            }
        }
        let groups = groups.into_iter().map(|(g, _)| g).collect();
        self.view_transition = Some(View::Running { overlay, groups });
        // With nothing to run (`animation: none`), it's over.
        self.finish_view_transition();
        true
    }

    /// One of a transition's boxes: the pseudo-element `part` of [`PARTS`], or a picture.
    fn view_box(&mut self, parent: NodeId, part: usize, name: &str, classes: &str, style: String) -> NodeId {
        let tag = PARTS.get(part).map_or(PICTURE, |p| p.1);
        let all = [(NAME, name), ("class", classes), ("style", &style)];
        let attrs: Vec<(&str, &str)> = all.into_iter().filter(|(_, v)| !v.is_empty()).collect();
        self.make_element(parent, None, tag, &attrs)
            .expect("a place for a view transition's box")
    }

    /// Starts `g` on its way from `from`, as its group's animation has it.
    fn send_view(&mut self, g: &Group, from: Rect) {
        let Some((frame, _)) = &self.current else { return };
        let Some(style) = frame.styles.get(g.node) else { return };
        let travel = style
            .animations
            .as_ref()
            .and_then(|a| a.each().find(|(n, _)| &***n == TRAVEL).map(|(_, t)| t));
        let to = g.rect;
        let Some(tm) = travel.filter(|t| t.duration > 0.0 && from != to) else {
            return;
        };
        let start = self.media.time + f64::from(tm.delay);
        let track = |node, property, from, to| Track {
            node,
            property,
            from,
            to,
            start,
            duration: tm.duration,
            easing: tm.easing.clone(),
            pivot: [0.0; 4],
            perspective: [0.0; 3],
            radii_mask: 15,
            scale: 1.0,
            animation: None,
        };
        let way = [from.x - to.x, from.y - to.y, from.w - to.w, from.h - to.h];
        let mut tracks = vec![track(
            g.node,
            Animatable::Place,
            AnimatedValue::Place(way),
            AnimatedValue::Place([0.0; 4]),
        )];
        let ctx = style.length_ctx(frame.styles.root, (frame.viewport.width, frame.viewport.height));
        // Both pictures are as wide as the group at every moment: the old from its own size, the new to its.
        let mut grow = |node: NodeId, a: f32, b: f32| {
            if a.is_finite() && b.is_finite() && a != b {
                let ops = |s: f32| Ops::of(&[TransformFn::Scale(s, s)], (1.0, 1.0), &ctx);
                let (a, b) = transform_pair(&ops(a), &ops(b));
                let (a, b) = (AnimatedValue::Transform(a), AnimatedValue::Transform(b));
                tracks.push(track(node, Animatable::Transform, a, b));
            }
        };
        if let Some(([_, picture], (w, _))) = g.old {
            grow(picture, 1.0, to.w / w);
        }
        if let Some([_, picture]) = g.new {
            grow(picture, from.w / to.w, 1.0);
        }
        for t in &tracks {
            self.media
                .tracks
                .retain(|o| (o.node, o.property) != (t.node, t.property));
            self.repainted.push(t.node);
        }
        self.media.tracks.append(&mut tracks);
        self.media.tracks.order_by_key(|t| (t.node, t.property));
    }

    /// Puts what a running transition shows where the page has it now.
    fn follow_views(&mut self) -> bool {
        let Some(View::Running { overlay, mut groups }) = self.view_transition.take() else {
            return false;
        };
        let page = self.page_rect();
        let mut moved = false;
        for g in &mut groups {
            let rect = match (&g.key, g.shows) {
                (Key::Page, _) if g.new.is_some() => Rect::new(0.0, 0.0, page.w, page.h),
                (_, Some(node)) => match self.view_rect(node) {
                    Some(r) => r,
                    None => continue,
                },
                _ => continue,
            };
            if rect == g.rect {
                continue;
            }
            moved = true;
            g.rect = rect;
            self.set_attr(g.node, "style", Some(&group_style(rect)));
            if let Some(([old, picture], size)) = g.old {
                let (outer, inner) = old_styles(rect, size);
                self.set_attr(old, "style", Some(&outer));
                self.set_attr(picture, "style", Some(&inner));
            }
            if let Some([new, _]) = g.new {
                self.set_attr(new, "style", Some(&new_style(rect)));
            }
        }
        self.view_transition = Some(View::Running { overlay, groups });
        // The page scrolled by the host is shown from there.
        if let Some(view) = &mut self.media.view_transition
            && view
                .pictures
                .values()
                .any(|p| matches!(p, ViewPicture::Page(r) if *r != page))
        {
            for p in Arc::make_mut(view).pictures.values_mut() {
                if let ViewPicture::Page(r) = p {
                    *r = page;
                }
            }
            self.repainted.push(overlay);
            moved = true;
        }
        moved
    }
}

fn group_style(r: Rect) -> String {
    let [x, y, w, h] = [r.x, r.y, r.w, r.h].map(px);
    format!("left: {x}; top: {y}; width: {w}; height: {h}")
}

/// The styles of an old picture's two boxes, of something `size` big, in a group at `to`: as wide as the group and as
/// high as that makes it, and its own size, grown to that.
fn old_styles(to: Rect, size: (f32, f32)) -> (String, String) {
    let grown = if size.0 > 0.0 { to.w / size.0 } else { 1.0 };
    (
        format!("height: {}", px(size.1 * grown)),
        format!(
            "width: {}; height: {}; transform: scale({grown})",
            px(size.0),
            px(size.1)
        ),
    )
}

fn new_style(r: Rect) -> String {
    format!("height: {}", px(r.h))
}
