//! Leaves alike but for their text or whose they are, of which a page has many (each card's label, and the button on a
//! line of its own): how their text is set is worked out once for them all. And how each inline box is lined up in its
//! line. And boxes alike: one styled as another was takes its layout style, and skips noting what neither has.

use super::*;
use crate::style::computed::{TextOrientation, VerticalAlign};

/// What a leaf of one plain text, or of nothing but an inline box, depends on besides its characters and whose it is:
/// the computed styles of its block and of the box (0 for a text), by their addresses, and whether its block's
/// `text-indent` indents it.
pub(crate) type AlikeKey = (usize, usize, bool);

/// A leaf that others may be like.
pub(crate) struct Alike {
    pub(crate) key: AlikeKey,
    pub(crate) leaf: LeafContent,
}

/// How many leaves unlike each other are kept: about as many as a card, a row or a form's line has.
const KEPT: usize = 8;

impl Builder<'_> {
    /// The key of `owner`'s leaf of `node` alone, when that's one plain text or an inline box and the leaf depends
    /// on nothing else.
    pub(crate) fn alike_key(&mut self, owner: NodeId, node: NodeId) -> Option<AlikeKey> {
        if self.math.is_some() || self.tree.generated(owner)[crate::dom::LINE].is_some() {
            return None;
        }
        let block = self.styles.get(owner)?;
        // Its first line is as its width has it (see `FirstLine`).
        let spacing = block.text_spacing();
        if spacing.indent_fraction != 0.0 {
            return None;
        }
        let indented = spacing.indent != 0.0;
        let at = |s: &ComputedStyle| std::ptr::from_ref(s) as usize;
        let inline = match &self.tree.node(node).kind {
            // Text that no white-space rule or case changes, so it's in the leaf as it's written.
            NodeKind::Text(t) => {
                let as_written = self.tree.letter_len(node) == 0
                    && self.tree.node(node).parent() == Some(owner)
                    && block.text_transform == TextTransform::None
                    && block.white_space.collapse != WhiteSpaceCollapse::Discard
                    && plain_text(t.as_bytes());
                if !as_written {
                    return None;
                }
                0
            }
            _ => {
                let inline = self.styles.get(node)?;
                if !inline.display.is_inline_box() || !joins_runs(inline) {
                    return None;
                }
                at(inline)
            }
        };
        if !self.asks_no_trim(owner) {
            return None;
        }
        let indents = indented && self.run_leads(owner, &Run::of(node), false);
        Some((at(block), inline, indents))
    }

    /// The leaf of `node` alone, as [`Builder::leaf_content`] would make it, when one of the last few was alike:
    /// as that one is, but for its text and whose it is.
    pub(crate) fn alike(&mut self, key: AlikeKey, node: NodeId) -> Option<LeafContent> {
        let k = self.alikes.iter().position(|l| l.key == key)?;
        if self.alikes[k].leaf.content.is_box() {
            self.scratch.clear();
            self.scratch.objects.push(node);
            return Some(self.alikes[k].leaf.clone());
        }
        let mut content = self.spare_content();
        let c = Arc::get_mut(&mut content).expect("not shared");
        let last = &self.alikes[k].leaf;
        c.runs.clone_from(&last.content.runs);
        c.run_styles.clone_from(&last.content.run_styles);
        c.spans.clear();
        c.text.clear();
        self.scratch.clear();
        match &self.tree.node(node).kind {
            NodeKind::Text(t) => {
                c.text.push_small(t);
                c.runs[0].range = 0..t.len();
            }
            _ => {
                c.text.push_str(&last.content.text);
                self.scratch.objects.push(node);
            }
        }
        Some(LeafContent {
            content,
            ..last.clone()
        })
    }

    /// Keeps `leaf` for those after it that are alike, in place of the oldest kept.
    pub(crate) fn keep_alike(&mut self, key: AlikeKey, leaf: LeafContent) {
        if self.alikes.len() == KEPT {
            self.alikes.remove(0);
        }
        self.alikes.push(Alike { key, leaf });
    }

    /// [`own_align`], with the fonts being laid out with.
    pub(crate) fn own_align(&mut self, style: &ComputedStyle, parent: &ComputedStyle, what: AlignOf) -> RunAlign {
        own_align(self.engine, style, parent, what)
    }

    /// In vertical typography, inline images and other replaced content sit on the central baseline
    /// halfway across their margin box (CSS Writing Modes §4.2). Baseline offsets still apply.
    pub(crate) fn box_align(&mut self, node: NodeId, style: &ComputedStyle, parent: &ComputedStyle) -> RunAlign {
        let mut a = self.own_align(style, parent, AlignOf::Box);
        if parent.writing_mode.is_vertical()
            && !parent.writing_mode.is_sideways()
            && parent.text_orientation != TextOrientation::Sideways
            && a.edge == Edge::None
            && a.ascent == 0.0
            && a.descent == 0.0
            && self.replaced.is(self.tree, self.styles, node)
        {
            let font = self.engine.choose_for(parent).font;
            a.raise -= self.engine.central_baseline(font, 0.0, parent.font_size);
            a.ascent = -0.5;
            a.descent = 0.5;
        }
        a
    }

    /// Notes what the box `n` just built for element `node` is, beside its layout style. `ordinary` when it's styled as
    /// one with nothing of what few boxes have (see [`Builder::remember`]), and no box has any.
    pub(super) fn note(
        &mut self,
        node: NodeId,
        n: crate::flow::NodeId,
        style: &ComputedStyle,
        ctx: &LengthCtx,
        (anchors_at, first_leaf, flex_text, ordinary, skipped): (usize, u32, bool, bool, bool),
    ) {
        if let Some(info) = self.built.info.get_mut(node.index()) {
            info.flow = Some(n);
            info.display = Some(style.display);
            info.marker_position = style.marker;
            info.white_space = Some(style.white_space);
            info.floated = lifted_out(style);
            info.laid = Laid::of(style);
            info.text_box_trim = style.text_box.trim;
            info.leaves = first_leaf..self.built.leaves.len() as u32;
            self.built.vertical |= style.writing_mode.is_vertical();
            info.flex_text = flex_text;
            info.clips = clips(style);
            info.skipped = skipped;
        }
        if ordinary {
            return;
        }
        self.built.boxes.name_anchor(anchors_at, n, style.anchor_names());
        self.built.boxes.scope_anchors(n, style.anchor_scope());
        self.built.boxes.set_anchor_area(node.index(), Area::of(style));
        self.built.boxes.set_ruby(node.index(), RubyRole::of(style));
        self.built.set_custom(node, style, ctx);
        self.built.boxes.set_default_anchor(node, n, style);
    }

    /// A box styled from computed style `style` before, and whether it's ordinary (see [`Builder::remember`]), when its
    /// lengths were all absolute, that's the same `part` of a table, if any, and a button or a select too if this one is
    /// (`fits`).
    pub(crate) fn liked(
        &self,
        (style, fits): (&ComputedStyle, bool),
        part: Option<Part>,
    ) -> Option<(crate::flow::NodeId, bool)> {
        let key = (std::ptr::from_ref(style) as usize, fits);
        let &(_, like) = self.like.iter().flatten().find(|(k, _)| *k == key)?;
        (self.built.boxes.part(like.0) == part).then_some(like)
    }

    /// Remembers that box `n` was styled from computed style `style` alone, as a button's or a select's if it `fits`.
    /// And whether it's an ordinary box: in no columns, with no shape for text to go around, not part of a ruby or of a
    /// custom layout, and with nothing of anchor positioning.
    pub(super) fn remember(&mut self, (style, fits): (&ComputedStyle, bool), n: crate::flow::NodeId, ctx: &LengthCtx) {
        let ordinary = Frag::of(style, ctx) == Frag::default()
            && style.anchoring.is_none()
            && style.shape.is_none()
            && RubyRole::of(style) == RubyRole::None
            && style.custom_layout.is_none()
            && style.display != Display::Layout;
        self.like.rotate_right(1);
        self.like[0] = Some(((std::ptr::from_ref(style) as usize, fits), (n, ordinary)));
    }
}

/// What a `vertical-align` moves.
#[doc(hidden)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AlignOf {
    /// An inline box, whose height isn't known yet.
    Box,
    /// An element of text.
    Text,
}

/// An element's own `vertical-align` (`style`), against its parent's baseline and font (`parent`): for an
/// inline box, with the shares of its height left to when it's sized; for an element of text, worked
/// out in its own font.
#[doc(hidden)]
pub fn own_align(engine: &mut TextEngine, style: &ComputedStyle, parent: &ComputedStyle, what: AlignOf) -> RunAlign {
    let size = parent.font_size;
    let mut a = RunAlign::default();
    match style.vertical_align {
        VerticalAlign::Baseline => {}
        VerticalAlign::Sub => a.raise = -size / 5.0,
        VerticalAlign::Super => a.raise = size / 3.0,
        VerticalAlign::Px(px) => a.raise = px,
        VerticalAlign::Percent(p) => a.raise = p / 100.0 * line_metrics(engine, style).2,
        // Half an x-height of the parent's font above the baseline.
        VerticalAlign::Middle => {
            let font = engine.choose_for(parent).font;
            a.raise = engine.font_edges(font).x_height / 2.0 * size;
            a.ascent = -0.5;
            a.descent = 0.5;
        }
        VerticalAlign::TextTop => {
            a.raise = line_metrics(engine, parent).0;
            a.ascent = -1.0;
        }
        VerticalAlign::TextBottom => {
            a.raise = -line_metrics(engine, parent).1;
            a.descent = 1.0;
        }
        VerticalAlign::Top => a.edge = Edge::Top,
        VerticalAlign::Bottom => a.edge = Edge::Bottom,
    }
    if what == AlignOf::Text && (a.ascent != 0.0 || a.descent != 0.0) {
        // Its box is as tall as its lines, not its letters.
        let (ascent, descent, height) = line_metrics(engine, style);
        let own = crate::text::LineStrut::new(ascent, descent, height);
        a.raise += a.ascent * own.above + a.descent * own.below;
        (a.ascent, a.descent) = (0.0, 0.0);
    }
    a
}

/// The ascent, descent and line height of `s`'s text, in pixels.
pub(crate) fn line_metrics(engine: &mut TextEngine, s: &ComputedStyle) -> (f32, f32, f32) {
    let font = engine.choose_for(s).font;
    let (ascent, descent, line) = engine.metrics(font);
    (ascent * s.font_size, descent * s.font_size, s.line_height_px(line))
}
