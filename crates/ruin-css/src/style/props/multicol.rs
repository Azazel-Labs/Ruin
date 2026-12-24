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
    RuleWidth(Length),
    RuleStyle(BorderStyle),
    RuleColor(ColorValue),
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
            Self::RuleWidth(_) => "column-rule-width",
            Self::RuleStyle(_) => "column-rule-style",
            Self::RuleColor(_) => "column-rule-color",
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
            Self::RuleWidth(v) => c.rule_width = v,
            Self::RuleStyle(v) => c.rule_style = v,
            Self::RuleColor(v) => c.rule_color = v,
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
        "column-rule" => &["column-rule-width", "column-rule-style", "column-rule-color"],
        "page-break-before" => &["break-before"],
        "page-break-after" => &["break-after"],
        "page-break-inside" => &["break-inside"],
        _ => return None,
    })
}

/// Copies multi-column or break longhand `name` from `p` into `s` (for `inherit` and `initial`); `false` if it
/// isn't one. `width` and `color` freeze a relative length and `currentcolor` as `p` computes them.
pub(super) fn copy(
    s: &mut ComputedStyle,
    name: &str,
    p: &ComputedStyle,
    width: impl Fn(Length) -> Length,
    color: impl Fn(ColorValue) -> ColorValue,
) -> bool {
    let c = p.columns();
    let decl = match name {
        "column-count" => ColumnDecl::Count(c.count),
        "column-width" => ColumnDecl::Width(c.width.map(&width)),
        "column-fill" => ColumnDecl::Fill(c.fill),
        "column-span" => ColumnDecl::Span(c.span),
        "column-rule-width" => ColumnDecl::RuleWidth(width(c.rule_width)),
        "column-rule-style" => ColumnDecl::RuleStyle(c.rule_style),
        "column-rule-color" => ColumnDecl::RuleColor(color(c.rule_color)),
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
        "column-rule-width" => push(ColumnDecl::RuleWidth(rule_width(i).ok_or(None)?)),
        "column-rule-style" => push(ColumnDecl::RuleStyle(border_style_opt(i)?.ok_or(None)?)),
        "column-rule-color" => push(ColumnDecl::RuleColor(i.color().ok_or(None)?)),
        "column-rule" => {
            let (mut width, mut style, mut color) = (None, None, None);
            while !i.at_end() {
                if width.is_none()
                    && let Some(l) = rule_width(i)
                {
                    width = Some(l);
                } else if style.is_none()
                    && let Some(s) = border_style_opt(i)?
                {
                    style = Some(s);
                } else if color.is_none()
                    && let Some(c) = i.color()
                {
                    color = Some(c);
                } else {
                    return Err(None);
                }
            }
            let initial = Columns::default();
            push(ColumnDecl::RuleWidth(width.unwrap_or(initial.rule_width)));
            push(ColumnDecl::RuleStyle(style.unwrap_or(initial.rule_style)));
            push(ColumnDecl::RuleColor(color.unwrap_or(initial.rule_color)));
        }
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

/// `column-rule-width`: a border width, keyword or length, never a percentage.
fn rule_width(i: &mut Input<'_, '_>) -> Option<Length> {
    for (name, px) in [("thin", 1.0), ("medium", 3.0), ("thick", 5.0)] {
        if i.eat_ident(name) {
            return Some(Length::Px(px));
        }
    }
    let save = i.pos;
    let l = non_negative(i).filter(|l| !l.has_percent());
    if l.is_none() {
        i.pos = save;
    }
    l
}

/// A gap: `normal` (`None`) or a length that isn't negative.
pub(super) fn gap(i: &mut Input<'_, '_>) -> Option<Option<Length>> {
    if i.eat_ident("normal") {
        return Some(None);
    }
    non_negative(i).map(Some)
}
