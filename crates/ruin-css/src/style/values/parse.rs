//! Parsing colors, gradients, shadows, tracks and grid templates.
use crate::style::position::position;

use super::*;

/// `#rgb`, `#rgba`, `#rrggbb` or `#rrggbbaa`.
pub fn hex_color(h: &str) -> Option<Color> {
    if !h.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let d = |i: usize, n: usize| u32::from_str_radix(&h[i..i + n], 16).ok();
    let (r, g, b, a) = match h.len() {
        3 | 4 => {
            let x = |i| d(i, 1).map(|v| v * 17);
            (x(0)?, x(1)?, x(2)?, if h.len() == 4 { x(3)? } else { 255 })
        }
        6 | 8 => (d(0, 2)?, d(2, 2)?, d(4, 2)?, if h.len() == 8 { d(6, 2)? } else { 255 }),
        _ => return None,
    };
    Some(Color::rgba(
        r as f32 / 255.0,
        g as f32 / 255.0,
        b as f32 / 255.0,
        a as f32 / 255.0,
    ))
}

/// `linear-gradient(...)`, `radial-gradient(...)` or `conic-gradient(...)`, or a `repeating-` form, after its
/// function token.
pub fn gradient(name: &str, args: &mut Input<'_, '_>) -> Option<Gradient> {
    // The part before the first comma: the gradient's line or shape, unless it's a stop already.
    let start = args.pos;
    let mut head = args.until_comma();
    let mixing = head_mixing(&mut head)?;
    // Where the stops start when nothing is said of the line or shape.
    let nothing_said = |args: &mut Input<'_, '_>, head: &mut Input<'_, '_>| match mixing {
        Some(_) => head.at_end().then_some(()),
        None => {
            args.pos = start;
            Some(())
        }
    };
    let name = lowercase(name);
    let (repeating, name) = match name.strip_prefix("repeating-") {
        Some(rest) => (true, rest),
        None => (false, name.as_str()),
    };
    let kind = match name {
        "linear-gradient" => {
            let to = if let Some(a) = head.angle() {
                Some((a, false, false))
            } else if head.eat_ident("to") {
                let mut x = 0;
                let mut y = 0;
                while let Some(side) = head.ident() {
                    match lowercase(side).as_str() {
                        "left" if x == 0 => x = -1,
                        "right" if x == 0 => x = 1,
                        "top" if y == 0 => y = -1,
                        "bottom" if y == 0 => y = 1,
                        _ => return None,
                    }
                }
                Some(match (x, y) {
                    (0, -1) => (0.0, false, true),
                    (1, 0) => (90.0, false, true),
                    (0, 1) => (180.0, false, true),
                    (-1, 0) => (270.0, false, true),
                    (1, -1) => (45.0, true, true),
                    (1, 1) => (135.0, true, true),
                    (-1, 1) => (225.0, true, true),
                    (-1, -1) => (315.0, true, true),
                    _ => return None,
                })
            } else {
                None
            };
            let (angle, to_corner, keyword) = match to {
                Some(to) if head.at_end() => to,
                Some(_) => return None,
                None => {
                    nothing_said(args, &mut head)?;
                    (180.0, false, true)
                }
            };
            GradientKind::Linear {
                angle,
                to_corner,
                keyword,
            }
        }
        "radial-gradient" => {
            let (mut circle, mut ellipse) = (false, false);
            let mut size = None;
            let mut radii = Vec::new();
            let mut center = (Length::Percent(50.0), Length::Percent(50.0));
            let mut any = false;
            while let Some(t) = head.peek() {
                match t {
                    Tok::Ident(s) => {
                        head.next();
                        let mut extent = |s: RadialSize| size.replace(s).is_none().then_some(());
                        match lowercase(s).as_str() {
                            "circle" if !circle && !ellipse => circle = true,
                            "ellipse" if !circle && !ellipse => ellipse = true,
                            "closest-side" => extent(RadialSize::ClosestSide)?,
                            "closest-corner" => extent(RadialSize::ClosestCorner)?,
                            "farthest-side" => extent(RadialSize::FarthestSide)?,
                            "farthest-corner" => extent(RadialSize::FarthestCorner)?,
                            "at" => {
                                center = position(&mut head)?;
                                if !head.at_end() {
                                    return None;
                                }
                            }
                            _ => {
                                // Not a shape: it was a color stop.
                                any = false;
                                break;
                            }
                        }
                        any = true;
                    }
                    // An explicit size, before `at`: a length or two, which no color stop starts with.
                    _ => match head.length() {
                        Some(l) if radii.len() < 2 && l.at_least_zero(true) == l.at_least_zero(false) => {
                            radii.push(l);
                            any = true;
                        }
                        Some(_) => return None,
                        None => {
                            any = false;
                            break;
                        }
                    },
                }
            }
            if !any {
                nothing_said(args, &mut head)?;
                radii.clear();
                (circle, ellipse, size) = (false, false, None);
            }
            // A circle's size is one length; an ellipse's two lengths or percentages; with no shape, the size
            // says which it is. A size is given once, as an extent or as lengths.
            let size = match (radii.as_slice(), circle, ellipse) {
                ([], ..) => size.unwrap_or(RadialSize::FarthestCorner),
                (..) if size.is_some() => return None,
                (&[r], _, false) if !matches!(r, Length::Percent(_)) => {
                    circle = true;
                    RadialSize::Radii(r, r)
                }
                (&[x, y], false, _) => RadialSize::Radii(x, y),
                _ => return None,
            };
            GradientKind::Radial { circle, size, center }
        }
        "conic-gradient" => {
            let mut from = 0.0;
            let mut center = (Length::Percent(50.0), Length::Percent(50.0));
            let mut any = false;
            if head.eat_ident("from") {
                from = head.angle()?;
                any = true;
            }
            if head.eat_ident("at") {
                center = position(&mut head)?;
                any = true;
            }
            if !any {
                nothing_said(args, &mut head)?;
            } else if !head.at_end() {
                return None;
            }
            GradientKind::Conic { from, center }
        }
        _ => return None,
    };
    let conic = matches!(kind, GradientKind::Conic { .. });
    // A conic stop is at an angle or a percentage of a turn; any other at a length or a percentage of the line.
    let at = |part: &mut Input<'_, '_>| -> Option<Length> {
        if !conic {
            return part.length();
        }
        if let Some(a) = part.angle() {
            return Some(Length::Percent(a / 3.6));
        }
        match part.peek()? {
            Tok::Percentage(v) => {
                part.next();
                Some(Length::Percent(v))
            }
            // A math function of percentages, such as `calc(var(--turn) * 75%)`; a length isn't a stop here.
            Tok::Function(_) => {
                let save = part.pos;
                match part.length()? {
                    Length::Percent(v) => Some(Length::Percent(v)),
                    _ => {
                        part.pos = save;
                        None
                    }
                }
            }
            _ => None,
        }
    };
    let mut stops = Vec::new();
    let mut older = true;
    while !args.at_end() {
        let mut part = args.until_comma();
        older &= older_form(&part);
        let color = part.color()?;
        let position = at(&mut part);
        let second = at(&mut part);
        if !part.at_end() {
            return None;
        }
        stops.push(GradientStop { color, position });
        if let Some(p) = second {
            stops.push(GradientStop {
                color,
                position: Some(p),
            });
        }
    }
    // Colors all in sRGB's older forms mix in sRGB unless asked otherwise, and any other in Oklab.
    let mixing = mixing
        .or((!older).then_some(Mixing::OKLAB))
        .filter(|m| m.space != Space::Srgb);
    // One color is the whole gradient's.
    if stops.len() == 1 {
        stops.push(stops[0].clone());
    }
    (!stops.is_empty()).then_some(Gradient {
        kind,
        stops,
        repeating,
        mixing,
    })
}

/// Splits a color interpolation method (`in oklch longer hue`) off the front or the back of a gradient's `head`;
/// `None` overall when it has one that doesn't parse.
fn head_mixing(head: &mut Input<'_, '_>) -> Option<Option<Mixing>> {
    let mut depth = 0;
    let at = head.toks.iter().position(|t| {
        match t.tok {
            Tok::Function(_) | Tok::LParen => depth += 1,
            Tok::RParen => depth -= 1,
            Tok::Ident(s) => return depth == 0 && crate::style::token::name_eq(s, "in"),
            _ => {}
        }
        false
    });
    let Some(at) = at else { return Some(None) };
    let mut rest = Input {
        toks: head.toks,
        pos: at,
    };
    let mixing = Mixing::parse(&mut rest)?;
    let before = Input::new(&head.toks[..at]);
    if before.clone().at_end() {
        *head = rest;
    } else if rest.at_end() {
        *head = before;
    } else {
        return None;
    }
    Some(Some(mixing))
}

/// A `box-shadow` list.
pub fn shadows(input: &mut Input<'_, '_>) -> Option<Arc<[Shadow]>> {
    shadow_list(input, false)
}

/// A `text-shadow` list: like `box-shadow`'s, without `inset` or a spread.
pub fn text_shadows(input: &mut Input<'_, '_>) -> Option<Arc<[Shadow]>> {
    shadow_list(input, true)
}

pub(crate) fn shadow_list(input: &mut Input<'_, '_>, text: bool) -> Option<Arc<[Shadow]>> {
    if input.eat_ident("none") {
        return input.at_end().then(|| Arc::from([]));
    }
    let mut out = Vec::new();
    while !input.at_end() {
        let mut part = input.until_comma();
        let mut inset = false;
        let mut color = None;
        let mut lengths = Vec::new();
        while !part.at_end() {
            if !text && !inset && part.eat_ident("inset") {
                inset = true;
            } else if lengths.is_empty()
                && let Some(l) = part.length_no_percent()
            {
                // The lengths come together, the blur never negative.
                lengths.push(l);
                loop {
                    let math = part.at_math();
                    let Some(l) = part.length_no_percent() else { break };
                    lengths.push(if lengths.len() == 2 { l.at_least_zero(math)? } else { l });
                }
            } else if color.is_none() {
                color = Some(part.color()?);
            } else {
                return None;
            }
        }
        if !(2..=if text { 3 } else { 4 }).contains(&lengths.len()) {
            return None;
        }
        let get = |i: usize| lengths.get(i).copied().unwrap_or(Length::ZERO);
        out.push(Shadow {
            inset,
            x: get(0),
            y: get(1),
            blur: get(2),
            spread: get(3),
            color: color.unwrap_or(ColorValue::CurrentColor),
        });
    }
    Some(out.into())
}

/// A `filter` list: empty for `none`.
pub fn filters(input: &mut Input<'_, '_>) -> Option<Arc<[FilterFn]>> {
    if input.eat_ident("none") {
        return input.at_end().then(|| Arc::from([]));
    }
    let mut out = Vec::new();
    while !input.at_end() {
        let Tok::Function(name) = input.peek()? else {
            return None;
        };
        let name = lowercase(name);
        input.next();
        let mut a = input.args()?;
        // A number or percentage, 1 when left out; negative is invalid, and some cap at 1.
        let mut amount = |cap: bool| -> Option<f32> {
            if a.at_end() {
                return Some(1.0);
            }
            let v = match a.peek()? {
                Tok::Percentage(p) => {
                    a.next();
                    p / 100.0
                }
                _ => a.number()?,
            };
            (v >= 0.0 && a.at_end()).then_some(if cap { v.min(1.0) } else { v })
        };
        let f = match name.as_str() {
            "blur" => FilterFn::Blur(match a.at_end() {
                true => Length::ZERO,
                false => {
                    let l = a.length_no_percent()?;
                    if !a.at_end() || matches!(l, Length::Px(v) if v < 0.0) {
                        return None;
                    }
                    l
                }
            }),
            "brightness" => FilterFn::Brightness(amount(false)?),
            "contrast" => FilterFn::Contrast(amount(false)?),
            "grayscale" => FilterFn::Grayscale(amount(true)?),
            "invert" => FilterFn::Invert(amount(true)?),
            "opacity" => FilterFn::Opacity(amount(true)?),
            "saturate" => FilterFn::Saturate(amount(false)?),
            "sepia" => FilterFn::Sepia(amount(true)?),
            "hue-rotate" => FilterFn::HueRotate(match a.at_end() {
                true => 0.0,
                false => {
                    let d = a.angle()?;
                    a.at_end().then_some(d)?
                }
            }),
            "drop-shadow" => {
                let mut color = None;
                let mut lengths = Vec::new();
                while !a.at_end() {
                    if let Some(l) = a.length_no_percent() {
                        lengths.push(l);
                    } else if color.is_none() {
                        color = Some(a.color()?);
                    } else {
                        return None;
                    }
                }
                if !(2..=3).contains(&lengths.len()) {
                    return None;
                }
                let get = |i: usize| lengths.get(i).copied().unwrap_or(Length::ZERO);
                FilterFn::DropShadow(Shadow {
                    inset: false,
                    x: get(0),
                    y: get(1),
                    blur: get(2),
                    spread: Length::ZERO,
                    color: color.unwrap_or(ColorValue::CurrentColor),
                })
            }
            _ => return None,
        };
        out.push(f);
    }
    (!out.is_empty()).then(|| out.into())
}

pub(crate) fn breadth(input: &mut Input<'_, '_>) -> Option<Breadth> {
    if let Some(l) = input.length_at_least_zero() {
        return Some(Breadth::Length(l));
    }
    match input.peek()? {
        Tok::Dimension(v, u) if v >= 0.0 && crate::style::token::name_eq(u, "fr") => {
            input.next();
            Some(Breadth::Fr(v))
        }
        Tok::Ident(s) => {
            let b = match lowercase(s).as_str() {
                "auto" => Breadth::Auto,
                "min-content" => Breadth::MinContent,
                "max-content" => Breadth::MaxContent,
                _ => return None,
            };
            input.next();
            Some(b)
        }
        _ => None,
    }
}

pub(crate) fn track_size(input: &mut Input<'_, '_>) -> Option<TrackSize> {
    if let Some(Tok::Function(f)) = input.peek() {
        let f = lowercase(f);
        if f == "minmax" {
            input.next();
            let mut a = input.args()?;
            let min = breadth(&mut a.until_comma())?;
            let max = breadth(&mut a)?;
            return Some(TrackSize::MinMax(min, max));
        }
        if f == "fit-content" {
            input.next();
            let mut a = input.args()?;
            let l = a.length_at_least_zero()?;
            return a.at_end().then_some(TrackSize::FitContent(l));
        }
    }
    // A length, which may be a math function.
    breadth(input).map(TrackSize::single)
}

/// A `grid-template-columns` or `-rows` track list (`none` is an empty list), or `subgrid` and its lines' names.
pub fn track_list(input: &mut Input<'_, '_>) -> Option<Vec<Track>> {
    if input.eat_ident("none") {
        return input.at_end().then(Vec::new);
    }
    if input.eat_ident("subgrid") {
        return subgrid_lines(input);
    }
    let mut out = Vec::new();
    while !input.at_end() {
        track_list_entry(input, &mut out, true)?;
    }
    out.iter().any(|t| !matches!(t, Track::Names(_))).then_some(out)
}

/// What follows `subgrid`: `[names]` for each line, and `repeat()` of those, by a number or (once) `auto-fill`.
fn subgrid_lines(input: &mut Input<'_, '_>) -> Option<Vec<Track>> {
    let mut out = vec![Track::Subgrid];
    let mut filled = false;
    while !input.at_end() {
        if input.peek() == Some(Tok::LBracket) {
            out.push(Track::Names(line_names(input)?));
            continue;
        }
        let (rep, mut a) = repeat_count(input)?;
        if rep == Repeat::AutoFit || (rep == Repeat::AutoFill && std::mem::replace(&mut filled, true)) {
            return None;
        }
        let mut inner = Vec::new();
        while !a.at_end() {
            inner.push(Track::Names(line_names(&mut a)?));
        }
        (!inner.is_empty()).then(|| out.push(Track::Repeat(rep, inner)))?;
    }
    Some(out)
}

/// `repeat(`, its count and the comma after it: the count, and what's repeated.
fn repeat_count<'a, 'b>(input: &mut Input<'a, 'b>) -> Option<(Repeat, Input<'a, 'b>)> {
    match input.next()? {
        Tok::Function(f) if crate::style::token::name_eq(f, "repeat") => {}
        _ => return None,
    }
    let mut a = input.args()?;
    let mut count = a.until_comma();
    let rep = match count.integer() {
        Some(n) if n >= 1 => Repeat::Count(n.min(i32::from(u16::MAX)) as u16),
        Some(_) => return None,
        None if count.eat_ident("auto-fill") => Repeat::AutoFill,
        None if count.eat_ident("auto-fit") => Repeat::AutoFit,
        None => return None,
    };
    count.at_end().then_some((rep, a))
}

/// The next entry of a track list onto `out`: a track, `[names]` (never two in a row), or with `repeat`,
/// `repeat()`.
pub(crate) fn track_list_entry(input: &mut Input<'_, '_>, out: &mut Vec<Track>, repeat: bool) -> Option<()> {
    match input.peek()? {
        Tok::LBracket => {
            if matches!(out.last(), Some(Track::Names(_))) {
                return None;
            }
            out.push(Track::Names(line_names(input)?));
        }
        Tok::Function(f) if repeat && crate::style::token::name_eq(f, "repeat") => {
            let (rep, mut a) = repeat_count(input)?;
            let mut inner = Vec::new();
            while !a.at_end() {
                track_list_entry(&mut a, &mut inner, false)?;
            }
            if !inner.iter().any(|t| matches!(t, Track::Single(_))) {
                return None;
            }
            out.push(Track::Repeat(rep, inner));
        }
        _ => out.push(Track::Single(track_size(input)?)),
    }
    Some(())
}

/// `[a b]`: the names of one grid line (none is allowed).
pub(crate) fn line_names(input: &mut Input<'_, '_>) -> Option<Arc<[Arc<str>]>> {
    if !input.eat(Tok::LBracket) {
        return None;
    }
    let mut names = Vec::new();
    while !input.eat(Tok::RBracket) {
        names.push(Arc::from(custom_ident(input.ident()?)?));
    }
    Some(names.into())
}

/// A name a grid line or area can have: an identifier other than `span`, `auto` and the CSS-wide keywords.
pub(crate) fn custom_ident(s: &str) -> Option<std::borrow::Cow<'_, str>> {
    let reserved = [
        "span",
        "auto",
        "initial",
        "inherit",
        "unset",
        "revert",
        "revert-layer",
        "revert-rule",
        "default",
    ];
    (!reserved.iter().any(|r| crate::style::token::name_eq(s, r))).then(|| crate::style::token::name_value(s))
}

/// `grid-template-areas`: `none`, or one string per row of cells, each cell an area's name or `.` (any run of
/// dots) for none, every row as long, and every name filling a rectangle.
pub fn grid_areas(input: &mut Input<'_, '_>) -> Option<Option<Arc<GridAreas>>> {
    if input.eat_ident("none") {
        return input.at_end().then_some(None);
    }
    let mut rows = Vec::new();
    while let Some(Tok::Str(s)) = input.peek() {
        input.next();
        rows.push(crate::style::token::unescape(s));
    }
    (input.at_end() && !rows.is_empty()).then_some(())?;
    area_rows(&rows.iter().map(String::as_str).collect::<Vec<_>>()).map(|a| Some(Arc::new(a)))
}

/// The `grid-template` shorthand: `none`, `<rows> / <columns>`, or the rows as area strings, each with its line
/// names and height (`auto` if left out), then `/ <columns>` (no `auto-fill`, `auto-fit` or `subgrid` there). Gives the rows,
/// the columns and the areas.
pub fn grid_template(input: &mut Input<'_, '_>) -> Option<GridTemplate> {
    if input.eat_ident("none") {
        return input.at_end().then(GridTemplate::default);
    }
    let mut rows_part = input.until_slash();
    if !rows_part.clone().any(|t| matches!(t, Tok::Str(_))) {
        let rows = track_list(&mut rows_part)?;
        let columns = track_list(input)?;
        return Some(GridTemplate {
            rows,
            columns,
            areas: None,
        });
    }
    let mut rows = Vec::new();
    let mut strings = Vec::new();
    loop {
        // Names after one row's height and before the next row's string name the same line.
        if rows_part.peek() == Some(Tok::LBracket) {
            let names = line_names(&mut rows_part)?;
            match rows.last_mut() {
                Some(Track::Names(before)) => *before = before.iter().chain(names.iter()).cloned().collect(),
                _ => rows.push(Track::Names(names)),
            }
        }
        let Some(Tok::Str(s)) = rows_part.next() else {
            return None;
        };
        strings.push(crate::style::token::unescape(s));
        let size = match rows_part.peek() {
            None | Some(Tok::Str(_) | Tok::LBracket) => TrackSize::single(Breadth::Auto),
            Some(_) => track_size(&mut rows_part)?,
        };
        rows.push(Track::Single(size));
        if rows_part.peek() == Some(Tok::LBracket) {
            rows.push(Track::Names(line_names(&mut rows_part)?));
        }
        if rows_part.at_end() {
            break;
        }
    }
    let areas = area_rows(&strings.iter().map(String::as_str).collect::<Vec<_>>())?;
    let columns = if input.at_end() {
        Vec::new()
    } else if input.eat_ident("none") {
        return None;
    } else {
        let columns = track_list(input)?;
        let auto = |t: &Track| matches!(t, Track::Repeat(Repeat::AutoFill | Repeat::AutoFit, _) | Track::Subgrid);
        (!columns.iter().any(auto)).then_some(columns)?
    };
    Some(GridTemplate {
        rows,
        columns,
        areas: Some(Arc::new(areas)),
    })
}

/// What [`grid_template`] sets.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GridTemplate {
    pub rows: Vec<Track>,
    pub columns: Vec<Track>,
    pub areas: Option<Arc<GridAreas>>,
}

/// The `grid` shorthand: what `grid-template` takes, or the tracks of one axis and `auto-flow` (with `dense` or
/// not) and the sizes of the tracks made as needed on the other: `auto-flow 40px / 1fr 1fr`, `100px / auto-flow`.
pub fn grid(input: &mut Input<'_, '_>) -> Option<Grid> {
    let mut after = input.clone();
    let mut before = after.until_slash();
    let flow = |part: &mut Input<'_, '_>| {
        let dense = part.eat_ident("dense");
        part.eat_ident("auto-flow").then(|| dense || part.eat_ident("dense"))
    };
    let sizes = |part: &mut Input<'_, '_>| {
        if part.at_end() {
            Some(Vec::new())
        } else {
            track_sizes(part)
        }
    };
    if let Some(dense) = flow(&mut before.clone()) {
        flow(&mut before);
        let auto_rows = sizes(&mut before)?;
        let columns = track_list(&mut after)?;
        *input = after;
        return Some(Grid {
            template: GridTemplate {
                columns,
                ..GridTemplate::default()
            },
            auto_rows,
            dense,
            ..Grid::default()
        });
    }
    if let Some(dense) = flow(&mut after.clone()) {
        flow(&mut after);
        let auto_columns = sizes(&mut after)?;
        let rows = track_list(&mut before)?;
        *input = after;
        return Some(Grid {
            template: GridTemplate {
                rows,
                ..GridTemplate::default()
            },
            auto_columns,
            by_column: true,
            dense,
            ..Grid::default()
        });
    }
    Some(Grid {
        template: grid_template(input)?,
        ..Grid::default()
    })
}

/// What [`grid`] sets: every other grid property of a container goes back to its initial value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Grid {
    pub template: GridTemplate,
    /// The sizes of the rows and of the columns made as needed; none is `auto`.
    pub auto_rows: Vec<TrackSize>,
    pub auto_columns: Vec<TrackSize>,
    /// Items fill column after column, rather than row after row.
    pub by_column: bool,
    pub dense: bool,
}

/// The areas `rows` (one string each) make: see [`grid_areas`].
pub fn area_rows(rows: &[&str]) -> Option<GridAreas> {
    let mut areas: Vec<GridArea> = Vec::new();
    let mut cells = Vec::new();
    let mut columns = None;
    for (r, row) in rows.iter().enumerate() {
        let r = u16::try_from(r + 1).ok()?;
        let mut c = 0u16;
        for cell in area_cells(row)? {
            c += 1;
            let Some(name) = cell else { continue };
            match areas.iter().position(|a| *a.name == *name) {
                Some(i) => {
                    let a = &mut areas[i];
                    a.row_end = r + 1;
                    a.column_start = a.column_start.min(c);
                    a.column_end = a.column_end.max(c + 1);
                    cells[i] += 1;
                }
                None => {
                    areas.push(GridArea {
                        name: Arc::from(name),
                        row_start: r,
                        row_end: r + 1,
                        column_start: c,
                        column_end: c + 1,
                    });
                    cells.push(1u32);
                }
            }
        }
        if c == 0 || *columns.get_or_insert(c) != c {
            return None;
        }
    }
    // Every cell named so lies inside its area's bounds, so it fills them if there are as many cells as they hold.
    let filled = areas
        .iter()
        .zip(&cells)
        .all(|(a, &n)| n == u32::from(a.row_end - a.row_start) * u32::from(a.column_end - a.column_start));
    filled.then_some(GridAreas {
        rows: u16::try_from(rows.len()).ok()?,
        columns: columns?,
        areas,
    })
}

/// The cells of one row of `grid-template-areas`: a name, or `None` for a run of dots (`a...b` is three cells);
/// `None` overall for anything else in it.
pub(crate) fn area_cells(row: &str) -> Option<impl Iterator<Item = Option<&str>>> {
    let name_char = |c: char| c.is_alphanumeric() || c == '-' || c == '_' || !c.is_ascii();
    let mut cells = Vec::new();
    let mut rest = row.trim_start_matches(|c: char| c.is_ascii_whitespace());
    while let Some(c) = rest.chars().next() {
        let end = if c == '.' {
            rest.find(|c| c != '.').unwrap_or(rest.len())
        } else if name_char(c) {
            rest.find(|c| !name_char(c)).unwrap_or(rest.len())
        } else {
            return None;
        };
        cells.push((c != '.').then_some(&rest[..end]));
        rest = rest[end..].trim_start_matches(|c: char| c.is_ascii_whitespace());
    }
    Some(cells.into_iter())
}

/// The sizes of implicit tracks (`grid-auto-rows`, `grid-auto-columns`): one or more, used in turn.
pub fn track_sizes(input: &mut Input<'_, '_>) -> Option<Vec<TrackSize>> {
    let mut out = Vec::new();
    while !input.at_end() {
        out.push(track_size(input)?);
    }
    (!out.is_empty()).then_some(out)
}

/// One grid line: `auto`, `3`, `-1`, `span 2`, `side`, `2 side`, `span side`, `span 2 side` (`span`, the number
/// and the name in any order).
pub fn grid_line(input: &mut Input<'_, '_>) -> Option<GridLine> {
    if input.eat_ident("auto") {
        return Some(GridLine::Auto);
    }
    let (mut span, mut n, mut name) = (false, None, None);
    loop {
        match input.peek() {
            Some(Tok::Ident(s)) if !span && crate::style::token::name_eq(s, "span") => {
                input.next();
                span = true;
            }
            Some(Tok::Ident(s)) if name.is_none() => {
                name = Some(custom_ident(s)?);
                input.next();
            }
            Some(Tok::Number(_) | Tok::Function(_)) if n.is_none() => {
                let v = input.integer()?;
                (v != 0 && v.unsigned_abs() <= i16::MAX as u32).then_some(())?;
                n = Some(v as i16);
            }
            _ => break,
        }
    }
    if span && n.is_some_and(|n| n < 0) {
        return None;
    }
    Some(match (span, n, name) {
        (true, Some(n), None) => GridLine::Span(n as u16),
        (false, Some(n), None) => GridLine::Line(n),
        (span, n, Some(name)) => GridLine::Named(Arc::new(NamedLine {
            name: Arc::from(name),
            index: n.unwrap_or(0),
            span,
        })),
        _ => return None,
    })
}
