//! Inline elements' opacity. An inline element has no box of its own to open a fade around: what it draws in
//! its text (the backgrounds, borders and outlines of its line fragments, its glyphs, their decoration lines,
//! shadows and strokes, and all of that of the inline elements in it) is drawn inside a [`Cmd::PushOpacity`] for
//! it, nested in those of the inline elements around it, as a box's opacity multiplies the alpha of each draw
//! inside it. A box it holds (an inline-block, a positioned box) takes its opacity into the box's own layer.

use super::*;

/// The fades a text being drawn has open, and the working memory for finding those a draw is in.
#[derive(Default)]
pub(crate) struct Fades {
    /// Whether any inline element in the text fades: without one, nothing is opened or looked for.
    pub(crate) on: bool,
    /// The inline elements whose fades are open, outermost first.
    open: Vec<NodeId>,
    chain: Vec<NodeId>,
}

impl Builder<'_> {
    /// Whether inline element `node` fades what it draws: below full opacity, or with its opacity animating
    /// (then it's faded at whatever opacity it has, as a box's layer is).
    #[inline]
    pub(crate) fn inline_fades(&self, node: NodeId) -> bool {
        self.styles.get(node).is_some_and(|s| s.opacity < 1.0) || self.fades(node)
    }

    /// Whether any inline element in text `t` fades what it draws.
    pub(crate) fn text_fades(&self, t: &TextLayout) -> bool {
        t.content
            .spans
            .iter()
            .enumerate()
            .any(|(k, s)| !s.range.is_empty() && self.inline_fades(s.node) && !between(t, k))
    }

    /// The fades text `t` opens and closes, when any of its inline elements fades.
    pub(crate) fn fades_of(&self, t: &TextLayout) -> Fades {
        Fades {
            on: self.text_fades(t),
            ..Fades::default()
        }
    }

    /// Opens the fades of the inline elements that what `node` draws in text `t` is in (`node` itself, if it's
    /// one), closing those open that it isn't in; with no node, closes them all. Each fade opened is recorded,
    /// relative to the text's first command, `first_cmd`, for its opacity's track to be tied to.
    pub(crate) fn fade_to(&mut self, t: &TextLayout, f: &mut Fades, node: Option<NodeId>, first_cmd: usize) {
        if !f.on {
            return;
        }
        f.chain.clear();
        if let Some(node) = node {
            self.fade_chain(t, node, &mut f.chain);
        }
        let keep = f.open.iter().zip(&f.chain).take_while(|(a, b)| a == b).count();
        while f.open.len() > keep {
            f.open.pop();
            self.cmds.push(Cmd::PopOpacity);
        }
        for &n in &f.chain[keep..] {
            let opacity = self.styles.get(n).map_or(1.0, |s| s.opacity);
            self.text_runs.push(TextRun::Fade {
                node: n,
                command: (self.cmds.len() - first_cmd) as u32,
            });
            self.cmds.push(Cmd::PushOpacity { opacity });
            f.open.push(n);
        }
    }

    /// The inline elements of text `t` that fade what `node` draws, outermost first: the innermost one that is
    /// `node` or holds it, and those around that one.
    fn fade_chain(&self, t: &TextLayout, node: NodeId, out: &mut Vec<NodeId>) {
        let spans = &t.content.spans;
        let mut at = Some(node);
        // Spans are listed before the ones they hold, so those around a span come before it.
        let k = loop {
            let Some(n) = at.filter(|&n| n != t.owner) else {
                return;
            };
            if let Some(k) = spans.iter().position(|s| s.node == n) {
                break k;
            }
            // An element with a box of its own isn't in the text.
            if self.layout.box_index(n).is_some() {
                return;
            }
            at = self.tree.node(n).parent();
        };
        let r = &spans[k].range;
        out.extend(
            spans[..=k]
                .iter()
                .enumerate()
                .filter(|(_, s)| s.range.start <= r.start && r.end <= s.range.end && self.inline_fades(s.node))
                .filter(|&(k, _)| !between(t, k))
                .map(|(_, s)| s.node),
        );
    }
}

/// Whether text `t` is between blocks in the inline element of its span `k`: in their box, which fades it with them.
fn between(t: &TextLayout, k: usize) -> bool {
    t.content.cut(k) == [true; 2]
}

impl Builder<'_> {
    /// Box `node`'s opacity (`style` is its style), and whether it animates: its own, times those of the inline
    /// elements it's in (an inline-block in a faded span), which its layer takes on.
    pub(crate) fn box_fade(&self, node: NodeId, style: &ComputedStyle) -> (f32, bool) {
        let (opacity, fades, _) = self.fade_around(node, style);
        (opacity, fades)
    }

    /// [`Builder::box_fade`], and whether box `node`'s parent has a box (or it has no parent), which leaves
    /// nothing around it to look at (see [`BoxCmds::BOXED_PARENT`]).
    pub(crate) fn fade_around(&self, node: NodeId, style: &ComputedStyle) -> (f32, bool, bool) {
        let (mut opacity, mut fades, mut boxed) = (style.opacity, self.fades(node) || keeps_fade(style), true);
        let parent = |n: NodeId| self.tree.get(n).and_then(|n| n.parent());
        let mut at = parent(node);
        while let Some(n) = at.filter(|&n| self.layout.box_index(n).is_none()) {
            boxed = false;
            let Some(s) = self.styles.get(n) else { break };
            // An element with no box at all (`display: contents`) has no opacity to give.
            if s.display.is_inline() {
                opacity *= s.opacity;
                fades |= self.fades(n);
            }
            at = parent(n);
        }
        // An out-of-flow box also takes on the opacity of those it's in but isn't drawn in.
        for n in self.layout.faded_with(node) {
            boxed = false;
            opacity *= self.styles.get(n).map_or(1.0, |s| s.opacity);
            fades |= self.fades(n);
        }
        (opacity, fades, boxed)
    }

    /// Whether box `node`'s element has a parent with a box of its own, or no parent: what
    /// [`BoxCmds::BOXED_PARENT`] says of it as it was drawn.
    pub(crate) fn parent_boxed(&self, node: NodeId) -> bool {
        let parent = self.tree.get(node).and_then(|n| n.parent());
        parent.is_none_or(|p| self.layout.box_index(p).is_some())
    }

    /// [`Builder::box_fade`] for a box drawn as `bc`, with `fades` its own [`Builder::fades`]: its own opacity
    /// when its parent had a box as it was drawn, without walking up. Debug builds walk up anyway, to check that
    /// whatever gives a parent a box or takes it away draws the box again.
    #[inline]
    pub(crate) fn drawn_fade(&self, bc: &BoxCmds, node: NodeId, style: &ComputedStyle, fades: bool) -> (f32, bool) {
        if !bc.has(BoxCmds::BOXED_PARENT) || self.layout.fades_apart() {
            return self.box_fade(node, style);
        }
        debug_assert_eq!(
            self.fade_around(node, style),
            (style.opacity, fades, true),
            "box {node:?} was drawn with its parent boxed, and it no longer is"
        );
        (style.opacity, fades)
    }
}

/// How many elements inside each other are drawn into layers of their own, each as big as what's drawn in it.
const MOST_LAYERS: usize = 32;

impl Builder<'_> {
    /// Whether what `node` draws can be a layer: not when [`MOST_LAYERS`] of those it's in are, or may be. It's drawn with
    /// no filter, mask, blend or isolation then.
    pub(crate) fn may_layer(&self, node: NodeId) -> bool {
        // So it's no more than this for nearly every page.
        if usize::from(self.styles.deepest) <= MOST_LAYERS {
            return true;
        }
        let parent = |&n: &NodeId| self.tree.get(n).and_then(|n| n.parent());
        let mut around = std::iter::successors(parent(&node), parent).filter(|&n| {
            self.styles.get(n).is_some_and(|s| {
                !s.filter.is_empty()
                    || s.mask_image.is_some()
                    || s.mix_blend_mode != BlendMode::Normal
                    || s.isolation == Isolation::Isolate
            })
        });
        around.nth(MOST_LAYERS - 1).is_none()
    }
}

/// Whether a box with `style` keeps its fade drawn at any opacity, 0 and 1 included, as while its opacity
/// animates: it transitions its opacity and opens what a renderer can't splice into a list it drew (a backdrop,
/// a filter, a mask, a blend or an isolated layer). A fade of it that starts at 0 or ends at 1 then patches its
/// opacity, where drawing it again (or no more) would have a renderer take the whole list.
pub(crate) fn keeps_fade(style: &ComputedStyle) -> bool {
    let opens = !style.backdrop_filter.is_empty()
        || !style.filter.is_empty()
        || style.mask_image.is_some()
        || style.mix_blend_mode != BlendMode::Normal
        || style.isolation == Isolation::Isolate;
    opens
        && style
            .transitions
            .as_ref()
            .is_some_and(|t| t.of(Animatable::Opacity).is_some())
}

/// The boxes in inline element `node` that aren't in another box of its (inline-blocks, positioned boxes), their
/// indices pushed to `out`: those whose layers take on its opacity.
pub(crate) fn held_boxes(tree: &Tree, layout: &LayoutResult, node: NodeId, out: &mut Vec<usize>) {
    for child in tree.rendered(node) {
        match layout.box_index(child) {
            Some(i) => out.push(i),
            None => held_boxes(tree, layout, child, out),
        }
    }
}

/// The opacities box `node` is drawn with but for that of `but`: its own, those of the inline elements it's in, and those
/// of the boxes it fades with though it isn't drawn in them.
pub(crate) fn other_opacities(tree: &Tree, styles: &Styles, layout: &LayoutResult, node: NodeId, but: NodeId) -> f32 {
    let of = |n: NodeId| styles.get(n).filter(|_| n != but).map_or(1.0, |s| s.opacity);
    let inline = |n: &NodeId| layout.box_index(*n).is_none();
    let spans = tree
        .ancestors(node)
        .take_while(inline)
        .filter(|&n| styles.get(n).is_some_and(|s| s.display.is_inline()));
    std::iter::once(node)
        .chain(spans)
        .chain(layout.faded_with(node))
        .map(of)
        .product()
}

/// Opacity track `t` scaled by `k`: an inline element's transition, or another box's, as a box that takes it on is
/// faded by it, times the opacities around that it doesn't animate.
pub(crate) fn scaled_opacity(t: &Track, k: f32) -> Track {
    use crate::style::transition::AnimatedValue;
    let scale = |v: &AnimatedValue| match v {
        AnimatedValue::Opacity(o) => AnimatedValue::Opacity(o * k),
        v => v.clone(),
    };
    let animation = t.animation.as_ref().map(|a| {
        let stops: Vec<_> = a
            .stops
            .iter()
            .map(|s| crate::style::animation::Stop {
                value: scale(&s.value),
                ..s.clone()
            })
            .collect();
        Arc::new(crate::style::animation::Animation {
            stops: stops.into(),
            ..(**a).clone()
        })
    });
    Track {
        from: scale(&t.from),
        to: scale(&t.to),
        animation,
        ..t.clone()
    }
}
