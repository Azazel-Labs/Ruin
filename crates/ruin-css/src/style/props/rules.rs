//! Parsing CSS Gap Decorations' properties: `column-rule`, `row-rule`, `rule` and all under them.

use super::*;

/// A gap decoration longhand's value (see [`GapRules`]).
#[derive(Clone, Debug, PartialEq)]
pub enum RuleDecl {
    Width(RuleAxis, RuleList<Length>),
    Style(RuleAxis, RuleList<BorderStyle>),
    Color(RuleAxis, RuleList<ColorValue>),
    Break(RuleAxis, RuleBreak),
    Items(RuleAxis, RuleItems),
    /// One of [`GapRule::inset`].
    Inset(RuleAxis, usize, RuleInset),
    /// `rule-overlap`: whether it's `column-over-row`.
    Overlap(bool),
}

/// Each axis' longhands: the insets first, as [`GapRule::inset`] has them.
const LONGHANDS: [[&str; 9]; 2] = [
    [
        "column-rule-inset-cap-start",
        "column-rule-inset-cap-end",
        "column-rule-inset-junction-start",
        "column-rule-inset-junction-end",
        "column-rule-width",
        "column-rule-style",
        "column-rule-color",
        "column-rule-break",
        "column-rule-visibility-items",
    ],
    [
        "row-rule-inset-cap-start",
        "row-rule-inset-cap-end",
        "row-rule-inset-junction-start",
        "row-rule-inset-junction-end",
        "row-rule-width",
        "row-rule-style",
        "row-rule-color",
        "row-rule-break",
        "row-rule-visibility-items",
    ],
];

/// Which axes gap decoration property `name` is of, and the rest of its name after `rule`; `None` when it isn't one.
pub(super) fn part(name: &str) -> Option<(&'static [RuleAxis], &str)> {
    use RuleAxis::{Column, Row};
    let (axes, rest): (&[_], _) = if let Some(rest) = name.strip_prefix("column-rule") {
        (&[Column], rest)
    } else if let Some(rest) = name.strip_prefix("row-rule") {
        (&[Row], rest)
    } else {
        (&[Column, Row], name.strip_prefix("rule")?)
    };
    (rest.is_empty() || rest.starts_with('-')).then_some((axes, rest))
}

/// Which of [`GapRule::inset`] the part of a name after `-inset` sets, in the order its values are written: the
/// last of them for the junctions.
fn insets(rest: &str) -> &'static [usize] {
    match rest {
        "" => &[0, 1, 2, 3],
        "-cap" => &[0, 1],
        "-junction" => &[2, 3],
        "-start" => &[0, 2],
        "-end" => &[1, 3],
        "-cap-start" => &[0],
        "-cap-end" => &[1],
        "-junction-start" => &[2],
        "-junction-end" => &[3],
        _ => &[],
    }
}

impl RuleDecl {
    pub(super) fn name(&self) -> &'static str {
        let (axis, at) = match self {
            Self::Inset(a, i, _) => (a, *i),
            Self::Width(a, _) => (a, 4),
            Self::Style(a, _) => (a, 5),
            Self::Color(a, _) => (a, 6),
            Self::Break(a, _) => (a, 7),
            Self::Items(a, _) => (a, 8),
            Self::Overlap(_) => return "rule-overlap",
        };
        LONGHANDS[usize::from(*axis == RuleAxis::Row)][at]
    }

    pub(super) fn apply(&self, s: &mut ComputedStyle) {
        s.set_gap_rules(|r| match self {
            Self::Width(a, v) => r.axis_mut(*a).width = v.clone(),
            Self::Style(a, v) => r.axis_mut(*a).style = v.clone(),
            Self::Color(a, v) => r.axis_mut(*a).color = v.clone(),
            Self::Break(a, v) => r.axis_mut(*a).breaks = *v,
            Self::Items(a, v) => r.axis_mut(*a).items = *v,
            Self::Inset(a, i, v) => r.axis_mut(*a).inset[*i] = *v,
            Self::Overlap(v) => r.column_over_row = *v,
        });
    }
}

/// The longhands of a gap decoration property, for CSS-wide keywords; `None` if `name` isn't one.
pub(super) fn longhands(name: &str) -> Option<Vec<&'static str>> {
    let (axes, rest) = part(name)?;
    let which: &[usize] = match rest {
        "-overlap" => return Some(vec!["rule-overlap"]),
        "" => &[4, 5, 6],
        "-width" => &[4],
        "-style" => &[5],
        "-color" => &[6],
        "-break" => &[7],
        "-visibility-items" => &[8],
        _ => insets(rest.strip_prefix("-inset").unwrap_or("-none")),
    };
    let of = |a: &RuleAxis| {
        let names = &LONGHANDS[usize::from(*a == RuleAxis::Row)];
        which.iter().map(move |&i| names[i])
    };
    Some(axes.iter().flat_map(of).collect())
}

/// Copies gap decoration longhand `name` from `p` into `s` (for `inherit` and `initial`); `false` if it isn't one.
/// `length` freezes a relative length as `p` computes it.
pub(super) fn copy(s: &mut ComputedStyle, name: &str, p: &ComputedStyle, length: impl Fn(Length) -> Length) -> bool {
    let Some((axes, rest)) = part(name) else { return false };
    let (r, a) = (p.gap_rules(), axes[0]);
    let from = r.axis(a);
    let decl = match rest {
        "-width" => RuleDecl::Width(a, from.width.map(|&l| length(l))),
        "-style" => RuleDecl::Style(a, from.style.clone()),
        "-color" => RuleDecl::Color(a, from.color.clone()),
        "-break" => RuleDecl::Break(a, from.breaks),
        "-visibility-items" => RuleDecl::Items(a, from.items),
        "-overlap" => RuleDecl::Overlap(r.column_over_row),
        _ => {
            let Some(&[i]) = rest.strip_prefix("-inset").map(insets) else {
                return false;
            };
            let v = match from.inset[i] {
                RuleInset::Length(l) => RuleInset::Length(length(l)),
                v => v,
            };
            RuleDecl::Inset(a, i, v)
        }
    };
    decl.apply(s);
    true
}

/// Parses gap decoration property `name` into `out`.
pub(super) fn parse(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<(), Option<DeclError>> {
    let (axes, rest) = part(name).ok_or(None)?;
    let mut each = |make: &dyn Fn(RuleAxis) -> RuleDecl| out.extend(axes.iter().map(|&a| Decl::Rule(make(a))));
    match rest {
        "" => {
            let l = list(i, &rule)?;
            each(&|a| RuleDecl::Width(a, l.map(|r| r.0)));
            each(&|a| RuleDecl::Style(a, l.map(|r| r.1)));
            each(&|a| RuleDecl::Color(a, l.map(|r| r.2)));
        }
        "-width" => {
            let l = list(i, &|i| line_width(i).ok_or(None))?;
            each(&|a| RuleDecl::Width(a, l.clone()));
        }
        "-style" => {
            let l = list(i, &|i| line_style(i)?.ok_or(None))?;
            each(&|a| RuleDecl::Style(a, l.clone()));
        }
        "-color" => {
            let l = list(i, &|i| i.color().ok_or(None))?;
            each(&|a| RuleDecl::Color(a, l.clone()));
        }
        "-break" => {
            let v = match lowercase(i.ident().ok_or(None)?).as_ref() {
                "normal" => RuleBreak::Normal,
                "none" => RuleBreak::None,
                "intersection" => RuleBreak::Intersection,
                _ => return Err(None),
            };
            each(&|a| RuleDecl::Break(a, v));
        }
        "-visibility-items" => {
            let v = match lowercase(i.ident().ok_or(None)?).as_ref() {
                "normal" => RuleItems::Normal,
                "all" => RuleItems::All,
                "around" => RuleItems::Around,
                "between" => RuleItems::Between,
                _ => return Err(None),
            };
            each(&|a| RuleDecl::Items(a, v));
        }
        "-overlap" if name == "rule-overlap" => {
            let v = match lowercase(i.ident().ok_or(None)?).as_ref() {
                "row-over-column" => false,
                "column-over-row" => true,
                _ => return Err(None),
            };
            out.push(Decl::Rule(RuleDecl::Overlap(v)));
        }
        _ => {
            let rest = rest.strip_prefix("-inset").ok_or(None)?;
            let which = insets(rest);
            // The start and end of the caps, then of the junctions: each end is its start's when it's left out, and the
            // junctions are the caps'.
            let mut v = [inset(i).ok_or(None)?; 4];
            if matches!(rest, "" | "-cap" | "-junction") {
                if !i.at_end() && i.peek() != Some(Tok::Delim('/')) {
                    let end = inset(i).ok_or(None)?;
                    (v[1], v[3]) = (end, end);
                }
                if rest.is_empty() && i.eat(Tok::Delim('/')) {
                    v[2] = inset(i).ok_or(None)?;
                    v[3] = if i.at_end() { v[2] } else { inset(i).ok_or(None)? };
                }
            }
            for (k, &at) in which.iter().enumerate() {
                each(&|a| RuleDecl::Inset(a, at, v[k]));
            }
        }
    }
    Ok(())
}

/// How far a rule stops short: a length, a percentage, or `overlap-join`.
fn inset(i: &mut Input<'_, '_>) -> Option<RuleInset> {
    if i.eat_ident("overlap-join") {
        return Some(RuleInset::OverlapJoin);
    }
    i.length().map(RuleInset::Length)
}

/// A rule's style keyword, consumed, if one is next: a border's, `hidden` being `none`.
fn line_style(i: &mut Input<'_, '_>) -> Result<Option<BorderStyle>, Option<DeclError>> {
    Ok(border_style_opt(i)?.map(|s| match s {
        BorderStyle::Hidden => BorderStyle::None,
        s => s,
    }))
}

/// `<line-width> || <line-style> || <color>`, up to the input's end.
fn rule(i: &mut Input<'_, '_>) -> Result<(Length, BorderStyle, ColorValue), Option<DeclError>> {
    let (mut width, mut style, mut color) = (None, None, None);
    if i.at_end() {
        return Err(None);
    }
    while !i.at_end() {
        if width.is_none()
            && let Some(l) = line_width(i)
        {
            width = Some(l);
        } else if style.is_none()
            && let Some(s) = line_style(i)?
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
    Ok((
        width.unwrap_or(Length::Px(3.0)),
        style.unwrap_or(BorderStyle::None),
        color.unwrap_or(ColorValue::CurrentColor),
    ))
}

/// A comma-separated list of `item`s and `repeat()`s of them, at most one of those `repeat(auto, ...)`.
fn list<T>(
    i: &mut Input<'_, '_>,
    item: &dyn Fn(&mut Input<'_, '_>) -> Result<T, Option<DeclError>>,
) -> Result<RuleList<T>, Option<DeclError>> {
    if i.ends_in_comma() || i.at_end() {
        return Err(None);
    }
    let whole = |part: &mut Input<'_, '_>| {
        let v = item(part)?;
        if part.at_end() { Ok(v) } else { Err(None) }
    };
    let (mut before, mut auto, mut after) = (Vec::new(), Vec::new(), Vec::new());
    // Whether the last run is of values written out, for the next one to join.
    let mut written = false;
    while !i.at_end() {
        let mut part = i.until_comma();
        let to = if auto.is_empty() { &mut before } else { &mut after };
        if !matches!(part.peek(), Some(Tok::Function(f)) if crate::style::token::name_eq(f, "repeat")) {
            let v = whole(&mut part)?;
            match to.last_mut() {
                Some(RuleRepeat { values, .. }) if written => values.push(v),
                _ => to.push(RuleRepeat {
                    times: 1,
                    values: vec![v],
                }),
            }
            written = true;
            continue;
        }
        written = false;
        part.pos += 1;
        let mut args = part.args().ok_or(None)?;
        if !part.at_end() || args.ends_in_comma() {
            return Err(None);
        }
        let mut times = args.until_comma();
        let count = match times.eat_ident("auto") {
            true => None,
            false => Some(times.integer().filter(|&n| n >= 1).ok_or(None)? as u32),
        };
        if !times.at_end() || args.at_end() {
            return Err(None);
        }
        let mut values = Vec::new();
        while !args.at_end() {
            values.push(whole(&mut args.until_comma())?);
        }
        match count {
            Some(times) => to.push(RuleRepeat { times, values }),
            None if auto.is_empty() => auto = values,
            None => return Err(None),
        }
    }
    // One value is every gap's.
    if auto.is_empty()
        && let [RuleRepeat { times: 1, values }] = &mut before[..]
        && values.len() == 1
    {
        return Ok(RuleList::One(values.remove(0)));
    }
    Ok(RuleList::Many(Arc::new(RuleValues { before, auto, after })))
}
