//! Flow-relative properties (`margin-inline-start`, `border-block`, `inset-inline`, `inline-size`...), which name
//! sides and sizes by the box's flow, not the page: its `writing-mode` and `direction` say which physical side
//! the block and inline starts and ends are, and whether the inline size is the width or the height.
//!
//! Each parses as its physical declaration in a horizontal left-to-right box (block-start is the top,
//! inline-start the left, the inline size the width) wrapped in [`Decl::Logical`], which maps it to the box it
//! applies to ([`mapped`]): `writing-mode` and `direction` apply before other declarations, so they're known by
//! then.

use super::*;

/// The flow-relative longhands, and the shorthands of one side, with the physical property each is in a
/// horizontal left-to-right box.
const LONGHANDS: &[(&str, &str)] = &[
    ("margin-block-start", "margin-top"),
    ("margin-inline-end", "margin-right"),
    ("margin-block-end", "margin-bottom"),
    ("margin-inline-start", "margin-left"),
    ("padding-block-start", "padding-top"),
    ("padding-inline-end", "padding-right"),
    ("padding-block-end", "padding-bottom"),
    ("padding-inline-start", "padding-left"),
    ("scroll-padding-block-start", "scroll-padding-top"),
    ("scroll-padding-inline-end", "scroll-padding-right"),
    ("scroll-padding-block-end", "scroll-padding-bottom"),
    ("scroll-padding-inline-start", "scroll-padding-left"),
    ("scroll-margin-block-start", "scroll-margin-top"),
    ("scroll-margin-inline-end", "scroll-margin-right"),
    ("scroll-margin-block-end", "scroll-margin-bottom"),
    ("scroll-margin-inline-start", "scroll-margin-left"),
    ("inset-block-start", "top"),
    ("inset-inline-end", "right"),
    ("inset-block-end", "bottom"),
    ("inset-inline-start", "left"),
    ("border-block-start", "border-top"),
    ("border-inline-end", "border-right"),
    ("border-block-end", "border-bottom"),
    ("border-inline-start", "border-left"),
    ("border-block-start-width", "border-top-width"),
    ("border-inline-end-width", "border-right-width"),
    ("border-block-end-width", "border-bottom-width"),
    ("border-inline-start-width", "border-left-width"),
    ("border-block-start-style", "border-top-style"),
    ("border-inline-end-style", "border-right-style"),
    ("border-block-end-style", "border-bottom-style"),
    ("border-inline-start-style", "border-left-style"),
    ("border-block-start-color", "border-top-color"),
    ("border-inline-end-color", "border-right-color"),
    ("border-block-end-color", "border-bottom-color"),
    ("border-inline-start-color", "border-left-color"),
    ("border-start-start-radius", "border-top-left-radius"),
    ("border-start-end-radius", "border-top-right-radius"),
    ("border-end-end-radius", "border-bottom-right-radius"),
    ("border-end-start-radius", "border-bottom-left-radius"),
    ("corner-start-start-shape", "corner-top-left-shape"),
    ("corner-start-end-shape", "corner-top-right-shape"),
    ("corner-end-end-shape", "corner-bottom-right-shape"),
    ("corner-end-start-shape", "corner-bottom-left-shape"),
    ("inline-size", "width"),
    ("block-size", "height"),
    ("min-inline-size", "min-width"),
    ("min-block-size", "min-height"),
    ("max-inline-size", "max-width"),
    ("max-block-size", "max-height"),
    ("overflow-inline", "overflow-x"),
    ("overflow-block", "overflow-y"),
    ("overscroll-behavior-inline", "overscroll-behavior-x"),
    ("overscroll-behavior-block", "overscroll-behavior-y"),
    ("contain-intrinsic-inline-size", "contain-intrinsic-width"),
    ("contain-intrinsic-block-size", "contain-intrinsic-height"),
];

/// Physical longhands of the four sides, top, right, bottom, left.
const SIDED: &[[&str; 4]] = &[
    ["margin-top", "margin-right", "margin-bottom", "margin-left"],
    ["padding-top", "padding-right", "padding-bottom", "padding-left"],
    [
        "scroll-padding-top",
        "scroll-padding-right",
        "scroll-padding-bottom",
        "scroll-padding-left",
    ],
    [
        "scroll-margin-top",
        "scroll-margin-right",
        "scroll-margin-bottom",
        "scroll-margin-left",
    ],
    ["top", "right", "bottom", "left"],
    [
        "border-top-width",
        "border-right-width",
        "border-bottom-width",
        "border-left-width",
    ],
    [
        "border-top-style",
        "border-right-style",
        "border-bottom-style",
        "border-left-style",
    ],
    [
        "border-top-color",
        "border-right-color",
        "border-bottom-color",
        "border-left-color",
    ],
];

/// The corners' radii, clockwise from the top left.
const CORNERS: [&str; 4] = [
    "border-top-left-radius",
    "border-top-right-radius",
    "border-bottom-right-radius",
    "border-bottom-left-radius",
];

/// Physical properties of the two axes: sizes, the width's then the height's, and the like.
const SIZES: &[[&str; 2]] = &[
    ["width", "height"],
    ["min-width", "min-height"],
    ["max-width", "max-height"],
    ["overflow-x", "overflow-y"],
    ["overscroll-behavior-x", "overscroll-behavior-y"],
    ["contain-intrinsic-width", "contain-intrinsic-height"],
];

/// Shorthands of a start and an end side: one value for both, or the start's then the end's.
const PAIRS: &[(&str, [&str; 2])] = &[
    ("margin-block", ["margin-block-start", "margin-block-end"]),
    ("margin-inline", ["margin-inline-start", "margin-inline-end"]),
    ("padding-block", ["padding-block-start", "padding-block-end"]),
    ("padding-inline", ["padding-inline-start", "padding-inline-end"]),
    (
        "scroll-padding-block",
        ["scroll-padding-block-start", "scroll-padding-block-end"],
    ),
    (
        "scroll-padding-inline",
        ["scroll-padding-inline-start", "scroll-padding-inline-end"],
    ),
    (
        "scroll-margin-block",
        ["scroll-margin-block-start", "scroll-margin-block-end"],
    ),
    (
        "scroll-margin-inline",
        ["scroll-margin-inline-start", "scroll-margin-inline-end"],
    ),
    ("inset-block", ["inset-block-start", "inset-block-end"]),
    ("inset-inline", ["inset-inline-start", "inset-inline-end"]),
    (
        "border-block-width",
        ["border-block-start-width", "border-block-end-width"],
    ),
    (
        "border-block-style",
        ["border-block-start-style", "border-block-end-style"],
    ),
    (
        "border-block-color",
        ["border-block-start-color", "border-block-end-color"],
    ),
    (
        "border-inline-width",
        ["border-inline-start-width", "border-inline-end-width"],
    ),
    (
        "border-inline-style",
        ["border-inline-start-style", "border-inline-end-style"],
    ),
    (
        "border-inline-color",
        ["border-inline-start-color", "border-inline-end-color"],
    ),
    (
        "corner-block-start-shape",
        ["corner-start-start-shape", "corner-start-end-shape"],
    ),
    (
        "corner-block-end-shape",
        ["corner-end-start-shape", "corner-end-end-shape"],
    ),
    (
        "corner-inline-start-shape",
        ["corner-start-start-shape", "corner-end-start-shape"],
    ),
    (
        "corner-inline-end-shape",
        ["corner-start-end-shape", "corner-end-end-shape"],
    ),
];

/// Shorthands that give both sides one value.
const BOTH: &[(&str, [&str; 2])] = &[
    ("border-block", ["border-block-start", "border-block-end"]),
    ("border-inline", ["border-inline-start", "border-inline-end"]),
];

/// The physical sides a horizontal left-to-right box's stand for in a box of this writing mode and direction
/// (see [`WritingMode::sides`]), the identity in one.
pub type Sides = [usize; 4];

const IDENTITY: Sides = [0, 1, 2, 3];

/// Parses a flow-relative property, or returns `false` for any other name.
pub(super) fn parse(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<bool, Option<DeclError>> {
    if let Some(&(_, physical)) = LONGHANDS.iter().find(|(n, _)| *n == name) {
        let from = out.len();
        parse_into(physical, i, out)?;
        for d in &mut out[from..] {
            let logical = logical_name(d.longhand_name()).ok_or(None)?;
            *d = Decl::Logical(logical, Box::new(d.clone()));
        }
    } else if let Some((_, [start, end])) = PAIRS.iter().find(|(n, _)| *n == name) {
        let mut again = i.clone();
        parse(start, i, out)?;
        if i.at_end() {
            parse(end, &mut again, out)?;
        } else {
            parse(end, i, out)?;
        }
    } else if let Some((_, [start, end])) = BOTH.iter().find(|(n, _)| *n == name) {
        let mut again = i.clone();
        parse(start, &mut again, out)?;
        parse(end, i, out)?;
    } else {
        return Ok(false);
    }
    Ok(true)
}

/// The flow-relative longhand whose physical property in a horizontal left-to-right box this is.
fn logical_name(physical: &str) -> Option<&'static str> {
    LONGHANDS.iter().find(|(_, p)| *p == physical).map(|&(n, _)| n)
}

/// How a box's flow maps the sides of a horizontal left-to-right one, or `None` when it is one.
#[inline]
pub(crate) fn flow_relative(s: &ComputedStyle) -> Option<Sides> {
    let sides = s.writing_mode.sides(s.direction == TextDirection::Rtl);
    (sides != IDENTITY).then_some(sides)
}

/// A flow-relative longhand's physical property in box `s`; its physical property in a horizontal
/// left-to-right box when `s` is `None`.
pub(super) fn physical(name: &str, s: Option<&ComputedStyle>) -> Option<&'static str> {
    let &(_, physical) = LONGHANDS.iter().find(|(n, _)| *n == name)?;
    Some(match s.and_then(flow_relative) {
        Some(sides) => physical_name(physical, sides),
        None => physical,
    })
}

/// Physical property `name` of a horizontal left-to-right box as the box `sides` maps it to has it.
fn physical_name(name: &'static str, sides: Sides) -> &'static str {
    for family in SIDED {
        if let Some(s) = family.iter().position(|n| *n == name) {
            return family[sides[s]];
        }
    }
    for corners in [&CORNERS, &SHAPED_CORNERS] {
        if let Some(c) = corners.iter().position(|n| *n == name) {
            return corners[corner(c, sides)];
        }
    }
    if let Some(pair) = SIZES.iter().find(|p| p.contains(&name)) {
        let height = pair[1] == name;
        return pair[(height != swaps_axes(sides)) as usize];
    }
    name
}

/// Whether the inline axis of the box `sides` maps to is the vertical one.
#[inline]
fn swaps_axes(sides: Sides) -> bool {
    sides[0] % 2 == 1
}

/// Corner `c` (clockwise from the top left) of a horizontal left-to-right box in the box `sides` maps to.
fn corner(c: usize, sides: Sides) -> usize {
    // Each corner is where two sides meet: the top left is the top's and the left's, and so on.
    const MEET: [[usize; 2]; 4] = [[0, 3], [0, 1], [2, 1], [2, 3]];
    let [a, b] = MEET[c].map(|s| sides[s]);
    MEET.iter()
        .position(|m| (m[0] == a && m[1] == b) || (m[0] == b && m[1] == a))
        .unwrap_or(c)
}

/// The longhands a flow-relative shorthand stands for, for CSS-wide keywords.
pub(super) fn expand(name: &str) -> Option<&'static [&'static str]> {
    if let Some((_, sides)) = PAIRS.iter().chain(BOTH).find(|(n, _)| *n == name) {
        return Some(sides);
    }
    Some(match name {
        "border-block-start" => &[
            "border-block-start-width",
            "border-block-start-style",
            "border-block-start-color",
        ],
        "border-block-end" => &[
            "border-block-end-width",
            "border-block-end-style",
            "border-block-end-color",
        ],
        "border-inline-start" => &[
            "border-inline-start-width",
            "border-inline-start-style",
            "border-inline-start-color",
        ],
        "border-inline-end" => &[
            "border-inline-end-width",
            "border-inline-end-style",
            "border-inline-end-color",
        ],
        _ => return None,
    })
}

/// A horizontal left-to-right box's physical declaration as it applies to the box `sides` maps to.
pub(crate) fn mapped(d: &Decl, sides: Sides) -> Decl {
    let swap = swaps_axes(sides);
    match d.clone() {
        Decl::Margin(s, v) => Decl::Margin(sides[s], v),
        Decl::Padding(s, v) => Decl::Padding(sides[s], v),
        Decl::ScrollPadding(s, v) => Decl::ScrollPadding(sides[s], v),
        Decl::ScrollMargin(s, v) => Decl::ScrollMargin(sides[s], v),
        Decl::Inset(s, v) => Decl::Inset(sides[s], v),
        Decl::BorderWidth(s, v) => Decl::BorderWidth(sides[s], v),
        Decl::BorderStyle(s, v) => Decl::BorderStyle(sides[s], v),
        Decl::BorderColor(s, v) => Decl::BorderColor(sides[s], v),
        Decl::BorderRadius(c, v) => Decl::BorderRadius(corner(c, sides), v),
        Decl::CornerShape(c, v) => Decl::CornerShape(corner(c, sides), v),
        Decl::Width(v) if swap => Decl::Height(v),
        Decl::Height(v) if swap => Decl::Width(v),
        Decl::MinWidth(v) if swap => Decl::MinHeight(v),
        Decl::MinHeight(v) if swap => Decl::MinWidth(v),
        Decl::MaxWidth(v) if swap => Decl::MaxHeight(v),
        Decl::MaxHeight(v) if swap => Decl::MaxWidth(v),
        Decl::OverflowX(v) if swap => Decl::OverflowY(v),
        Decl::OverflowY(v) if swap => Decl::OverflowX(v),
        Decl::Overscroll(axis, v) if swap => Decl::Overscroll(1 - axis, v),
        Decl::ContainIntrinsic(axis, v) if swap => Decl::ContainIntrinsic(1 - axis, v),
        other => other,
    }
}

/// Every physical declaration a flow-relative one may apply as, whichever writing mode and direction the box
/// has.
pub(crate) fn every_mapping(d: &Decl) -> impl Iterator<Item = Decl> + '_ {
    const MODES: [WritingMode; 5] = [
        WritingMode::HorizontalTb,
        WritingMode::VerticalRl,
        WritingMode::VerticalLr,
        WritingMode::SidewaysRl,
        WritingMode::SidewaysLr,
    ];
    MODES
        .into_iter()
        .flat_map(|m| [m.sides(false), m.sides(true)])
        .map(move |sides| mapped(d, sides))
}
