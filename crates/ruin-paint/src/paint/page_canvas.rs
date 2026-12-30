//! The page's canvas: everything there is to draw the page on, which the background of the root element fills, or the
//! `body`'s when the root has none, whatever the size of either.
//!
//! Most pages have a color there and nothing else, which is [`DisplayList::canvas`]: what a renderer clears its target
//! to, and so costs nothing. The rest is drawn by the root element's box, before all else in it: images, and the color too
//! where the root has an opacity, a filter, a clip path or a mask, as those are the canvas's as well. The images are
//! placed in the root element's box and go on from there, over the whole page.
//!
//! The canvas isn't transformed with the root element, so where that has a transform it's drawn ahead of its box.

use super::*;
use crate::style::computed::{BackgroundLayers, Contain, Display};

/// How the canvas of a page is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PageCanvas {
    /// The color under all of the page: [`DisplayList::canvas`].
    pub(crate) color: Color,
    /// Who draws the rest of it.
    pub(crate) by: DrawnBy,
}

/// Whose background the canvas took, and what the root element's box draws of it. A page drawn with another one is
/// built again.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct DrawnBy {
    /// The element whose background it is, which doesn't draw it in its own box.
    pub(crate) from: Option<NodeId>,
    /// The root element, when its box draws images on the canvas or its color.
    pub(crate) root: Option<NodeId>,
    /// Whether it's the color too.
    fills: bool,
    /// Whether it's drawn ahead of the root element's box, which is transformed.
    pub(crate) ahead: bool,
    /// Whether the root element is a `body`, the page having left out its `html`.
    bare_body: bool,
}

/// The root element and the `body`, as far as the page has them. A page may leave out its `html` tag, which a browser
/// would put around the body.
pub(super) fn root_and_body(tree: &Tree, atoms: &Atoms) -> (Option<NodeId>, Option<NodeId>) {
    // Without the name, no element of the page has it: many made in code have neither.
    let child = |of: NodeId, name: &str| {
        let tag = atoms.get(name)?;
        tree.children(of)
            .find(|&n| tree.element(n).is_some_and(|e| e.tag == tag))
    };
    let html = child(tree.root(), "html");
    let body = child(html.unwrap_or(tree.root()), "body");
    (html.or(body), body)
}

impl PageCanvas {
    /// Nothing on it.
    const EMPTY: PageCanvas = PageCanvas {
        color: Color::TRANSPARENT,
        by: DrawnBy {
            from: None,
            root: None,
            fills: false,
            ahead: false,
            bare_body: false,
        },
    };

    /// How the canvas is drawn with `styles`. An element that isn't displayed gives it no background, nor does a `body`
    /// when it or the root is contained, or an image is in the root's place.
    pub(crate) fn of(tree: &Tree, atoms: &Atoms, styles: &Styles, media: &Media) -> PageCanvas {
        let (Some(root), body) = root_and_body(tree, atoms) else {
            return PageCanvas::EMPTY;
        };
        let Some(root_style) = styles.get(root).filter(|s| s.display != Display::None) else {
            return PageCanvas::EMPTY;
        };
        // Looked for once: this runs for every change to a page, and few have an animated canvas.
        let animated = [Some(root), body].map(|n| n.filter(|&n| media.has_tracks(n)));
        let runs = |n: NodeId, p: Animatable| {
            if animated.contains(&Some(n)) {
                media.track(n, p)
            } else {
                None
            }
        };
        let color_of = |n: NodeId, s: &ComputedStyle| {
            let color = s.background_color.resolve(s.color);
            (!color.is_transparent() || runs(n, Animatable::BackgroundColor).is_some()).then_some(color)
        };
        let images = |n: NodeId, s: &ComputedStyle| {
            s.background_image.is_some() || runs(n, Animatable::BackgroundImage).is_some()
        };
        let has = |n: NodeId, s: &ComputedStyle| color_of(n, s).is_some() || images(n, s);
        let uncontained = |s: &ComputedStyle| s.contain == Contain::default();
        let from = if has(root, root_style) {
            Some((root, root_style))
        } else {
            body.filter(|&b| b != root && uncontained(root_style) && root_style.content.replacement().is_none())
                .and_then(|b| Some((b, styles.get(b)?)))
                .filter(|&(b, s)| s.display.has_box() && uncontained(s) && has(b, s))
        };
        let Some((from, style)) = from else {
            return PageCanvas::EMPTY;
        };
        let color = color_of(from, style);
        let moving = runs(from, Animatable::BackgroundColor);
        // What makes one picture of the root element does so of the canvas.
        let one_picture = root_style.opacity < 1.0
            || fade::keeps_fade(root_style)
            || !root_style.filter.is_empty()
            || !matches!(root_style.clip_path, ClipPathValue::None)
            || root_style.mask_image.is_some()
            || animated[0].is_some()
                && [Animatable::Opacity, Animatable::Filter, Animatable::ClipPath]
                    .iter()
                    .chain(&MASK)
                    .any(|&p| runs(root, p).is_some());
        let layers = style.background_layers.as_deref();
        let count = style.background_image.as_ref().map_or(0, |l| l.len());
        let blends = (0..count).any(|k| BackgroundLayers::blend(layers, k) != BlendMode::Normal);
        let fills = color.is_some() && (one_picture || blends || moving.is_some());
        // Under a color that hides what's under it all the way, the one it goes to may stay: a target that's cleared to
        // a color is drawn in fewer steps.
        let under = !fills || !one_picture && !blends && moving.is_some_and(|k| media.tracks[k].opaque());
        let drawn = fills || images(from, style);
        PageCanvas {
            color: color.filter(|_| under).unwrap_or(Color::TRANSPARENT),
            by: DrawnBy {
                from: Some(from),
                root: drawn.then_some(root),
                fills,
                ahead: drawn && !one_picture && may_move(root_style, media, root),
                bare_body: body == Some(root),
            },
        }
    }
}

/// All of a page `size` big, seen in a view of `viewport`: as far as its canvas is drawn.
pub(crate) fn canvas_rect(size: (f32, f32), viewport: (f32, f32)) -> Rect {
    let most = |size: f32, view: f32| if view.is_finite() { size.max(view) } else { size };
    Rect::new(0.0, 0.0, most(size.0, viewport.0), most(size.1, viewport.1))
}

/// `nodes` with the root element, when it draws the canvas and that's another one now: its background's element is among
/// them, or the page is `resized`. `None` when they're as they were.
pub(crate) fn with_canvas(by: &DrawnBy, resized: bool, nodes: &[NodeId]) -> Option<Vec<NodeId>> {
    let (root, from) = (by.root?, by.from?);
    if nodes.contains(&root) || !(resized || nodes.contains(&from)) {
        return None;
    }
    let mut all = nodes.to_vec();
    // (Drawn ahead of the root element, it's built again: see [`patch`].)
    all.insert(all.partition_point(|&n| n < root), root);
    Some(all)
}

impl Builder<'_> {
    /// Notes which scroll containers move what the canvas shows, when `node`'s box draws it (see [`note`]).
    pub(crate) fn note_canvas(&self, node: NodeId, out: &mut Vec<(NodeId, NodeId)>) {
        if self.canvas.root == Some(node)
            && let Some(style) = self.canvas.from.and_then(|n| self.styles.get(n))
        {
            scroll_ties(self.tree, self.styles, node, style, out);
        }
    }

    /// Draws the canvas ahead of the root element's box, when that's transformed. Returns the commands it took.
    pub(crate) fn canvas_ahead(&mut self) -> Range<usize> {
        let start = self.cmds.len();
        if self.canvas.ahead
            && let Some(b) = self.canvas.root.and_then(|n| self.layout.box_of(n))
        {
            self.page_canvas(b);
        }
        start..self.cmds.len()
    }

    /// Draws the canvas in the root element's box `b`, styled `root`, unless it was ahead of it. Where the root is one
    /// picture its transform is undone, so that the canvas stays where it is: but not while a transition moves it, or
    /// off the plane of the page.
    pub(crate) fn canvas_within(&mut self, b: &BoxLayout, root: &ComputedStyle) {
        if self.canvas.ahead {
            return;
        }
        let still = match self.placement(root, b) {
            Some(Placement::Flat(t)) if self.track(b.node, Animatable::Transform).is_none() => vector::invert(&t),
            _ => None,
        };
        self.cmds.extend(still.map(Cmd::PushTransform));
        self.page_canvas(b);
        self.cmds.extend(still.map(|_| Cmd::PopTransform));
    }

    /// Draws what isn't [`DisplayList::canvas`] of the canvas, placed in the root element's box `b`.
    fn page_canvas(&mut self, b: &BoxLayout) {
        let by = self.canvas;
        let Some(from) = by.from else { return };
        let styles = self.styles;
        let Some(style) = styles.get(from) else { return };
        if let Some(mut index) = self.index.take() {
            self.note_canvas(b.node, &mut index.scroll_bgs);
            self.index = Some(index);
        }
        let ctx = self.ctx(style);
        let page = canvas_rect(self.layout.size, self.viewport);
        let at = (page.x - self.origin.0, page.y - self.origin.1);
        let bounds = RRect::new(Rect::new(at.0, at.1, page.w, page.h), [0.0; 4]);
        // The `html` a page left out is as wide as the view, and holds its `body` and the margins of it.
        let (rect, border, padding) = if by.bare_body {
            let (x, y) = (-self.origin.0, -self.origin.1);
            let above = b.rect.y - y;
            let tall = b.rect.h + 2.0 * above.max(0.0);
            (Rect::new(x, y, self.viewport.0, tall), [0.0; 4], [0.0; 4])
        } else {
            (b.rect, b.border, b.padding)
        };
        let shape = RRect::new(rect, [0.0; 4]);
        let edges = BgEdges {
            padding,
            glyphs: None,
            bordered: false,
            placed: None,
        };
        let now = self.images_now(from);
        let count = match &now {
            Some(now) => now.layers().len(),
            None => style.background_image.as_ref().map_or(0, |l| l.len()),
        };
        let mut plan = self.bg_plan(b.node, style, shape, shape.inset(border), &edges, count.max(1));
        plan.on_canvas(bounds);
        self.bg_open(&mut plan, from);
        if by.fills {
            self.bg_layer(&mut plan, from, None);
            self.cmds.push(Cmd::Fill {
                joins: [false; 4],
                shape: bounds,
                paint: Paint::Solid(style.background_color.resolve(style.color)),
            });
        }
        self.bg_images(&mut plan, from, style, &ctx, [bounds; 2], now.as_deref());
        self.bg_close(&mut plan, from);
    }
}
