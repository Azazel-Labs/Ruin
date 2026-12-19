//! Logical properties (`margin-inline-start`, `border-block`, `inset-inline`, `inline-size`...) in the
//! horizontal writing mode, the only one Sprig lays out: the block sides are top and bottom, and the inline sides
//! are left and right, swapped when `direction: rtl`.
//!
//! A block-side or size name is an alias of its physical property. An inline-side name parses as its
//! left-to-right physical declaration wrapped in [`Decl::Logical`], which mirrors it as it applies to a
//! right-to-left box (`direction` applies before other declarations, so it's known by then).

use super::*;

/// Logical longhands, and the inline-side shorthands of one side, with their physical names left-to-right and
/// right-to-left.
const INLINE: &[(&str, &str, &str)] = &[
    ("margin-inline-start", "margin-left", "margin-right"),
    ("margin-inline-end", "margin-right", "margin-left"),
    ("padding-inline-start", "padding-left", "padding-right"),
    ("padding-inline-end", "padding-right", "padding-left"),
    (
        "scroll-padding-inline-start",
        "scroll-padding-left",
        "scroll-padding-right",
    ),
    (
        "scroll-padding-inline-end",
        "scroll-padding-right",
        "scroll-padding-left",
    ),
    (
        "scroll-margin-inline-start",
        "scroll-margin-left",
        "scroll-margin-right",
    ),
    ("scroll-margin-inline-end", "scroll-margin-right", "scroll-margin-left"),
    ("inset-inline-start", "left", "right"),
    ("inset-inline-end", "right", "left"),
    ("border-inline-start", "border-left", "border-right"),
    ("border-inline-end", "border-right", "border-left"),
    ("border-inline-start-width", "border-left-width", "border-right-width"),
    ("border-inline-end-width", "border-right-width", "border-left-width"),
    ("border-inline-start-style", "border-left-style", "border-right-style"),
    ("border-inline-end-style", "border-right-style", "border-left-style"),
    ("border-inline-start-color", "border-left-color", "border-right-color"),
    ("border-inline-end-color", "border-right-color", "border-left-color"),
    (
        "border-start-start-radius",
        "border-top-left-radius",
        "border-top-right-radius",
    ),
    (
        "border-start-end-radius",
        "border-top-right-radius",
        "border-top-left-radius",
    ),
    (
        "border-end-start-radius",
        "border-bottom-left-radius",
        "border-bottom-right-radius",
    ),
    (
        "border-end-end-radius",
        "border-bottom-right-radius",
        "border-bottom-left-radius",
    ),
];

/// Names that mean their physical property whatever the direction.
const ALIASES: &[(&str, &str)] = &[
    ("inline-size", "width"),
    ("block-size", "height"),
    ("min-inline-size", "min-width"),
    ("min-block-size", "min-height"),
    ("max-inline-size", "max-width"),
    ("max-block-size", "max-height"),
    ("margin-block-start", "margin-top"),
    ("margin-block-end", "margin-bottom"),
    ("padding-block-start", "padding-top"),
    ("padding-block-end", "padding-bottom"),
    ("scroll-padding-block-start", "scroll-padding-top"),
    ("scroll-padding-block-end", "scroll-padding-bottom"),
    ("scroll-margin-block-start", "scroll-margin-top"),
    ("scroll-margin-block-end", "scroll-margin-bottom"),
    ("inset-block-start", "top"),
    ("inset-block-end", "bottom"),
    ("border-block-start", "border-top"),
    ("border-block-end", "border-bottom"),
    ("border-block-start-width", "border-top-width"),
    ("border-block-end-width", "border-bottom-width"),
    ("border-block-start-style", "border-top-style"),
    ("border-block-end-style", "border-bottom-style"),
    ("border-block-start-color", "border-top-color"),
    ("border-block-end-color", "border-bottom-color"),
    // Sprig's lines run left to right or right to left, never top to bottom.
    ("overscroll-behavior-inline", "overscroll-behavior-x"),
    ("overscroll-behavior-block", "overscroll-behavior-y"),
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
];

/// Shorthands that give both sides one value.
const BOTH: &[(&str, [&str; 2])] = &[
    ("border-block", ["border-block-start", "border-block-end"]),
    ("border-inline", ["border-inline-start", "border-inline-end"]),
];

/// Parses a logical property, or returns `false` for any other name.
pub(super) fn parse(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<bool, Option<DeclError>> {
    if let Some(&(_, physical)) = ALIASES.iter().find(|(n, _)| *n == name) {
        parse_into(physical, i, out)?;
    } else if let Some(&(_, ltr, _)) = INLINE.iter().find(|(n, ..)| *n == name) {
        let from = out.len();
        parse_into(ltr, i, out)?;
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

/// The logical longhand whose left-to-right physical property this is.
fn logical_name(physical: &str) -> Option<&'static str> {
    INLINE.iter().find(|(_, ltr, _)| *ltr == physical).map(|&(n, ..)| n)
}

/// An inline-side logical longhand's physical property for a box of this direction.
pub(super) fn physical(name: &str, rtl: bool) -> Option<&'static str> {
    INLINE
        .iter()
        .find(|(n, ..)| *n == name)
        .map(|&(_, ltr, r)| if rtl { r } else { ltr })
}

/// The longhands a logical shorthand or alias stands for, for CSS-wide keywords.
pub(super) fn expand(name: &str) -> Option<&'static [&'static str]> {
    if let Some((_, physical)) = ALIASES.iter().find(|(n, _)| *n == name) {
        return Some(std::slice::from_ref(physical));
    }
    if let Some((_, sides)) = PAIRS.iter().chain(BOTH).find(|(n, _)| *n == name) {
        return Some(sides);
    }
    Some(match name {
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

/// A physical declaration as it applies to a right-to-left box: left and right swapped.
pub(crate) fn mirrored(d: &Decl) -> Decl {
    let side = |s: usize| match s {
        1 => 3,
        3 => 1,
        s => s,
    };
    match d.clone() {
        Decl::Margin(s, v) => Decl::Margin(side(s), v),
        Decl::Padding(s, v) => Decl::Padding(side(s), v),
        Decl::ScrollPadding(s, v) => Decl::ScrollPadding(side(s), v),
        Decl::ScrollMargin(s, v) => Decl::ScrollMargin(side(s), v),
        Decl::Inset(s, v) => Decl::Inset(side(s), v),
        Decl::BorderWidth(s, v) => Decl::BorderWidth(side(s), v),
        Decl::BorderStyle(s, v) => Decl::BorderStyle(side(s), v),
        Decl::BorderColor(s, v) => Decl::BorderColor(side(s), v),
        // Corners go clockwise from top-left.
        Decl::BorderRadius(c, v) => Decl::BorderRadius([1, 0, 3, 2][c], v),
        other => other,
    }
}
