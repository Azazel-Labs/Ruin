//! Parsing CSS Multi-column Layout's properties and CSS Fragmentation's breaks.

use super::*;

/// A multi-column or break longhand's value (see [`Columns`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ColumnDecl {
    /// `column-count`: `None` is `auto`.
    Count(Option<u32>),
    /// `column-width`: `None` is `auto`.
    Width(Option<Length>),
    Fill(ColumnFill),
    /// `column-span`: whether it's `all`.
    Span(bool),
    BreakBefore(Break),
    BreakAfter(Break),
    BreakInside(BreakInside),
    Orphans(u32),
    Widows(u32),
}

impl ColumnDecl {
    pub(super) fn name(&self) -> &'static str {
        match self {
            Self::Count(_) => "column-count",
            Self::Width(_) => "column-width",
            Self::Fill(_) => "column-fill",
            Self::Span(_) => "column-span",
            Self::BreakBefore(_) => "break-before",
            Self::BreakAfter(_) => "break-after",
            Self::BreakInside(_) => "break-inside",
            Self::Orphans(_) => "orphans",
            Self::Widows(_) => "widows",
        }
    }

    pub(super) fn apply(&self, s: &mut ComputedStyle) {
        s.set_columns(|c| match *self {
            Self::Count(v) => c.count = v,
            Self::Width(v) => c.width = v,
            Self::Fill(v) => c.fill = v,
            Self::Span(v) => c.span = v,
            Self::BreakBefore(v) => c.break_before = v,
            Self::BreakAfter(v) => c.break_after = v,
            Self::BreakInside(v) => c.break_inside = v,
            Self::Orphans(v) => c.orphans = v,
            Self::Widows(v) => c.widows = v,
        });
    }
}

/// The longhands of the multi-column and break shorthands, for CSS-wide keywords.
pub(super) fn longhands(name: &str) -> Option<&'static [&'static str]> {
    Some(match name {
        "columns" => &["column-width", "column-count"],
        "page-break-before" => &["break-before"],
        "page-break-after" => &["break-after"],
        "page-break-inside" => &["break-inside"],
        _ => return None,
    })
}

/// Copies multi-column or break longhand `name`, or one of the lanes', which are kept with them, from `p` into `s` (for
/// `inherit` and `initial`); `false` if it isn't one. `width` freezes a relative length as `p` computes it.
pub(super) fn copy(s: &mut ComputedStyle, name: &str, p: &ComputedStyle, width: impl Fn(Length) -> Length) -> bool {
    let c = p.columns();
    if name == "fit-tolerance" {
        let tolerance = c.fit_tolerance.map(width);
        s.set_columns(|c| c.fit_tolerance = tolerance);
        return true;
    }
    if name == "grid-lanes-direction" {
        s.set_columns(|to| to.lanes_direction = c.lanes_direction);
        return true;
    }
    if name == "grid-lanes-pack" {
        s.set_columns(|to| to.lanes_dense = c.lanes_dense);
        return true;
    }
    let decl = match name {
        "column-count" => ColumnDecl::Count(c.count),
        "column-width" => ColumnDecl::Width(c.width.map(&width)),
        "column-fill" => ColumnDecl::Fill(c.fill),
        "column-span" => ColumnDecl::Span(c.span),
        "break-before" => ColumnDecl::BreakBefore(c.break_before),
        "break-after" => ColumnDecl::BreakAfter(c.break_after),
        "break-inside" => ColumnDecl::BreakInside(c.break_inside),
        "orphans" => ColumnDecl::Orphans(c.orphans),
        "widows" => ColumnDecl::Widows(c.widows),
        _ => return false,
    };
    decl.apply(s);
    true
}

/// Parses multi-column or break property `name` into `out`.
pub(super) fn parse(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<(), Option<DeclError>> {
    let mut push = |d: ColumnDecl| out.push(Decl::Column(d));
    match name {
        "column-count" => push(ColumnDecl::Count(count(i).ok_or(None)?)),
        "column-width" => push(ColumnDecl::Width(width(i).ok_or(None)?)),
        "columns" => {
            let (mut w, mut n) = (None, None);
            let mut autos = 0;
            while !i.at_end() {
                if i.eat_ident("auto") {
                    autos += 1;
                } else if n.is_none()
                    && let Some(v) = positive(i)
                {
                    n = Some(v);
                } else if w.is_none()
                    && let Some(Some(v)) = width(i)
                {
                    w = Some(v);
                } else {
                    return Err(None);
                }
            }
            if autos + usize::from(n.is_some()) + usize::from(w.is_some()) > 2 {
                return Err(None);
            }
            push(ColumnDecl::Width(w));
            push(ColumnDecl::Count(n));
        }
        "column-fill" => push(ColumnDecl::Fill(match lowercase(i.ident().ok_or(None)?).as_ref() {
            "balance" => ColumnFill::Balance,
            "auto" => ColumnFill::Auto,
            "balance-all" => ColumnFill::BalanceAll,
            _ => return Err(None),
        })),
        "column-span" => push(ColumnDecl::Span(match lowercase(i.ident().ok_or(None)?).as_ref() {
            "none" => false,
            "all" => true,
            _ => return Err(None),
        })),
        "break-before" | "break-after" => {
            let b = match lowercase(i.ident().ok_or(None)?).as_ref() {
                "auto" => Break::Auto,
                "avoid" | "avoid-column" => Break::Avoid,
                "column" | "always" | "all" => Break::Column,
                "avoid-page" | "page" | "left" | "right" | "recto" | "verso" => Break::Page,
                _ => return Err(None),
            };
            push(if name == "break-before" {
                ColumnDecl::BreakBefore(b)
            } else {
                ColumnDecl::BreakAfter(b)
            });
        }
        // The legacy page breaks are aliases: `always` breaks a page, which a multi-column box doesn't (CSS
        // Fragmentation maps it to `page`, not `column`).
        "page-break-before" | "page-break-after" => {
            let b = match lowercase(i.ident().ok_or(None)?).as_ref() {
                "auto" => Break::Auto,
                "avoid" => Break::Avoid,
                "always" | "left" | "right" => Break::Page,
                _ => return Err(None),
            };
            push(if name == "page-break-before" {
                ColumnDecl::BreakBefore(b)
            } else {
                ColumnDecl::BreakAfter(b)
            });
        }
        "break-inside" | "page-break-inside" => {
            let b = match lowercase(i.ident().ok_or(None)?).as_ref() {
                "auto" => BreakInside::Auto,
                "avoid" => BreakInside::Avoid,
                "avoid-column" if name == "break-inside" => BreakInside::Avoid,
                "avoid-page" if name == "break-inside" => BreakInside::AvoidPage,
                _ => return Err(None),
            };
            push(ColumnDecl::BreakInside(b));
        }
        "orphans" => push(ColumnDecl::Orphans(positive(i).ok_or(None)?)),
        "widows" => push(ColumnDecl::Widows(positive(i).ok_or(None)?)),
        _ => return Err(None),
    }
    Ok(())
}

/// A positive integer (`column-count`, `orphans`, `widows`).
fn positive(i: &mut Input<'_, '_>) -> Option<u32> {
    let save = i.pos;
    match i.integer() {
        Some(n) if n >= 1 => Some(n as u32),
        _ => {
            i.pos = save;
            None
        }
    }
}

/// `column-count`: `auto` or a positive integer.
fn count(i: &mut Input<'_, '_>) -> Option<Option<u32>> {
    if i.eat_ident("auto") {
        return Some(None);
    }
    positive(i).map(Some)
}

/// `column-width`: `auto` or a length that isn't negative, never a percentage.
fn width(i: &mut Input<'_, '_>) -> Option<Option<Length>> {
    if i.eat_ident("auto") {
        return Some(None);
    }
    let save = i.pos;
    let l = non_negative(i).filter(|l| !l.has_percent());
    if l.is_none() {
        i.pos = save;
    }
    l.map(Some)
}

/// `fit-tolerance`: `normal` (`None`), `infinite` or a length that isn't negative.
pub(super) fn tolerance(i: &mut Input<'_, '_>) -> Option<Option<Length>> {
    if i.eat_ident("normal") {
        return Some(None);
    }
    if i.eat_ident("infinite") {
        return Some(Some(Length::Px(f32::INFINITY)));
    }
    i.length_at_least_zero().map(Some)
}

/// `grid-lanes-direction`: `normal`, or `row` or `column`, `fill-reverse` and `track-reverse`, any of them once.
pub(super) fn lanes_direction(i: &mut Input<'_, '_>) -> Option<LanesDirection> {
    let mut to = LanesDirection::default();
    if i.eat_ident("normal") {
        return Some(to);
    }
    while !i.at_end() {
        if to.rows.is_none() && i.eat_ident("row") {
            to.rows = Some(true);
        } else if to.rows.is_none() && i.eat_ident("column") {
            to.rows = Some(false);
        } else if !to.fill_reverse && i.eat_ident("fill-reverse") {
            to.fill_reverse = true;
        } else if !to.track_reverse && i.eat_ident("track-reverse") {
            to.track_reverse = true;
        } else {
            return None;
        }
    }
    (to != LanesDirection::default()).then_some(to)
}

/// A gap: `normal` (`None`) or a length that isn't negative.
pub(super) fn gap(i: &mut Input<'_, '_>) -> Option<Option<Length>> {
    if i.eat_ident("normal") {
        return Some(None);
    }
    non_negative(i).map(Some)
}
