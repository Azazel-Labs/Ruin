//! MathML (`display: math`): formulas laid out as MathML Core says, by the measures the font's `MATH` table gives.
//!
//! Every element has a box of its own, as any element does: it takes a background, a border, hover and hit testing.
//! `ruin::flow` sees only the `math` element, which [`View::math_layout`] sizes and places; from there down,
//! [`View::math_box`] lays each element out once, children first, and its parent puts it on its baseline. What
//! isn't MathML in a formula (text, HTML in an `mtext`) is laid out by `ruin::flow`, as wide as its content.
//!
//! A formula is laid out alike however it's asked, so its root keeps what it made ([`MathBox::laid`]) until
//! something in it changes: the questions a line or a flex row asks before placing it cost one layout.

mod dictionary;
mod operator;
mod schemata;
mod spec;
mod table;

use std::sync::Arc;

use crate::flow::{
    AxisStaticEdge, AxisStaticPosition, Line, MaybeMath, MaybeResolve, OofCandidate, OofCandidates, OofPositioningArea,
    Rect, RequestedAxis, ResolveOrZero, SizingMode,
};
use crate::text::{MathShape, Paragraph};

use super::view::{Measure, View};
use super::*;

use dictionary::Form;
use operator::Operator;
pub(crate) use spec::MathSpec;
use spec::{Role, Scripts, plain};

/// An element's box in a formula, by its element (see [`Boxes::set_math`]).
pub(crate) struct MathBox {
    spec: Arc<MathSpec>,
    /// What a formula's root made of its content, until something in it changes.
    laid: Option<Arc<Content>>,
    /// What it draws besides its text and children, and how far its baseline is below its top, as it was last
    /// laid out.
    marks: Marks,
    baseline: f32,
}

/// The lines and the sign a box draws, from its border box's top left.
#[derive(Clone, Debug, Default)]
pub struct Marks {
    /// A fraction's bar, and the line over a root.
    pub bars: Vec<crate::layout::Rect>,
    /// A root's sign: where its paragraph's top left goes.
    pub sign: Option<(f32, f32, Arc<Paragraph>)>,
}

impl Marks {
    /// Whether it draws as `other` does. (A sign's paragraph is made afresh each time: its glyphs say.)
    pub(crate) fn same(&self, other: &Marks) -> bool {
        self.bars == other.bars
            && match (&self.sign, &other.sign) {
                (Some(a), Some(b)) => (a.0, a.1) == (b.0, b.1) && a.2.glyphs == b.2.glyphs,
                (None, None) => true,
                _ => false,
            }
    }
}

/// Text in a formula as its line has it: its width, how far its ink reaches above and below its baseline, and what
/// the font says of its glyph when it's one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Token {
    pub(crate) width: f32,
    pub(crate) ascent: f32,
    pub(crate) descent: f32,
    pub(crate) italic: f32,
    pub(crate) accent: Option<f32>,
}

/// The size a character is drawn at in place of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stretched {
    /// How tall it is, or how wide unless it's `vertical`.
    pub(crate) target: f32,
    pub(crate) vertical: bool,
    /// How much further above its baseline it reaches than below, whatever its glyph does.
    pub(crate) lean: Option<f32>,
}

/// The size an operator is asked to stretch to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Stretch {
    #[default]
    No,
    /// To reach as far above and below the baseline as what's beside it.
    Block(f32, f32),
    /// To be as wide as what it's over or under.
    Inline(f32),
}

/// What a box is laid out for: where the operator it is (or holds, see [`View::core`]) stands, and what that
/// stretches to.
#[derive(Clone, Copy, Debug, Default)]
struct Ask {
    form: Form,
    stretch: Stretch,
}

impl Ask {
    /// For a script, which comes after what it's on.
    const SCRIPT: Ask = Ask {
        form: Form::Postfix,
        stretch: Stretch::No,
    };
}

/// A box laid out, its own children placed in it.
#[derive(Clone, Debug, Default)]
struct Out {
    /// Its border box, and how far its baseline is below its top.
    size: Size<f32>,
    baseline: f32,
    margin: Rect<f32>,
    /// Its italic correction, and where an accent goes over it from its margin box's left.
    italic: f32,
    accent: Option<f32>,
    /// What's positioned in it and held by a box further out.
    held: OofCandidates,
}

impl Out {
    /// Its margin box's width, and how far that reaches above and below its baseline.
    fn width(&self) -> f32 {
        self.margin.left + self.size.width + self.margin.right
    }

    fn ascent(&self) -> f32 {
        self.baseline + self.margin.top
    }

    fn descent(&self) -> f32 {
        self.size.height - self.baseline + self.margin.bottom
    }
}

/// A child in its parent's content.
#[derive(Clone, Debug)]
struct Placed {
    k: NodeId,
    /// Its margin box's left from the content's, and how far its baseline is above the content's.
    x: f32,
    up: f32,
    out: Out,
}

/// A line in a box's content: from `x` across `width`, its top `up` above the baseline, `thickness` tall.
#[derive(Clone, Copy, Debug)]
struct Bar {
    x: f32,
    up: f32,
    width: f32,
    thickness: f32,
}

/// What's in a box's content box, about its baseline.
#[derive(Clone, Debug, Default)]
struct Content {
    width: f32,
    ascent: f32,
    descent: f32,
    italic: f32,
    accent: Option<f32>,
    kids: Vec<Placed>,
    bars: Vec<Bar>,
    /// A root's sign: its left, how far its own baseline is above the content's, and its shape.
    sign: Option<(f32, f32, MathShape)>,
    /// Whether it's centered in a box wider than it, rather than at its start.
    centered: bool,
    /// How much of the room it leaves goes to its left, where that's said (in a table's cell).
    align: Option<f32>,
}

impl Content {
    /// Puts child `k`, laid out as `out`, at `x` with its baseline `up` above this one's.
    fn put(&mut self, k: NodeId, x: f32, up: f32, out: Out) {
        self.kids.push(Placed { k, x, up, out });
    }

    /// Grows it to reach as far above and below its baseline as `out` does with its own `up` above.
    fn reach(&mut self, out: &Out, up: f32) {
        self.ascent = self.ascent.max(out.ascent() + up);
        self.descent = self.descent.max(out.descent() - up);
    }

    /// Nothing yet, for growing: its ascent and descent the least there are.
    fn empty() -> Content {
        Content {
            ascent: f32::NEG_INFINITY,
            descent: f32::NEG_INFINITY,
            ..Content::default()
        }
    }

    /// It once grown, an empty one with no height.
    fn done(mut self) -> Content {
        if self.ascent == f32::NEG_INFINITY {
            (self.ascent, self.descent) = (0.0, 0.0);
        }
        self
    }
}

/// How a box is sized in its frame: its edges, and its own sizes where its style gives them.
struct Sizing {
    padding: Rect<f32>,
    border: Rect<f32>,
    margin: Rect<f32>,
    /// Its border box's, as its style has it.
    size: Size<Option<f32>>,
    min: Size<Option<f32>>,
    max: Size<Option<f32>>,
}

impl Sizing {
    /// No edges, and as big as its content.
    const NONE: Sizing = Sizing {
        padding: Rect::ZERO,
        border: Rect::ZERO,
        margin: Rect::ZERO,
        size: Size::NONE,
        min: Size::NONE,
        max: Size::NONE,
    };
}

impl Boxes {
    /// Sets what element `dom`'s box is in a formula: `None` for a box that isn't in one, or that CSS lays out
    /// another way.
    pub(crate) fn set_math(&mut self, dom: usize, spec: Option<MathSpec>) {
        if spec.is_none() && self.maths.len() <= dom {
            return;
        }
        if self.maths.len() <= dom {
            self.maths.resize_with(dom + 1, || None);
        }
        self.maths[dom] = spec.map(|spec| {
            Box::new(MathBox {
                spec: Arc::new(spec),
                laid: None,
                marks: Marks::default(),
                baseline: 0.0,
            })
        });
    }

    /// Sets what element `dom`'s box, restyled where it is, is in a formula. Returns whether that's something
    /// else than it was: it's then to be laid out again.
    pub(crate) fn restyle_math(&mut self, dom: usize, spec: Option<MathSpec>) -> bool {
        match (self.maths.get_mut(dom).and_then(Option::as_mut), spec) {
            (Some(m), Some(spec)) => {
                let new = *m.spec != spec;
                if new {
                    m.spec = Arc::new(spec);
                }
                new
            }
            (None, None) => false,
            (_, spec) => {
                self.set_math(dom, spec);
                true
            }
        }
    }

    /// How far formula `n`'s baseline is below its top, as it was last laid out.
    pub(crate) fn math_baseline(&self, n: NodeId) -> Option<f32> {
        if self.lays_out_math(n) {
            self.math_box(n).map(|m| m.baseline)
        } else {
            None
        }
    }

    fn math_box(&self, n: NodeId) -> Option<&MathBox> {
        match self.kind(n) {
            Kind::Element(dom) | Kind::TextBox(dom, _) => self.maths.get(dom.index())?.as_deref(),
            _ => None,
        }
    }

    fn math_box_mut(&mut self, n: NodeId) -> Option<&mut MathBox> {
        match self.kind(n) {
            Kind::Element(dom) | Kind::TextBox(dom, _) => self.maths.get_mut(dom.index())?.as_deref_mut(),
            _ => None,
        }
    }

    /// What box `n` is in a formula, if it's in one.
    fn math(&self, n: NodeId) -> Option<Arc<MathSpec>> {
        self.math_box(n).map(|m| m.spec.clone())
    }

    /// Whether box `n` is one of a formula's.
    pub(crate) fn is_math(&self, n: NodeId) -> bool {
        !self.maths.is_empty() && self.math_box(n).is_some()
    }

    /// Whether [`View::math_layout`] lays box `n` out, rather than `ruin::flow` as it would any box: every box of a
    /// formula but those that hold text, which it lays out as a leaf or as a block of what's in them.
    pub(crate) fn lays_out_math(&self, n: NodeId) -> bool {
        !self.maths.is_empty()
            && matches!(self.kind(n), Kind::Element(_))
            && self.math_box(n).is_some_and(|m| !m.spec.role.holds_text())
    }

    /// Forgets what formula root `n` made, if it's one.
    pub(crate) fn forget_math(&mut self, n: NodeId) {
        if !self.maths.is_empty()
            && let Some(m) = self.math_box_mut(n)
        {
            m.laid = None;
        }
    }

    /// What box `n` draws besides its text and children, if it draws anything.
    pub(crate) fn math_marks(&self, n: NodeId) -> Option<&Marks> {
        if self.maths.is_empty() {
            return None;
        }
        let marks = &self.math_box(n)?.marks;
        (!marks.bars.is_empty() || marks.sign.is_some()).then_some(marks)
    }
}

impl<M: Measure> View<'_, M> {
    /// Lays out box `n`, a formula's root (or an element of one that isn't in one), for `ruin::flow`.
    pub(crate) fn math_layout(&mut self, n: NodeId, inputs: LayoutInput) -> LayoutOutput {
        let Some(spec) = self.boxes.math(n) else {
            return LayoutOutput::HIDDEN;
        };
        let content = match self.boxes.math_box(n).and_then(|m| m.laid.clone()) {
            Some(c) => c,
            None => {
                profiling::scope!("ruin math");
                let c = Arc::new(self.math_content(n, &spec, Ask::default()));
                if let Some(m) = self.boxes.math_box_mut(n) {
                    m.laid = Some(c.clone());
                }
                c
            }
        };
        let mut s = self.math_sizing(n, inputs.parent_size);
        if inputs.sizing_mode == SizingMode::ContentSize {
            (s.size, s.min, s.max) = (Size::NONE, Size::NONE, Size::NONE);
        }
        s.size = inputs.known_dimensions.or(s.size.maybe_clamp(s.min, s.max));
        let out = self.math_place(n, &spec, &content, &s, inputs.run_mode == RunMode::PerformLayout);
        let baseline = Some(out.baseline);
        let mut output = LayoutOutput::from_sizes_and_baselines(
            out.size,
            crate::flow::ScrollableOverflow::ZERO,
            Baselines {
                first: baseline,
                last: baseline,
            },
        );
        if inputs.run_mode == RunMode::PerformLayout {
            output.oof_candidates = out.held;
            output.oof_positioning_area = Some(positioning_area(out.size, s.border));
        }
        output
    }

    /// Lays out box `n` of a formula, asked `ask`, and what's in it.
    fn math_box(&mut self, n: NodeId, ask: Ask) -> Out {
        let spec = match self.boxes.math(n) {
            Some(spec) => spec,
            None => return self.foreign(n),
        };
        let content = match self.boxes.kind(n) {
            // Text alone, whatever element it's in.
            kind @ Kind::TextBox(..) if self.node(n).len == 0 => match spec.role {
                Role::Operator => self.operator(n, &spec, ask),
                _ => self.token(kind),
            },
            _ if spec.role.holds_text() => return self.foreign(n),
            _ => self.math_content(n, &spec, ask),
        };
        let mut s = self.math_sizing(n, Size::NONE);
        s.size = s.size.maybe_clamp(s.min, s.max);
        let mut out = self.math_place(n, &spec, &content, &s, true);
        // What's positioned in it, and not held further in.
        let mut output = LayoutOutput::from_outer_size(out.size);
        output.oof_candidates = out.held;
        output.oof_positioning_area = Some(positioning_area(out.size, s.border));
        crate::flow::compute_oof_layout(self, n, &mut output);
        out.held = output.oof_candidates;
        out
    }

    /// What's in box `n`, an element of a formula that isn't text alone.
    fn math_content(&mut self, n: NodeId, spec: &MathSpec, ask: Ask) -> Content {
        let kids = self.math_kids(n);
        let mut content = match spec.role {
            Role::Space => Content {
                width: plain(spec.extents.width).unwrap_or(0.0),
                ascent: plain(spec.extents.height).unwrap_or(0.0),
                descent: plain(spec.extents.depth).unwrap_or(0.0),
                ..Content::default()
            },
            Role::Fraction if kids.len() == 2 => self.fraction(&kids, spec, ask),
            Role::Sqrt => self.radical(&kids, None, spec),
            Role::Root if kids.len() == 2 => self.radical(&kids[..1], Some(kids[1]), spec),
            Role::Scripts(s) if kids.len() == s.children() => self.scripts(&kids, s, spec, ask),
            Role::Limits(s) if kids.len() == s.children() => self.limits(&kids, s, spec, ask),
            Role::Multiscripts => match self.multiscripts(&kids, spec, ask) {
                Some(c) => c,
                None => self.math_row(&kids, ask, false),
            },
            Role::Padded => self.padded(&kids, spec, ask),
            Role::Table => self.table(n, spec),
            _ => self.math_row(&kids, ask, spec.role == Role::Math),
        };
        content.centered |= spec.role == Role::Math && spec.block;
        content
    }

    /// The children of `n` in its flow that are drawn.
    fn math_kids(&self, n: NodeId) -> Vec<NodeId> {
        self.boxes
            .kids_of(n)
            .iter()
            .copied()
            .filter(|&k| !self.boxes.out_of_flow(k) && self.boxes.style_at(k).display != crate::flow::Display::None)
            .collect()
    }

    /// Lays out what's in a formula and isn't MathML, or an element whose text holds other boxes, with
    /// `ruin::flow`, as wide as its content.
    fn foreign(&mut self, n: NodeId) -> Out {
        let margin = self.math_sizing(n, Size::NONE).margin;
        let mut input = LayoutInput {
            run_mode: RunMode::ComputeSize,
            sizing_mode: SizingMode::InherentSize,
            axis: RequestedAxis::Horizontal,
            known_dimensions: Size::NONE,
            known_dimensions_are_definite: Size {
                width: false,
                height: false,
            },
            parent_size: Size::NONE,
            available_space: Size {
                width: AvailableSpace::MaxContent,
                height: AvailableSpace::MaxContent,
            },
            vertical_margins_are_collapsible: Line::FALSE,
        };
        let width = self.compute_child_layout(n, input).size.width;
        input.run_mode = RunMode::PerformLayout;
        input.axis = RequestedAxis::Both;
        input.known_dimensions.width = Some(width);
        input.known_dimensions_are_definite.width = true;
        input.available_space.width = AvailableSpace::Definite(width);
        let out = self.compute_child_layout(n, input);
        let baseline = self.first_baseline(n, &out);
        Out {
            size: out.size,
            baseline,
            margin,
            held: out.oof_candidates,
            ..Out::default()
        }
    }

    /// Where box `n`'s first line sits from its top, laid out as `out`: at its bottom with no line.
    fn first_baseline(&mut self, n: NodeId, out: &LayoutOutput) -> f32 {
        if let Some(b) = out.baselines.first {
            return b;
        }
        let kind = self.boxes.kind(n);
        if self.node(n).len == 0 && matches!(kind, Kind::Text(_) | Kind::TextBox(..)) {
            let s = self.math_sizing(n, Size::NONE);
            let edges = s.padding + s.border;
            let width = (out.size.width - edges.horizontal_axis_sum()).max(0.0);
            if let Some((first, _)) = self.measure.baselines(kind, width, None) {
                return edges.top + first;
            }
        }
        out.size.height
    }

    /// Text alone, as tall as its ink.
    fn token(&mut self, kind: Kind) -> Content {
        let t = self.measure.math_token(kind, None).unwrap_or_default();
        Content {
            width: t.width,
            ascent: t.ascent,
            descent: t.descent,
            italic: t.italic,
            accent: t.accent,
            ..Content::default()
        }
    }

    /// Box `n`'s edges and sizes, percentages those of `parent`.
    fn math_sizing(&self, n: NodeId, parent: Size<Option<f32>>) -> Sizing {
        let style = self.boxes.style_at(n);
        let calc = |v, b| self.boxes.resolve_calc(v, b);
        let padding = style.padding.resolve_or_zero(parent.width, calc);
        let border = style.border.resolve_or_zero(parent.width, calc);
        let adjust = if style.box_sizing == crate::flow::BoxSizing::ContentBox {
            (padding + border).sum_axes()
        } else {
            Size::ZERO
        };
        Sizing {
            padding,
            border,
            margin: style.margin.resolve_or_zero(parent.width, calc),
            size: style.size.maybe_resolve(parent, calc).maybe_add(adjust),
            min: style.min_size.maybe_resolve(parent, calc).maybe_add(adjust),
            max: style.max_size.maybe_resolve(parent, calc).maybe_add(adjust),
        }
    }

    /// Puts `content` in box `n`, sized by `s`: the box laid out, its children in their places when `keep`.
    fn math_place(&mut self, n: NodeId, spec: &MathSpec, content: &Content, s: &Sizing, keep: bool) -> Out {
        let edges = s.padding + s.border;
        let (left, top) = (edges.left, edges.top);
        let pb = edges.sum_axes();
        let size = s
            .size
            .unwrap_or(Size {
                width: content.width + pb.width,
                height: (content.ascent + content.descent).max(0.0) + pb.height,
            })
            .maybe_clamp(s.min, s.max)
            .maybe_max(pb.map(Some));
        // In a box wider than it, content starts at the start or is centered.
        let spare = size.width - pb.width - content.width;
        let dx = left
            + match (content.align, content.centered, spec.rtl) {
                (Some(a), ..) => a * spare.max(0.0),
                (None, true, _) => 0.5 * spare.max(0.0),
                (None, false, true) => spare,
                (None, false, false) => 0.0,
            };
        let baseline = top + content.ascent;
        let mut out = Out {
            size,
            baseline,
            margin: s.margin,
            // A letter leans out of its box by less with padding after it. (MathML Core adds the padding to the lean,
            // which would leave it twice.)
            italic: (content.italic - edges.right).max(0.0),
            accent: None,
            held: OofCandidates::new(),
        };
        out.accent = content.accent.map(|a| a + dx + s.margin.left);
        if !keep {
            return out;
        }
        // Right to left, what's laid out from the left goes from the right.
        let across = |x: f32, width: f32| dx + if spec.rtl { content.width - x - width } else { x };
        for p in &content.kids {
            let ks = self.math_sizing(p.k, Size::NONE);
            let layout = Layout {
                order: self.boxes.kids_of(n).iter().position(|&k| k == p.k).unwrap_or(0) as u32,
                location: Point {
                    x: across(p.x, p.out.width()) + p.out.margin.left,
                    y: baseline - p.up - p.out.baseline,
                },
                size: p.out.size,
                scrollbar_size: Size::ZERO,
                border: ks.border,
                padding: ks.padding,
                margin: p.out.margin,
            };
            self.set_unrounded_layout(p.k, &layout);
            let mut held = p.out.held.clone();
            if !held.is_empty() {
                held.translate(layout.location);
                out.held.append(&mut held);
            }
        }
        // What's positioned starts at the content box's corner, and is placed by the box that holds it.
        for (order, &k) in self.boxes.kids_of(n).iter().enumerate() {
            if self.boxes.out_of_flow(k) && self.boxes.style_at(k).display != crate::flow::Display::None {
                out.held.push(OofCandidate {
                    node: k,
                    order: order as u32,
                    position: self.boxes.style_at(k).position,
                    top_layer: self.boxes.top_layer(k),
                    static_position: Point {
                        x: AxisStaticPosition::from_edge(left, AxisStaticEdge::Start),
                        y: AxisStaticPosition::from_edge(top, AxisStaticEdge::Start),
                    },
                });
            }
        }
        let marks = Marks {
            bars: content
                .bars
                .iter()
                .map(|b| crate::layout::Rect::new(across(b.x, b.width), baseline - b.up, b.width, b.thickness))
                .collect(),
            sign: content.sign.as_ref().map(|(x, up, shape)| {
                let p = shape.paragraph(spec.font, spec.size, 0, 0, 0.0);
                (across(*x, shape.width), baseline - up - shape.ascent, Arc::new(p))
            }),
        };
        if let Some(m) = self.boxes.math_box_mut(n) {
            let moved = !m.marks.same(&marks);
            (m.marks, m.baseline) = (marks, baseline);
            if moved && self.boxes.track {
                self.boxes.changed.push(n);
            }
        }
        out
    }

    /// Lays `kids` out in a row on one baseline: `root` when it's the formula's own, whose operators have their
    /// spaces around them even when there's nothing else (an operator alone in any other row leaves its spaces to the
    /// row it's in).
    fn math_row(&mut self, kids: &[NodeId], ask: Ask, root: bool) -> Content {
        let cores: Vec<Option<NodeId>> = kids.iter().map(|&k| self.core(k)).collect();
        // The first and the last child that isn't space, when there's more than one, say where the operators
        // between them stand.
        let solid: Vec<usize> = (0..kids.len()).filter(|&i| !self.space_like(kids[i])).collect();
        let alone = solid.len() == 1 && cores[solid[0]].is_some() && !root;
        let form = |i: usize| match solid[..] {
            _ if alone => ask.form,
            [first, .., _] if first == i => Form::Prefix,
            [.., _, last] if last == i => Form::Postfix,
            _ => Form::Infix,
        };
        let ops: Vec<Option<Operator>> = (0..kids.len())
            .map(|i| cores[i].map(|c| self.operator_of(c, form(i))))
            .collect();
        let grows = |i: usize| ops[i].as_ref().is_some_and(|o| o.stretchy && !o.across);
        let mut outs: Vec<Option<Out>> = vec![None; kids.len()];
        let mut stretch = ask.stretch;
        if !alone {
            // Operators stretch to what's beside them, laid out first.
            let mut beside: Option<(f32, f32)> = None;
            for (i, &k) in kids.iter().enumerate() {
                if grows(i) {
                    continue;
                }
                let out = self.math_box(
                    k,
                    Ask {
                        form: form(i),
                        stretch: Stretch::No,
                    },
                );
                let (a, d) = beside.unwrap_or((f32::NEG_INFINITY, f32::NEG_INFINITY));
                beside = Some((a.max(out.ascent()), d.max(out.descent())));
                outs[i] = Some(out);
            }
            let (a, d) = beside.unwrap_or((0.0, 0.0));
            stretch = Stretch::Block(a, d);
        }
        let spaced = !alone;
        let mut content = Content::empty();
        let mut italic = 0.0;
        for (i, &k) in kids.iter().enumerate() {
            let out = match outs[i].take() {
                Some(out) => out,
                None => self.math_box(k, Ask { form: form(i), stretch }),
            };
            let op = ops[i].as_ref();
            // A slanted letter leans over what comes after it, unless that leans too.
            let slanted = op.is_none() && out.italic != 0.0;
            if let Some(op) = op.filter(|_| spaced) {
                content.width += op.lspace;
            }
            if !slanted {
                content.width += italic;
            }
            italic = if slanted { out.italic } else { 0.0 };
            let x = content.width;
            content.width += out.width();
            if let Some(op) = op.filter(|_| spaced) {
                content.width += op.rspace;
            }
            content.reach(&out, 0.0);
            content.italic = out.italic;
            if kids.len() == 1 {
                content.accent = out.accent;
            }
            content.put(k, x, 0.0, out);
        }
        if kids.len() > 1 || root {
            // Its last letter's lean is in its width.
            content.width += italic;
            if italic != 0.0 {
                content.italic = 0.0;
            }
        }
        content.done()
    }

    /// The operator box `n` is, or holds as its core (an "embellished operator"): an `mo`, one with scripts on it or
    /// over a fraction's bar, or one in a row of nothing else but space.
    fn core(&self, n: NodeId) -> Option<NodeId> {
        let spec = self.boxes.math(n)?;
        match spec.role {
            Role::Operator => matches!(self.boxes.kind(n), Kind::TextBox(..)).then_some(n),
            Role::Scripts(_) | Role::Limits(_) | Role::Multiscripts | Role::Fraction => {
                self.core(*self.math_kids(n).first()?)
            }
            Role::Row | Role::Padded => {
                let mut core = None;
                for k in self.math_kids(n) {
                    if self.space_like(k) {
                        continue;
                    }
                    if core.is_some() {
                        return None;
                    }
                    core = Some(self.core(k)?);
                }
                core
            }
            _ => None,
        }
    }

    /// Whether box `n` is only space or words between the formula's parts: an `mspace`, an `mtext`, or a row of them.
    fn space_like(&self, n: NodeId) -> bool {
        let Some(spec) = self.boxes.math(n) else {
            return false;
        };
        match spec.role {
            Role::Space | Role::Words => true,
            Role::Row | Role::Padded => {
                matches!(self.boxes.kind(n), Kind::Element(_)) && self.math_kids(n).iter().all(|&k| self.space_like(k))
            }
            _ => false,
        }
    }

    /// The operator `core` is, standing as `form` says.
    fn operator_of(&mut self, core: NodeId, form: Form) -> Operator {
        let text = self.measure.math_text(self.boxes.kind(core));
        match self.boxes.math(core) {
            Some(spec) => Operator::of(&spec, text, form),
            None => Operator::default(),
        }
    }

    /// The operator that's the core of `n`, if it's one.
    fn base_operator(&mut self, n: NodeId, form: Form) -> Option<Operator> {
        let core = self.core(n)?;
        Some(self.operator_of(core, form))
    }
}

/// The area a box `size` big with borders `border` places what's positioned in it in.
fn positioning_area(size: Size<f32>, border: Rect<f32>) -> OofPositioningArea {
    OofPositioningArea {
        size: Size {
            width: size.width - border.horizontal_axis_sum(),
            height: size.height - border.vertical_axis_sum(),
        },
        offset: Point {
            x: border.left,
            y: border.top,
        },
    }
}
