//! `text-underline-offset`, `text-underline-position`, `text-decoration-skip-ink`, the `text-emphasis`
//! properties, `caret-color` and `interest-delay`.

use super::*;

pub(super) fn parse(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<(), Option<DeclError>> {
    match name {
        "text-underline-offset" => out.push(Decl::TextUnderlineOffset(if i.eat_ident("auto") {
            None
        } else {
            Some(i.length().ok_or(None)?)
        })),
        "text-underline-position" => out.push(Decl::TextUnderlinePosition(underline_position(i)?)),
        "text-decoration-skip-ink" => {
            out.push(Decl::TextDecorationSkipInk(match i.ident().map(lowercase).as_deref() {
                Some("auto") => SkipInk::Auto,
                Some("none") => SkipInk::None,
                Some("all") => SkipInk::All,
                _ => return Err(None),
            }))
        }
        "text-emphasis-style" => out.push(Decl::TextEmphasisStyle(emphasis_style(i)?.ok_or(None)?)),
        "text-emphasis-color" => out.push(Decl::TextEmphasisColor(i.color().ok_or(None)?)),
        "text-emphasis-position" => out.push(Decl::TextEmphasisPosition(emphasis_position(i)?)),
        "text-emphasis" => {
            let (mut style, mut color) = (None, None);
            while !i.at_end() {
                if style.is_none()
                    && let Some(s) = emphasis_style(i)?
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
            if style.is_none() && color.is_none() {
                return Err(None);
            }
            out.push(Decl::TextEmphasisStyle(style.unwrap_or_default()));
            out.push(Decl::TextEmphasisColor(color.unwrap_or(ColorValue::CurrentColor)));
        }
        "caret-color" => out.push(Decl::CaretColor(if i.eat_ident("auto") {
            ColorValue::CurrentColor
        } else {
            i.color().ok_or(None)?
        })),
        "interest-delay-start" => out.push(Decl::InterestDelayStart(delay(i)?)),
        "interest-delay-end" => out.push(Decl::InterestDelayEnd(delay(i)?)),
        "interest-delay" => {
            let start = delay(i)?;
            let end = if i.at_end() { start } else { delay(i)? };
            out.push(Decl::InterestDelayStart(start));
            out.push(Decl::InterestDelayEnd(end));
        }
        _ => return Err(None),
    }
    Ok(())
}

/// `normal | <time [0s,∞]>`.
fn delay(i: &mut Input<'_, '_>) -> Result<Option<f32>, Option<DeclError>> {
    if i.eat_ident("normal") {
        return Ok(None);
    }
    i.time().filter(|&t| t >= 0.0).map(Some).ok_or(None)
}

/// `auto | [from-font | under] || [left | right]`.
fn underline_position(i: &mut Input<'_, '_>) -> Result<UnderlinePosition, Option<DeclError>> {
    if i.eat_ident("auto") {
        return Ok(UnderlinePosition::default());
    }
    let (mut metric, mut side) = (None, None);
    while !i.at_end() {
        match i.ident().map(lowercase).as_deref() {
            Some("from-font") if metric.is_none() => metric = Some(UnderlineMetric::FromFont),
            Some("under") if metric.is_none() => metric = Some(UnderlineMetric::Under),
            Some("left") if side.is_none() => side = Some(UnderlineSide::Left),
            Some("right") if side.is_none() => side = Some(UnderlineSide::Right),
            _ => return Err(None),
        }
    }
    if metric.is_none() && side.is_none() {
        return Err(None);
    }
    Ok(UnderlinePosition {
        metric: metric.unwrap_or_default(),
        side: side.unwrap_or_default(),
    })
}

/// `none | [[filled | open] || <shape>] | <string>`, or `None` (consuming nothing) when what's next isn't one.
fn emphasis_style(i: &mut Input<'_, '_>) -> Result<Option<EmphasisStyle>, Option<DeclError>> {
    if let Some(Tok::Str(s)) = i.peek() {
        i.pos += 1;
        return Ok(Some(EmphasisStyle::String(unescape(s).into())));
    }
    if i.eat_ident("none") {
        return Ok(Some(EmphasisStyle::None));
    }
    let (mut open, mut shape) = (None, None);
    loop {
        let save = i.pos;
        let word = i.ident().map(lowercase);
        match word.as_deref() {
            Some(f @ ("filled" | "open")) if open.is_none() => open = Some(f == "open"),
            Some(s) if shape.is_none() && emphasis_shape(s).is_some() => shape = emphasis_shape(s),
            _ => {
                i.pos = save;
                break;
            }
        }
    }
    if open.is_none() && shape.is_none() {
        return Ok(None);
    }
    Ok(Some(EmphasisStyle::Shape {
        open: open.unwrap_or(false),
        shape,
    }))
}

fn emphasis_shape(s: &str) -> Option<EmphasisShape> {
    Some(match s {
        "dot" => EmphasisShape::Dot,
        "circle" => EmphasisShape::Circle,
        "double-circle" => EmphasisShape::DoubleCircle,
        "triangle" => EmphasisShape::Triangle,
        "sesame" => EmphasisShape::Sesame,
        _ => return None,
    })
}

/// `[over | under] && [right | left]?`.
fn emphasis_position(i: &mut Input<'_, '_>) -> Result<EmphasisPosition, Option<DeclError>> {
    let (mut under, mut left) = (None, None);
    while !i.at_end() {
        match i.ident().map(lowercase).as_deref() {
            Some(s @ ("over" | "under")) if under.is_none() => under = Some(s == "under"),
            Some(s @ ("left" | "right")) if left.is_none() => left = Some(s == "left"),
            _ => return Err(None),
        }
    }
    Ok(EmphasisPosition {
        under: under.ok_or(None)?,
        left: left.unwrap_or(false),
    })
}
