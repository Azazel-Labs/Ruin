//! Building the box tree from the document: elements, replaced content, runs of inline text.

use super::*;
use crate::style::computed::{FieldSizing, ScrollbarGutter};
use crate::style::math::Tag;

pub(crate) struct Builder<'a> {
    pub(crate) tree: &'a Tree,
    pub(crate) styles: &'a Styles,
    pub(crate) engine: &'a mut TextEngine,
    pub(crate) viewport: Viewport,
    pub(crate) br: Option<Atom>,
    pub(crate) replaced: Replaced,
    /// MathML's names, in a document with a formula.
    pub(crate) math: Option<crate::style::math::Names>,
    pub(crate) built: &'a mut Built,
    /// Children of the elements being built, innermost last: each element's are on top while it's built.
    pub(crate) kids: Vec<crate::flow::NodeId>,
    /// Reused for every leaf's text.
    pub(crate) scratch: InlineBuilder,
    /// Boxes styled from a computed style, by its address, most recent first: an element sharing one (its
    /// lengths absolute, as each of these is) is styled as the box was, without making or comparing a `ruin::flow`
    /// style again. Pages repeat a few in turn (a card, its label, its value, its button).
    pub(crate) like: [Option<(usize, crate::flow::NodeId)>; LIKE],
    /// The first anonymous text leaf, every one of which has the default style.
    pub(crate) anonymous: Option<crate::flow::NodeId>,
    /// Set while text is read as its block's first line has it, to whether that's in the line's own case.
    pub(crate) first_line: Option<bool>,
}

/// How many computed styles [`Builder::like`] remembers boxes for.
pub(crate) const LIKE: usize = 8;

/// The character an inline box takes in its text: U+FFFC OBJECT REPLACEMENT CHARACTER.
pub(crate) const OBJECT: char = '\u{fffc}';

/// `length` in pixels, when it's not of its containing block's width.
fn px(length: crate::flow::LengthPercentage) -> Option<f32> {
    match length.expand() {
        crate::flow::ExpandedLengthPercentage::Length(px) => Some(px),
        _ => None,
    }
}

/// A new box's `ruin::flow` style: its own, or the one another box has. (Made and moved once per box: boxing the
/// style would allocate for every one.)
#[allow(clippy::large_enum_variant)]
pub(crate) enum Styled {
    Own(crate::flow::Style),
    Like(crate::flow::NodeId),
}

/// Elements whose children aren't laid out: a `canvas` or a `lottie`, whose children are fallback content, an `img`,
/// and an `svg`, whose children are its drawing. And an `input`, whose text box is centered in it top to bottom, as in
/// browsers, whatever its display (a checkbox's or radio button's mark as its style centers it).
#[derive(Clone, Copy)]
pub(crate) struct Replaced {
    pub(crate) canvas: Option<Atom>,
    pub(crate) input: Option<Atom>,
    pub(crate) svg: Option<Atom>,
    pub(crate) lottie: Option<Atom>,
    pub(crate) img: Option<Atom>,
    pub(crate) width: Option<Atom>,
    pub(crate) height: Option<Atom>,
    pub(crate) viewbox: Option<Atom>,
    pub(crate) type_attr: Option<Atom>,
    pub(crate) textarea: Option<Atom>,
    pub(crate) rows: Option<Atom>,
    pub(crate) button: Option<Atom>,
    pub(crate) select: Option<Atom>,
    pub(crate) ruin_text: Option<Atom>,
    pub(crate) spans: SpanNames,
    /// The width of a classic scrollbar, which `overflow: scroll` boxes keep room for (see
    /// [`Layouter::set_scrollbar_width`](crate::layout::Layouter::set_scrollbar_width)).
    pub(crate) scrollbar: f32,
}

impl Replaced {
    pub(crate) fn new(atoms: &Atoms, scrollbar: f32) -> Replaced {
        Replaced {
            canvas: atoms.get("canvas"),
            input: atoms.get("input"),
            svg: atoms.get("svg"),
            lottie: atoms.get("lottie"),
            img: atoms.get("img"),
            width: atoms.get("width"),
            height: atoms.get("height"),
            viewbox: atoms.get("viewbox"),
            type_attr: atoms.get("type"),
            textarea: atoms.get("textarea"),
            rows: atoms.get("rows"),
            button: atoms.get("button"),
            select: atoms.get("select"),
            ruin_text: atoms.get("ruin-text"),
            spans: SpanNames::new(atoms),
            scrollbar,
        }
    }

    /// How much room a classic scrollbar of `style`'s takes: none for `scrollbar-width: none`, which hides it.
    pub(crate) fn gutter(&self, style: &ComputedStyle) -> f32 {
        if style.scrollbar_width == crate::style::computed::ScrollbarWidth::None {
            0.0
        } else {
            self.scrollbar
        }
    }

    /// Keeps room in `style`'s box for its classic scrollbars, if it has them: beside what an `overflow: scroll` box
    /// holds, and with `scrollbar-gutter: stable` whether or not it scrolls down, on both sides for `both-edges`.
    fn gutters(&self, style: &ComputedStyle, t: &mut crate::flow::Style) {
        t.scrollbar_width = self.gutter(style);
        let holds = style.scrollbar_gutter != ScrollbarGutter::Auto && t.scrollbar_width > 0.0;
        // A box that clips by `overflow: clip` alone is no scroll container, and has no scrollbars.
        if !holds || !matches!(style.overflow_y, Overflow::Hidden | Overflow::Auto | Overflow::Scroll) {
            return;
        }
        t.overflow.y = crate::flow::Overflow::Scroll;
        if style.scrollbar_gutter == ScrollbarGutter::BothEdges {
            let other = match style.direction {
                TextDirection::Ltr => &mut t.padding.left,
                TextDirection::Rtl => &mut t.padding.right,
            };
            if let Some(px) = px(*other) {
                *other = crate::flow::LengthPercentage::length(px + t.scrollbar_width);
                // Out of the width its style gives it, as the other side's is.
                if t.box_sizing == crate::flow::BoxSizing::ContentBox
                    && let Some(width) = t.size.width.into_option()
                {
                    t.size.width = crate::flow::Dimension::length((width - t.scrollbar_width).max(0.0));
                }
            }
        }
    }

    /// Whether `node` is an `svg` or a `lottie`, whose size its attributes give when its style doesn't.
    pub(crate) fn sized_by_attributes(&self, tree: &Tree, node: NodeId) -> bool {
        tree.element(node).is_some_and(|e| {
            (self.svg.is_some() && Some(e.tag) == self.svg) || (self.lottie.is_some() && Some(e.tag) == self.lottie)
        })
    }

    /// Whether `node` is an `img`, sized by its image.
    pub(crate) fn is_img(&self, tree: &Tree, node: NodeId) -> bool {
        self.img.is_some() && tree.element(node).is_some_and(|e| Some(e.tag) == self.img)
    }

    /// Whether `node` is a field's text box (`ruin-text`), which holds its value or its placeholder.
    pub(crate) fn is_field_text(&self, tree: &Tree, node: NodeId) -> bool {
        self.ruin_text.is_some() && tree.element(node).is_some_and(|e| Some(e.tag) == self.ruin_text)
    }

    /// Whether `node` is an `input`.
    pub(crate) fn is_input(&self, tree: &Tree, node: NodeId) -> bool {
        self.input.is_some() && tree.element(node).is_some_and(|e| Some(e.tag) == self.input)
    }

    /// Whether `node` is a checkbox or a radio button: an `input` whose mark (`ruin-check`) is centered in it.
    pub(crate) fn is_toggle(&self, tree: &Tree, node: NodeId) -> bool {
        self.is_input(tree, node)
            && tree.element(node).is_some_and(|e| {
                self.type_attr
                    .and_then(|a| e.attr(a))
                    .is_some_and(|t| t.value.eq_ignore_ascii_case("checkbox") || t.value.eq_ignore_ascii_case("radio"))
            })
    }

    /// Whether `node` is an `input` the user types into: neither a toggle, a slider nor a button.
    fn is_text_input(&self, tree: &Tree, node: NodeId) -> bool {
        let other = || {
            let kind = self.type_attr.and_then(|a| tree.element(node)?.attr(a));
            kind.is_some_and(|t| t.value.eq_ignore_ascii_case("range") || is_button_type(&t.value))
        };
        self.is_input(tree, node) && !self.is_toggle(tree, node) && !other()
    }

    /// The width a form control takes where its `width` is `auto`, as in browsers: a text field's 150px, a
    /// textarea's 180px, a slider's 129px, a button's, a file input's or a select's content. Like an `auto` width, it gives way
    /// where it would be stretched: in a column flex container or a grid (`item_stretches_auto_width`).
    /// A checkbox's or radio button's is its style's 13px, which it keeps.
    pub(crate) fn control_width(&self, tree: &Tree, node: NodeId) -> Option<crate::flow::Dimension> {
        let e = tree.element(node)?;
        let tag = Some(e.tag);
        if tag == self.button || tag == self.select {
            Some(crate::flow::Dimension::fit_content())
        } else if tag == self.textarea {
            Some(crate::flow::Dimension::length(180.0))
        } else if self.is_input(tree, node) {
            let kind = self
                .type_attr
                .and_then(|a| e.attr(a))
                .map(|t| t.value.as_str())
                .unwrap_or("");
            if kind.eq_ignore_ascii_case("checkbox") || kind.eq_ignore_ascii_case("radio") {
                Some(crate::flow::Dimension::length(13.0))
            } else if kind.eq_ignore_ascii_case("range") {
                Some(crate::flow::Dimension::length(129.0))
            } else if is_button_type(kind) {
                Some(crate::flow::Dimension::fit_content())
            } else {
                Some(crate::flow::Dimension::length(150.0))
            }
        } else {
            None
        }
    }

    /// Gives a form control whose `width` is `auto` its own ([`Replaced::control_width`]), marked to stretch as an
    /// `auto` one would. Every box of an element, its own or a text leaf of a button's, is styled through it.
    /// `field-sizing: content` gives a text field its text's width instead, and a text area its text's height too.
    pub(crate) fn control_size(&self, tree: &Tree, node: NodeId, style: &ComputedStyle, t: &mut crate::flow::Style) {
        let area = self.textarea.is_some() && tree.element(node).is_some_and(|e| Some(e.tag) == self.textarea);
        let by_text = style.field_sizing == FieldSizing::Content && (area || self.is_text_input(tree, node));
        if area && !by_text && t.size.height.is_auto() {
            // As many lines as its `rows` says.
            let rows = self
                .rows
                .and_then(|a| tree.element(node)?.attr(a))
                .and_then(|r| r.value.trim().parse::<f32>().ok())
                .filter(|&r| r >= 1.0)
                .unwrap_or(2.0)
                .floor();
            // Those lines, whatever `box-sizing` says a height is of.
            let around = match t.box_sizing {
                crate::flow::BoxSizing::ContentBox => 0.0,
                crate::flow::BoxSizing::BorderBox => [t.padding.top, t.padding.bottom, t.border.top, t.border.bottom]
                    .into_iter()
                    .filter_map(px)
                    .sum(),
            };
            t.size.height = crate::flow::Dimension::length(rows * style.line_height_px(1.2) + around);
        }
        if t.size.width.is_auto()
            && let Some(width) = self.control_width(tree, node)
        {
            t.size.width = if by_text {
                crate::flow::Dimension::fit_content()
            } else {
                width
            };
            // A checkbox or radio button keeps its 13px; any other control stretches as an `auto` width would.
            t.item_stretches_auto_width = !self.is_toggle(tree, node);
        }
    }

    /// Says where a form control sits on a line of text, as in browsers: a text field on its text's baseline, with
    /// text or not, and a checkbox, radio button or slider on its bottom border. The rest do as their boxes do: a
    /// button or a select on its label, a textarea on its bottom margin edge.
    pub(crate) fn control_baseline(
        &self,
        tree: &Tree,
        node: NodeId,
        style: &ComputedStyle,
        engine: &mut TextEngine,
        t: &mut crate::flow::Style,
    ) {
        if !style.display.is_inline_box() || !self.is_input(tree, node) {
            return;
        }
        let kind = self.type_attr.and_then(|a| tree.element(node)?.attr(a));
        let slider = kind.is_some_and(|t| t.value.eq_ignore_ascii_case("range"));
        t.line_baseline = if slider || self.is_toggle(tree, node) {
            crate::flow::LineBaseline::BorderBottom
        } else {
            let font = engine.choose_for(style).font;
            let (ascent, descent, _) = engine.metrics(font);
            crate::flow::LineBaseline::BelowMiddle((ascent - descent) / 2.0 * engine.drawn_size(font, style))
        };
    }

    /// Whether `node`'s box is styled apart from others with the same computed style (see [`Builder::like`]).
    pub(crate) fn own_style(&self, tree: &Tree, node: NodeId) -> bool {
        self.sized_by_attributes(tree, node)
            || self.is_input(tree, node)
            || self.is_img(tree, node)
            || self.control_width(tree, node).is_some()
    }

    /// What part of a table `node` is, if it's one: not a replaced element or a field, whatever its display.
    pub(crate) fn table_part(&self, tree: &Tree, styles: &Styles, node: NodeId) -> Option<Part> {
        part_of(tree, styles, node).filter(|_| !self.is(tree, node) && !self.is_input(tree, node))
    }

    pub(crate) fn is(&self, tree: &Tree, node: NodeId) -> bool {
        tree.element(node).is_some_and(|e| {
            Some(e.tag) == self.canvas
                || (self.svg.is_some() && Some(e.tag) == self.svg)
                || (self.lottie.is_some() && Some(e.tag) == self.lottie)
                || (self.img.is_some() && Some(e.tag) == self.img)
        })
    }

    /// The element's `ruin::flow` style. An svg takes its size from its `width` and `height` attributes where CSS
    /// leaves it auto, and its aspect ratio from its `viewBox`; without either, it's 300 by 150, as in browsers.
    /// A lottie sizes the same way, without a viewBox (its animation fits in whatever box it gets). An img takes
    /// its size from its `width` and `height` attributes, then from its image's natural size
    /// ([`Styles::natural_sizes`]), and its aspect ratio from the image (or both attributes); one with neither is
    /// empty.
    pub(crate) fn style(
        &self,
        tree: &Tree,
        node: NodeId,
        styles: &Styles,
        style: &ComputedStyle,
        ctx: &LengthCtx,
        rel: &mut Relative,
    ) -> crate::flow::Style {
        let mut t = to_flow(style, ctx, node, rel, styles.layout_samples.of(node));
        self.gutters(style, &mut t);
        if styles.skips.skips(node, style) {
            skipped_size(styles, node, style, &mut t);
        }
        if self.is_img(tree, node) {
            self.img_size(tree, node, styles.natural_sizes.get(&node).copied(), &mut t);
            return t;
        }
        self.control_size(tree, node, style, &mut t);
        if self.is_input(tree, node)
            && matches!(t.display, crate::flow::Display::Block | crate::flow::Display::FlowRoot)
        {
            t.display = crate::flow::Display::Flex;
            // A checkbox's or radio button's mark stays where its style puts it, centered unless restyled; a text
            // field's text box fills its width, centered top to bottom.
            if !self.is_toggle(tree, node) {
                t.flex_direction = crate::flow::FlexDirection::Column;
                t.justify_content = crate::flow::AlignContent::CENTER;
                t.align_items = crate::flow::AlignItems::STRETCH;
            }
        }
        let Some(e) = tree.element(node).filter(|_| self.sized_by_attributes(tree, node)) else {
            return t;
        };
        let attr = |a: Option<Atom>| a.and_then(|a| e.attr(a)).map(|a| a.value.as_str());
        let ratio = attr(self.viewbox).filter(|_| Some(e.tag) == self.svg).and_then(|v| {
            let n: Vec<f32> = v
                .split(|c: char| c.is_ascii_whitespace() || c == ',')
                .filter(|s| !s.is_empty())
                .map(|s| s.parse().ok())
                .collect::<Option<_>>()?;
            (n.len() == 4 && n[2] > 0.0 && n[3] > 0.0).then(|| n[2] / n[3])
        });
        for (size, a, fallback) in [
            (&mut t.size.width, self.width, 300.0),
            (&mut t.size.height, self.height, 150.0),
        ] {
            if size.is_auto() {
                match attr(a).and_then(svg_length) {
                    Some(d) => *size = d,
                    None if ratio.is_none() => *size = crate::flow::Dimension::length(fallback),
                    None => {}
                }
            }
        }
        if t.aspect_ratio.is_none() && !(definite(t.size.width) && definite(t.size.height)) {
            t.aspect_ratio = ratio;
        }
        t
    }
}

/// Has a box whose content is left out (see [`Skips`](crate::style::computed::Skips)) laid out as size containment
/// has it: as big as its style says its content is, or as its content was.
fn skipped_size(styles: &Styles, node: NodeId, style: &ComputedStyle, t: &mut crate::flow::Style) {
    t.contain = t.contain | crate::flow::Contain::INLINE_SIZE | crate::flow::Contain::BLOCK_SIZE;
    let skipping = style.skipping();
    let was = |axis: usize| {
        skipping
            .remembers(axis)
            .then(|| styles.skips.size(node, axis))
            .flatten()
    };
    if let Some(w) = was(0) {
        t.contain_intrinsic.width = w;
    }
    if let Some(h) = was(1) {
        t.contain_intrinsic.height = h;
    }
}

impl Replaced {
    /// An img's size where CSS leaves it auto (see [`Replaced::style`]).
    pub(crate) fn img_size(&self, tree: &Tree, node: NodeId, natural: Option<(f32, f32)>, t: &mut crate::flow::Style) {
        let value = |a: Option<Atom>| {
            let e = tree.element(node)?;
            a.and_then(|a| e.attr(a)).map(|a| a.value.as_str())
        };
        let (vw, vh) = (value(self.width), value(self.height));
        let (aw, ah) = (vw.and_then(svg_length), vh.and_then(svg_length));
        // Pixels, not percentages, give a ratio.
        let px = |v: Option<&str>| {
            v.filter(|v| !v.trim().ends_with('%'))
                .and_then(|v| v.trim().trim_end_matches("px").trim().parse::<f32>().ok())
        };
        let ratio = natural
            .filter(|&(w, h)| w > 0.0 && h > 0.0)
            .map(|(w, h)| w / h)
            .or_else(|| match (px(vw), px(vh)) {
                (Some(w), Some(h)) if w > 0.0 && h > 0.0 => Some(w / h),
                _ => None,
            });
        if t.size.width.is_auto()
            && let Some(w) = aw
        {
            t.size.width = w;
        }
        if t.size.height.is_auto()
            && let Some(h) = ah
        {
            t.size.height = h;
        }
        if t.size.width.is_auto() && t.size.height.is_auto() {
            let (w, h) = natural.unwrap_or((0.0, 0.0));
            t.size.width = crate::flow::Dimension::length(w);
            t.size.height = crate::flow::Dimension::length(h);
        }
        if t.aspect_ratio.is_none() && !(definite(t.size.width) && definite(t.size.height)) {
            t.aspect_ratio = ratio;
        }
    }
}

/// Whether a `ruin::flow` size is given (a length or a percentage), not auto.
pub(crate) fn definite(d: crate::flow::Dimension) -> bool {
    !d.is_auto()
}

/// An svg's `width` or `height`: a number of pixels, with or without `px`, or a percentage.
pub(crate) fn svg_length(v: &str) -> Option<crate::flow::Dimension> {
    let v = v.trim();
    if let Some(p) = v.strip_suffix('%') {
        return p
            .trim()
            .parse::<f32>()
            .ok()
            .map(|p| crate::flow::Dimension::percent(p / 100.0));
    }
    let n: f32 = v.strip_suffix("px").unwrap_or(v).trim().parse().ok()?;
    (n >= 0.0).then(|| crate::flow::Dimension::length(n))
}

impl Builder<'_> {
    /// Builds the `ruin::flow` node for a rendered element, or `None` for text and `display: none`. Inline elements
    /// that get here (at the root, or as flex and grid items) are block-level.
    pub(crate) fn element(&mut self, node: NodeId) -> Option<crate::flow::NodeId> {
        let replaced = self.replaced.is(self.tree, node);
        let style = self.styles.get(node)?;
        if style.display == Display::None {
            return None;
        }
        // What's in it isn't laid out, though the box is.
        let skipped = self.styles.skips.skips(node, style);
        let first_leaf = self.built.leaves.len() as u32;
        // Its anchor names go before its descendants', in tree order.
        let anchors_at = self.built.boxes.anchor_mark();
        self.built.info[node.index()].marker = None;
        if let Some(marker) = self.tree.generated(node)[2]
            && self
                .styles
                .get(marker)
                .is_some_and(|s| s.marker == Some(crate::style::lists::Position::Outside))
            && let Some(flow) = self.element(marker)
            && let Kind::TextBox(_, leaf) = self.built.boxes.kind(flow)
        {
            self.built.info[node.index()].marker = Some(leaf);
            self.built.marked.push(node.index() as u32);
        }
        let inline_runs = style.display.lays_out_text();
        let part = self.replaced.table_part(self.tree, self.styles, node);
        let holds_cells = part.is_some_and(Part::holds_parts);
        let place = flex_place(style).filter(|_| !self.built.plain_flex);
        let base = self.kids.len();
        let mut run: Option<(NodeId, NodeId)> = None;
        let mut blocks = false;
        for child in self.tree.rendered(node) {
            if replaced || skipped || part == Some(Part::Column) {
                break;
            }
            let child_style = self.styles.get(child);
            if child_style.is_some_and(|s| s.marker == Some(crate::style::lists::Position::Outside)) {
                continue;
            }
            let is_text = matches!(&self.tree.node(child).kind, NodeKind::Text(_));
            // A replaced element made inline is part of a text run, as an inline box. So is a float after some of
            // the text, beside the line it's in (see `View::place_floats`); one before it all goes first.
            let is_inline = child_style.is_some_and(|s| self.replaced.joins_runs(self.tree, child, s));
            let holds = if is_inline && inline_runs {
                self.holds(child)
            } else {
                Among::Text
            };
            let floated = inline_runs && child_style.is_some_and(floats) && run.is_some_and(|r| !self.blank(r));
            if is_text || floated || (is_inline && inline_runs && holds != Among::Blocks) {
                run = Some((run.map_or(child, |r| r.0), child));
                blocks |= floated || holds == Among::Floats;
                continue;
            }
            if child_style.is_none_or(|s| s.display == Display::None) {
                continue;
            }
            blocks = true;
            self.flush(node, run.take());
            if let Some(n) = self.element(child) {
                self.kids.push(n);
            }
        }
        let ctx = style.length_ctx(self.styles.root, (self.viewport.width, self.viewport.height));
        let mut rel = Relative::default();
        // A block of nothing but inline content is that content's leaf. (Not when it scrolls or clips: `ruin::flow`
        // lays out scroll containers' contents its own way.)
        let visible = style.overflow_x == Overflow::Visible && style.overflow_y == Overflow::Visible;
        // Nor when it lays its content out in columns: the text is its child, moved into them.
        let frag = Frag::of(style, &ctx);
        self.built.multicol |= frag.columns.is_some();
        self.built.boxes.set_frag(node.index(), frag);
        self.built.set_float_shape(node, style, &ctx);
        // Text alone in a formula is a box of its parts only where MathML has text: in an `mi`, an `mo`.
        #[cfg(feature = "math")]
        let texts = {
            let math = self
                .math
                .as_ref()
                .and_then(|names| MathSpec::of(names, self.tree, node, style, &ctx, self.engine));
            let texts = math.as_ref().is_none_or(MathSpec::holds_text);
            self.built.boxes.set_math(node.index(), math);
            texts
        };
        #[cfg(not(feature = "math"))]
        let texts = true;
        if !blocks
            && texts
            && !holds_cells
            && (inline_runs || place.is_some())
            && visible
            && frag.columns.is_none()
            && let Some(run) = run
            && let Some(c) = self.leaf_content(node, run)
        {
            // A box whose layout is animated has a style of its own, shared with none.
            let samples = self.styles.layout_samples.of(node);
            // So has a form control's, whose width is its element's.
            let control = self.replaced.control_width(self.tree, node).is_some();
            let (styled, key) = match self.liked(style, part).filter(|_| samples.is_empty() && !control) {
                Some(like) => (Styled::Like(like), None),
                None => {
                    let mut ts = to_flow(style, &ctx, node, &mut rel, samples);
                    self.replaced.gutters(style, &mut ts);
                    self.replaced.control_size(self.tree, node, style, &mut ts);
                    self.fit_part(node, part, style, &ctx, &mut ts);
                    let tries = tries_of(style, &ts, &ctx, node, &mut rel);
                    self.built
                        .boxes
                        .set_calcs(node.index(), &ctx, &rel.calcs, style.position_anchor());
                    self.built.boxes.set_tries(node.index(), tries);
                    if rel.viewport {
                        self.built.uses_viewport(node);
                    }
                    let alone =
                        absolute(&rel) && samples.is_empty() && !control && style.position_try_fallbacks().is_empty();
                    (Styled::Own(ts), alone.then_some(style))
                }
            };
            let n = self.new_leaf(node, run, c, styled, |leaf| Kind::TextBox(node, leaf));
            if let Some(leaf) = self.built.leaves.last_mut() {
                leaf.place = place;
            }
            // Its inline boxes add leaves of their own after it.
            self.objects(n);
            self.set_part(n, node, part, style, &ctx);
            if let Some(style) = key {
                self.remember(style, n);
            }
            if let Some(info) = self.built.info.get_mut(node.index()) {
                info.flow = Some(n);
                info.display = Some(style.display);
                info.marker_position = style.marker;
                info.white_space = Some(style.white_space);
                info.floated = lifted_out(style);
                info.text_box_trim = style.text_box.trim;
                info.leaves = first_leaf..self.built.leaves.len() as u32;
                self.built.vertical |= style.writing_mode.is_vertical();
                info.flex_text = place.is_some();
            }
            self.built.boxes.name_anchor(anchors_at, n, style.anchor_names());
            self.built.boxes.scope_anchors(n, style.anchor_scope());
            self.built.boxes.set_anchor_area(node.index(), Area::of(style));
            self.built.boxes.set_ruby(node.index(), RubyRole::of(style));
            self.built.set_custom(node, style, &ctx);
            self.built.boxes.set_default_anchor(node, n, style);
            return Some(n);
        }
        self.flush(node, run.take());
        self.table_kids(style, part, base);

        let strut = !skipped && self.built.info[node.index()].marker.is_some() && self.kids.len() == base;
        // An empty field's text box is a line of its text tall, on that line's baseline, as with text in it: emptying
        // a field moves nothing (its carets are out of flow).
        let blank_field = !skipped
            && self.replaced.is_field_text(self.tree, node)
            && self.kids[base..].iter().all(|&k| self.built.boxes.out_of_flow(k));
        let strut = strut || blank_field;
        let sized = skipped
            || self.replaced.own_style(self.tree, node)
            || strut
            || !self.styles.layout_samples.of(node).is_empty();
        let n = match self.liked(style, part).filter(|_| !sized) {
            Some(like) => self
                .built
                .boxes
                .node_like(like, Kind::Element(node), &self.kids[base..]),
            None => {
                let mut ts = self.replaced.style(self.tree, node, self.styles, style, &ctx, &mut rel);
                self.replaced
                    .control_baseline(self.tree, node, style, self.engine, &mut ts);
                self.fit_part(node, part, style, &ctx, &mut ts);
                let above = strut
                    .then(|| markers::empty_strut(style, self.engine, &mut ts))
                    .flatten();
                let tries = tries_of(style, &ts, &ctx, node, &mut rel);
                self.built
                    .boxes
                    .set_calcs(node.index(), &ctx, &rel.calcs, style.position_anchor());
                self.built.boxes.set_tries(node.index(), tries);
                if rel.viewport {
                    self.built.uses_viewport(node);
                }
                let n = self.built.boxes.node(ts, Kind::Element(node), &self.kids[base..]);
                if blank_field {
                    self.built.boxes.set_strut(n, above);
                }
                if absolute(&rel) && !sized && style.position_try_fallbacks().is_empty() {
                    self.remember(style, n);
                }
                n
            }
        };
        self.kids.truncate(base);
        self.set_part(n, node, part, style, &ctx);
        if let Some(info) = self.built.info.get_mut(node.index()) {
            info.flow = Some(n);
            info.display = Some(style.display);
            info.marker_position = style.marker;
            info.white_space = Some(style.white_space);
            info.floated = lifted_out(style);
            info.text_box_trim = style.text_box.trim;
            info.leaves = first_leaf..self.built.leaves.len() as u32;
            self.built.vertical |= style.writing_mode.is_vertical();
            info.flex_text = place.is_some();
            info.skipped = skipped;
        }
        self.built.boxes.name_anchor(anchors_at, n, style.anchor_names());
        self.built.boxes.scope_anchors(n, style.anchor_scope());
        self.built.boxes.set_anchor_area(node.index(), Area::of(style));
        self.built.boxes.set_ruby(node.index(), RubyRole::of(style));
        self.built.set_custom(node, style, &ctx);
        self.built.boxes.set_default_anchor(node, n, style);
        Some(n)
    }

    /// Turns a run of inline content into an anonymous text leaf, unless it is only collapsible whitespace.
    pub(crate) fn flush(&mut self, owner: NodeId, run: Option<(NodeId, NodeId)>) {
        let Some(run) = run else { return };
        // Between a table's parts, white space is dropped however it's kept in text.
        if self.styles.get(owner).is_some_and(|s| s.display.holds_cells()) && self.only_space(run) {
            return;
        }
        let Some(c) = self.leaf_content(owner, run) else {
            // No text for its floats to be beside: they're boxes of the block, in their inline elements' own if they're
            // in some, which `position: relative` and the like apply to.
            if !std::mem::take(&mut self.scratch.floats).is_empty() {
                let mut next = Some(run.0);
                while let Some(n) = next {
                    next = (n != run.1).then(|| self.tree.next_rendered(n)).flatten();
                    let floated = self.styles.get(n).is_some_and(floats) || self.holds(n) == Among::Floats;
                    if floated && let Some(n) = self.element(n) {
                        self.kids.push(n);
                    }
                }
            }
            return;
        };
        let styled = match self.anonymous {
            Some(like) => Styled::Like(like),
            None => Styled::Own(crate::flow::Style::default()),
        };
        let n = self.new_leaf(owner, run, c, styled, Kind::Text);
        self.objects(n);
        self.anonymous.get_or_insert(n);
        self.kids.push(n);
    }

    /// Makes the boxes of the inline boxes in the text of leaf `n`, just made, its children, and after them those of
    /// the floats in it.
    pub(crate) fn objects(&mut self, n: crate::flow::NodeId) {
        if self.scratch.objects.is_empty() && self.scratch.floats.is_empty() {
            return;
        }
        let mut objects = std::mem::take(&mut self.scratch.objects);
        objects.extend(self.scratch.floats.drain(..).map(|f| f.0));
        let base = self.kids.len();
        for &o in &objects {
            let k = if self.stray_part(o) {
                self.inline_table(o)
            } else {
                self.element(o)
            };
            self.kids.extend(k);
        }
        self.built.boxes.set_children(n, &self.kids[base..]);
        self.kids.truncate(base);
        objects.clear();
        self.scratch.objects = objects;
    }

    /// A box styled from computed style `style` before, when its lengths were all absolute, that's the same `part` of a
    /// table, if any.
    pub(crate) fn liked(&self, style: &ComputedStyle, part: Option<Part>) -> Option<crate::flow::NodeId> {
        let key = std::ptr::from_ref(style) as usize;
        let (_, n) = self.like.iter().flatten().find(|(k, _)| *k == key)?;
        (self.built.boxes.part(*n) == part).then_some(*n)
    }

    /// Remembers that box `n` was styled from computed style `style` alone.
    pub(crate) fn remember(&mut self, style: &ComputedStyle, n: crate::flow::NodeId) {
        self.like.rotate_right(1);
        self.like[0] = Some((std::ptr::from_ref(style) as usize, n));
    }

    /// Makes a text leaf of `run` with its `ruin::flow` node, styled `style` and standing for `kind(leaf)`.
    pub(crate) fn new_leaf(
        &mut self,
        owner: NodeId,
        run: (NodeId, NodeId),
        c: LeafContent,
        style: Styled,
        kind: impl FnOnce(u32) -> Kind,
    ) -> crate::flow::NodeId {
        let leaf = self.built.leaves.len();
        if let Some(first) = &c.first {
            self.mark(first.node, leaf as u32);
        }
        let mut next = Some(run.0);
        while let Some(n) = next {
            next = (n != run.1).then(|| self.tree.next_rendered(n)).flatten();
            if self.in_run(owner, n) {
                self.mark(n, leaf as u32);
            }
        }
        let n = match style {
            Styled::Own(style) => self.built.boxes.leaf(style, kind(leaf as u32)),
            Styled::Like(like) => self.built.boxes.leaf_like(like, kind(leaf as u32)),
        };
        self.built.leaves.push(Leaf {
            owner,
            node: n,
            run,
            content: c.content,
            stale: false,
            wrap: c.wrap,
            words: c.words,
            align: c.align,
            metrics: c.metrics,
            base_rtl: c.base_rtl,
            max_lines: c.max_lines,
            fit: c.fit,
            wrap_style: c.wrap_style,
            floats: c.floats,
            room: None,
            min_content: None,
            unwrapped: None,
            unwrapped_size: (0.0, 0.0, 0),
            fresh: false,
            cached: false,
            retired: [None, None],
            cache: Measures::NONE,
            place: None,
            walked: Walked::NONE,
            read: NO_TEXT,
            dead: false,
            bands: None,
            first: c.first,
            #[cfg(feature = "math")]
            stretched: false,
        });
        n
    }

    /// Whether `node`, a child of `owner`, is inline content that joins a leaf: text, or an inline element
    /// unless `owner` lays its children out as flex or grid items.
    pub(crate) fn in_run(&self, owner: NodeId, node: NodeId) -> bool {
        match &self.tree.node(node).kind {
            NodeKind::Text(_) => true,
            NodeKind::Element(_) => {
                let inline_runs = self.styles.get(owner).is_some_and(|s| s.display.lays_out_text());
                let joins = |s| {
                    floats(s) || (self.replaced.joins_runs(self.tree, node, s) && self.holds(node) != Among::Blocks)
                };
                inline_runs && self.styles.get(node).is_some_and(joins)
            }
            NodeKind::Document => false,
        }
    }

    /// What inline element `node` holds among the inline content in it, in it or in an inline element in it. One
    /// with a block or an absolutely positioned box is laid out as a block of its own, the text before and after the
    /// box on lines of their own around it, as browsers split an inline box around a block in it. Read as text, the
    /// box would get no box at all.
    pub(crate) fn holds(&self, node: NodeId) -> Among {
        let Some(style) = self.styles.get(node) else {
            return Among::Text;
        };
        if !style.display.is_inline() || self.replaced.is(self.tree, node) {
            return Among::Text;
        }
        let mut holds = Among::Text;
        for child in self.tree.rendered(node) {
            let NodeKind::Element(e) = &self.tree.node(child).kind else {
                continue;
            };
            let found = match self.styles.get(child) {
                Some(s) if s.display == Display::None || Some(e.tag) == self.br => Among::Text,
                // Those are in an inline table there.
                Some(_) if self.stray_part(child) => Among::Text,
                Some(s) if floats(s) => Among::Floats,
                Some(s) if !self.replaced.joins_runs(self.tree, child, s) => Among::Blocks,
                Some(_) => self.holds(child),
                None => Among::Text,
            };
            if found == Among::Blocks {
                return found;
            }
            if found == Among::Floats {
                holds = found;
            }
        }
        holds
    }

    /// Whether the run of siblings `run` is nothing but white space that collapses.
    fn blank(&self, run: (NodeId, NodeId)) -> bool {
        let mut next = Some(run.0);
        while let Some(n) = next {
            next = (n != run.1).then(|| self.tree.next_rendered(n)).flatten();
            let collapses = || {
                let owner = self.tree.node(n).parent().and_then(|p| self.styles.get(p));
                owner.is_none_or(|s| {
                    matches!(
                        s.white_space.collapse,
                        WhiteSpaceCollapse::Collapse | WhiteSpaceCollapse::Discard
                    )
                })
            };
            match &self.tree.node(n).kind {
                NodeKind::Text(t) if t.bytes().all(|c| matches!(c, b' ' | b'\t' | b'\n' | b'\r')) && collapses() => {}
                NodeKind::Element(_) if self.styles.get(n).is_none_or(|s| s.display == Display::None) => {}
                _ => return false,
            }
        }
        true
    }

    /// The text of a leaf made of `run`, or `None` if it's only collapsible whitespace.
    pub(crate) fn inline_text(&mut self, owner: NodeId, run: (NodeId, NodeId)) -> Option<Arc<InlineText>> {
        let style = self.styles.get(owner).expect("owner style");
        let mut b = std::mem::take(&mut self.scratch);
        b.clear();
        let mut next = Some(run.0);
        while let Some(n) = next {
            next = (n != run.1).then(|| self.tree.next_rendered(n)).flatten();
            if self.in_run(owner, n) {
                self.inline(n, owner, &mut b);
            }
        }
        // Copied into a spare content: the builder keeps its buffers for the next leaf.
        let mut content = self.spare_content();
        let c = Arc::get_mut(&mut content).expect("not shared");
        b.finish_into(&mut c.runs);
        let token = self
            .math
            .as_ref()
            .filter(|_| style.display.inner() == Display::Math)
            .and_then(|names| names.tag(self.tree.element(owner)?))
            .filter(|t| t.holds_text());
        let italic = style.text_transform == TextTransform::MathAuto;
        if (italic || token == Some(Tag::Operator)) && c.runs.len() == 1 {
            math_letter(&mut b, &mut c.runs[0], italic);
        }
        let first = style.text_spacing().indent != 0.0 && self.leads(owner, run.0, false);
        spacing::indent(&mut c.runs, &b.text, style, first);
        let blank = b.text.is_empty();
        c.text.clear();
        c.text.push_str(&b.text);
        c.run_styles.clear();
        c.run_styles.extend_from_slice(&b.styles);
        c.spans.clear();
        c.spans.extend_from_slice(&b.spans);
        self.scratch = b;
        if blank {
            self.built.spare.push_front(content);
            return None;
        }
        Some(content)
    }

    /// Whether `owner` is a part of a formula that holds text.
    fn is_token(&self, owner: NodeId, style: &ComputedStyle) -> bool {
        cfg!(feature = "math")
            && style.display.inner() == Display::Math
            && self
                .math
                .as_ref()
                .and_then(|names| names.tag(self.tree.element(owner)?))
                .is_some_and(|t| t.holds_text())
    }

    /// The strut of lines in a block styled `style`.
    pub(crate) fn strut(&mut self, style: &ComputedStyle) -> crate::text::LineStrut {
        let choice = self.engine.choose_for(style);
        let (ascent, descent, natural) = self.engine.metrics(choice.font);
        let size = self.engine.drawn_size(choice.font, style);
        crate::text::LineStrut::new(
            ascent * size,
            descent * size,
            style.line_height_at(natural, size),
        )
    }

    /// The text and settings of a leaf made of `run`, or `None` if it's only collapsible whitespace.
    pub(crate) fn leaf_content(&mut self, owner: NodeId, run: (NodeId, NodeId)) -> Option<LeafContent> {
        let content = self.inline_text(owner, run)?;
        let style = self.styles.get(owner).expect("owner style");
        let token = self.is_token(owner, style);
        let strut = self.strut(style);
        let trim = if token {
            // A formula's parts are as tall as their ink, which MathML spaces them by.
            let ink = Some(crate::text::TrimEdge::Ink { fallback: 0.0 });
            crate::text::LineTrim { start: ink, end: ink }
        } else {
            let choice = self.engine.choose_for(style);
            self.leaf_trim(owner, run, choice.font)
        };
        let floats = &self.scratch.floats;
        let floats = (!floats.is_empty()).then(|| floats.iter().map(|f| f.1 as u32).collect());
        let style = self.styles.get(owner).expect("owner style");
        let c = LeafContent {
            content,
            wrap: style.white_space.wrap && !token,
            words: Words::of(style),
            // Lines are set left to right: a right-to-left line starts at the right. A ruby's bases and its
            // annotations are placed in their columns by `ruby-align` (see `boxes::ruby`).
            align: ruby_align(style).unwrap_or_else(|| spacing::line_align(style)),
            wrap_style: spacing::wrap_style(style),
            metrics: crate::text::LineMetrics {
                // Each run has its own, or its fonts' for `normal`.
                height: None,
                strut: Some(strut),
                trim,
            },
            base_rtl: style.direction == TextDirection::Rtl,
            max_lines: style.line_clamp,
            fit: text_fit(style),
            first: None,
            floats,
        };
        Some(if token { c } else { self.with_first_line(owner, run, c) })
    }

    /// A leaf content to fill: a spare one nothing else holds, or a new one. One still held goes to the back, and
    /// the spares grow until the oldest are let go by the time they come round.
    pub(crate) fn spare_content(&mut self) -> Arc<InlineText> {
        match self.built.spare.pop_front() {
            Some(c) if Arc::strong_count(&c) == 1 && Arc::weak_count(&c) == 0 => c,
            Some(c) => {
                self.built.spare.push_back(c);
                Arc::default()
            }
            None => Arc::default(),
        }
    }

    /// Leaf `l`'s content when only the characters of its text changed, made without reading its run again: when
    /// nothing was restyled, and the leaf is one text node set in one run whose new text no white-space rule
    /// changes (see [`plain_text`]). It's the old content with the new text, as [`Builder::leaf_content`] would
    /// make it. `None` otherwise.
    pub(crate) fn retexted(&mut self, l: usize) -> Option<LeafContent> {
        if self.built.restyled {
            return None;
        }
        let leaf = &self.built.leaves[l];
        let (first, last) = leaf.run;
        let NodeKind::Text(t) = &self.tree.node(first).kind else {
            return None;
        };
        let old = &leaf.content;
        if first != last
            || leaf.first.is_some()
            || self.tree.laid_text(first).1 != 0
            || old.runs.len() != 1
            || old.run_styles.len() != 1
            || !old.spans.is_empty()
            || !plain_text(t.as_bytes())
            // A minus, in a formula (see `Builder::leaf_content`).
            || &**t == "-"
        {
            return None;
        }
        let (run, style) = (old.runs[0].clone(), old.run_styles[0].clone());
        // Text drawn in another case, or with its spaces discarded, is made by reading it again.
        if self
            .styles
            .get(style.node)
            .is_none_or(|s| small_caps::rewrites(s) || s.white_space.collapse == WhiteSpaceCollapse::Discard)
        {
            return None;
        }
        let (wrap, words, align, metrics, base_rtl, max_lines, fit, wrap_style) = (
            leaf.wrap,
            leaf.words,
            leaf.align,
            leaf.metrics,
            leaf.base_rtl,
            leaf.max_lines,
            leaf.fit,
            leaf.wrap_style,
        );
        let floats = leaf.floats.clone();
        let mut content = self.spare_content();
        let c = Arc::get_mut(&mut content).expect("not shared");
        c.text.clear();
        c.text.push_small(t);
        c.runs.clear();
        c.runs.push(TextRun {
            range: 0..t.len(),
            ..run
        });
        c.run_styles.clear();
        c.run_styles.push(style);
        c.spans.clear();
        #[cfg(test)]
        {
            self.built.retexted += 1;
        }
        Some(LeafContent {
            content,
            wrap,
            words,
            align,
            metrics,
            base_rtl,
            max_lines,
            fit,
            wrap_style,
            first: None,
            floats,
        })
    }

    /// Records that inline content (a node of a leaf's run, and what [`Builder::inline`] reads of it) is in
    /// `leaf`.
    pub(crate) fn mark(&mut self, node: NodeId, leaf: u32) {
        // A float is a box of its own.
        if self.styles.get(node).is_some_and(floats) {
            return;
        }
        if let Some(info) = self.built.info.get_mut(node.index()) {
            info.leaf = Some(leaf);
        }
        let NodeKind::Element(e) = &self.tree.node(node).kind else {
            return;
        };
        let Some(style) = self.styles.get(node) else { return };
        if let Some(info) = self.built.info.get_mut(node.index()) {
            info.display = Some(style.display);
            info.marker_position = style.marker;
            info.white_space = Some(style.white_space);
            info.floated = lifted_out(style);
        }
        // What's in an inline box is its own, not the text's, as is a replaced element's, and a table's part.
        if style.display == Display::None
            || self.stray_part(node)
            || style.display.is_inline_box()
            || Some(e.tag) == self.br
            || self.replaced.is(self.tree, node)
        {
            return;
        }
        if let Some(line) = self.tree.generated(node)[crate::dom::LINE] {
            self.mark(line, leaf);
        }
        for child in self.tree.rendered(node) {
            self.mark(child, leaf);
        }
    }

    /// Appends one inline-level node (text or an inline element) to the leaf being built.
    pub(crate) fn inline(&mut self, node: NodeId, parent: NodeId, b: &mut InlineBuilder) {
        match &self.tree.node(node).kind {
            NodeKind::Text(_) => {
                let (t, letter) = self.tree.laid_text(node);
                if letter > 0 {
                    if t.is_empty() {
                        return;
                    }
                    // The rest of the first word, wherever its letter is.
                    b.in_word = !t.starts_with(char::is_whitespace);
                }
                let from = self.styling(parent);
                let style = self.styles.get(from).expect("parent style");
                let mut s = self.run_style(from, style);
                s.0.align = b.align;
                let (_, made) = small_caps(style, s.0.font, self.engine);
                let case = match self.first_line {
                    // Where the first line's own case would make the text longer or shorter.
                    Some(false) => self
                        .styles
                        .get(parent)
                        .map_or(style.text_transform, |s| s.text_transform),
                    _ => style.text_transform,
                };
                b.text(t, style.white_space, case, made, s);
            }
            NodeKind::Element(e) => {
                let Some(style) = self.styles.get(node) else { return };
                if style.display == Display::None {
                    return;
                }
                if floats(style) {
                    b.floats.push((node, b.text.len()));
                    return;
                }
                let around = self.styling(parent);
                if Some(e.tag) == self.br {
                    let parent_style = self.styles.get(around).expect("parent style");
                    let mut s = self.run_style(around, parent_style);
                    s.0.align = b.align;
                    b.line_break(s);
                    return;
                }
                // An inline box is one object in the text, a box of its own laid out where the text puts it. So is
                // an inline replaced element (an `img`, `svg`, `canvas` or `lottie` made `inline`).
                if style.display.is_inline_box() || self.replaced.is(self.tree, node) {
                    let parent_style = self.styles.get(around).expect("parent style");
                    let mut s = self.run_style(around, parent_style);
                    s.0.align = b.align.within(self.own_align(style, parent_style, true));
                    b.inline_box(node, s);
                    return;
                }
                let (start, outer) = (b.text.len(), b.align);
                let own = self.styles.get(self.styling(node)).unwrap_or(style);
                if own.vertical_align != VerticalAlign::Baseline {
                    let parent_style = self.styles.get(around).expect("parent style");
                    b.align = outer.within(self.own_align(own, parent_style, false));
                }
                let [before, after] = self.inline_edges(node, style);
                // Before those of the elements in it, whose backgrounds go over its own.
                let span = b.spans.len();
                b.spans.push(InlineSpan {
                    node,
                    range: start..start,
                });
                if before != 0.0 {
                    b.edge(false, before);
                }
                let mut next = self.tree.rendered(node).next();
                while let Some(child) = next {
                    let mut last = child;
                    if self.stray_part(child) {
                        // An anonymous inline table, of these and those after them.
                        last = self.strays_after(child);
                        let mut s = self.run_style(node, style);
                        s.0.align = b.align;
                        b.inline_box(child, s);
                    } else {
                        self.inline(child, node, b);
                    }
                    next = self.tree.next_rendered(last);
                }
                if after != 0.0 {
                    b.edge(true, after);
                }
                b.align = outer;
                b.spans[span].range = start.min(b.text.len())..b.text.len();
            }
            NodeKind::Document => {}
        }
    }

    pub(crate) fn run_style(&mut self, node: NodeId, style: &ComputedStyle) -> (RunStyle, f32) {
        let choice = self.engine.choose_for(style);
        let size = self.engine.drawn_size(choice.font, style);
        let run = RunStyle {
            node,
            font: choice.font,
            later: choice.later,
            synthetic_italic: choice.synthetic_italic,
            spaces: match (style.white_space.collapse, style.white_space.wrap) {
                (WhiteSpaceCollapse::BreakSpaces, true) => crate::text::SpaceHandling::BreakSpaces,
                (
                    WhiteSpaceCollapse::Preserve | WhiteSpaceCollapse::PreserveSpaces | WhiteSpaceCollapse::BreakSpaces,
                    false,
                ) => crate::text::SpaceHandling::Preserve,
                _ => crate::text::SpaceHandling::Hang,
            },
            spacing: spacing::run_spacing(style),
            letter_spacing: style.letter_spacing,
            emoji: style.font_controls().emoji,
            features: font_features(style, choice.font, self.engine),
            line_height: match style.line_height {
                crate::style::computed::LineHeight::Normal => None,
                _ => Some(style.lh()),
            },
            align: RunAlign::default(),
        };
        (run, size)
    }

    /// What an inline element (`style`) puts before and after its text, in logical order: its margin, border and
    /// padding at its inline start and end. Percentages are of nothing, as the text is built before its width is
    /// known.
    fn inline_edges(&self, node: NodeId, style: &ComputedStyle) -> [f32; 2] {
        let ctx = style.length_ctx(self.styles.root, (self.viewport.width, self.viewport.height));
        let samples = &self.styles.layout_samples;
        let side = |i: usize| {
            let margin = match style.margin[i] {
                LengthAuto::Length(l) => l.resolve(0.0, &ctx),
                LengthAuto::Auto => 0.0,
            };
            let margin = samples.px(node, MARGINS[i], Some(margin), 0.0, &ctx).unwrap_or(0.0);
            let padding = style.padding[i].resolve(0.0, &ctx);
            let padding = samples.px(node, PADDINGS[i], Some(padding), 0.0, &ctx).unwrap_or(0.0);
            margin + style.border_px(i, &ctx) + padding
        };
        let (left, right) = (side(3), side(1));
        if style.direction == TextDirection::Rtl {
            [right, left]
        } else {
            [left, right]
        }
    }

    /// The ascent, descent and line height of `s`'s text, in pixels.
    fn line_metrics(&mut self, s: &ComputedStyle) -> (f32, f32, f32) {
        let font = self.engine.choose_for(s).font;
        let (ascent, descent, line) = self.engine.metrics(font);
        let size = self.engine.drawn_size(font, s);
        (ascent * size, descent * size, s.line_height_at(line, size))
    }

    /// An element's own `vertical-align` (`style`), against its parent's baseline and font (`parent`): for an
    /// inline box (`boxed`), with the shares of its height left to when it's sized; for an element of text, worked
    /// out in its own font.
    fn own_align(&mut self, style: &ComputedStyle, parent: &ComputedStyle, boxed: bool) -> RunAlign {
        let size = parent.font_size;
        let mut a = RunAlign::default();
        match style.vertical_align {
            VerticalAlign::Baseline => {}
            VerticalAlign::Sub => a.raise = -size / 5.0,
            VerticalAlign::Super => a.raise = size / 3.0,
            VerticalAlign::Px(px) => a.raise = px,
            VerticalAlign::Percent(p) => a.raise = p / 100.0 * self.line_metrics(style).2,
            // Half an x-height of the parent's font above the baseline.
            VerticalAlign::Middle => {
                let font = self.engine.choose_for(parent).font;
                a.raise = self.engine.font_edges(font).x_height / 2.0 * self.engine.drawn_size(font, parent);
                a.ascent = -0.5;
                a.descent = 0.5;
            }
            VerticalAlign::TextTop => {
                a.raise = self.line_metrics(parent).0;
                a.ascent = -1.0;
            }
            VerticalAlign::TextBottom => {
                a.raise = -self.line_metrics(parent).1;
                a.descent = 1.0;
            }
            VerticalAlign::Top => a.edge = Edge::Top,
            VerticalAlign::Bottom => a.edge = Edge::Bottom,
        }
        if !boxed && (a.ascent != 0.0 || a.descent != 0.0) {
            let (ascent, descent, _) = self.line_metrics(style);
            a.raise += a.ascent * ascent + a.descent * descent;
            (a.ascent, a.descent) = (0.0, 0.0);
        }
        a
    }
}

/// Whether text reads the same under every `white-space`: printable ASCII and single spaces between words,
/// nothing to collapse, trim or expand. Not blank.
pub(crate) fn plain_text(b: &[u8]) -> bool {
    !b.is_empty()
        && b[0] != b' '
        && b[b.len() - 1] != b' '
        && b.iter().all(|&c| c.is_ascii_graphic() || c == b' ')
        && !b.windows(2).any(|w| w == b"  ")
}

/// Draws the one character `b`'s text is, its run `run`, as math has it: a letter in italics when `italic`, or an
/// operator's hyphen as a minus. Text of any other length is left as it is.
fn math_letter(b: &mut InlineBuilder, run: &mut TextRun, italic: bool) {
    let mut chars = b.text.chars();
    let (Some(c), None) = (chars.next(), chars.next()) else {
        return;
    };
    let drawn = if italic {
        crate::style::math::italic(c)
    } else {
        (c == '-').then_some('\u{2212}')
    };
    let Some(drawn) = drawn else { return };
    let was = b.text.len();
    b.text.clear();
    b.text.push(drawn);
    let len = b.text.len();
    run.range = 0..len;
    for s in b.spans.iter_mut().filter(|s| s.range.end == was) {
        s.range.end = len;
        s.range.start = s.range.start.min(len);
    }
}

/// See [`Builder::holds`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Among {
    /// Text and inline boxes alone.
    Text,
    /// Floats among them.
    Floats,
    /// A block, or a box out of flow.
    Blocks,
}

/// Collects the text of an inline run, collapsing whitespace the way `white-space` asks.
#[derive(Default)]
pub(crate) struct InlineBuilder {
    pub(crate) text: String,
    /// Run starts: byte offset, style index and font size.
    pub(crate) starts: Vec<(usize, u32, f32)>,
    pub(crate) styles: Vec<RunStyle>,
    pub(crate) spans: Vec<InlineSpan>,
    /// Where its inline boxes are: the byte offset of each one's U+FFFC, in order.
    pub(crate) boxes: Vec<usize>,
    /// Its inline boxes' elements, in order, for the builder to make their boxes.
    pub(crate) objects: Vec<NodeId>,
    /// The floats in it, in order, and the byte offset of each in the text.
    pub(crate) floats: Vec<(NodeId, usize)>,
    /// Where its preserved tabs are: the byte offset of the space standing for each, in order.
    pub(crate) tabs: Vec<usize>,
    /// Whether a letter or digit came since the last whitespace, for `text-transform: capitalize`.
    pub(crate) in_word: bool,
    /// Only a collapsible trailing space can be removed. Preserved spaces in adjacent inlines stay.
    collapsible_tail: bool,
    /// Where the inline elements it's in put its text up and down (`vertical-align`), added up.
    pub(crate) align: RunAlign,
    /// The inline elements' edges ([`TextRun::edges`]): at which byte, whether it's an end edge, and how wide.
    pub(crate) edges: Vec<(usize, bool, f32)>,
}

impl InlineBuilder {
    pub(crate) fn begin(&mut self, (s, size): (RunStyle, f32)) {
        let i = match self.styles.iter().position(|x| *x == s) {
            Some(i) => i,
            None => {
                self.styles.push(s);
                self.styles.len() - 1
            }
        } as u32;
        let at = self.text.len();
        match self.starts.last_mut() {
            Some(last) if last.1 == i && last.2 == size => {}
            Some(last) if last.0 == at => *last = (at, i, size),
            _ => self.starts.push((at, i, size)),
        }
    }

    /// Appends text `t` of `style`, in the letters `case` makes of it, those `made` says as small capitals.
    pub(crate) fn text(
        &mut self,
        t: &str,
        ws: WhiteSpace,
        case: TextTransform,
        made: Option<MadeCaps>,
        style: (RunStyle, f32),
    ) {
        // With `hyphens: none` a soft hyphen is no break: a combining grapheme joiner, as long and as invisible.
        let soft_hyphens = style.0.spacing.hyphen.is_some();
        // A letter at a time, in runs of its own where some are made small capitals.
        let mut changed = String::new();
        let mut is_small = None;
        let sized = |b: &mut InlineBuilder, small: bool, now: &mut Option<bool>| {
            if now.replace(small) != Some(small) {
                let (mut s, mut size) = style.clone();
                if small {
                    // Its lines are still the text's.
                    s.spacing.line_size = size;
                    size *= SMALL_CAPS;
                }
                b.begin((s, size));
            }
        };
        let mut letter = |b: &mut InlineBuilder, c: char, now: &mut Option<bool>| match (c, made) {
            ('\u{ad}', _) if !soft_hyphens => b.text.push('\u{34f}'),
            (c, None) => case.push(c, &mut b.in_word, &mut b.text),
            (c, Some(made)) => {
                case.push(c, &mut b.in_word, &mut changed);
                for c in changed.drain(..) {
                    let small = made.small(c).or(*now).unwrap_or(false);
                    sized(b, small, now);
                    made.push(c, small, &mut b.text);
                }
            }
        };
        let space = |b: &mut InlineBuilder, now: &mut Option<bool>| {
            if let Some(made) = made {
                sized(b, made.small(' ') == Some(true), now);
            }
        };
        self.begin(style.clone());
        match ws.collapse {
            WhiteSpaceCollapse::Collapse | WhiteSpaceCollapse::PreserveBreaks | WhiteSpaceCollapse::Discard => {
                for c in t.chars() {
                    if c == '\n' && ws.collapse == WhiteSpaceCollapse::PreserveBreaks {
                        self.line_break(style.clone());
                        is_small = None;
                    } else if matches!(c, ' ' | '\t' | '\n' | '\r') {
                        self.in_word = false;
                        if ws.collapse != WhiteSpaceCollapse::Discard
                            && !self.text.is_empty()
                            && !self.text.ends_with('\n')
                            && !self.collapsible_tail
                        {
                            space(self, &mut is_small);
                            self.text.push(' ');
                            self.collapsible_tail = true;
                        }
                    } else {
                        letter(self, c, &mut is_small);
                        self.collapsible_tail = false;
                    }
                }
            }
            WhiteSpaceCollapse::Preserve | WhiteSpaceCollapse::BreakSpaces | WhiteSpaceCollapse::PreserveSpaces => {
                // `preserve-spaces` keeps spaces, its tabs and newlines made spaces.
                let spaces = ws.collapse == WhiteSpaceCollapse::PreserveSpaces;
                for c in t.chars() {
                    // Raw HTML newlines are normalized by the parser. A CR introduced by an entity or
                    // document edit is a space in CSS, not a newline and not discarded.
                    let c = if c == '\r' || spaces && matches!(c, '\n' | '\t') {
                        ' '
                    } else {
                        c
                    };
                    match c {
                        '\n' => {
                            self.trim_collapsible_tail();
                            self.in_word = false;
                            self.text.push('\n');
                        }
                        // A space that is a run of its own, as wide as its tab stops are apart (see `finish_into`).
                        '\t' => {
                            self.in_word = false;
                            space(self, &mut is_small);
                            self.tabs.push(self.text.len());
                            self.text.push(' ');
                        }
                        c if c.is_whitespace() => {
                            self.in_word = false;
                            space(self, &mut is_small);
                            self.text.push(c);
                        }
                        c => letter(self, c, &mut is_small),
                    }
                    self.collapsible_tail = false;
                }
            }
        }
    }

    /// An inline box, in the font and size of the text it's in (its line is at least as tall as that text's): a
    /// U+FFFC that is a run of its own.
    pub(crate) fn inline_box(&mut self, node: NodeId, style: (RunStyle, f32)) {
        self.begin(style);
        self.objects.push(node);
        self.boxes.push(self.text.len());
        self.text.push(OBJECT);
        self.collapsible_tail = false;
        self.in_word = false;
    }

    pub(crate) fn line_break(&mut self, style: (RunStyle, f32)) {
        self.trim_collapsible_tail();
        self.begin(style);
        self.text.push('\n');
        self.in_word = false;
    }

    fn trim_collapsible_tail(&mut self) {
        if !std::mem::take(&mut self.collapsible_tail) {
            return;
        }
        debug_assert!(self.text.ends_with(' '));
        self.text.pop();
        let len = self.text.len();
        for start in &mut self.starts {
            start.0 = start.0.min(len);
        }
        for edge in &mut self.edges {
            edge.0 = edge.0.min(len);
        }
        for span in &mut self.spans {
            span.range = span.range.start.min(len)..span.range.end.min(len);
        }
    }

    pub(crate) fn clear(&mut self) {
        self.in_word = false;
        self.collapsible_tail = false;
        self.align = RunAlign::default();
        self.text.clear();
        self.starts.clear();
        self.styles.clear();
        self.spans.clear();
        self.boxes.clear();
        self.objects.clear();
        self.floats.clear();
        self.tabs.clear();
        self.edges.clear();
    }

    /// An inline element's start (or `end`) edge, `width` wide, where the text is: a run starts (or ends) there.
    pub(crate) fn edge(&mut self, end: bool, width: f32) {
        let at = self.text.len();
        self.edges.push((at, end, width));
        if let Some(&last) = self.starts.last()
            && last.0 < at
        {
            self.starts.push((at, last.1, last.2));
        }
    }

    /// Ends the text (only collapsible trailing spaces are removed) and writes its runs into `runs`.
    pub(crate) fn finish_into(&mut self, runs: &mut Few<TextRun>) {
        self.trim_collapsible_tail();
        let len = self.text.len();
        for float in &mut self.floats {
            float.1 = float.1.min(len);
        }
        runs.clear();
        let mut boxes = self.boxes.iter().copied().peekable();
        let mut tabs = self.tabs.iter().copied().peekable();
        let edges = &self.edges;
        // The edges a run of bytes `range` starts and ends with.
        let edged = |range: &Range<usize>| {
            let mut e = [0.0; 2];
            for &(at, end, width) in edges {
                if (!end && at == range.start) || (end && at.min(len) == range.end) {
                    e[end as usize] += width;
                }
            }
            e
        };
        for (k, &(start, style, size)) in self.starts.iter().enumerate() {
            let start = start.min(len);
            let end = self.starts.get(k + 1).map_or(len, |n| n.0.min(len));
            if start < end {
                let s = &self.styles[style as usize];
                let run = |range: Range<usize>, inline_box, tab: bool| TextRun {
                    emoji: s.emoji,
                    features: s.features.clone(),
                    line_height: s.line_height,
                    edges: if edges.is_empty() { [0.0; 2] } else { edged(&range) },
                    range,
                    font: s.font,
                    later: s.later,
                    spaces: s.spaces,
                    size,
                    style,
                    letter_spacing: s.letter_spacing,
                    inline_box,
                    vertical_align: s.align.text(),
                    spacing: crate::text::RunSpacing {
                        tab: s.spacing.tab.filter(|_| tab),
                        ..s.spacing
                    },
                };
                // Each inline box is a run of its own, sized when it's laid out, and so is each tab.
                let mut at = start;
                loop {
                    let (b, t) = (boxes.peek().filter(|&&b| b < end), tabs.peek().filter(|&&t| t < end));
                    let (from, boxed) = match (b, t) {
                        (Some(&b), Some(&t)) if t < b => (t, false),
                        (Some(&b), _) => (b, true),
                        (None, Some(&t)) => (t, false),
                        (None, None) => break,
                    };
                    if boxed {
                        boxes.next();
                    } else {
                        tabs.next();
                    }
                    if at < from {
                        runs.push(run(at..from, None, false));
                    }
                    at = from + if boxed { OBJECT.len_utf8() } else { 1 };
                    runs.push(run(from..at, boxed.then(Box::default), !boxed));
                }
                if at < end {
                    runs.push(run(at..end, None, false));
                }
            }
        }
        for s in &mut self.spans {
            s.range = s.range.start.min(len)..s.range.end.min(len);
        }
    }
}

/// A length as `ruin::flow` takes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Lp {
    Px(f32),
    /// A fraction of the basis.
    Fraction(f32),
    Calc(crate::flow::CalcHandle),
}

/// How a ruby's bases or an annotation's text sits in its column, by `ruby-align`: `None` for any other box's.
fn ruby_align(style: &ComputedStyle) -> Option<crate::text::TextAlign> {
    use crate::style::computed::RubyAlign;
    if !matches!(style.display, Display::Ruby | Display::RubyText) {
        return None;
    }
    Some(match (style.ruby.align, style.direction) {
        (RubyAlign::Start, TextDirection::Ltr) => crate::text::TextAlign::Left,
        (RubyAlign::Start, TextDirection::Rtl) => crate::text::TextAlign::Right,
        (RubyAlign::Center, _) => crate::text::TextAlign::Center,
        (RubyAlign::SpaceBetween, _) => crate::text::TextAlign::SpaceBetween,
        (RubyAlign::SpaceAround, _) => crate::text::TextAlign::SpaceAround,
    })
}

/// Whether an `input` of this `type` is one a user presses, which is as wide as what it says.
fn is_button_type(kind: &str) -> bool {
    ["submit", "reset", "button", "image", "file", "color"]
        .iter()
        .any(|t| kind.trim().eq_ignore_ascii_case(t))
}
