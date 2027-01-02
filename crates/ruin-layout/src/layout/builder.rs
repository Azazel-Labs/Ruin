//! Building the box tree from the document: elements, replaced content, runs of inline text.

use super::*;
use crate::style::computed::BaselineSource;
use crate::style::math::Tag;

pub(crate) struct Builder<'a> {
    pub(crate) tree: &'a Tree,
    pub(crate) styles: &'a Styles,
    pub(crate) engine: &'a mut TextEngine,
    pub(crate) viewport: Viewport,
    /// Forced (`br`) and optional (`wbr`) line breaks.
    pub(crate) breaks: [Option<Atom>; 2],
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
    /// Set while text is read as its block's first line has it, to whether that's in the line's own case.
    pub(crate) first_line: Option<bool>,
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
/// and an `svg`, whose children are its drawing; and any element or generated box whose `content` is an image. And an `input`, whose text box is centered in it top to bottom, as in
/// browsers, whatever its display (a checkbox's or radio button's mark as its style centers it).
#[derive(Clone, Copy)]
pub(crate) struct Replaced {
    pub(crate) html: Option<Atom>,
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
            html: atoms.get("html"),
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

    /// Sets how much room `t`, the box of `style`, keeps for a scrollbar: a classic one's, but none for
    /// `scrollbar-width: none`, which hides it, and as much as it takes for one a page of the web's styles.
    pub(crate) fn gutter(&self, style: &ComputedStyle, t: &mut crate::flow::Style) {
        use crate::flow::Scrollbars;
        if let Some(bars) = style.web_bars() {
            t.scrollbars = Scrollbars::new(bars.thickness(true), bars.thickness(false));
        } else if style.scrollbar_width != crate::style::computed::ScrollbarWidth::None {
            t.scrollbars = Scrollbars::new(self.scrollbar, self.scrollbar);
        }
    }

    /// Whether `node` is an `svg` or a `lottie`, whose size its attributes give when its style doesn't.
    #[inline]
    pub(crate) fn sized_by_attributes(&self, tree: &Tree, node: NodeId) -> bool {
        tree.element(node).is_some_and(|e| {
            (self.svg.is_some() && Some(e.tag) == self.svg) || (self.lottie.is_some() && Some(e.tag) == self.lottie)
        })
    }

    /// Whether `node` is the page's root element.
    #[inline]
    fn is_html(&self, tree: &Tree, node: NodeId) -> bool {
        self.html.is_some()
            && tree.element(node).is_some_and(|e| Some(e.tag) == self.html)
            && tree.node(node).parent() == Some(tree.root())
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
    /// where it would be stretched: in a column flex container or a grid (`Contain::STRETCHES_WIDTH`).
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
        if self.textarea.is_some()
            && style.baseline_source == BaselineSource::Auto
            && tree.element(node).is_some_and(|e| Some(e.tag) == self.textarea)
        {
            t.line_baseline = crate::flow::LineBaseline::MarginBottom;
        }
        if style.field_fits && style.height == Size::TwoRows {
            t.size.height = crate::flow::Dimension::auto();
        }
        if t.size.width.is_auto()
            && let Some(width) = self.control_width(tree, node, style.field_fits)
        {
            t.size.width = width;
            // A checkbox or radio button keeps its 13px; any other control stretches as an `auto` width would.
            if !self.is_toggle(tree, node) {
                t.contain |= crate::flow::Contain::STRETCHES_WIDTH;
            }
        }
    }

    /// Says where a form control sits on a line of text, as in browsers: a text field on its text's baseline, with
    /// text or not, and a checkbox, radio button or slider on its bottom border. The rest do as their boxes do: a
    /// button or a select on its label, a textarea on its bottom margin edge ([`Replaced::control_size`]).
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
    pub(crate) fn own_style(&self, tree: &Tree, styles: &Styles, node: NodeId) -> bool {
        self.is_html(tree, node)
            || self.sized_by_attributes(tree, node)
            || tree
                .element(node)
                .is_some_and(|e| self.canvas.is_some() && Some(e.tag) == self.canvas)
            || self.is_input(tree, node)
            || self.is_img(tree, node)
            || styles.shows_image(node)
            || (self.control_width(tree, node, false).is_some() && !self.fits_content(tree, node))
    }

    /// What part of a table `node` is, if it's one: not a replaced element or a field, whatever its display.
    #[inline]
    pub(crate) fn table_part(&self, tree: &Tree, styles: &Styles, node: NodeId) -> Option<Part> {
        part_of(tree, styles, node).filter(|_| !self.is(tree, styles, node) && !self.is_input(tree, node))
    }

    #[inline]
    pub(crate) fn is(&self, tree: &Tree, styles: &Styles, node: NodeId) -> bool {
        styles.shows_image(node) || self.is_kind(tree, node)
    }

    /// Whether `node` is an element that's replaced whatever its style.
    fn is_kind(&self, tree: &Tree, node: NodeId) -> bool {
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
    /// proportions where CSS sizes one side. One whose `content` is an image is sized as an img.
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
        self.gutter(style, &mut t);
        // The root element holds a formatting context of its own: its margins stay apart from its content's.
        if t.display == crate::flow::Display::Block && self.is_html(tree, node) {
            t.display = crate::flow::Display::FlowRoot;
        }
        if styles.skips.skips(node, style) {
            skipping::skipped_size(styles, node, style, &mut t);
        }
        let natural = || styles.natural_sizes.get(&node).copied();
        if style.content.replacement().is_some() {
            content_size(natural(), style.aspect_ratio_auto, &mut t);
            return t;
        }
        if self.is_img(tree, node) {
            self.img_size(tree, node, natural(), style.aspect_ratio_auto, &mut t);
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
            self.canvas_size(e, style.aspect_ratio_auto, &mut t);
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
        for (size, a) in [(&mut t.size.width, self.width), (&mut t.size.height, self.height)] {
            if size.is_auto()
                && let Some(d) = attr(a).and_then(svg_length)
            {
                *size = d;
            }
        }
        // With neither, it's as wide as there's room, and its viewBox gives its height: in a line too.
        let natural = crate::style::NaturalSize {
            ratio,
            ..crate::style::NaturalSize::default()
        };
        content_size(Some(natural), style.aspect_ratio_auto, &mut t);
        t
    }
}

/// Whether a `ruin::flow` size is a length, which is known whatever it's in.
pub(crate) fn fixed(d: crate::flow::Dimension) -> bool {
    d.into_raw().tag() == crate::flow::CompactLength::LENGTH_TAG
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
        let replaced = self.replaced.is(self.tree, self.styles, node);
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
            self.built.info[node.index()].marker = LeafAt::new(leaf);
            self.built.marked.push(node.index() as u32);
        }
        let inline_runs = style.display.lays_out_text();
        let part = self.replaced.table_part(self.tree, self.styles, node);
        let holds_cells = part.is_some_and(Part::holds_parts);
        let place = flex_place(style).filter(|_| !self.built.plain_flex);
        let base = self.kids.len();
        let mut run: Option<Run> = None;
        let mut blocks = false;
        for child in self.styles.laid_in(self.tree, node) {
            if replaced || skipped || part == Some(Part::Column) {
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
            let is_inline = child_style.is_some_and(|s| self.replaced.joins_runs(self.tree, self.styles, child, s));
            let holds = if is_inline && inline_runs {
                self.holds(child)
            } else {
                Among::Text
            };
            let floated = inline_runs && child_style.is_some_and(beside_lines) && run.is_some_and(|r| !self.blank(&r));
            if is_text || floated || (is_inline && inline_runs && holds != Among::Blocks) {
                run = Some(Run::and(run, child));
                blocks |= floated || holds == Among::Floats;
                if is_inline && self.clears(child, child_style) {
                    blocks = true;
                    self.break_under(node, child_style, &mut run);
                }
                continue;
            }
            if child_style.is_none_or(|s| s.display == Display::None) {
                continue;
            }
            blocks = true;
            if is_inline && inline_runs {
                self.split(node, child, &mut run);
                continue;
            }
            self.flush(node, run.take());
            if let Some(n) = self.element(child) {
                self.kids.push(n);
            }
        }
        let ctx = style.length_ctx(self.styles.root, (self.viewport.width, self.viewport.height));
        let mut rel = Relative::default();
        // A block of nothing but inline content is that content's leaf. (Not when it scrolls or clips: `ruin::flow`
        // lays out scroll containers' contents its own way.)
        let visible = !clips(style);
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
            && let Some(c) = self.leaf_content(node, &run)
        {
            // A box whose layout is animated has a style of its own, shared with none.
            let samples = self.styles.layout_samples.of(node);
            // So has a form control's whose width is by its attributes.
            let control = !fits && self.replaced.control_width(self.tree, node, false).is_some();
            let (styled, key) = match liked.filter(|_| samples.is_empty() && !control) {
                Some((like, _)) => (Styled::Like(like), None),
                None => {
                    let mut ts = to_flow(style, &ctx, node, &mut rel, samples);
                    self.replaced.gutter(style, &mut ts);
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
                (anchors_at, first_leaf, place.is_some(), ordinary, skipped),
            );
            return Some(n);
        }
        self.flush(node, run.take());
        self.table_kids(style, part, base);

        // (Boxes out of flow aren't what's in a list item.)
        let strut = !skipped
            && self.built.info[node.index()].marker.is_some()
            && self.kids[base..].iter().all(|&k| self.built.boxes.out_of_flow(k));
        // An empty field's text box is a line of its text tall, on that line's baseline, as with text in it: emptying
        // a field moves nothing (its carets are out of flow).
        let blank_field = !skipped
            && self.replaced.is_field_text(self.tree, node)
            && self.kids[base..].iter().all(|&k| self.built.boxes.out_of_flow(k));
        let strut = strut || blank_field;
        let sized = skipped
            || self.replaced.own_style(self.tree, self.styles, node)
            || strut
            || !self.styles.layout_samples.of(node).is_empty();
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
            (anchors_at, first_leaf, place.is_some(), ordinary, skipped),
        );
        Some(n)
    }

    /// Turns a run of inline content into an anonymous text leaf, unless it is only collapsible whitespace. Returns
    /// whether it did.
    pub(crate) fn flush(&mut self, owner: NodeId, run: Option<Run>) -> bool {
        let Some(run) = run else { return false };
        // Between a table's parts, white space is dropped however it's kept in text.
        let in_table = self.styles.get(owner).is_some_and(|s| s.display.holds_cells());
        if in_table && self.only_space(&run) {
            return false;
        }
        let Some(c) = self.leaf_content(owner, &run) else {
            // No text for its floats to be beside: they're boxes of the block, in their inline elements' own if they're
            // in some, which `position: relative` and the like apply to.
            if !std::mem::take(&mut self.scratch.floats).is_empty() {
                let mut next = Some(run.start());
                while let Some(step) = next {
                    next = self.step(&run, step);
                    let (at, n) = step;
                    let floated = at == At::Whole
                        && (self.styles.get(n).is_some_and(beside_lines) || self.holds(n) == Among::Floats);
                    if floated && let Some(n) = self.element(n) {
                        self.kids.push(n);
                    }
                }
            } else if in_table {
                // An inline element with nothing in it has a cell all the same.
                let n = (self.built.boxes).node(crate::flow::Style::default(), Kind::Anon, &[]);
                self.kids.push(n);
            }
            return false;
        };
        let styled = match self.anonymous {
            Some(like) => Styled::Like(like),
            None => Styled::Own(crate::flow::Style::default()),
        };
        let n = self.new_leaf(owner, run, c, styled, Kind::Text);
        self.objects(n);
        self.anonymous.get_or_insert(n);
        self.kids.push(n);
        true
    }

    /// Whether `node`, styled `style`, is a `br` with a `clear`: what's after it goes under the floats before it, as
    /// browsers have it.
    pub(crate) fn clears(&self, node: NodeId, style: Option<&ComputedStyle>) -> bool {
        style.is_some_and(|s| matches!(lifted_out(s), LiftedOut::Clearing(_)))
            && self.tree.element(node).is_some_and(|e| Some(e.tag) == self.breaks[0])
    }

    /// Ends `run`, whose last node is a `br` that [clears](Self::clears) floats, styled `style`: a box with nothing in
    /// it goes under those, and what's next after that.
    pub(crate) fn break_under(&mut self, owner: NodeId, style: Option<&ComputedStyle>, run: &mut Option<Run>) {
        self.flush(owner, run.take());
        let style = crate::flow::Style {
            display: crate::flow::Display::Block,
            clear: style.map_or(crate::flow::Clear::None, clear),
            ..crate::flow::Style::default()
        };
        let n = self.built.boxes.node(style, Kind::Anon, &[]);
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

    /// Makes a text leaf of `run` with its `ruin::flow` node, styled `style` and standing for `kind(leaf)`.
    pub(crate) fn new_leaf(
        &mut self,
        owner: NodeId,
        run: Run,
        c: LeafContent,
        style: Styled,
        kind: impl FnOnce(u32) -> Kind,
    ) -> crate::flow::NodeId {
        let leaf = self.built.leaves.len();
        let (nodes, how) = run.parts();
        let mut rare = c.rare;
        if let Some(line) = rare.as_ref().and_then(|r| r.first.as_ref()?.node) {
            // The line's style, and what the text itself has of it.
            self.mark(line, leaf as u32);
            if let Some(own) = self.tree.generated(owner)[crate::dom::LINE] {
                self.mark(own, leaf as u32);
            }
        }
        let single = run.single();
        if let Some(n) = single.filter(|&n| self.in_run(owner, n)) {
            self.mark(n, leaf as u32);
        }
        let mut next = single.is_none().then(|| run.start());
        while let Some(step) = next {
            next = self.step(&run, step);
            let (at, n) = step;
            let owner = match self.styles.box_parent(self.tree, n) {
                Some(p) if run.is_cut() => p,
                _ => owner,
            };
            if at == At::Whole && (self.in_run(owner, n) || run.is_cut() && self.stray_part(n)) {
                self.mark(n, leaf as u32);
            }
        }
        let n = match style {
            Styled::Own(style) => self.built.boxes.leaf(style, kind(leaf as u32)),
            Styled::Like(like) => self.built.boxes.leaf_like(like, kind(leaf as u32)),
        };
        boxes::grow(&mut self.built.leaves);
        if how.is_cut() {
            rare.get_or_insert_default().how = how;
        }
        self.built.leaves.push(Leaf {
            owner,
            node: n,
            nodes,
            content: c.content,
            stale: false,
            wrap: c.wrap,
            words: c.words,
            align: c.align,
            metrics: c.metrics,
            base_rtl: c.base_rtl,
            max_lines: c.max_lines,
            rare,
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
                let joins = |s| self.replaced.joins_runs(self.tree, self.styles, node, s);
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
    /// with a block is split around it (see [`Builder::split`]). Floats and positioned boxes in it are boxes of their own beside the text, which stays on its lines.
    pub(crate) fn holds(&self, node: NodeId) -> Among {
        let Some(style) = self.styles.get(node) else {
            return Among::Text;
        };
        if !style.display.is_inline() || self.replaced.is(self.tree, self.styles, node) {
            return Among::Text;
        }
        let mut holds = Among::Text;
        for child in self.styles.laid_in(self.tree, node) {
            let NodeKind::Element(e) = &self.tree.node(child).kind else {
                continue;
            };
            let found = match self.styles.get(child) {
                Some(s) if s.display == Display::None => Among::Text,
                // What's after it goes in a block of its own.
                Some(_) if self.clears(child, self.styles.get(child)) => Among::Blocks,
                Some(_) if self.breaks.contains(&Some(e.tag)) => Among::Text,
                Some(s) if beside_lines(s) => Among::Floats,
                // Those are in an inline table there.
                Some(_) if self.stray_part(child) => Among::Text,
                Some(s) if !self.replaced.joins_runs(self.tree, self.styles, child, s) => Among::Blocks,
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

    /// Whether `run` is nothing but white space that collapses.
    pub(crate) fn blank(&self, run: &Run) -> bool {
        let mut next = Some(run.start());
        while let Some(step) = next {
            next = self.step(run, step);
            let (At::Whole, n) = step else { continue };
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
                NodeKind::Text(t) => {
                    let letter = self.tree.letter_len(n);
                    let rest = &t.as_bytes()[letter..];
                    // All there was may be in a `::first-letter` box.
                    let gone = letter > 0 && rest.is_empty();
                    if !gone && !(rest.iter().all(|c| matches!(c, b' ' | b'\t' | b'\n' | b'\r')) && collapses()) {
                        return false;
                    }
                }
                NodeKind::Element(_) if self.styles.get(n).is_none_or(|s| s.display == Display::None) => {}
                _ => return false,
            }
        }
        true
    }

    /// The text and settings of a leaf made of `run`, or `None` if it's only collapsible whitespace.
    pub(crate) fn leaf_content(&mut self, owner: NodeId, run: &Run) -> Option<LeafContent> {
        let alike = run.single().and_then(|n| Some((self.alike_key(owner, n)?, n)));
        if let Some(c) = alike.and_then(|(key, n)| self.alike(key, n)) {
            return Some(c);
        }
        let style = self.styles.get(owner).expect("owner style");
        let token = self
            .math
            .as_ref()
            .filter(|_| style.display.inner() == Display::Math)
            .and_then(|names| names.tag(self.tree.element(owner)?))
            .filter(|t| t.holds_text());
        let mut read = self.read(owner, run, token)?;
        let ending = self.ending(owner, style, &mut read.content);
        let token = cfg!(feature = "math") && token.is_some();
        let choice = self.engine.choose_for(style);
        let strut = self.strut(style, choice.font);
        let trim = if token {
            // A formula's parts are as tall as their ink, which MathML spaces them by.
            let ink = Some(crate::text::TrimEdge::Ink { fallback: 0.0 });
            crate::text::LineTrim { start: ink, end: ink }
        } else {
            self.leaf_trim(owner, run, choice.font)
        };
        let (rtl, fit) = (read.rtl, text_fit(style));
        let mut rare = read.rare;
        if fit.is_some() {
            let rare = rare.get_or_insert_default();
            rare.fit = fit;
            // DEBT(until fitting lines says how far it scaled each): edges in text fitted to its box go where the line
            // breaker has them.
            rare.sides = None;
        }
        if ending.is_some() {
            rare.get_or_insert_default().ending = ending;
        }
        let c = LeafContent {
            content: read.content,
            wrap: read.wrap && !token,
            words: Words::of(style),
            // Lines are set left to right: a right-to-left line starts at the right. A ruby's bases and its
            // annotations are placed in their columns by `ruby-align` (see `boxes::ruby`).
            align: ruby_align(style).unwrap_or_else(|| spacing::line_align(style, rtl)),
            wrap_style: spacing::wrap_style(style),
            metrics: crate::text::LineMetrics {
                // Each run has its own, or its fonts' for `normal`.
                height: None,
                strut: Some(strut),
                trim,
            },
            base_rtl: rtl,
            max_lines: style.clamped_to().and_then(|c| c.lines),
            rare,
        };
        let same = |r: &Rare| r.sides.is_none() && r.moves.is_none();
        if let Some((key, _)) = alike.filter(|_| c.rare.as_deref().is_none_or(same) && read.wide.is_empty()) {
            self.keep_alike(key, c.clone());
            return Some(c);
        }
        Some(if token {
            c
        } else {
            self.with_first_line(owner, run, c, read.wide)
        })
    }

    /// The strut of lines in a block styled `style`, whose font is `font`.
    pub(crate) fn strut(&mut self, style: &ComputedStyle, font: FontId) -> crate::text::LineStrut {
        let font = self.engine.first_available(font);
        let (ascent, descent, natural) = self.engine.metrics(font);
        crate::text::LineStrut::new(
            ascent * style.font_size,
            descent * style.font_size,
            style.line_height_px(natural),
        )
    }

    /// Sets the tab stops of `styles` that count spaces as far apart as spaces of their block (styled `block`) are, with
    /// its letter and word spacing, whatever inline element a tab is in.
    fn space_tabs(&mut self, block: &ComputedStyle, styles: &mut [InlineStyle]) {
        let font = self.engine.choose_for(block).font;
        let word = spacing::run_spacing(block).word;
        let space = self.engine.space_advance(font, block.font_size) + block.letter_spacing + word;
        for tab in styles.iter_mut().filter_map(|s| s.spacing.tab.as_mut()) {
            if let crate::text::TabSize::Spaces(n) = *tab {
                *tab = crate::text::TabSize::Px(n * space);
            }
        }
    }

    /// The text of a leaf made of `run`, or `None` if it's only collapsible whitespace. `token` is what part of a formula
    /// `owner` is, if it's one that holds text.
    pub(crate) fn read(&mut self, owner: NodeId, run: &Run, token: Option<Tag>) -> Option<Read> {
        let style = self.styles.get(owner).expect("owner style");
        let mut b = std::mem::take(&mut self.scratch);
        b.clear();
        b.goes = (
            Frame::of(style.writing_mode),
            style.used_direction() == TextDirection::Rtl,
        );
        // DEBT(until a field's caret knows of letters it can't be between): one in a field does nothing.
        let around = if style.unicode_bidi == UnicodeBidi::Normal || self.replaced.is_field_text(self.tree, owner) {
            None
        } else {
            block_embed(style.unicode_bidi, style.used_direction() == TextDirection::Rtl)
        };
        if let Some(e) = around {
            b.embed(e);
        }
        if self.first_line.is_some() {
            b.align = self.line_align(owner);
        }
        if run.is_cut() {
            self.read_cut(owner, run, &mut b);
        } else {
            // Siblings, all of them whole.
            let mut next = Some(run.first);
            while let Some(n) = next {
                next = (n != run.last).then(|| self.styles.next_laid(self.tree, n)).flatten();
                if self.in_run(owner, n) {
                    self.inline(n, owner, &mut b);
                }
            }
        }
        if style.writing_mode.is_vertical() {
            for s in &mut b.styles {
                if let Some(own) = self.styles.get(s.node) {
                    s.spacing.standing = spacing::standing(own, style.writing_mode);
                }
            }
        }
        if !b.tabs.is_empty() {
            self.space_tabs(style, &mut b.styles);
        }
        // Copied into a spare content: the builder keeps its buffers for the next leaf.
        let mut content = self.spare_content();
        let c = Arc::get_mut(&mut content).expect("not shared");
        b.finish_into(&mut c.runs);
        let italic = style.text_transform == TextTransform::MathAuto;
        if (italic || token == Some(Tag::Operator)) && c.runs.len() == 1 {
            math_letter(&mut b, &mut c.runs[0], italic);
        }
        let first = self.indents(owner, run, style);
        let spacing = style.text_spacing();
        spacing::indent(&mut c.runs, &b.text, spacing.indent, first, spacing.indent_each_line);
        // DEBT(until a line can have a direction of its own): the lines after a break go as the first do.
        let rtl = if style.unicode_bidi == UnicodeBidi::Plaintext {
            reads_from_right(&b.text)
        } else {
            style.used_direction() == TextDirection::Rtl
        };
        let sides = b.sides(style, first, rtl);
        let moves = (!b.moves.is_empty()).then(|| b.moves.drain(..).collect());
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
            let wide = b
                .edges
                .iter()
                .any(|&(at, end, w)| end && w.of != 0.0 && at >= b.text.len());
            last.spacing.ends_at_break = last.edges[1] == 0.0 && !wide;
        }
        let blank = b.is_blank();
        c.text.clear();
        c.text.push_str(&b.text);
        c.run_styles.clear();
        c.run_styles.extend(b.styles.iter().map(|s| s.kept(owner)));
        c.set_spans(&mut b);
        let floats = (!b.floats.is_empty()).then(|| b.floats.iter().map(|f| f.1).collect());
        let held = self.held(&b, &c.spans);
        let outdented = c.runs.first().is_some_and(|r| r.edges[0] < 0.0);
        let any = floats.is_some() || held.is_some() || sides.is_some() || moves.is_some() || outdented;
        let rare = any.then(|| {
            Box::new(Rare {
                floats,
                held,
                sides,
                moves,
                outdented,
                ..Rare::default()
            })
        });
        let wide = b.wide_edges();
        self.scratch = b;
        if blank {
            self.built.spare.push_front(content);
            return None;
        }
        Some(Read {
            content,
            wrap,
            rare,
            wide,
            rtl,
        })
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
        let first = leaf.run().single()?;
        let NodeKind::Text(t) = &self.tree.node(first).kind else {
            return None;
        };
        let old = &leaf.content;
        if leaf.first().is_some()
            || leaf.sides().is_some()
            || leaf.moves().is_some()
            || self.tree.letter_len(first) != 0
            || old.runs.len() != 1
            || old.run_styles.len() != 1
            || !old.spans.is_empty()
            || !plain_text(t.as_bytes())
            // A minus, in a formula (see `Builder::leaf_content`).
            || &**t == "-"
        {
            return None;
        }
        let (run, style) = (old.runs[0].clone(), old.run_styles[0]);
        // Text drawn in another case, or with its spaces discarded, is made by reading it again.
        if self.styles.get(style.node.unwrap_or(leaf.owner)).is_none_or(|s| {
            s.text_transform != TextTransform::None || s.white_space.collapse == WhiteSpaceCollapse::Discard
        }) {
            return None;
        }
        // One with a `unicode-bidi` has controls around it, or goes the way that its text says.
        let owner = self.styles.get(leaf.owner);
        if owner.is_none_or(|s| s.unicode_bidi != UnicodeBidi::Normal) {
            return None;
        }
        let (wrap, words, align, metrics, base_rtl, max_lines, wrap_style) = (
            leaf.wrap,
            leaf.words,
            leaf.align,
            leaf.metrics,
            leaf.base_rtl,
            leaf.max_lines,
            leaf.wrap_style,
        );
        let (fit, floats, outdented) = (leaf.fit(), leaf.floats().cloned(), leaf.outdented());
        let ending = leaf.rare.as_ref().and_then(|r| r.ending.clone());
        let any = fit.is_some() || floats.is_some() || outdented || ending.is_some();
        let rare = any.then(|| {
            Box::new(Rare {
                fit,
                floats,
                outdented,
                ending,
                ..Rare::default()
            })
        });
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
            wrap_style,
            rare,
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
            info.leaf = LeafAt::new(leaf);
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
            info.laid = Laid::of(style);
        }
        // What's in an inline box is its own, not the text's, as is a replaced element's, and a table's part.
        if style.display == Display::None
            || self.stray_part(node)
            || style.display.is_inline_box()
            || self.breaks.contains(&Some(e.tag))
            || self.replaced.is(self.tree, self.styles, node)
        {
            return;
        }
        if let Some(line) = self.tree.generated(node)[crate::dom::LINE] {
            self.mark(line, leaf);
        }
        for child in self.styles.laid_in(self.tree, node) {
            self.mark(child, leaf);
        }
    }

    /// Appends one inline-level node (text or an inline element) to the leaf being built.
    pub(crate) fn inline(&mut self, node: NodeId, parent: NodeId, b: &mut InlineBuilder) {
        match &self.tree.node(node).kind {
            NodeKind::Text(t) => {
                let (letter, mut t) = (self.tree.letter_len(node), t.as_str());
                if letter > 0 {
                    t = &t[letter..];
                    if t.is_empty() {
                        return;
                    }
                    // The rest of the first word, wherever its letter is.
                    b.in_word = !t.starts_with(char::is_whitespace);
                }
                let parent = self.text_parent(node, parent);
                let from = self.styling(parent);
                let style = self.styles.get(from).expect("parent style");
                let mut s = self.run_style(from, style);
                s.0.align = b.align;
                let case = match self.first_line {
                    // Where the first line's own case would make the text longer or shorter.
                    Some(false) => self
                        .styles
                        .get(parent)
                        .map_or(style.text_transform, |s| s.text_transform),
                    _ => style.text_transform,
                };
                b.text(t, style.white_space, case.for_text(style), s);
            }
            NodeKind::Element(e) => {
                let Some(style) = self.styles.get(node) else { return };
                if style.display == Display::None {
                    return;
                }
                if floats(style) {
                    // What's positioned in it may have the inline element as its containing block, as it does itself.
                    b.floats.push((node, b.text.len() as u32, b.holders.last().copied()));
                    return;
                }
                if positioned(style) {
                    // Where a block would go, if it was one: under the line (see `View::inline_layout`).
                    let block = !(style.display.is_inline() || style.display.is_inline_box());
                    let flag = match block {
                        true if b.edged_line() => BLOCK_LEVEL | EDGED,
                        true => BLOCK_LEVEL,
                        false => 0,
                    };
                    // A fixed box's containing block is the viewport's, or a transformed box's, never an inline's.
                    let holder = b
                        .holders
                        .last()
                        .copied()
                        .filter(|_| style.position == Position::Absolute);
                    b.floats.push((node, b.text.len() as u32 | flag, holder));
                    return;
                }
                let around = self.styling(parent);
                if self.breaks.contains(&Some(e.tag)) {
                    let around = self.styling(self.text_parent(node, parent));
                    let parent_style = self.styles.get(around).expect("parent style");
                    let mut s = self.run_style(around, parent_style);
                    s.0.align = b.align;
                    if Some(e.tag) == self.breaks[0] {
                        b.line_break(s);
                    } else {
                        b.word_break(s);
                    }
                    return;
                }
                // An inline box is one object in the text, a box of its own laid out where the text puts it. So is
                // an inline replaced element (an `img`, `svg`, `canvas` or `lottie`, inline unless styled otherwise).
                if style.display.is_inline_box() || self.replaced.is(self.tree, self.styles, node) {
                    let parent_style = self.styles.get(around).expect("parent style");
                    let mut s = self.run_style(around, parent_style);
                    s.0.align = b.align.within(self.box_align(node, style, parent_style));
                    // An image and the like that has a `unicode-bidi` goes as a letter of its `direction` does.
                    let embed = (style.unicode_bidi != UnicodeBidi::Normal && style.display.is_inline())
                        .then(|| embed(style.unicode_bidi, style.used_direction() == TextDirection::Rtl))
                        .flatten();
                    if let Some(e) = embed {
                        b.embed(e);
                    }
                    b.inline_box(node, s);
                    if let Some(&holder) = b.holders.last()
                        && !self.replaced.is(self.tree, self.styles, node)
                    {
                        b.boxes_held.push((b.objects.len() - 1, holder));
                    }
                    if embed.is_some() {
                        b.end_embed();
                    }
                    return;
                }
                let Some(open) = self.open(node, parent, true, b) else {
                    return;
                };
                let mut next = self.styles.laid_in(self.tree, node).next();
                while let Some(child) = next {
                    let mut last = child;
                    if self.stray_part(child) {
                        // An anonymous inline table, of these and those after them.
                        last = self.strays_after(child);
                        self.anonymous_table(child, node, b);
                    } else {
                        self.inline(child, node, b);
                    }
                    next = self.styles.next_laid(self.tree, last);
                }
                self.close(open, true, b);
            }
            NodeKind::Document => {}
        }
    }

    /// The element whose style text `node`, laid out in `parent`, has: the one it's written in, when that has no box.
    #[inline]
    fn text_parent(&self, node: NodeId, parent: NodeId) -> NodeId {
        let written = self.tree.node(node).parent().filter(|&p| self.styles.unboxed(p));
        written.unwrap_or(parent)
    }

    pub(crate) fn run_style(&mut self, node: NodeId, style: &ComputedStyle) -> (InlineStyle, f32) {
        let choice = self.engine.choose_for(style);
        let run = InlineStyle {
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
            language: style.shaping_language(),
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
    /// padding at its inline start and end.
    pub(crate) fn inline_edges(&self, node: NodeId, style: &ComputedStyle) -> [OfWidth; 2] {
        let ctx = style.length_ctx(self.styles.root, (self.viewport.width, self.viewport.height));
        let side = |i: usize| inline_side(node, style, i, &ctx, &self.styles.layout_samples);
        let (left, right) = (side(3), side(1));
        if style.used_direction() == TextDirection::Rtl {
            [right, left]
        } else {
            [left, right]
        }
    }
}

/// Whether text reads the same under every `white-space`: printable ASCII and single spaces between words,
/// nothing to collapse, trim or expand. Not blank.
pub(crate) fn plain_text(b: &[u8]) -> bool {
    // In one pass, as most texts asked about are a word or a number: a space may only follow something else.
    let mut last = b' ';
    for &c in b {
        if !(b' '..=b'~').contains(&c) || (c == b' ' && last == b' ') {
            return false;
        }
        last = c;
    }
    last != b' '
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

/// What [`Builder::read`] makes of a run.
pub(crate) struct Read {
    pub(crate) content: Arc<InlineText>,
    /// Whether its lines wrap.
    pub(crate) wrap: bool,
    /// See [`LeafContent::rare`].
    pub(crate) rare: Option<Box<Rare>>,
    /// The edges in it that are a part of its block's width.
    pub(crate) wide: Vec<WideEdge>,
    /// Whether its lines start at the right.
    pub(crate) rtl: bool,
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

/// Whether `style`'s box scrolls or clips what's in it.
pub(crate) fn clips(style: &ComputedStyle) -> bool {
    style.overflow_x != Overflow::Visible || style.overflow_y != Overflow::Visible
}
