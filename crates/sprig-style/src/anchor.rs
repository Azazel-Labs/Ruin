//! CSS Anchor Positioning's values ([docs/anchor.md](../../../docs/anchor.md)): anchor names, and the
//! `anchor()` and `anchor-size()` functions, which are lengths that only layout can resolve.
//!
//! Names and functions are interned for the life of the process, as math functions are, so the lengths that hold
//! them stay `Copy`.

use std::cell::Cell;
use std::sync::{LazyLock, Mutex, RwLock};

use sprig_hash::FastMap;

use crate::token::{Tok, lowercase};
use crate::values::{Input, Length};

/// An anchor name, a `<dashed-ident>` such as `--menu`: interned, so two equal names are the same.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AnchorName(u32);

/// The names interned, by name and by number.
type Names = (FastMap<Box<str>, u32>, Vec<&'static str>);

static NAMES: LazyLock<Mutex<Names>> = LazyLock::new(Mutex::default);

impl AnchorName {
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

    /// The name, with its two dashes.
    pub fn as_str(self) -> &'static str {
        NAMES.lock().unwrap_or_else(|e| e.into_inner()).1[self.0 as usize]
    }

    /// A `<dashed-ident>` next in `i`.
    pub(crate) fn parse(i: &mut Input<'_, '_>) -> Option<AnchorName> {
        match i.peek()? {
            Tok::Ident(s) if s.starts_with("--") && s.len() > 2 => {
                i.next();
                Some(AnchorName::new(s))
            }
            _ => None,
        }
    }
}

impl std::fmt::Debug for AnchorName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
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
    (allowed & ANCHOR != 0 && crate::token::name_eq(name, "anchor"))
        || (allowed & ANCHOR_SIZE != 0 && crate::token::name_eq(name, "anchor-size"))
}

/// The anchor function `name` with arguments `args`.
pub(crate) fn parse(name: &str, mut args: Input<'_, '_>) -> Option<AnchorRef> {
    let size = crate::token::name_eq(name, "anchor-size");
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

#[cfg(test)]
mod tests;
