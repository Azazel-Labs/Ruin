//! Building the box tree from the document: elements, replaced content, runs of inline text.

use super::*;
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
    /// style again. Pages repeat a few in turn (a card, its label, its value, its button). A button's or a select's
    /// (`true`) is as wide as its content where another element's isn't.
    pub(crate) like: [Option<Like>; LIKE],
    /// An element that asks for no `text-box-trim`, nor does any around it (see [`Builder::leaf_trim`]).
    pub(crate) untrimmed: Option<NodeId>,
    /// How many times [`Builder::asks_no_trim`] has looked, or that it needn't.
    pub(crate) trim_looks: u32,
    /// The first anonymous text leaf, every one of which has the default style.
    pub(crate) anonymous: Option<crate::flow::NodeId>,
    /// The last few leaves unlike each other (see [`Builder::alike`]).
    pub(crate) alikes: Vec<Alike>,
}

/// How many computed styles [`Builder::like`] remembers boxes for.
pub(crate) const LIKE: usize = 8;

/// A computed style by where it is, and whether for a button's or a select's box; a box styled from it, and whether
/// that's an ordinary one (see [`Builder::remember`]).
pub(crate) type Like = ((usize, bool), (crate::flow::NodeId, bool));

/// The character an inline box takes in its text: U+FFFC OBJECT REPLACEMENT CHARACTER.
pub(crate) const OBJECT: char = '\u{fffc}';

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

    /// The width a form control takes where its `width` is `auto`, as in browsers: a text field's 150px, a
    /// textarea's 180px, a slider's 129px, a button's or a select's content. Like an `auto` width, it gives way
    /// where it would be stretched: in a column flex container or a grid (`item_stretches_auto_width`).
    /// A checkbox's or radio button's is its style's 13px, which it keeps. A field with `field-sizing: content` is
    /// as wide as its text, or its placeholder (`fits`).
    pub(crate) fn control_width(&self, tree: &Tree, node: NodeId, fits: bool) -> Option<crate::flow::Dimension> {
        let e = tree.element(node)?;
        let tag = Some(e.tag);
        if tag == self.button || tag == self.select {
            Some(crate::flow::Dimension::fit_content())
        } else if tag == self.textarea {
            Some(if fits {
                crate::flow::Dimension::fit_content()
            } else {
                crate::flow::Dimension::length(180.0)
            })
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
            } else if fits {
                Some(crate::flow::Dimension::fit_content())
            } else {
                Some(crate::flow::Dimension::length(150.0))
            }
        } else {
            None
        }
    }

    /// Whether `node` is a button or a select, whose own width is `fit-content` whatever its attributes.
    pub(crate) fn fits_content(&self, tree: &Tree, node: NodeId) -> bool {
        tree.element(node)
            .is_some_and(|e| Some(e.tag) == self.button || Some(e.tag) == self.select)
    }

    /// Gives a form control whose `width` is `auto` its own ([`Replaced::control_width`]), marked to stretch as an
    /// `auto` one would. Every box of an element, its own or a text leaf of a button's, is styled through it.
    pub(crate) fn control_size(&self, tree: &Tree, node: NodeId, style: &ComputedStyle, t: &mut crate::flow::Style) {
        if style.field_fits && style.height == Size::TwoRows {
            t.size.height = crate::flow::Dimension::auto();
        }
        if t.size.width.is_auto()
            && let Some(width) = self.control_width(tree, node, style.field_fits)
        {
            t.size.width = width;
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
            crate::flow::LineBaseline::BelowMiddle((ascent - descent) / 2.0 * style.font_size)
        };
    }

    /// Whether `node`'s box is styled apart from others of its kind with the same computed style (see
    /// [`Builder::like`]).
    pub(crate) fn own_style(&self, tree: &Tree, node: NodeId) -> bool {
        self.sized_by_attributes(tree, node)
            || tree
                .element(node)
                .is_some_and(|e| self.canvas.is_some() && Some(e.tag) == self.canvas)
            || self.is_input(tree, node)
            || self.is_img(tree, node)
            || (self.control_width(tree, node, false).is_some() && !self.fits_content(tree, node))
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
    /// leaves it auto, and its aspect ratio from its `viewBox`, its width 100% with only that; without either, it's
    /// 300 by 150, as in browsers.
    /// A lottie sizes the same way, without a viewBox (its animation fits in whatever box it gets). An img takes
    /// its size from its `width` and `height` attributes, then from its image's natural size
    /// ([`Styles::natural_sizes`]), and its aspect ratio from the image (or both attributes); one with neither is
    /// empty. A canvas is as big as its `width` and `height` attributes, 300 by 150 without them, and keeps their
    /// proportions where CSS sizes one side.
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
        t.scrollbar_width = self.gutter(style);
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
        if let Some(e) = tree
            .element(node)
            .filter(|e| self.canvas.is_some() && Some(e.tag) == self.canvas)
        {
            self.canvas_size(e, &mut t);
            return t;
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
        // With neither, its width is 100% (SVG 2's `auto`), and its viewBox gives its height: in a line too.
        if ratio.is_some() && t.size.width.is_auto() && t.size.height.is_auto() {
            t.size.width = crate::flow::Dimension::percent(1.0);
        }
        if t.aspect_ratio.is_none() && !(definite(t.size.width) && definite(t.size.height)) {
            t.aspect_ratio = ratio;
        }
        t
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
            if replaced || part == Some(Part::Column) {
                break;
            }
            let child_style = self.styles.get(child);
            if child_style.is_some_and(|s| s.marker == Some(crate::style::lists::Position::Outside)) {
                continue;
            }
            let is_text = matches!(&self.tree.node(child).kind, NodeKind::Text(_));
            // A replaced element made inline is part of a text run, as an inline box. So is a float after some of
            // the text, beside the line it's in (see `View::place_floats`), and a positioned box, which goes where it
            // is in the text when nothing else places it (see `View::inline_layout`); one before it all goes first.
            let is_inline = child_style.is_some_and(|s| self.replaced.joins_runs(self.tree, child, s));
            let holds = if is_inline && inline_runs {
                self.holds(child)
            } else {
                Among::Text
            };
            let floated = inline_runs && child_style.is_some_and(beside_lines) && run.is_some_and(|r| !self.blank(r));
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
        let fits = self.replaced.fits_content(self.tree, node);
        let liked = self.liked((style, fits), part);
        // Styled as a box that has nothing of what few boxes do, on a page where none has yet: nothing to note.
        let ordinary = liked.is_some_and(|(_, ordinary)| ordinary) && self.built.boxes.all_ordinary();
        // Nor is one that lays its content out in columns that content's leaf: the text is its child, moved into them.
        let frag = if ordinary {
            Frag::default()
        } else {
            Frag::of(style, &ctx)
        };
        if !ordinary {
            self.built.multicol |= frag.columns.is_some();
            self.built.boxes.set_frag(node.index(), frag);
            self.built.set_float_shape(node, style, &ctx);
        }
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
            // So has a form control's whose width is by its attributes.
            let control = !fits && self.replaced.control_width(self.tree, node, false).is_some();
            let (styled, key) = match liked.filter(|_| samples.is_empty() && !control) {
                Some((like, _)) => (Styled::Like(like), None),
                None => {
                    let mut ts = to_flow(style, &ctx, node, &mut rel, samples);
                    ts.scrollbar_width = self.replaced.gutter(style);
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
                    (Styled::Own(ts), alone.then_some((style, fits)))
                }
            };
            let n = self.new_leaf(node, run, c, styled, |leaf| Kind::TextBox(node, leaf));
            if let Some(leaf) = self.built.leaves.last_mut() {
                leaf.place = place;
            }
            // Its inline boxes add leaves of their own after it.
            self.objects(n);
            self.set_part(n, node, part, style, &ctx);
            if let Some(key) = key {
                self.remember(key, n, &ctx);
            }
            self.note(
                node,
                n,
                style,
                &ctx,
                (anchors_at, first_leaf, place.is_some(), ordinary),
            );
            return Some(n);
        }
        self.flush(node, run.take());
        self.table_kids(style, part, base);

        // (Boxes out of flow aren't what's in a list item.)
        let strut = self.built.info[node.index()].marker.is_some()
            && self.kids[base..].iter().all(|&k| self.built.boxes.out_of_flow(k));
        // An empty field's text box is a line of its text tall, on that line's baseline, as with text in it: emptying
        // a field moves nothing (its carets are out of flow).
        let blank_field = self.replaced.is_field_text(self.tree, node)
            && self.kids[base..].iter().all(|&k| self.built.boxes.out_of_flow(k));
        let strut = strut || blank_field;
        let sized =
            self.replaced.own_style(self.tree, node) || strut || !self.styles.layout_samples.of(node).is_empty();
        let n = match liked.filter(|_| !sized) {
            Some((like, _)) => self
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
                    self.remember((style, fits), n, &ctx);
                }
                n
            }
        };
        self.kids.truncate(base);
        self.set_part(n, node, part, style, &ctx);
        self.note(
            node,
            n,
            style,
            &ctx,
            (anchors_at, first_leaf, place.is_some(), ordinary),
        );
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
                    let floated = self.styles.get(n).is_some_and(beside_lines) || self.holds(n) == Among::Floats;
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

    /// Notes what the box `n` just built for element `node` is, beside its layout style. `ordinary` when it's styled as
    /// one with nothing of what few boxes have (see [`Builder::remember`]), and no box has any.
    fn note(
        &mut self,
        node: NodeId,
        n: crate::flow::NodeId,
        style: &ComputedStyle,
        ctx: &LengthCtx,
        (anchors_at, first_leaf, flex_text, ordinary): (usize, u32, bool, bool),
    ) {
        if let Some(info) = self.built.info.get_mut(node.index()) {
            info.flow = Some(n);
            info.display = Some(style.display);
            info.marker_position = style.marker;
            info.white_space = Some(style.white_space);
            info.floated = lifted_out(style);
            info.text_box_trim = style.text_box.trim;
            info.leaves = first_leaf..self.built.leaves.len() as u32;
            self.built.vertical |= style.writing_mode.is_vertical();
            info.flex_text = flex_text;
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

    /// A box styled from computed style `style` before, and whether it's ordinary (see [`Builder::remember`]), when its lengths were all absolute, that's the same `part` of a
    /// table, if any, and a button or a select too if this one is (`fits`).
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
    /// And whether it's an ordinary box: in no columns, with no shape for text to go around, not part of a ruby or of a custom layout, and with nothing of
    /// anchor positioning.
    fn remember(&mut self, (style, fits): (&ComputedStyle, bool), n: crate::flow::NodeId, ctx: &LengthCtx) {
        let ordinary = Frag::of(style, ctx) == Frag::default()
            && style.anchoring.is_none()
            && style.shape.is_none()
            && RubyRole::of(style) == RubyRole::None
            && style.custom_layout.is_none()
            && style.display != Display::Layout;
        self.like.rotate_right(1);
        self.like[0] = Some(((std::ptr::from_ref(style) as usize, fits), (n, ordinary)));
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
        boxes::grow(&mut self.built.leaves);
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
            rare: Rare::of(c.fit, c.floats, c.held),
            wrap_style: c.wrap_style,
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
                let joins = |s| self.replaced.joins_runs(self.tree, node, s);
                inline_runs
                    && self
                        .styles
                        .get(node)
                        .is_some_and(|s| beside_lines(s) || (joins(s) && self.holds(node) != Among::Blocks))
            }
            NodeKind::Document => false,
        }
    }

    /// What inline element `node` holds among the inline content in it, in it or in an inline element in it. One
    /// with a block is laid out as a block of its own, the text before and after the block on lines of their own
    /// around it, as browsers split an inline box around a block in it. Read as text, the block would get no box at
    /// all. Floats and positioned boxes in it are boxes of their own beside the text, which stays on its lines.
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
                Some(s) if beside_lines(s) => Among::Floats,
                // Those are in an inline table there.
                Some(_) if self.stray_part(child) => Among::Text,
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

    /// The text and settings of a leaf made of `run`, or `None` if it's only collapsible whitespace.
    pub(crate) fn leaf_content(&mut self, owner: NodeId, run: (NodeId, NodeId)) -> Option<LeafContent> {
        let alike = self.alike_key(owner, run);
        if let Some(c) = alike.and_then(|key| self.alike(key, owner, run.0)) {
            return Some(c);
        }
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
        if style.writing_mode.is_vertical() {
            for s in &mut b.styles {
                if let Some(own) = self.styles.get(s.node) {
                    s.spacing.standing = spacing::standing(own, style.writing_mode);
                }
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
        let token = cfg!(feature = "math") && token.is_some();
        let first = self.tree.rendered(owner).next() == Some(run.0);
        spacing::indent(&mut c.runs, &b.text, style, first);
        // The text wraps if any of it does, each run that doesn't staying on its line.
        let wrap = c.runs.iter().any(|r| !r.spacing.nowrap) || c.runs.is_empty() && style.white_space.wrap;
        if !wrap {
            c.runs.iter_mut().for_each(|r| r.spacing.nowrap = false);
        }
        // A line break at its end adds no line, but in a field, whose caret goes there, and where the end of an inline
        // element has a border, a padding or a margin after it.
        if b.text.ends_with('\n')
            && !self.replaced.is_field_text(self.tree, owner)
            && let Some(last) = c.runs.last_mut()
        {
            last.spacing.ends_at_break = last.edges[1] == 0.0;
        }
        let blank = b.text.is_empty();
        c.text.clear();
        c.text.push_str(&b.text);
        c.run_styles.clear();
        c.run_styles.extend_from_slice(&b.styles);
        c.spans.clear();
        c.spans.extend_from_slice(&b.spans);
        let floats = (!b.floats.is_empty()).then(|| b.floats.iter().map(|f| f.1).collect());
        // Which of its spans holds each positioned box, if one does.
        let span = |f: &(NodeId, u32, Option<NodeId>)| {
            let found = f.2.and_then(|h| b.spans.iter().position(|s| s.node == h));
            found.map_or(u32::MAX, |i| i as u32)
        };
        let held = b
            .floats
            .iter()
            .any(|f| f.2.is_some())
            .then(|| b.floats.iter().map(span).collect());
        self.scratch = b;
        if blank {
            self.built.spare.push_front(content);
            return None;
        }
        let choice = self.engine.choose_for(style);
        let (ascent, descent, natural) = self.engine.metrics(choice.font);
        let height = style.line_height_px(natural);
        let trim = if token {
            // A formula's parts are as tall as their ink, which MathML spaces them by.
            let ink = Some(crate::text::TrimEdge::Ink { fallback: 0.0 });
            crate::text::LineTrim { start: ink, end: ink }
        } else {
            self.leaf_trim(owner, run, choice.font)
        };
        let style = self.styles.get(owner).expect("owner style");
        let c = LeafContent {
            content,
            wrap: wrap && !token,
            words: Words::of(style),
            // Lines are set left to right: a right-to-left line starts at the right. A ruby's bases and its
            // annotations are placed in their columns by `ruby-align` (see `boxes::ruby`).
            align: ruby_align(style).unwrap_or_else(|| spacing::line_align(style)),
            wrap_style: spacing::wrap_style(style),
            metrics: crate::text::LineMetrics {
                // Each run has its own, or its fonts' for `normal`.
                height: None,
                strut: Some(crate::text::LineStrut::new(
                    ascent * style.font_size,
                    descent * style.font_size,
                    height,
                )),
                trim,
            },
            base_rtl: style.used_direction() == TextDirection::Rtl,
            max_lines: style.line_clamp,
            fit: text_fit(style),
            floats,
            held,
        };
        if let Some(key) = alike {
            self.keep_alike(key, c.clone());
        }
        Some(c)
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
        if self.styles.get(style.node).is_none_or(|s| {
            s.text_transform != TextTransform::None || s.white_space.collapse == WhiteSpaceCollapse::Discard
        }) {
            return None;
        }
        let (wrap, words, align, metrics, base_rtl, max_lines, fit, wrap_style) = (
            leaf.wrap,
            leaf.words,
            leaf.align,
            leaf.metrics,
            leaf.base_rtl,
            leaf.max_lines,
            leaf.fit(),
            leaf.wrap_style,
        );
        let floats = leaf.floats().cloned();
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
            floats,
            held: None,
        })
    }

    /// Records that inline content (a node of a leaf's run, and what [`Builder::inline`] reads of it) is in
    /// `leaf`.
    pub(crate) fn mark(&mut self, node: NodeId, leaf: u32) {
        // A float is a box of its own, and so is a positioned box.
        if self.styles.get(node).is_some_and(beside_lines) {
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
        for child in self.tree.rendered(node) {
            self.mark(child, leaf);
        }
    }

    /// Appends one inline-level node (text or an inline element) to the leaf being built.
    pub(crate) fn inline(&mut self, node: NodeId, parent: NodeId, b: &mut InlineBuilder) {
        match &self.tree.node(node).kind {
            NodeKind::Text(t) => {
                let style = self.styles.get(parent).expect("parent style");
                let mut s = self.run_style(parent, style);
                s.0.align = b.align;
                b.text(t, style.white_space, style.text_transform, s);
            }
            NodeKind::Element(e) => {
                let Some(style) = self.styles.get(node) else { return };
                if style.display == Display::None {
                    return;
                }
                if floats(style) {
                    b.floats.push((node, b.text.len() as u32, None));
                    return;
                }
                if positioned(style) {
                    // Where a block would go, if it was one: under the line (see `View::inline_layout`).
                    let block = !(style.display.is_inline() || style.display.is_inline_box());
                    let flag = if block { BLOCK_LEVEL } else { 0 };
                    // A fixed box's containing block is the viewport's, or a transformed box's, never an inline's.
                    let holder = b
                        .holders
                        .last()
                        .copied()
                        .filter(|_| style.position == Position::Absolute);
                    b.floats.push((node, b.text.len() as u32 | flag, holder));
                    return;
                }
                if Some(e.tag) == self.br {
                    let parent_style = self.styles.get(parent).expect("parent style");
                    let mut s = self.run_style(parent, parent_style);
                    s.0.align = b.align;
                    b.line_break(s);
                    return;
                }
                // An inline box is one object in the text, a box of its own laid out where the text puts it. So is
                // an inline replaced element (an `img`, `svg`, `canvas` or `lottie`, inline unless styled otherwise).
                if style.display.is_inline_box() || self.replaced.is(self.tree, node) {
                    let parent_style = self.styles.get(parent).expect("parent style");
                    let mut s = self.run_style(parent, parent_style);
                    s.0.align = b.align.within(self.own_align(style, parent_style, true));
                    b.inline_box(node, s);
                    return;
                }
                let (start, outer) = (b.text.len(), b.align);
                if style.vertical_align != VerticalAlign::Baseline {
                    let parent_style = self.styles.get(parent).expect("parent style");
                    b.align = outer.within(self.own_align(style, parent_style, false));
                }
                let [before, after] = self.inline_edges(node, style);
                if before != 0.0 {
                    b.edge(false, before);
                }
                let holds = style.position.positioned() || style.will_change.position();
                if holds {
                    b.holders.push(node);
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
                if holds {
                    b.holders.pop();
                }
                if after != 0.0 {
                    b.edge(true, after);
                }
                b.align = outer;
                b.spans.push(InlineSpan {
                    node,
                    range: start..b.text.len(),
                });
            }
            NodeKind::Document => {}
        }
    }

    pub(crate) fn run_style(&mut self, node: NodeId, style: &ComputedStyle) -> (RunStyle, f32) {
        let choice = self.engine.choose_for(style);
        let run = RunStyle {
            node,
            font: choice.font,
            synthetic_italic: choice.synthetic_italic,
            spaces: match (style.white_space.collapse, style.white_space.wrap) {
                (WhiteSpaceCollapse::BreakSpaces, true) => crate::text::SpaceHandling::BreakSpaces,
                (WhiteSpaceCollapse::Preserve | WhiteSpaceCollapse::PreserveSpaces, true) => {
                    crate::text::SpaceHandling::HangAtWraps
                }
                (
                    WhiteSpaceCollapse::Preserve | WhiteSpaceCollapse::PreserveSpaces | WhiteSpaceCollapse::BreakSpaces,
                    false,
                ) => crate::text::SpaceHandling::Preserve,
                _ => crate::text::SpaceHandling::Hang,
            },
            spacing: spacing::run_spacing(style),
            letter_spacing: style.letter_spacing,
            language: style.text_spacing().language,
            features: font_features(style, self.engine, choice.font),
            line_height: match style.line_height {
                crate::style::computed::LineHeight::Normal => None,
                _ => Some(style.lh()),
            },
            align: RunAlign::default(),
        };
        (run, style.font_size)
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
        if style.used_direction() == TextDirection::Rtl {
            [right, left]
        } else {
            [left, right]
        }
    }

    /// The ascent, descent and line height of `s`'s text, in pixels.
    pub(crate) fn line_metrics(&mut self, s: &ComputedStyle) -> (f32, f32, f32) {
        let font = self.engine.choose_for(s).font;
        let (ascent, descent, line) = self.engine.metrics(font);
        (ascent * s.font_size, descent * s.font_size, s.line_height_px(line))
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
    /// Floats or positioned boxes among them, boxes of their own beside the lines.
    Floats,
    /// A block.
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
    /// The floats and positioned boxes in it, in order, and the byte offset of each in the text, with
    /// [`BLOCK_LEVEL`] set for a positioned box that was a block, and the inline element in it that is a positioned
    /// box's containing block, if one is.
    pub(crate) floats: Vec<(NodeId, u32, Option<NodeId>)>,
    /// The positioned inline elements being read, innermost last: the containing blocks of absolutely positioned
    /// boxes in them.
    pub(crate) holders: Vec<NodeId>,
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

    pub(crate) fn text(&mut self, t: &str, ws: WhiteSpace, case: TextTransform, style: (RunStyle, f32)) {
        // With `hyphens: none` a soft hyphen is no break: a combining grapheme joiner, as long and as invisible.
        let soft_hyphens = style.0.spacing.hyphen.is_some();
        let letter = |b: &mut InlineBuilder, c: char| match c {
            '\u{ad}' if !soft_hyphens => b.text.push('\u{34f}'),
            c => case.push(c, &mut b.in_word, &mut b.text),
        };
        self.begin(style.clone());
        match ws.collapse {
            WhiteSpaceCollapse::Collapse | WhiteSpaceCollapse::PreserveBreaks | WhiteSpaceCollapse::Discard => {
                for c in t.chars() {
                    if c == '\n' && ws.collapse == WhiteSpaceCollapse::PreserveBreaks {
                        self.line_break(style.clone());
                    } else if matches!(c, ' ' | '\t' | '\n' | '\r') {
                        self.in_word = false;
                        if ws.collapse != WhiteSpaceCollapse::Discard
                            && !self.text.is_empty()
                            && !self.text.ends_with('\n')
                            && !self.collapsible_tail
                        {
                            self.text.push(' ');
                            self.collapsible_tail = true;
                        } else if ws.wrap && self.collapsible_tail {
                            self.wrap_after_tail();
                        }
                    } else {
                        letter(self, c);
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
                            self.tabs.push(self.text.len());
                            self.text.push(' ');
                        }
                        c if c.is_whitespace() => {
                            self.in_word = false;
                            self.text.push(c);
                        }
                        c => letter(self, c),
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

    /// A space that wraps was collapsed into the one the text ends with. A line may break at it still, even when the
    /// one that stays is in an element that doesn't wrap: then that one is a run of its own.
    fn wrap_after_tail(&mut self) {
        let at = self.text.len() - 1;
        let Some(k) = self.starts.iter().rposition(|s| s.0 <= at) else {
            return;
        };
        let (from, style, size) = self.starts[k];
        if !self.styles[style as usize].spacing.nowrap {
            return;
        }
        let mut s = self.styles[style as usize].clone();
        s.spacing.nowrap = false;
        let i = self.styles.iter().position(|x| *x == s).unwrap_or_else(|| {
            self.styles.push(s);
            self.styles.len() - 1
        }) as u32;
        if from == at {
            self.starts[k].1 = i;
        } else {
            self.starts.insert(k + 1, (at, i, size));
        }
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
        self.holders.clear();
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
            let flag = float.1 & BLOCK_LEVEL;
            float.1 = (float.1 & !BLOCK_LEVEL).min(len as u32) | flag;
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
                    features: s.features.clone(),
                    line_height: s.line_height,
                    edges: if edges.is_empty() { [0.0; 2] } else { edged(&range) },
                    range,
                    font: s.font,
                    spaces: s.spaces,
                    size,
                    style,
                    letter_spacing: s.letter_spacing,
                    language: s.language,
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
