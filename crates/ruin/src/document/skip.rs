//! Leaving out what nobody sees (`content-visibility`). A box with `auto` has its content laid out and drawn only
//! while it's near the view, or something in it has the focus or is selected; the rest of the time it's a box of its
//! `contain-intrinsic-size`. Where each one is comes from the last layout, so an update looks before it lays out,
//! with the scrolling since, and again after, until it finds no more to show.
//!
//! What comes near the view is shown half a view before it's in sight, and left out again once it's a whole view
//! away, so that scrolling back and forth across the edge changes nothing. Only an update's first look leaves
//! content out: what a layout moved away from the view stays until the next, so no two boxes can keep trading places.

use super::*;
use crate::layout::Rect;
use crate::paint::{Placement, vector};
use crate::style::computed::{ContentVisibility, Display, Position, Skips, holds_fixed};
use crate::style::transition::Animatable;
use crate::style::values::Size;

/// How far past the view's edges content is shown, in views: half of one each way.
const NEAR: f32 = 0.5;
/// How far past them content that was shown stays.
const FAR: f32 = 1.0;

/// What a document keeps to decide which content is left out ([`Skips`] has what it decided).
#[derive(Debug, Default)]
pub(crate) struct Skipping {
    /// The boxes whose content the next pass leaves out or puts back.
    pub(crate) turned: Vec<NodeId>,
    /// Whether the frame changed since the last look.
    pub(crate) stale: bool,
    /// What the last look was at: the part of the page in view, and what's kept shown.
    looked: Option<(Option<Rect>, Vec<NodeId>)>,
    /// Whether the host said how far it scrolled the page. A page as tall as its content is one it scrolls then; until
    /// it does, it draws all of it (into a picture, say), and only scroll containers in it leave anything out.
    pub(crate) paged: bool,
    /// An element to scroll to once it's laid out: what it's in was left out when it was asked for.
    pub(crate) reveal: Option<NodeId>,
}

impl Skipping {
    /// The part of the page in view: `None` when all of it is.
    pub(crate) fn view(&self, scroll: (f32, f32), viewport: Viewport) -> Option<Rect> {
        let (w, h) = (viewport.width, viewport.height);
        match (viewport.auto_height, self.paged) {
            (false, _) => Some(Rect::new(0.0, 0.0, w, h)),
            (true, true) => Some(Rect::new(scroll.0, scroll.1, w, h)),
            (true, false) => None,
        }
    }
}

/// Where something shows, as the corners of a box: near the view, and no farther than what's shown stays.
#[derive(Clone, Copy, Debug)]
struct Window {
    near: [f32; 4],
    far: [f32; 4],
}

/// The corners of a window nothing is in.
const NOWHERE: [f32; 4] = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];

const ANYWHERE: Window = {
    const ALL: [f32; 4] = [f32::NEG_INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::INFINITY];
    Window { near: ALL, far: ALL }
};

impl Window {
    fn each(self, f: impl Fn([f32; 4], f32) -> [f32; 4]) -> Window {
        let whole = |r: [f32; 4]| if r[0] > r[2] || r[1] > r[3] { NOWHERE } else { r };
        Window {
            near: whole(f(self.near, NEAR)),
            far: whole(f(self.far, FAR)),
        }
    }

    /// The part of it in `r`.
    fn cut(self, r: Rect) -> Window {
        self.each(|w, _| [w[0].max(r.x), w[1].max(r.y), w[2].min(r.right()), w[3].min(r.bottom())])
    }

    /// Grown on each side by how far content is shown past a view of `size`.
    fn grown(self, size: (f32, f32)) -> Window {
        self.each(|w, by| {
            let (x, y) = (by * size.0, by * size.1);
            [w[0] - x, w[1] - y, w[2] + x, w[3] + y]
        })
    }

    /// Moved by `(x, y)`.
    fn moved(self, x: f32, y: f32) -> Window {
        self.each(|w, _| [w[0] + x, w[1] + y, w[2] + x, w[3] + y])
    }

    /// The box around it seen through `t`.
    fn through(self, t: &vector::Transform) -> Window {
        self.each(|w, _| {
            if w == NOWHERE {
                return w;
            }
            let corners = [[w[0], w[1]], [w[2], w[1]], [w[0], w[3]], [w[2], w[3]]];
            corners.iter().fold(NOWHERE, |r, &c| {
                let [x, y] = vector::apply(t, c);
                [r[0].min(x), r[1].min(y), r[2].max(x), r[3].max(y)]
            })
        })
    }
}

/// Where a box shows, in the coordinates it's laid out in; `None` when it may be anywhere.
type Shown = Option<Window>;

/// Finds which content shows in a layout.
pub(crate) struct Look<'a> {
    pub(crate) tree: &'a Tree,
    pub(crate) styles: &'a Styles,
    pub(crate) layout: &'a LayoutResult,
    pub(crate) media: &'a Media,
    pub(crate) viewport: Viewport,
    /// The part of the page in view.
    pub(crate) view: Option<Rect>,
    /// Elements shown wherever they are, in order.
    pub(crate) kept: &'a [NodeId],
}

impl Look<'_> {
    /// Decides which content is left out: puts in `turned` each box whose content was and isn't now, or, with
    /// `hide`, the other way round. Returns whether there were any.
    pub(crate) fn decide(&self, skips: &mut Skips, hide: bool, turned: &mut Vec<NodeId>) -> bool {
        profiling::scope!("ruin find skipped");
        let before = turned.len();
        let was_on = std::mem::replace(&mut skips.on, true);
        let mut windows = FastMap::default();
        for b in &self.layout.boxes {
            let n = b.node;
            let auto = |s: &ComputedStyle| s.content_visibility() == ContentVisibility::Auto;
            if !self.styles.get(n).is_some_and(auto) || self.tree.get(n).is_none() {
                continue;
            }
            let was = !was_on || skips.shown.contains_key(&n);
            let kept = self.kept.binary_search(&n).is_ok();
            let show = kept || (was && !hide) || {
                self.own(n, &mut windows).is_none_or(|w| {
                    let w = if was { w.far } else { w.near };
                    let r = b.rect;
                    r.right() >= w[0] && r.x <= w[2] && r.bottom() >= w[1] && r.y <= w[3]
                })
            };
            if show {
                skips.shown.insert(n, ());
            } else {
                skips.shown.remove(&n);
            }
            if was != show {
                turned.push(n);
            }
        }
        if hide {
            // What went with what it's in is looked at again when that's back.
            skips.shown.retain(|&n, _| self.layout.box_index(n).is_some());
        }
        turned.len() > before
    }

    /// Where element `n`'s box shows.
    fn own(&self, n: NodeId, windows: &mut FastMap<NodeId, Shown>) -> Shown {
        let around = self.around(n, windows)?;
        let style = self.styles.get(n)?;
        if !crate::paint::may_move(style, self.media, n) {
            return Some(around);
        }
        // One on its way somewhere, or off the plane, may come into view with nothing laid out again.
        if self.media.track(n, Animatable::Transform).is_some() || style.preserves_3d() {
            return None;
        }
        let size = (self.viewport.width, self.viewport.height);
        match crate::paint::placement_now(self.tree, self.styles, self.layout, size, self.media, n) {
            None => Some(around),
            Some(Placement::Flat(t)) => Some(around.through(&vector::invert(&t)?)),
            Some(_) => None,
        }
    }

    /// Where what's laid out around element `n`'s box shows: in what holds it, or on the page.
    fn around(&self, n: NodeId, windows: &mut FastMap<NodeId, Shown>) -> Shown {
        let holder = match self.styles.get(n)?.position {
            // It stays where it is in the window, as the page scrolls or not.
            Position::Fixed => return None,
            Position::Absolute => self.tree.ancestors(n).find(|&a| {
                self.styles
                    .get(a)
                    .is_some_and(|s| s.position != Position::Static || holds_fixed(s))
            }),
            Position::Static | Position::Relative => self.tree.get(n)?.parent(),
        };
        if let Some(h) = holder.filter(|&h| self.styles.get(h).is_some()) {
            return self.inside(h, windows);
        }
        let view = self.view?;
        let r = [view.x, view.y, view.right(), view.bottom()];
        Some(Window { near: r, far: r }.grown((view.w, view.h)))
    }

    /// Where what's in element `n` shows.
    fn inside(&self, n: NodeId, windows: &mut FastMap<NodeId, Shown>) -> Shown {
        if let Some(&w) = windows.get(&n) {
            return w;
        }
        let w = self.window(n, windows);
        windows.insert(n, w);
        w
    }

    fn window(&self, n: NodeId, windows: &mut FastMap<NodeId, Shown>) -> Shown {
        let own = self.own(n, windows);
        let (Some(b), Some(style)) = (self.layout.box_of(n), self.styles.get(n)) else {
            return own;
        };
        let axes = style.clip_axes();
        if axes == [false; 2] {
            return own;
        }
        // Wherever it is, what it clips shows nothing more.
        let own = own.unwrap_or(ANYWHERE);
        let pad = b.padding_box();
        let cut = own.cut(crate::paint::clip_window(pad, axes));
        if !crate::paint::scrolls(style) {
            return Some(cut);
        }
        // It's a view of its own, on the page's or near it.
        let (x, y) = self.media.scroll_offset(n);
        Some(cut.grown((pad.w, pad.h)).moved(x, y))
    }
}

impl Document {
    /// Decides again which content is left out of layout, if the frame, the scrolling or what's kept shown changed
    /// since the last time. Returns whether the next pass has any to put back or, with `hide`, to leave out.
    pub(crate) fn sync_skips(&mut self, viewport: Viewport, hide: bool) -> bool {
        if !self.current.as_ref().is_some_and(|(f, _)| f.styles.skipping) {
            return false;
        }
        let looked = Some((self.skip.view(self.page_scroll, viewport), self.kept_shown()));
        let stale = std::mem::take(&mut self.skip.stale) || !self.scrolled.is_empty() || !self.translated.is_empty();
        if !stale && self.skip.looked == looked {
            return false;
        }
        self.skip.looked = looked;
        let (Some((frame, _)), Some((view, kept))) = (&mut self.current, &self.skip.looked) else {
            return false;
        };
        let mut skips = std::mem::take(&mut frame.styles.skips);
        let look = Look {
            tree: &self.tree,
            styles: &frame.styles,
            layout: &frame.layout,
            media: &self.media,
            viewport,
            view: *view,
            kept,
        };
        let turned = look.decide(&mut skips, hide, &mut self.skip.turned);
        frame.styles.skips = skips;
        turned
    }

    /// The elements shown wherever they are, in order: those the focus is in, those with an end of a selection in
    /// them or between its ends, and those holding what's to be scrolled to.
    pub(crate) fn kept_shown(&self) -> Vec<NodeId> {
        let mut out = Vec::new();
        if self.selections.whole() {
            // All of it, for what's in it to be selected.
            out.extend(self.tree.descendants(self.tree.root()));
        }
        let mut keep = |n: NodeId| {
            if self.tree.get(n).is_some() {
                out.push(n);
                out.extend(self.tree.ancestors(n));
            }
        };
        for user in User::ALL {
            if let Some(n) = self.held_focus(user) {
                keep(n);
            }
        }
        if let Some(n) = self.skip.reveal {
            keep(n);
        }
        for (a, b) in self.selections.ends() {
            keep(a);
            keep(b);
        }
        for (a, b) in self.selections.ends() {
            if a == b || self.tree.get(a).is_none() || self.tree.get(b).is_none() {
                continue;
            }
            // What's between them, in the innermost element holding both.
            let holds = |n: &NodeId| *n == b || self.tree.is_inside(b, *n);
            if let Some(both) = std::iter::once(a).chain(self.tree.ancestors(a)).find(holds) {
                let after = self.tree.descendants(both).skip_while(|&n| n != a && n != b).skip(1);
                out.extend(after.take_while(|&n| n != a && n != b));
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// What a layout made afresh leaves out before it's looked at: what the last frame did, if there was one.
    pub(crate) fn skip_anew(&mut self, viewport: Viewport) -> Anew {
        self.skip.turned.clear();
        let view = self.skip.view(self.page_scroll, viewport);
        let mut skips = self
            .current
            .as_ref()
            .map_or_else(Skips::default, |(f, _)| f.styles.skips.clone());
        skips.on = true;
        Anew {
            skips,
            view,
            kept: self.kept_shown(),
        }
    }

    /// A warning on the first of a page's sections with `content-visibility: auto` whose height nothing guesses: taken
    /// to be empty, they all start in view, so none is left out.
    pub(crate) fn skip_diagnostics(&self, styles: &Styles, out: &mut Vec<Diagnostic>) {
        if !styles.skipping {
            return;
        }
        let unguessed = |n: NodeId| {
            styles.get(n).is_some_and(|s| {
                s.content_visibility() == ContentVisibility::Auto
                    && s.skipping().intrinsic[1].length.is_none()
                    && s.height == Size::Auto
                    && s.min_height == Size::Auto
                    && s.aspect_ratio.is_none()
                    && !s.writing_mode.is_vertical()
                    && !s.position.out_of_flow()
            })
        };
        // A grid's rows may size them.
        let sizes = |n: NodeId| {
            let display = styles.get(n).map(|s| s.display);
            matches!(display, Some(Display::Grid | Display::InlineGrid | Display::Layout))
        };
        let first = self.tree.descendants(self.tree.root()).find(|&n| {
            let next = std::iter::successors(self.tree.node(n).next_sibling(), |&n| self.tree.node(n).next_sibling())
                .find(|&n| self.tree.element(n).is_some());
            unguessed(n) && next.is_some_and(unguessed) && !self.tree.node(n).parent().is_some_and(sizes)
        });
        let Some(n) = first else { return };
        let node = self.tree.node(n);
        out.push(
            Diagnostic::warning(
                "no-size-guess",
                node.source.unwrap_or(self.page),
                node.span,
                format!(
                    "`{}` and the one after it have `content-visibility: auto` and no `contain-intrinsic-size`: they're \
                     taken to be empty until they're laid out, so all like them start in view and are laid out at once",
                    self.selector(n)
                ),
            )
            .with_help("guess how tall what's in them is: `contain-intrinsic-size: 200px`"),
        );
    }

    /// Whether `node` is in content the live frame leaves out.
    pub(crate) fn left_out(&self, node: NodeId) -> bool {
        self.current
            .as_ref()
            .is_some_and(|(f, _)| f.styles.in_skipped(&self.tree, node))
    }

    /// What to scroll to for `node`: itself, or, while it's in content left out, the box it's in that has a place, and
    /// it once the next update has laid it out.
    pub(crate) fn reveal_later(&mut self, node: NodeId) -> Option<NodeId> {
        let (frame, _) = self.current.as_ref()?;
        if !frame.styles.in_skipped(&self.tree, node) {
            return Some(node);
        }
        self.skip.reveal = Some(node);
        self.tree.ancestors(node).find(|&a| frame.layout.box_index(a).is_some())
    }

    /// Scrolls to what [`Document::scroll_into_view`] was asked for while what it's in was left out, and selects the
    /// rest of a page selected whole, now that they're laid out. Returns whether anything changed.
    pub(crate) fn reveal_skipped(&mut self) -> bool {
        if self.selections.whole() && self.select_whole() {
            return true;
        }
        let Some(n) = self.skip.reveal.take_if(|_| self.current.is_some()) else {
            return false;
        };
        let had = self.scrolled.len();
        if self.tree.get(n).is_some() {
            self.scroll_into_view(n);
        }
        // One still left out (its content is `hidden` now) isn't waited for.
        self.skip.reveal = None;
        self.scrolled.len() > had
    }
}

/// Which content a layout made afresh leaves out: see [`Document::skip_anew`].
pub(crate) struct Anew {
    pub(crate) skips: Skips,
    view: Option<Rect>,
    kept: Vec<NodeId>,
}

impl Anew {
    /// Shows what `layout`, made with `styles`, left out near the view. Returns whether there was any, for it to be
    /// laid out again.
    pub(crate) fn show_more(
        &self,
        tree: &Tree,
        styles: &mut Styles,
        layout: &LayoutResult,
        media: &Media,
        viewport: Viewport,
    ) -> bool {
        if !styles.skipping {
            return false;
        }
        let mut skips = std::mem::take(&mut styles.skips);
        let look = Look {
            tree,
            styles,
            layout,
            media,
            viewport,
            view: self.view,
            kept: &self.kept,
        };
        let more = look.decide(&mut skips, false, &mut Vec::new());
        styles.skips = skips;
        more
    }
}

/// Takes in, before a layout, what's skipped: takes out of `moved` (what changed) what's in content left out, which
/// isn't laid out; adds to `turned` those of the rest whose style says now that their content is left out, or isn't;
/// and keeps the size of what's about to be left out for `contain-intrinsic-size: auto`.
pub(crate) fn turn(
    tree: &Tree,
    frame: &mut Frame,
    layouter: &Layouter,
    moved: &mut Vec<NodeId>,
    turned: &mut Vec<NodeId>,
) {
    let styles = &frame.styles;
    if !styles.skipping {
        return;
    }
    let skips = |n: NodeId| styles.get(n).is_some_and(|s| styles.skips.skips(n, s));
    let turns = |n: NodeId| layouter.skipped(n).is_some_and(|was| was != skips(n));
    moved.retain(|&n| !styles.in_skipped(tree, n));
    turned.extend(moved.iter().copied().filter(|&n| turns(n)));
    turned.retain(|&n| turns(n));
    for &n in turned.iter() {
        let (Some(style), Some(b)) = (frame.styles.get(n), frame.layout.box_of(n)) else {
            continue;
        };
        if layouter.skipped(n) == Some(false) && (0..2).any(|axis| style.skipping().remembers(axis)) {
            let r = b.content_box();
            frame.styles.skips.sizes.insert(n, (r.w.max(0.0), r.h.max(0.0)));
        }
    }
}
