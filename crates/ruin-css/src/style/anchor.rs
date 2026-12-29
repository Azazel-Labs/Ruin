//! CSS Anchor Positioning's values (`docs/anchor.md`): anchor names, and the
//! `anchor()` and `anchor-size()` functions, which are lengths that only layout can resolve.
//!
//! Names and functions are interned for the life of the process, as math functions are, so the lengths that hold
//! them stay `Copy`.

use std::cell::Cell;
use std::sync::{Arc, LazyLock, Mutex, RwLock};

use crate::hash::FastMap;

use crate::style::token::{Tok, lowercase};
use crate::style::values::{Input, Length};

/// An anchor name, a `<dashed-ident>` such as `--menu`: interned, so two equal names are the same.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AnchorName(u32);

/// The names interned, by name and by number.
type Names = (FastMap<Box<str>, u32>, Vec<&'static str>);

static NAMES: LazyLock<Mutex<Names>> = LazyLock::new(Mutex::default);

/// The bit that tells an opener's name ([`AnchorName::opener`]) from those interned.
const OPENER: u32 = 1 << 31;

impl AnchorName {
    /// `position-anchor: none`, which no element has as its name.
    pub(crate) const NONE: AnchorName = AnchorName(u32::MAX);
    /// `position-anchor: auto`, where nothing is the box's anchor without a name.
    pub(crate) const AUTO: AnchorName = AnchorName(u32::MAX - 1);

    /// Whether it's a keyword of `position-anchor`, not a name.
    pub(crate) fn is_keyword(self) -> bool {
        self == AnchorName::NONE || self == AnchorName::AUTO
    }

    /// The name `name` (with its two dashes), interned.
    pub fn new(name: &str) -> AnchorName {
        let mut names = NAMES.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(&id) = names.0.get(name) {
            return AnchorName(id);
        }
        let id = names.1.len() as u32;
        names.1.push(Box::leak(name.into()));
        names.0.insert(name.into(), id);
        AnchorName(id)
    }

    /// The name the element at DOM index `index` has for what it opened, which has no other default anchor. No
    /// style sheet can write it.
    pub(crate) fn opener(index: usize) -> AnchorName {
        AnchorName(OPENER | index as u32)
    }

    /// The name, with its two dashes: empty for an opener's.
    pub fn as_str(self) -> &'static str {
        if self == AnchorName::NONE {
            return "none";
        }
        if self == AnchorName::AUTO {
            return "auto";
        }
        if self.0 & OPENER != 0 {
            return "";
        }
        NAMES.lock().unwrap_or_else(|e| e.into_inner()).1[self.0 as usize]
    }

    /// A `<dashed-ident>` next in `i`, escapes decoded.
    pub(crate) fn parse(i: &mut Input<'_, '_>) -> Option<AnchorName> {
        match i.peek()? {
            Tok::Ident(s) => {
                let name = AnchorName::of(s)?;
                i.next();
                Some(name)
            }
            _ => None,
        }
    }

    /// `position-anchor`'s value next in `i`: `None` for `normal`.
    pub(crate) fn parse_default(i: &mut Input<'_, '_>) -> Option<Option<AnchorName>> {
        Some(if i.eat_ident("normal") {
            None
        } else if i.eat_ident("none") {
            Some(AnchorName::NONE)
        } else if i.eat_ident("auto") {
            Some(AnchorName::AUTO)
        } else {
            Some(AnchorName::parse(i)?)
        })
    }

    /// The name an identifier token spells, escapes decoded, if it's a `<dashed-ident>`.
    pub(crate) fn of(raw: &str) -> Option<AnchorName> {
        let s = crate::style::token::name_value(raw);
        (s.starts_with("--") && s.len() > 2).then(|| AnchorName::new(&s))
    }
}

impl std::fmt::Debug for AnchorName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// `anchor-scope`: which anchor names a box keeps to its subtree, for only the boxes in it to be placed against.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum AnchorScope {
    #[default]
    None,
    /// Every name.
    All,
    Names(Arc<[AnchorName]>),
}

impl AnchorScope {
    /// Whether it keeps `name` to the subtree.
    pub fn covers(&self, name: AnchorName) -> bool {
        match self {
            AnchorScope::None => false,
            // What opened a box is its anchor from anywhere.
            AnchorScope::All => name.0 & OPENER == 0,
            AnchorScope::Names(names) => names.contains(&name),
        }
    }

    /// `anchor-scope`'s value, next in `i`.
    pub(crate) fn parse(i: &mut Input<'_, '_>) -> Option<AnchorScope> {
        if i.eat_ident("none") {
            return Some(AnchorScope::None);
        }
        if i.eat_ident("all") {
            return Some(AnchorScope::All);
        }
        let mut names = vec![AnchorName::parse(i)?];
        while i.eat(Tok::Comma) {
            names.push(AnchorName::parse(i)?);
        }
        Some(AnchorScope::Names(names.into()))
    }
}

/// The cells of one axis of `position-area`, which the anchor's two edges split its containing block into: 0 is
/// before the anchor (left, top), 1 the anchor's own span and 2 after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AreaSpan {
    /// The first and last cell it spans.
    pub first: u8,
    pub last: u8,
    /// Whether it was given in logical terms in the inline axis (`start`, `inline-end`, `x-start`...), so the
    /// cells count from the right in a right-to-left containing block.
    pub logical: bool,
}

impl AreaSpan {
    const ALL: AreaSpan = AreaSpan {
        first: 0,
        last: 2,
        logical: false,
    };

    /// The cells counted from the left (or top): flipped where it's logical and the containing block is
    /// right-to-left (`rtl`).
    pub fn physical(self, rtl: bool) -> (u8, u8) {
        if self.logical && rtl {
            (2 - self.last, 2 - self.first)
        } else {
            (self.first, self.last)
        }
    }
}

/// `position-area`: a box's containing block is the cells around its default anchor it names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PositionArea {
    pub x: AreaSpan,
    pub y: AreaSpan,
}

/// The axis a `position-area` keyword is for.
#[derive(Clone, Copy, PartialEq)]
enum AreaAxis {
    X,
    Y,
    Either,
}

/// A `position-area` keyword's axis and cells.
fn area_keyword(word: &str) -> Option<(AreaAxis, AreaSpan)> {
    let span = |first, last, logical| AreaSpan { first, last, logical };
    match word {
        "center" => return Some((AreaAxis::Either, span(1, 1, false))),
        "span-all" => return Some((AreaAxis::Either, AreaSpan::ALL)),
        "left" => return Some((AreaAxis::X, span(0, 0, false))),
        "right" => return Some((AreaAxis::X, span(2, 2, false))),
        "span-left" => return Some((AreaAxis::X, span(0, 1, false))),
        "span-right" => return Some((AreaAxis::X, span(1, 2, false))),
        "top" => return Some((AreaAxis::Y, span(0, 0, false))),
        "bottom" => return Some((AreaAxis::Y, span(2, 2, false))),
        "span-top" => return Some((AreaAxis::Y, span(0, 1, false))),
        "span-bottom" => return Some((AreaAxis::Y, span(1, 2, false))),
        _ => {}
    }
    // The logical ones: [span-]?[self-]?[x-|y-|inline-|block-]?(start|end). Ruin lays out horizontal-tb only, so
    // x and inline are the inline axis, and y and block the block axis, whose start is always its top.
    let (spans, rest) = match word.strip_prefix("span-") {
        Some(rest) => (true, rest),
        None => (false, word),
    };
    let rest = rest.strip_prefix("self-").unwrap_or(rest);
    let (axis, side) = match rest.split_once('-') {
        Some(("x" | "inline", side)) => (AreaAxis::X, side),
        Some(("y" | "block", side)) => (AreaAxis::Y, side),
        None => (AreaAxis::Either, rest),
        _ => return None,
    };
    let (first, last) = match (side, spans) {
        ("start", false) => (0, 0),
        ("end", false) => (2, 2),
        ("start", true) => (0, 1),
        ("end", true) => (1, 2),
        _ => return None,
    };
    Some((axis, span(first, last, true)))
}

impl PositionArea {
    /// `position-area`'s value next in `i`, with `None` for `none`: one keyword or two, for different axes. One
    /// for one axis spans all of the other; one for either is both, and two for either are the block axis's,
    /// then the inline axis's.
    pub(crate) fn parse(i: &mut Input<'_, '_>) -> Option<Option<PositionArea>> {
        if i.eat_ident("none") {
            return Some(None);
        }
        let first = area_keyword(&lowercase(i.ident()?))?;
        let second = match i.peek() {
            Some(Tok::Ident(_)) => Some(area_keyword(&lowercase(i.ident()?))?),
            _ => None,
        };
        let inline = |s: AreaSpan| s;
        let block = |s: AreaSpan| AreaSpan { logical: false, ..s };
        use AreaAxis::*;
        let (x, y) = match (first, second) {
            ((X, s), None) => (inline(s), AreaSpan::ALL),
            ((Y, s), None) => (AreaSpan::ALL, block(s)),
            ((Either, s), None) => (inline(s), block(s)),
            ((X, a), Some((Y | Either, b))) | ((Either, a), Some((Y, b))) => (inline(a), block(b)),
            ((Y | Either, a), Some((X | Either, b))) => (inline(b), block(a)),
            _ => return None,
        };
        Some(Some(PositionArea { x, y }))
    }
}

/// Which edge of the anchor `anchor()` is the position of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AnchorSide {
    Top,
    Right,
    Bottom,
    Left,
    /// The start or end of the axis of the inset it's in, in the containing block's writing mode, or the
    /// positioned box's own (`self-start`, `self-end`).
    Start,
    End,
    SelfStart,
    SelfEnd,
    /// The anchor's edge on the same side as the inset it's in, or the opposite one.
    Inside,
    Outside,
    Center,
    /// That far from the start edge to the end edge, 0 to 1.
    Fraction(f32),
}

/// Which of the anchor's lengths `anchor-size()` is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnchorSize {
    Width,
    Height,
    /// In the containing block's writing mode.
    Block,
    Inline,
    /// In the positioned box's writing mode.
    SelfBlock,
    SelfInline,
    /// The one along the axis of the property it's in.
    Axis,
}

/// What an anchor function measures.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AnchorWhat {
    Side(AnchorSide),
    Size(AnchorSize),
    /// Layout's form of a side, which [`settle`] gives: the point `at` (0 to 1) across the anchor along the
    /// vertical or horizontal axis, as a distance from the containing block's start edge on that axis, or its end
    /// edge (`from_end`, in a `bottom` or `right` inset).
    At {
        vertical: bool,
        at: f32,
        from_end: bool,
    },
}

/// An `anchor()` or `anchor-size()`: of the anchor named, or the positioned box's default anchor; what of it; and
/// the length it is when there's no such anchor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnchorFn {
    pub name: Option<AnchorName>,
    pub what: AnchorWhat,
    pub fallback: Option<Length>,
}

/// An interned [`AnchorFn`].
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct AnchorRef(u32);

static FNS: LazyLock<RwLock<Vec<AnchorFn>>> = LazyLock::new(RwLock::default);

impl AnchorRef {
    pub(crate) fn new(f: AnchorFn) -> AnchorRef {
        let mut fns = FNS.write().unwrap_or_else(|e| e.into_inner());
        if let Some(i) = fns.iter().position(|g| *g == f) {
            return AnchorRef(i as u32);
        }
        fns.push(f);
        AnchorRef(fns.len() as u32 - 1)
    }

    /// The function.
    pub fn get(self) -> AnchorFn {
        FNS.read().unwrap_or_else(|e| e.into_inner())[self.0 as usize]
    }

    /// The bits a program's key holds it by.
    pub(crate) fn bits(self) -> u32 {
        self.0
    }
}

impl std::fmt::Debug for AnchorRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.get())
    }
}

/// Which anchor functions the value being parsed may have: none but where a property's parser allows them.
pub(crate) const ANCHOR: u8 = 1;
pub(crate) const ANCHOR_SIZE: u8 = 2;

thread_local! {
    static ALLOWED: Cell<u8> = const { Cell::new(0) };
}

/// The anchor functions the property `name` may have: `anchor()` in insets, and `anchor-size()` in insets, sizes and
/// margins.
pub(crate) fn allowed_in(name: &str) -> u8 {
    match name {
        "inset" | "top" | "right" | "bottom" | "left" => ANCHOR | ANCHOR_SIZE,
        _ if name.starts_with("inset-") => ANCHOR | ANCHOR_SIZE,
        _ if name.starts_with("margin") => ANCHOR_SIZE,
        "width" | "height" | "min-width" | "min-height" | "max-width" | "max-height" => ANCHOR_SIZE,
        _ if name.ends_with("inline-size") || name.ends_with("block-size") => ANCHOR_SIZE,
        _ => 0,
    }
}

/// Allows the anchor functions in `which` while the guard is held.
pub(crate) fn allow(which: u8) -> Allowed {
    Allowed(ALLOWED.replace(which))
}

pub(crate) struct Allowed(u8);

impl Drop for Allowed {
    fn drop(&mut self) {
        ALLOWED.set(self.0);
    }
}

/// Whether `name` is an anchor function the value being parsed may have.
pub(crate) fn is_anchor(name: &str) -> bool {
    let allowed = ALLOWED.get();
    (allowed & ANCHOR != 0 && crate::style::token::name_eq(name, "anchor"))
        || (allowed & ANCHOR_SIZE != 0 && crate::style::token::name_eq(name, "anchor-size"))
}

/// The anchor function `name` with arguments `args`.
pub(crate) fn parse(name: &str, mut args: Input<'_, '_>) -> Option<AnchorRef> {
    let size = crate::style::token::name_eq(name, "anchor-size");
    let mut head = args.until_comma();
    let mut anchor = None;
    let mut what = None;
    while !head.at_end() {
        if let Some(n) = AnchorName::parse(&mut head) {
            anchor.is_none().then_some(())?;
            anchor = Some(n);
            continue;
        }
        what.is_none().then_some(())?;
        what = Some(if size {
            AnchorWhat::Size(size_of(&mut head)?)
        } else {
            AnchorWhat::Side(side(&mut head)?)
        });
    }
    let what = match (what, size) {
        (Some(w), _) => w,
        (None, true) => AnchorWhat::Size(AnchorSize::Axis),
        (None, false) => return None,
    };
    let comma = args.pos > 0 && args.toks[args.pos - 1].tok == Tok::Comma;
    let fallback = if !comma {
        None
    } else {
        let l = args.length()?;
        args.at_end().then_some(l)
    };
    Some(AnchorRef::new(AnchorFn {
        name: anchor,
        what,
        fallback,
    }))
}

fn side(i: &mut Input<'_, '_>) -> Option<AnchorSide> {
    if let Some(Tok::Percentage(v)) = i.peek() {
        i.next();
        return Some(AnchorSide::Fraction(v / 100.0));
    }
    Some(match lowercase(i.ident()?).as_str() {
        "top" => AnchorSide::Top,
        "right" => AnchorSide::Right,
        "bottom" => AnchorSide::Bottom,
        "left" => AnchorSide::Left,
        "start" => AnchorSide::Start,
        "end" => AnchorSide::End,
        "self-start" => AnchorSide::SelfStart,
        "self-end" => AnchorSide::SelfEnd,
        "inside" => AnchorSide::Inside,
        "outside" => AnchorSide::Outside,
        "center" => AnchorSide::Center,
        _ => return None,
    })
}

fn size_of(i: &mut Input<'_, '_>) -> Option<AnchorSize> {
    Some(match lowercase(i.ident()?).as_str() {
        "width" => AnchorSize::Width,
        "height" => AnchorSize::Height,
        "block" => AnchorSize::Block,
        "inline" => AnchorSize::Inline,
        "self-block" => AnchorSize::SelfBlock,
        "self-inline" => AnchorSize::SelfInline,
        _ => return None,
    })
}

/// Which property of a box a length is in, for [`settle`]: an inset or margin on a side (0 top, 1 right, 2 bottom,
/// 3 left), or a size along an axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnchorProp {
    Inset(usize),
    Margin(usize),
    Size { vertical: bool },
}

/// `l` as layout takes it, in the property `prop` of a box that is absolutely positioned (`positioned`) or not,
/// in a containing block of direction `rtl`: each anchor function in it in its physical form (an
/// [`AnchorWhat::At`], or the anchor's width or height), or its fallback where it means nothing there (any on a box
/// that isn't absolutely positioned, or `anchor(top)` in `left`). `None` when one means nothing and has no
/// fallback, which makes the property its initial value.
pub fn settle(l: Length, prop: AnchorProp, positioned: bool, rtl: bool) -> Option<Length> {
    match l {
        Length::Calc(c) if c.has_anchor() => c.map_anchors(&|f| positioned.then(|| physical(f, prop, rtl))?),
        l => Some(l),
    }
}

fn physical(f: AnchorFn, prop: AnchorProp, rtl: bool) -> Option<AnchorFn> {
    let axis_of = |side: usize| side.is_multiple_of(2);
    let what = match (f.what, prop) {
        (AnchorWhat::Size(s), _) => {
            let vertical = match s {
                AnchorSize::Width | AnchorSize::Inline | AnchorSize::SelfInline => false,
                AnchorSize::Height | AnchorSize::Block | AnchorSize::SelfBlock => true,
                AnchorSize::Axis => match prop {
                    AnchorProp::Inset(side) | AnchorProp::Margin(side) => axis_of(side),
                    AnchorProp::Size { vertical } => vertical,
                },
            };
            AnchorWhat::Size(if vertical {
                AnchorSize::Height
            } else {
                AnchorSize::Width
            })
        }
        (AnchorWhat::Side(s), AnchorProp::Inset(side)) => {
            let vertical = axis_of(side);
            let from_end = side == 1 || side == 2;
            // How far from the start to the end edge of the axis, where the start is left or top.
            let flip = |f: f32| if rtl && !vertical { 1.0 - f } else { f };
            let at = match s {
                AnchorSide::Top if vertical => 0.0,
                AnchorSide::Bottom if vertical => 1.0,
                AnchorSide::Left if !vertical => 0.0,
                AnchorSide::Right if !vertical => 1.0,
                AnchorSide::Top | AnchorSide::Bottom | AnchorSide::Left | AnchorSide::Right => return None,
                AnchorSide::Start | AnchorSide::SelfStart => flip(0.0),
                AnchorSide::End | AnchorSide::SelfEnd => flip(1.0),
                AnchorSide::Center => 0.5,
                AnchorSide::Fraction(f) => flip(f),
                AnchorSide::Inside => f32::from(u8::from(from_end)),
                AnchorSide::Outside => f32::from(u8::from(!from_end)),
            };
            AnchorWhat::At { vertical, at, from_end }
        }
        (AnchorWhat::Side(_), _) => return None,
        (AnchorWhat::At { .. }, _) => f.what,
    };
    Some(AnchorFn { what, ..f })
}

/// Interned again by whoever reads it.
impl crate::cook::wire::Wire for AnchorName {
    fn write(&self, w: &mut crate::cook::wire::Writer<'_>) {
        w.str(self.as_str());
    }
    fn read(r: &mut crate::cook::wire::Reader<'_>) -> Option<Self> {
        Some(match r.str()? {
            "none" => AnchorName::NONE,
            "auto" => AnchorName::AUTO,
            name => AnchorName::new(name),
        })
    }
}

/// As the function it is, interned again by whoever reads it.
impl crate::cook::wire::Wire for AnchorRef {
    fn write(&self, w: &mut crate::cook::wire::Writer<'_>) {
        self.get().write(w);
    }
    fn read(r: &mut crate::cook::wire::Reader<'_>) -> Option<Self> {
        Some(AnchorRef::new(AnchorFn::read(r)?))
    }
}

mod tries;
pub use tries::{PositionTryRule, PositionVisibility, Tactic, TryOption, TryOrder};
pub(crate) use tries::{parse_fallbacks, tried_property, tried_styles};

#[cfg(test)]
mod tests;
