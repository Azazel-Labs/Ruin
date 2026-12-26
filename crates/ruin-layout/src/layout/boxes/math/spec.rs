//! What an element of a formula is and how it's set, from its tag, its attributes and its style.

use std::sync::Arc;

use super::dictionary::Form;
use crate::dom::{Element, NodeId, Tree};
use crate::style::ComputedStyle;
use crate::style::computed::{Display, FontStyle, MathShift, MathStyle, TextAlign, TextDirection};
use crate::style::math::{Name, Names, Tag};
use crate::style::token::tokenize;
use crate::style::values::{Input, Length, LengthCtx};
use crate::text::{FontId, MathConstants, TextEngine};

/// Which scripts a base has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Scripts {
    /// One lower (or under it).
    Low,
    /// One higher (or over it).
    High,
    /// A lower one, then a higher one.
    Both,
}

impl Scripts {
    /// How many children an element with these has, its base among them.
    pub(super) fn children(self) -> usize {
        if self == Scripts::Both { 3 } else { 2 }
    }
}

/// How an element is laid out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    /// `math` itself: a row whose operators always have their spaces.
    Math,
    Row,
    /// An identifier, a number or a string.
    Token,
    /// An `mtext`, which counts as space between operators.
    Words,
    Operator,
    Space,
    Fraction,
    Sqrt,
    Root,
    /// Scripts beside a base.
    Scripts(Scripts),
    /// Scripts over and under it.
    Limits(Scripts),
    Multiscripts,
    Prescripts,
    Padded,
    Table,
    TableRow,
    TableCell,
}

impl Role {
    fn of(tag: Tag) -> Role {
        match tag {
            Tag::Math => Role::Math,
            Tag::Row | Tag::Error | Tag::Phantom | Tag::First => Role::Row,
            Tag::Identifier | Tag::Number => Role::Token,
            Tag::Text | Tag::Annotation => Role::Words,
            Tag::Operator => Role::Operator,
            Tag::Space => Role::Space,
            Tag::Fraction => Role::Fraction,
            Tag::Sqrt => Role::Sqrt,
            Tag::Root => Role::Root,
            Tag::Sub => Role::Scripts(Scripts::Low),
            Tag::Sup => Role::Scripts(Scripts::High),
            Tag::SubSup => Role::Scripts(Scripts::Both),
            Tag::Under => Role::Limits(Scripts::Low),
            Tag::Over => Role::Limits(Scripts::High),
            Tag::UnderOver => Role::Limits(Scripts::Both),
            Tag::Multiscripts => Role::Multiscripts,
            Tag::Prescripts => Role::Prescripts,
            Tag::Padded => Role::Padded,
            Tag::Table => Role::Table,
            Tag::TableRow => Role::TableRow,
            Tag::TableCell => Role::TableCell,
        }
    }

    /// Whether what's in it is text (and what HTML has in text), not parts of a formula.
    pub(super) fn holds_text(self) -> bool {
        matches!(self, Role::Token | Role::Words | Role::Operator)
    }
}

/// A length an attribute gives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Extent {
    Px(f32),
    /// Of whatever it's a length of.
    Fraction(f32),
}

impl Extent {
    /// In pixels, percentages of `whole`.
    pub(super) fn of(self, whole: f32) -> f32 {
        match self {
            Extent::Px(v) => v,
            Extent::Fraction(f) => f * whole,
        }
    }
}

/// An element's lengths, those its attributes give.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Extents {
    pub(super) width: Option<Extent>,
    pub(super) height: Option<Extent>,
    pub(super) depth: Option<Extent>,
    pub(super) lspace: Option<Extent>,
    pub(super) rspace: Option<Extent>,
    pub(super) voffset: Option<Extent>,
    pub(super) min: Option<Extent>,
    pub(super) max: Option<Extent>,
    pub(super) thickness: Option<Extent>,
}

/// What an operator's attributes say in place of the dictionary.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Properties {
    pub(super) form: Option<Form>,
    pub(super) stretchy: Option<bool>,
    pub(super) symmetric: Option<bool>,
    pub(super) largeop: Option<bool>,
    pub(super) movablelimits: Option<bool>,
}

/// What an element is in a formula, and what it's laid out by besides its box's style.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MathSpec {
    pub(super) role: Role,
    /// Whether it's a block of its own, not in a line of text.
    pub(super) block: bool,
    pub(super) rtl: bool,
    /// `math-style: normal`: set as on a line of its own.
    pub(super) display: bool,
    /// `math-shift: compact`: its superscripts go up less.
    pub(super) cramped: bool,
    /// How much of the room a table cell's content leaves goes to its left.
    pub(super) align: f32,
    pub(super) font: FontId,
    pub(super) size: f32,
    /// What the font says of setting math, in em.
    pub(super) k: Arc<MathConstants>,
    pub(super) extents: Extents,
    pub(super) op: Properties,
    /// `accent` and `accentunder`: whether what's over it, or under it, is an accent.
    pub(super) accents: [bool; 2],
    /// How many columns and rows a table's cell covers.
    pub(super) spans: [usize; 2],
}

/// The most columns and rows a cell covers, as in HTML.
const MOST_COLUMNS: usize = 1000;
const MOST_ROWS: usize = 65534;

impl MathSpec {
    /// What element `node`, styled `style`, its lengths resolved with `ctx`, is in a formula: `None` when it isn't
    /// MathML's, or its `display` lays it out as something else.
    pub(crate) fn of(
        names: &Names,
        tree: &Tree,
        node: NodeId,
        style: &ComputedStyle,
        ctx: &LengthCtx,
        engine: &mut TextEngine,
    ) -> Option<MathSpec> {
        if style.display.inner() != Display::Math {
            return None;
        }
        let e = tree.element(node)?;
        // `display: math` on an element that isn't MathML's lays it out as a block.
        let role = Role::of(names.tag(e)?);
        let font = engine
            .choose(
                &style.font_family,
                style.font_weight,
                style.font_style == FontStyle::Italic,
            )
            .font;
        let rtl = style.direction == TextDirection::Rtl;
        let bare = e.attrs.is_empty();
        let extent = |name: Name| {
            if bare {
                None
            } else {
                extent(&names.attr(e, name)?.value, ctx)
            }
        };
        let boolean = |name: Name| if bare { None } else { names.boolean(e, name) };
        let span = |name: Name, most: usize| {
            let n = names.attr(e, name).and_then(|a| a.value.trim().parse::<usize>().ok());
            n.unwrap_or(1).clamp(1, most)
        };
        Some(MathSpec {
            role,
            block: style.display == Display::Math,
            rtl,
            display: style.math.style() == MathStyle::Normal,
            cramped: style.math.shift() == MathShift::Compact,
            align: match style.text_align {
                TextAlign::Left | TextAlign::LegacyLeft => 0.0,
                TextAlign::Right | TextAlign::LegacyRight => 1.0,
                TextAlign::Center | TextAlign::LegacyCenter => 0.5,
                TextAlign::Start | TextAlign::Justify => f32::from(u8::from(rtl)),
                TextAlign::End => f32::from(u8::from(!rtl)),
            },
            font,
            size: style.font_size,
            k: engine.font_math(font).constants.clone(),
            extents: Extents {
                width: extent(Name::Width),
                height: extent(Name::Height),
                depth: extent(Name::Depth),
                lspace: extent(Name::LSpace),
                rspace: extent(Name::RSpace),
                voffset: extent(Name::VOffset),
                min: extent(Name::MinSize),
                max: extent(Name::MaxSize),
                thickness: extent(Name::LineThickness),
            },
            op: Properties {
                form: form(names, e),
                stretchy: boolean(Name::Stretchy),
                symmetric: boolean(Name::Symmetric),
                largeop: boolean(Name::LargeOp),
                movablelimits: boolean(Name::MovableLimits),
            },
            accents: [
                boolean(Name::Accent) == Some(true),
                boolean(Name::AccentUnder) == Some(true),
            ],
            spans: if role == Role::TableCell {
                [span(Name::ColumnSpan, MOST_COLUMNS), span(Name::RowSpan, MOST_ROWS)]
            } else {
                [1, 1]
            },
        })
    }

    /// Whether what's in it is text.
    pub(crate) fn holds_text(&self) -> bool {
        self.role.holds_text()
    }

    /// `v` em in pixels, at the element's size.
    pub(super) fn px(&self, v: f32) -> f32 {
        v * self.size
    }

    /// Of a pair of constants, the one for the style it's set in, in pixels.
    pub(super) fn styled(&self, pair: [f32; 2]) -> f32 {
        self.px(pair[usize::from(self.display)])
    }

    /// How far the line fractions' bars are on is above the baseline.
    pub(super) fn axis(&self) -> f32 {
        self.px(self.k.axis_height)
    }
}

/// A length given without a percentage, and not below zero: what `mspace` and `mpadded` take.
pub(super) fn plain(e: Option<Extent>) -> Option<f32> {
    match e? {
        Extent::Px(v) => Some(v.max(0.0)),
        Extent::Fraction(_) => None,
    }
}

fn form(names: &Names, e: &Element) -> Option<Form> {
    let v = &names.attr(e, Name::Form)?.value;
    [
        ("prefix", Form::Prefix),
        ("infix", Form::Infix),
        ("postfix", Form::Postfix),
    ]
    .into_iter()
    .find(|(n, _)| v.eq_ignore_ascii_case(n))
    .map(|(_, f)| f)
}

/// A length or percentage as MathML's attributes have them, which is as CSS does.
fn extent(v: &str, ctx: &LengthCtx) -> Option<Extent> {
    let toks = tokenize(v);
    let mut i = Input::new(&toks);
    let l = i.length()?;
    if !i.at_end() {
        return None;
    }
    match l {
        Length::Percent(p) => Some(Extent::Fraction(p / 100.0)),
        l => l.to_px(ctx).map(Extent::Px),
    }
}
