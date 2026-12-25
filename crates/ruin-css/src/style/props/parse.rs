//! Parsing a declaration's value into declarations, shorthands expanded.

use super::*;

/// The corners' shapes' longhands, clockwise from the top left.
pub(crate) const SHAPED_CORNERS: [&str; 4] = [
    "corner-top-left-shape",
    "corner-top-right-shape",
    "corner-bottom-right-shape",
    "corner-bottom-left-shape",
];

/// Parses `name: value` into longhand declarations. The name is lowercase; the value has no `var()` (see
/// [`Decl::Pending`]).
/// [`parse`] for an svg presentation attribute, where a length can be a bare number of user units (`font-size="12"`).
pub fn parse_presentation(name: &str, toks: &[Token<'_>]) -> Result<Vec<Decl>, DeclError> {
    if name == "font-size"
        && let [t] = toks
        && let Tok::Number(v) = t.tok
        && v >= 0.0
    {
        return Ok(vec![Decl::FontSize(FontSizeValue::Length(Length::Px(v)))]);
    }
    // A geometry attribute's bare number is user units too (`r="4"`).
    if let Some(g) = Geometry::from_name(name)
        && let [t] = toks
        && let Tok::Number(v) = t.tok
        && (v >= 0.0 || !(g == Geometry::R || g.has_auto()))
    {
        return Ok(vec![Decl::Geometry(g, Some(Length::Px(v)))]);
    }
    parse(name, toks)
}

pub fn parse(name: &str, toks: &[Token<'_>]) -> Result<Vec<Decl>, DeclError> {
    let mut out = Vec::new();
    parse_onto(name, toks, &mut out)?;
    Ok(out)
}

/// [`parse`], appending to `out`, which an error leaves as it was.
pub fn parse_onto(name: &str, toks: &[Token<'_>], out: &mut Vec<Decl>) -> Result<(), DeclError> {
    if let Some(d) = form_box::parse_overlay(name, toks) {
        out.push(d);
        return Ok(());
    }
    let spec = lookup(name)?;
    if let Some(keyword) = CssWide::parse(toks) {
        wide::expand(spec.name, keyword, out);
        return Ok(());
    }
    let invalid = || DeclError::Invalid { syntax: spec.syntax };
    let mut i = Input::new(toks);
    let len = out.len();
    let parsed = match parse_into(name, &mut i, out) {
        Ok(()) if i.at_end() => Ok(()),
        Ok(()) => Err(invalid()),
        Err(e) => Err(e.unwrap_or_else(invalid)),
    };
    if parsed.is_err() {
        out.truncate(len);
    }
    parsed
}

/// `Err(None)` for "invalid value"; `Err(Some(..))` for a more specific reason.
pub(crate) fn parse_into(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<(), Option<DeclError>> {
    macro_rules! kw {
        ($($s:literal => $v:expr),+ $(,)?) => {{
            match i.ident().map(lowercase).as_deref() {
                $(Some($s) => $v,)+
                _ => return Err(None),
            }
        }};
    }
    let push = |out: &mut Vec<Decl>, d: Decl| out.push(d);
    let _anchors = crate::style::anchor::allow(crate::style::anchor::allowed_in(name));
    if logical::parse(name, i, out)? {
        return Ok(());
    }
    if name.starts_with("border-image") && crate::style::border_image::parse(name, i, out)? {
        return Ok(());
    }
    if color_adjust::parse(name, i, out)? {
        return Ok(());
    }
    if form_box::parse(name, i, out)? {
        return Ok(());
    }
    if timeline::parse(name, i, out)? {
        return Ok(());
    }
    match name {
        "nav-up" | "nav-right" | "nav-down" | "nav-left" => {
            let side = match name {
                "nav-up" => 0,
                "nav-right" => 1,
                "nav-down" => 2,
                _ => 3,
            };
            push(
                out,
                Decl::Navigation(side, crate::style::navigation::parse(i).ok_or(None)?),
            );
        }
        "display" => match lists::layout(i)? {
            Some(name) => push(out, Decl::DisplayLayout(name)),
            None => push(out, Decl::Display(lists::display(i)?)),
        },
        "list-style" => lists::shorthand(i, out)?,
        "list-style-image" => push(out, Decl::ListStyleImage(take_image(i)?.ok_or(None)?)),
        "list-style-type" => push(out, Decl::ListStyleType(lists::kind(i)?)),
        "list-style-position" => push(
            out,
            Decl::ListStylePosition(
                kw!("inside" => crate::style::lists::Position::Inside, "outside" => crate::style::lists::Position::Outside),
            ),
        ),
        "position" => {
            let v = kw!("static" => Position::Static, "relative" => Position::Relative, "absolute" => Position::Absolute,
                "fixed" => Position::Fixed,
                "sticky" => return Err(Some(DeclError::UnsupportedValue { reason: "sticky positioning isn't supported" })));
            push(out, Decl::Position(v));
        }
        "z-index" => {
            let z = if i.eat_ident("auto") {
                None
            } else {
                let n = i.number().filter(|v| v.fract() == 0.0).ok_or(None)?;
                Some(n.clamp(i32::MIN as f32, i32::MAX as f32) as i32)
            };
            push(out, Decl::ZIndex(z));
        }
        "order" => {
            let n = i.number().filter(|v| v.fract() == 0.0).ok_or(None)?;
            push(out, Decl::Order(n.clamp(i32::MIN as f32, i32::MAX as f32) as i32));
        }
        "inset" => four(i, Input::length_auto)?
            .into_iter()
            .enumerate()
            .for_each(|(s, v)| out.push(Decl::Inset(s, v))),
        "top" | "right" | "bottom" | "left" => push(out, Decl::Inset(side(name), i.length_auto().ok_or(None)?)),
        "width" => push(out, Decl::Width(i.size(false).ok_or(None)?)),
        "height" => push(out, Decl::Height(i.size(false).ok_or(None)?)),
        "min-width" => push(out, Decl::MinWidth(i.size(false).ok_or(None)?)),
        "min-height" => push(out, Decl::MinHeight(i.size(false).ok_or(None)?)),
        "max-width" => push(out, Decl::MaxWidth(i.size(true).ok_or(None)?)),
        "max-height" => push(out, Decl::MaxHeight(i.size(true).ok_or(None)?)),
        "aspect-ratio" => {
            let v = if i.eat_ident("auto") {
                None
            } else {
                let a = i.number().ok_or(None)?;
                let b = if i.eat(Tok::Delim('/')) {
                    i.number().ok_or(None)?
                } else {
                    1.0
                };
                if a <= 0.0 || b <= 0.0 {
                    return Err(None);
                }
                Some(a / b)
            };
            push(out, Decl::AspectRatio(v));
        }
        "box-sizing" => push(
            out,
            Decl::BoxSizing(kw!("content-box" => BoxSizing::ContentBox, "border-box" => BoxSizing::BorderBox)),
        ),
        "float" => {
            let v = match i.ident().map(lowercase).as_deref() {
                Some("none") => Float::None,
                Some("left") => Float::Left,
                Some("right") => Float::Right,
                Some("inline-start" | "inline-end") => {
                    return Err(Some(DeclError::UnsupportedValue {
                        reason: "logical float sides aren't supported; use float: left | right",
                    }));
                }
                _ => return Err(None),
            };
            push(out, Decl::Float(v));
        }
        "clear" => {
            let v = match i.ident().map(lowercase).as_deref() {
                Some("none") => Clear::None,
                Some("left") => Clear::Left,
                Some("right") => Clear::Right,
                Some("both") => Clear::Both,
                Some("inline-start" | "inline-end") => {
                    return Err(Some(DeclError::UnsupportedValue {
                        reason: "logical clear sides aren't supported; use clear: left | right | both",
                    }));
                }
                _ => return Err(None),
            };
            push(out, Decl::Clear(v));
        }
        "contain" => {
            let mut v = Contain::default();
            let mut seen = (false, false, false, false);
            loop {
                let Some(word) = i.ident().map(lowercase) else {
                    return Err(None);
                };
                match word.as_str() {
                    "none" | "content" | "strict" if !(seen.0 || seen.1 || seen.2 || seen.3) && i.at_end() => {
                        let on = word != "none";
                        let size = word == "strict";
                        v = Contain {
                            layout: on,
                            paint: on,
                            style: on,
                            inline_size: size,
                            block_size: size,
                        };
                        break;
                    }
                    "layout" if !seen.0 => (v.layout, seen.0) = (true, true),
                    "paint" if !seen.1 => seen.1 = true,
                    "style" if !seen.2 => (v.style, seen.2) = (true, true),
                    "size" if !seen.3 => (v.inline_size, v.block_size, seen.3) = (true, true, true),
                    "inline-size" if !seen.3 => (v.inline_size, seen.3) = (true, true),
                    _ => return Err(None),
                }
                if word == "paint" {
                    v.paint = true;
                }
                if i.at_end() {
                    break;
                }
            }
            push(out, Decl::Contain(v));
        }
        "container-type" => push(out, Decl::ContainerType(crate::style::container::kind(i)?)),
        "container-name" => push(out, Decl::ContainerName(crate::style::container::names(i)?)),
        "container" => {
            let v = crate::style::container::shorthand(i)?;
            push(out, Decl::ContainerName(v.names));
            push(out, Decl::ContainerType(v.kind));
        }
        "overflow" | "overflow-x" | "overflow-y" => {
            let x = overflow(i)?;
            let y = if name == "overflow" && !i.at_end() {
                overflow(i)?
            } else {
                x
            };
            match name {
                "overflow-x" => push(out, Decl::OverflowX(x)),
                "overflow-y" => push(out, Decl::OverflowY(x)),
                _ => {
                    push(out, Decl::OverflowX(x));
                    push(out, Decl::OverflowY(y));
                }
            }
        }
        "margin" => four(i, Input::length_auto)?
            .into_iter()
            .enumerate()
            .for_each(|(s, v)| out.push(Decl::Margin(s, v))),
        "margin-top" | "margin-right" | "margin-bottom" | "margin-left" => {
            push(out, Decl::Margin(side(&name[7..]), i.length_auto().ok_or(None)?))
        }
        "padding" => four(i, non_negative)?
            .into_iter()
            .enumerate()
            .for_each(|(s, v)| out.push(Decl::Padding(s, v))),
        "padding-top" | "padding-right" | "padding-bottom" | "padding-left" => {
            push(out, Decl::Padding(side(&name[8..]), non_negative(i).ok_or(None)?))
        }
        "content-visibility"
        | "contain-intrinsic-size"
        | "contain-intrinsic-width"
        | "contain-intrinsic-height"
        | "overflow-anchor" => skipping::parse(name, i, out)?,
        "scroll-snap-type"
        | "scroll-snap-align"
        | "scroll-snap-stop"
        | "scroll-behavior"
        | "scroll-marker-group"
        | "scroll-target-group"
        | "scroll-initial-target" => snap::parse(name, i, out)?,
        "scroll-padding"
        | "scroll-padding-top"
        | "scroll-padding-right"
        | "scroll-padding-bottom"
        | "scroll-padding-left"
        | "scroll-margin"
        | "scroll-margin-top"
        | "scroll-margin-right"
        | "scroll-margin-bottom"
        | "scroll-margin-left" => snap::parse(name, i, out)?,
        "gap" => {
            let row = multicol::gap(i).ok_or(None)?;
            let col = if i.at_end() { row } else { multicol::gap(i).ok_or(None)? };
            push(out, Decl::RowGap(row.unwrap_or(Length::Px(0.0))));
            push(out, Decl::ColumnGap(col));
        }
        // `normal` is no gap between rows: only columns of text have one (`1em`).
        "row-gap" => push(
            out,
            Decl::RowGap(multicol::gap(i).ok_or(None)?.unwrap_or(Length::Px(0.0))),
        ),
        "column-gap" => push(out, Decl::ColumnGap(multicol::gap(i).ok_or(None)?)),
        "columns" | "column-count" | "column-width" | "column-fill" | "column-span" | "column-rule"
        | "column-rule-width" | "column-rule-style" | "column-rule-color" | "break-before" | "break-after"
        | "break-inside" | "page-break-before" | "page-break-after" | "page-break-inside" | "orphans" | "widows" => {
            multicol::parse(name, i, out)?
        }
        "flex" => {
            let (g, s, b) = if i.eat_ident("none") {
                (0.0, 0.0, Size::Auto)
            } else if i.eat_ident("auto") {
                (1.0, 1.0, Size::Auto)
            } else if i.eat_ident("initial") {
                (0.0, 1.0, Size::Auto)
            } else if let Some(g) = i.number() {
                let s = i.number().unwrap_or(1.0);
                let b = if i.at_end() {
                    Size::Length(Length::Percent(0.0))
                } else {
                    flex_basis(i).ok_or(None)?
                };
                (g, s, b)
            } else {
                (1.0, 1.0, flex_basis(i).ok_or(None)?)
            };
            push(out, Decl::FlexGrow(g));
            push(out, Decl::FlexShrink(s));
            push(out, Decl::FlexBasis(b));
        }
        "flex-direction" => push(out, Decl::FlexDirection(flex_direction(i)?)),
        "flex-wrap" => push(out, Decl::FlexWrap(flex_wrap(i)?)),
        "flex-flow" => {
            while !i.at_end() {
                if let Some(Tok::Ident(s)) = i.peek() {
                    if matches!(lowercase(s).as_str(), "nowrap" | "wrap" | "wrap-reverse" | "balance") {
                        push(out, Decl::FlexWrap(flex_wrap(i)?));
                    } else {
                        push(out, Decl::FlexDirection(flex_direction(i)?));
                    }
                } else {
                    return Err(None);
                }
            }
        }
        "flex-line-count" => {
            let n = i.number().filter(|v| *v >= 1.0 && v.fract() == 0.0).ok_or(None)?;
            push(out, Decl::FlexLineCount(n.min(f32::from(u16::MAX)) as u16));
        }
        "flex-grow" => push(out, Decl::FlexGrow(i.number().filter(|v| *v >= 0.0).ok_or(None)?)),
        "flex-shrink" => push(out, Decl::FlexShrink(i.number().filter(|v| *v >= 0.0).ok_or(None)?)),
        "flex-basis" => push(out, Decl::FlexBasis(flex_basis(i).ok_or(None)?)),
        "justify-content" => push(out, Decl::JustifyContent(content_align(i)?)),
        "align-content" => push(out, Decl::AlignContent(content_align(i)?)),
        "align-items" => push(out, Decl::AlignItems(item_align(i)?)),
        "align-self" => push(
            out,
            Decl::AlignSelf(if i.eat_ident("auto") { None } else { self_align(i)? }),
        ),
        "justify-items" => push(out, Decl::JustifyItems(item_align(i)?)),
        "justify-self" => push(
            out,
            Decl::JustifySelf(if i.eat_ident("auto") { None } else { self_align(i)? }),
        ),
        "place-content" => {
            let a = content_align(i)?;
            let j = if i.at_end() { a } else { content_align(i)? };
            push(out, Decl::AlignContent(a));
            push(out, Decl::JustifyContent(j));
        }
        "place-items" => {
            let a = item_align(i)?;
            let j = if i.at_end() { a } else { item_align(i)? };
            push(out, Decl::AlignItems(a));
            push(out, Decl::JustifyItems(j));
        }
        "place-self" => {
            let a = if i.eat_ident("auto") { None } else { self_align(i)? };
            let j = if i.at_end() {
                a
            } else if i.eat_ident("auto") {
                None
            } else {
                self_align(i)?
            };
            push(out, Decl::AlignSelf(a));
            push(out, Decl::JustifySelf(j));
        }
        "grid-template-columns" => push(out, Decl::GridTemplateColumns(track_list(i).ok_or(None)?.into())),
        "grid-template-rows" => push(out, Decl::GridTemplateRows(track_list(i).ok_or(None)?.into())),
        "grid-auto-columns" => push(out, Decl::GridAutoColumns(track_sizes(i).ok_or(None)?.into())),
        "grid-auto-rows" => push(out, Decl::GridAutoRows(track_sizes(i).ok_or(None)?.into())),
        "grid-template-areas" => push(out, Decl::GridTemplateAreas(grid_areas(i).ok_or(None)?)),
        "grid-template" => {
            let t = grid_template(i).ok_or(None)?;
            push(out, Decl::GridTemplateRows(t.rows.into()));
            push(out, Decl::GridTemplateColumns(t.columns.into()));
            push(out, Decl::GridTemplateAreas(t.areas));
        }
        "grid-area" => {
            let mut lines = vec![grid_line(i).ok_or(None)?];
            while lines.len() < 4 && i.eat(Tok::Delim('/')) {
                lines.push(grid_line(i).ok_or(None)?);
            }
            // A side left out copies a name given for the side opposite (rows from rows, columns from columns,
            // the column start from the row start), and is auto otherwise.
            let copy = |l: &GridLine| l.ident().cloned().unwrap_or(GridLine::Auto);
            let row_start = lines[0].clone();
            let column_start = lines.get(1).cloned().unwrap_or_else(|| copy(&row_start));
            let row_end = lines.get(2).cloned().unwrap_or_else(|| copy(&row_start));
            let column_end = lines.get(3).cloned().unwrap_or_else(|| copy(&column_start));
            push(out, Decl::GridRowStart(row_start));
            push(out, Decl::GridColumnStart(column_start));
            push(out, Decl::GridRowEnd(row_end));
            push(out, Decl::GridColumnEnd(column_end));
        }
        "grid-column" | "grid-row" => {
            let start = grid_line(i).ok_or(None)?;
            let end = if i.eat(Tok::Delim('/')) {
                grid_line(i).ok_or(None)?
            } else {
                start.ident().cloned().unwrap_or(GridLine::Auto)
            };
            if name == "grid-column" {
                push(out, Decl::GridColumnStart(start));
                push(out, Decl::GridColumnEnd(end));
            } else {
                push(out, Decl::GridRowStart(start));
                push(out, Decl::GridRowEnd(end));
            }
        }
        "grid-column-start" => push(out, Decl::GridColumnStart(grid_line(i).ok_or(None)?)),
        "grid-column-end" => push(out, Decl::GridColumnEnd(grid_line(i).ok_or(None)?)),
        "grid-row-start" => push(out, Decl::GridRowStart(grid_line(i).ok_or(None)?)),
        "grid-row-end" => push(out, Decl::GridRowEnd(grid_line(i).ok_or(None)?)),
        "grid-auto-flow" => {
            let col = match i.ident().map(lowercase).as_deref() {
                Some("row") => false,
                Some("column") => true,
                Some("dense") => false,
                _ => return Err(None),
            };
            let dense = i.eat_ident("dense");
            push(
                out,
                Decl::GridAutoFlow(match (col, dense) {
                    (false, false) => GridAutoFlow::Row,
                    (true, false) => GridAutoFlow::Column,
                    (false, true) => GridAutoFlow::RowDense,
                    (true, true) => GridAutoFlow::ColumnDense,
                }),
            );
        }
        "background-color" => push(out, Decl::BackgroundColor(i.color().ok_or(None)?)),
        "background" | "background-image" => backgrounds::shorthand(name, i, out)?,
        "background-clip"
        | "background-origin"
        | "background-attachment"
        | "background-blend-mode"
        | "background-position-x"
        | "background-position-y" => backgrounds::parse(name, i, out)?,
        "background-position" | "background-size" | "background-repeat" => {
            if i.ends_in_comma() {
                return Err(None);
            }
            let (mut positions, mut sizes, mut repeats) = (Vec::new(), Vec::new(), Vec::new());
            while !i.at_end() {
                let mut part = i.until_comma();
                match name {
                    "background-position" => {
                        positions.push(background_position(&mut part).ok_or(None)?);
                    }
                    "background-size" => sizes.push(bg_size(&mut part).ok_or(None)?),
                    _ => repeats.push(bg_repeat(&mut part).ok_or(None)?),
                }
                if !part.at_end() {
                    return Err(None);
                }
            }
            push(
                out,
                match name {
                    "background-position" => Decl::BackgroundPosition(layer_list(positions, BG_ORIGIN)),
                    "background-size" => Decl::BackgroundSize(layer_list(sizes, BgSize::AUTO)),
                    _ => Decl::BackgroundRepeat(layer_list(repeats, [BgRepeat::Repeat; 2])),
                },
            );
        }
        "border" | "border-top" | "border-right" | "border-bottom" | "border-left" => {
            let mut width = None;
            let mut style = None;
            let mut color = None;
            while !i.at_end() {
                if width.is_none()
                    && let Some(l) = line_width(i)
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
            let sides: &[usize] = if name == "border" {
                &[0, 1, 2, 3]
            } else {
                &[side(&name[7..])]
            };
            for &s in sides {
                push(out, Decl::BorderWidth(s, width.unwrap_or(Length::Px(3.0))));
                push(out, Decl::BorderStyle(s, style.unwrap_or(BorderStyle::None)));
                push(out, Decl::BorderColor(s, color.unwrap_or(ColorValue::CurrentColor)));
            }
        }
        "outline" => {
            let (mut width, mut style, mut color) = (None, None, None);
            while !i.at_end() {
                if width.is_none()
                    && let Some(l) = line_width(i)
                {
                    width = Some(l);
                } else if style.is_none()
                    && let Some(s) = outline_style_opt(i)?
                {
                    style = Some(s);
                } else if color.is_none()
                    && let Some(c) = outline_color_opt(i)?
                {
                    color = Some(c);
                } else {
                    return Err(None);
                }
            }
            push(out, Decl::OutlineWidth(width.unwrap_or(Length::Px(3.0))));
            push(out, Decl::OutlineStyle(style.unwrap_or(BorderStyle::None)));
            push(out, Decl::OutlineColor(color.unwrap_or(ColorValue::CurrentColor)));
        }
        "outline-width" => push(out, Decl::OutlineWidth(line_width(i).ok_or(None)?)),
        "outline-style" => push(out, Decl::OutlineStyle(outline_style_opt(i)?.ok_or(None)?)),
        "outline-color" => push(out, Decl::OutlineColor(outline_color_opt(i)?.ok_or(None)?)),
        "outline-offset" => push(out, Decl::OutlineOffset(i.length_no_percent().ok_or(None)?)),
        "border-width" => four(i, line_width)?
            .into_iter()
            .enumerate()
            .for_each(|(s, v)| out.push(Decl::BorderWidth(s, v))),
        "border-style" => {
            // Keeping why a keyword was refused, as the longhands do.
            let mut refused = None;
            let styles = four(i, |i| border_style_opt(i).map_err(|e| refused = e).ok().flatten());
            let styles = styles.map_err(|e| refused.or(e))?;
            for (s, v) in styles.into_iter().enumerate() {
                out.push(Decl::BorderStyle(s, v));
            }
        }
        "border-color" => four(i, Input::color)?
            .into_iter()
            .enumerate()
            .for_each(|(s, v)| out.push(Decl::BorderColor(s, v))),
        "border-radius" => {
            // border-radius goes clockwise from top-left, like the sides from top.
            let v = corner_pairs(i).ok_or(None)?;
            v.into_iter()
                .enumerate()
                .for_each(|(c, l)| out.push(Decl::BorderRadius(c, l)));
        }
        "corner-shape" => {
            let shapes = four(i, CornerShape::parse)?;
            for (c, s) in shapes.into_iter().enumerate() {
                out.push(Decl::CornerShape(c, s));
            }
        }
        "corner-top-shape" | "corner-right-shape" | "corner-bottom-shape" | "corner-left-shape" => {
            let [a, b] = match name {
                "corner-top-shape" => [0, 1],
                "corner-right-shape" => [1, 2],
                "corner-bottom-shape" => [3, 2],
                _ => [0, 3],
            };
            let first = CornerShape::parse(i).ok_or(None)?;
            let second = if i.at_end() {
                first
            } else {
                CornerShape::parse(i).ok_or(None)?
            };
            out.extend([Decl::CornerShape(a, first), Decl::CornerShape(b, second)]);
        }
        _ if SHAPED_CORNERS.contains(&name) => {
            let c = SHAPED_CORNERS.iter().position(|n| *n == name).unwrap_or(0);
            push(out, Decl::CornerShape(c, CornerShape::parse(i).ok_or(None)?));
        }
        "border-collapse" | "border-spacing" | "caption-side" | "empty-cells" | "table-layout" => {
            tables::parse(name, i, out)?
        }
        _ if name.starts_with("border-") && name.ends_with("-radius") => {
            let corner = match &name[7..name.len() - 7] {
                "top-left" => 0,
                "top-right" => 1,
                "bottom-right" => 2,
                "bottom-left" => 3,
                _ => return Err(None),
            };
            let across = non_negative(i).ok_or(None)?;
            let down = if i.at_end() {
                across
            } else {
                non_negative(i).ok_or(None)?
            };
            push(out, Decl::BorderRadius(corner, [across, down]));
        }
        _ if name.starts_with("border-") => {
            let rest = &name[7..];
            let (s, what) = rest.split_once('-').ok_or(None)?;
            let s = side(s);
            match what {
                "width" => push(out, Decl::BorderWidth(s, line_width(i).ok_or(None)?)),
                "style" => push(out, Decl::BorderStyle(s, border_style_opt(i)?.ok_or(None)?)),
                "color" => push(out, Decl::BorderColor(s, i.color().ok_or(None)?)),
                _ => return Err(None),
            }
        }
        "box-shadow" => push(out, Decl::BoxShadow(shadows(i).ok_or(None)?)),
        "filter" => push(out, Decl::Filter(filters(i).ok_or(None)?)),
        "backdrop-filter" => push(out, Decl::BackdropFilter(filters(i).ok_or(None)?)),
        "text-shadow" => push(out, Decl::TextShadow(text_shadows(i).ok_or(None)?)),
        "opacity" => {
            let v = match i.peek() {
                _ if i.at_math() => match crate::style::calc::number_or_percentage(i).ok_or(None)? {
                    (true, p) => p / 100.0,
                    (false, v) => v,
                },
                Some(Tok::Number(v)) => {
                    i.next();
                    v
                }
                Some(Tok::Percentage(p)) => {
                    i.next();
                    p / 100.0
                }
                _ => return Err(None),
            };
            push(out, Decl::Opacity(v.clamp(0.0, 1.0)));
        }
        "anchor-name" => {
            let names = if i.eat_ident("none") {
                Arc::from([])
            } else {
                let mut names = vec![crate::style::anchor::AnchorName::parse(i).ok_or(None)?];
                while i.eat(Tok::Comma) {
                    names.push(crate::style::anchor::AnchorName::parse(i).ok_or(None)?);
                }
                Arc::from(names)
            };
            push(out, Decl::AnchorName(names));
        }
        "position-anchor" => {
            let v = if i.eat_ident("none") || i.eat_ident("auto") || i.eat_ident("normal") {
                None
            } else {
                Some(crate::style::anchor::AnchorName::parse(i).ok_or(None)?)
            };
            push(out, Decl::PositionAnchor(v));
        }
        "anchor-scope" => push(
            out,
            Decl::AnchorScope(crate::style::anchor::AnchorScope::parse(i).ok_or(None)?),
        ),
        "position-area" => push(
            out,
            Decl::PositionArea(crate::style::anchor::PositionArea::parse(i).ok_or(None)?),
        ),
        "position-try-fallbacks" => push(
            out,
            Decl::PositionTryFallbacks(crate::style::anchor::parse_fallbacks(i).ok_or(None)?),
        ),
        "position-try-order" => push(
            out,
            Decl::PositionTryOrder(crate::style::anchor::TryOrder::parse(i).ok_or(None)?),
        ),
        "position-visibility" => push(
            out,
            Decl::PositionVisibility(crate::style::anchor::PositionVisibility::parse(i).ok_or(None)?),
        ),
        "position-try" => {
            let order = crate::style::anchor::TryOrder::parse(i).unwrap_or_default();
            push(out, Decl::PositionTryOrder(order));
            push(
                out,
                Decl::PositionTryFallbacks(crate::style::anchor::parse_fallbacks(i).ok_or(None)?),
            );
        }
        "isolation" => push(
            out,
            Decl::Isolation(kw!("auto" => Isolation::Auto, "isolate" => Isolation::Isolate)),
        ),
        "view-transition-name" => push(out, Decl::ViewTransitionName(crate::style::view_transition::name(i)?)),
        "view-transition-class" => push(
            out,
            Decl::ViewTransitionClass(crate::style::view_transition::classes(i)?),
        ),
        "mix-blend-mode" => {
            let mode = i.ident().map(lowercase);
            match mode.as_deref() {
                Some(m) => match BlendMode::from_name(m) {
                    Some(v) => push(out, Decl::MixBlendMode(v)),
                    None => return Err(None),
                },
                None => return Err(None),
            }
        }
        "effect" => {
            let v = if i.eat_ident("none") {
                None
            } else {
                Some(comma_list(i, |i| match i.next()? {
                    Tok::Ident(s) if !is_wide_keyword(s) && !crate::style::token::name_eq(s, "none") => {
                        Some(Arc::from(crate::style::token::name_value(s)))
                    }
                    _ => None,
                })?)
            };
            push(out, Decl::Effect(v));
        }
        "appearance" => push(out, Decl::Appearance(appearance::parse(i)?)),
        "color" => push(out, Decl::Color(i.color().ok_or(None)?)),
        "-webkit-text-stroke-color" => push(out, Decl::TextStrokeColor(i.color().ok_or(None)?)),
        "-webkit-text-stroke-width" => push(out, Decl::TextStrokeWidth(text_stroke_width(i).ok_or(None)?)),
        "-webkit-text-stroke" => {
            let (mut width, mut color) = (None, None);
            while !i.at_end() {
                if width.is_none()
                    && let Some(w) = text_stroke_width(i)
                {
                    width = Some(w);
                } else if color.is_none()
                    && let Some(c) = i.color()
                {
                    color = Some(c);
                } else {
                    return Err(None);
                }
            }
            if width.is_none() && color.is_none() {
                return Err(None);
            }
            push(out, Decl::TextStrokeWidth(width.unwrap_or(Length::ZERO)));
            push(out, Decl::TextStrokeColor(color.unwrap_or(ColorValue::CurrentColor)));
        }
        "-webkit-text-fill-color" => push(out, Decl::TextFillColor(i.color().ok_or(None)?)),
        "transition-property" => {
            let v = if i.eat_ident("none") {
                Arc::from([])
            } else {
                comma_list(i, |i| match i.ident()? {
                    s if crate::style::token::name_eq(s, "none") => None,
                    s => transition_property(s),
                })?
            };
            push(out, Decl::TransitionProperty(v));
        }
        "transition-duration" => push(out, Decl::TransitionDuration(comma_list(i, duration)?)),
        "transition-delay" => push(out, Decl::TransitionDelay(comma_list(i, time)?)),
        "transition-timing-function" => push(out, Decl::TransitionTimingFunction(comma_list_err(i, easing)?)),
        "transition-behavior" => push(
            out,
            Decl::TransitionBehavior(comma_list(i, |i| TransitionBehavior::named(&lowercase(i.ident()?)))?),
        ),
        "transition" => {
            let t = transition_shorthand(i)?;
            out.extend([
                Decl::TransitionProperty(t.property),
                Decl::TransitionDuration(t.duration),
                Decl::TransitionDelay(t.delay),
                Decl::TransitionTimingFunction(t.easing),
                Decl::TransitionBehavior(t.behavior),
            ]);
        }
        "animation-name" => push(out, Decl::AnimationName(comma_list(i, animation_name)?)),
        "animation-duration" => push(
            out,
            Decl::AnimationDuration(comma_list(i, |i| {
                if i.eat_ident("auto") { Some(0.0) } else { duration(i) }
            })?),
        ),
        "animation-timing-function" => push(out, Decl::AnimationTimingFunction(comma_list_err(i, easing)?)),
        "animation-delay" => push(out, Decl::AnimationDelay(comma_list(i, time)?)),
        "animation-iteration-count" => push(out, Decl::AnimationIterationCount(comma_list(i, iteration_count)?)),
        "animation-direction" => push(
            out,
            Decl::AnimationDirection(comma_list(i, |i| Direction::named(&lowercase(i.ident()?)))?),
        ),
        "animation-fill-mode" => push(
            out,
            Decl::AnimationFillMode(comma_list(i, |i| Fill::named(&lowercase(i.ident()?)))?),
        ),
        "animation-play-state" => push(out, Decl::AnimationPlayState(comma_list(i, play_state)?)),
        "transform" => push(out, Decl::Transform(transform_list(i).ok_or(None)?)),
        "offset" | "offset-path" | "offset-distance" | "offset-rotate" | "offset-anchor" | "offset-position"
        | "transform-box" => motion::parse(name, i, out)?,
        "translate" => push(out, Decl::Translate(individual::translate(i).ok_or(None)?)),
        "rotate" => push(out, Decl::Rotate(individual::rotate(i).ok_or(None)?)),
        "scale" => push(out, Decl::Scale(individual::scale(i).ok_or(None)?)),
        "transform-origin" | "perspective-origin" => {
            let axis = |i: &mut Input<'_, '_>| -> Option<(Length, Option<bool>)> {
                // The keyword's axis: `Some(true)` for x only, `Some(false)` for y only.
                let kw = |v: f32, x: Option<bool>| Some((Length::Percent(v), x));
                if let Some(l) = i.length() {
                    return Some((l, None));
                }
                match lowercase(i.ident()?).as_str() {
                    "left" => kw(0.0, Some(true)),
                    "right" => kw(100.0, Some(true)),
                    "top" => kw(0.0, Some(false)),
                    "bottom" => kw(100.0, Some(false)),
                    "center" => kw(50.0, None),
                    _ => None,
                }
            };
            let (a, ax) = axis(i).ok_or(None)?;
            let (b, bx) = if i.at_end() {
                (Length::Percent(50.0), None)
            } else {
                axis(i).ok_or(None)?
            };
            // `top left` names y first.
            let (x, y) = if ax == Some(false) || bx == Some(true) {
                (b, a)
            } else {
                (a, b)
            };
            push(
                out,
                match name {
                    "transform-origin" => Decl::TransformOrigin(x, y),
                    _ => Decl::PerspectiveOrigin(x, y),
                },
            );
        }
        "perspective" => {
            let v = if i.eat_ident("none") {
                None
            } else {
                match i.length().ok_or(None)? {
                    Length::Percent(_) => return Err(None),
                    Length::Px(v) if v < 0.0 => return Err(None),
                    l => Some(l),
                }
            };
            push(out, Decl::Perspective(v));
        }
        "backface-visibility" => push(
            out,
            Decl::BackfaceVisibility(kw!(
                "visible" => BackfaceVisibility::Visible,
                "hidden" => BackfaceVisibility::Hidden
            )),
        ),
        "transform-style" => push(
            out,
            Decl::TransformStyle(kw!(
                "flat" => TransformStyle::Flat,
                "preserve-3d" => TransformStyle::Preserve3d
            )),
        ),
        "fill" | "stroke" => {
            let paint = if i.eat_ident("none") {
                SvgFill::None
            } else if let Some(url) = take_url(i) {
                let url = url?;
                let id = url.strip_prefix('#').ok_or(None)?;
                let fallback = if i.at_end() || i.eat_ident("none") {
                    None
                } else {
                    Some(i.color().ok_or(None)?)
                };
                SvgFill::Url {
                    id: id.into(),
                    fallback,
                }
            } else {
                SvgFill::Color(i.color().ok_or(None)?)
            };
            push(
                out,
                if name == "fill" {
                    Decl::Fill(paint)
                } else {
                    Decl::Stroke(paint)
                },
            );
        }
        "stop-color" => push(out, Decl::StopColor(i.color().ok_or(None)?)),
        "fill-opacity" | "stroke-opacity" | "stop-opacity" => {
            let v = match i.next() {
                Some(Tok::Number(v)) => v,
                Some(Tok::Percentage(p)) => p / 100.0,
                _ => return Err(None),
            }
            .clamp(0.0, 1.0);
            push(
                out,
                match name {
                    "fill-opacity" => Decl::FillOpacity(v),
                    "stroke-opacity" => Decl::StrokeOpacity(v),
                    _ => Decl::StopOpacity(v),
                },
            );
        }
        "fill-rule" => push(
            out,
            Decl::FillRule(kw!("nonzero" => FillRule::NonZero, "evenodd" => FillRule::EvenOdd)),
        ),
        "clip-rule" => push(
            out,
            Decl::ClipRule(kw!("nonzero" => FillRule::NonZero, "evenodd" => FillRule::EvenOdd)),
        ),
        "clip-path" => push(out, Decl::ClipPath(clip_path(i).ok_or(None)?)),
        "mask" | "mask-image" | "mask-type" | "mask-position" | "mask-size" | "mask-repeat" | "mask-origin"
        | "mask-clip" | "mask-mode" | "mask-composite" => mask::parse(name, i, out)?,
        // A bare number is user units, as SVG allows.
        "stroke-width" => match i.peek() {
            Some(Tok::Number(v)) if v >= 0.0 => {
                i.next();
                push(out, Decl::StrokeWidth(Length::Px(v)));
            }
            _ => push(out, Decl::StrokeWidth(non_negative(i).ok_or(None)?)),
        },
        "stroke-dasharray" => {
            if i.eat_ident("none") {
                push(out, Decl::StrokeDasharray(Arc::from([])));
            } else {
                // Commas or spaces between, as SVG allows.
                let mut v = Vec::new();
                while !i.at_end() {
                    let l = user_length(i)
                        .filter(|l| !matches!(l, Length::Px(p) if *p < 0.0))
                        .ok_or(None)?;
                    v.push(l);
                    i.eat(Tok::Comma);
                }
                if v.is_empty() {
                    return Err(None);
                }
                push(out, Decl::StrokeDasharray(v.into()));
            }
        }
        "stroke-dashoffset" => push(out, Decl::StrokeDashoffset(user_length(i).ok_or(None)?)),
        "vector-effect" => {
            let on = if i.eat_ident("none") {
                false
            } else if i.eat_ident("non-scaling-stroke") {
                true
            } else {
                return Err(None);
            };
            push(out, Decl::VectorEffect(on));
        }
        "marker" => {
            let v = marker_ref(i)?;
            (0..3).for_each(|k| out.push(Decl::SvgMarker(k, v.clone())));
        }
        "marker-start" | "marker-mid" | "marker-end" => {
            let k = MARKERS.iter().position(|m| *m == name).unwrap_or(0);
            push(out, Decl::SvgMarker(k, marker_ref(i)?));
        }
        "paint-order" => {
            if i.eat_ident("normal") {
                push(out, Decl::PaintOrder(PaintOrder::NORMAL));
            } else {
                let mut named = Vec::new();
                while let Some(word) = i.ident() {
                    let layer = match lowercase(word).as_ref() {
                        "fill" => PaintLayer::Fill,
                        "stroke" => PaintLayer::Stroke,
                        "markers" => PaintLayer::Markers,
                        _ => return Err(None),
                    };
                    if named.contains(&layer) {
                        return Err(None);
                    }
                    named.push(layer);
                }
                if named.is_empty() {
                    return Err(None);
                }
                push(out, Decl::PaintOrder(PaintOrder::of(&named)));
            }
        }
        "cx" | "cy" | "r" | "rx" | "ry" | "x" | "y" => {
            let g = Geometry::from_name(name).ok_or(None)?;
            let v = if g.has_auto() && i.eat_ident("auto") {
                None
            } else if g == Geometry::R || g.has_auto() {
                Some(non_negative(i).ok_or(None)?)
            } else {
                Some(i.length().ok_or(None)?)
            };
            push(out, Decl::Geometry(g, v));
        }
        "text-anchor" => push(
            out,
            Decl::TextAnchor(
                kw!("start" => TextAnchor::Start, "middle" => TextAnchor::Middle, "end" => TextAnchor::End),
            ),
        ),
        "dominant-baseline" => push(
            out,
            Decl::DominantBaseline(kw!(
                "auto" => DominantBaseline::Alphabetic,
                "alphabetic" => DominantBaseline::Alphabetic,
                "middle" => DominantBaseline::Middle,
                "central" => DominantBaseline::Central,
                "hanging" => DominantBaseline::Hanging,
                "text-top" => DominantBaseline::TextTop,
                "text-before-edge" => DominantBaseline::TextTop,
                "text-bottom" => DominantBaseline::TextBottom,
                "text-after-edge" => DominantBaseline::TextBottom,
                "ideographic" => DominantBaseline::TextBottom
            )),
        ),
        "stroke-linecap" => push(
            out,
            Decl::StrokeLinecap(kw!("butt" => LineCap::Butt, "round" => LineCap::Round, "square" => LineCap::Square)),
        ),
        "stroke-linejoin" => push(
            out,
            Decl::StrokeLinejoin(
                kw!("miter" => LineJoin::Miter, "round" => LineJoin::Round, "bevel" => LineJoin::Bevel),
            ),
        ),
        "stroke-miterlimit" => match i.next() {
            Some(Tok::Number(v)) if v >= 1.0 => push(out, Decl::StrokeMiterlimit(v)),
            _ => return Err(None),
        },
        "font-family" => {
            let mut families: Vec<Arc<str>> = Vec::new();
            while !i.at_end() {
                let mut part = i.until_comma();
                let name = match part.peek() {
                    Some(Tok::Str(s)) => {
                        part.next();
                        unescape(s)
                    }
                    _ => {
                        let mut words = Vec::new();
                        while let Some(w) = part.ident() {
                            words.push(crate::style::token::name_value(w));
                        }
                        words.join(" ")
                    }
                };
                if name.is_empty() || !part.at_end() {
                    return Err(None);
                }
                families.push(name.into());
            }
            push(out, Decl::FontFamily(families.into()));
        }
        "font-size" => {
            let v = if let Some(l) = non_negative(i) {
                FontSizeValue::Length(l)
            } else {
                kw!("xx-small" => FontSizeValue::Px(9.0), "x-small" => FontSizeValue::Px(10.0), "small" => FontSizeValue::Px(13.0),
                    "medium" => FontSizeValue::Px(16.0), "large" => FontSizeValue::Px(18.0), "x-large" => FontSizeValue::Px(24.0),
                    "xx-large" => FontSizeValue::Px(32.0), "xxx-large" => FontSizeValue::Px(48.0),
                    "smaller" => FontSizeValue::Smaller, "larger" => FontSizeValue::Larger, "math" => FontSizeValue::Math)
            };
            push(out, Decl::FontSize(v));
        }
        "font-weight" => {
            let v = if let Some(n) = i.number() {
                if !(1.0..=1000.0).contains(&n) {
                    return Err(None);
                }
                FontWeightValue::Absolute(n as u16)
            } else {
                kw!("normal" => FontWeightValue::Absolute(400), "bold" => FontWeightValue::Absolute(700),
                    "bolder" => FontWeightValue::Bolder, "lighter" => FontWeightValue::Lighter)
            };
            push(out, Decl::FontWeight(v));
        }
        "font-style" => push(out, Decl::FontStyle(font_controls::style(i).ok_or(None)?)),
        "font" => {
            // Style, weight, small caps and width in any order, or `normal`s, then the size, line height and
            // family. What isn't given is reset, as CSS has it.
            let (mut style, mut weight, mut caps, mut width) = (None, None, None, None);
            for _ in 0..4 {
                match i.peek() {
                    Some(Tok::Ident(v)) => {
                        match lowercase(v).as_str() {
                            "normal" => {}
                            "italic" | "oblique" if style.is_none() => {
                                style = Some(font_controls::style(i).ok_or(None)?);
                                continue;
                            }
                            "bold" if weight.is_none() => weight = Some(FontWeightValue::Absolute(700)),
                            "bolder" if weight.is_none() => weight = Some(FontWeightValue::Bolder),
                            "lighter" if weight.is_none() => weight = Some(FontWeightValue::Lighter),
                            "small-caps" if caps.is_none() => caps = Some(FontVariantCaps::SMALL),
                            "caption" | "icon" | "menu" | "message-box" | "small-caption" | "status-bar" => {
                                return Err(Some(DeclError::UnsupportedValue {
                                    reason: "system fonts aren't read; give a size and a family",
                                }));
                            }
                            k => match width_keyword(k) {
                                Some(w) if width.is_none() => width = Some(w),
                                _ => break,
                            },
                        }
                        i.next();
                    }
                    Some(Tok::Number(n)) if weight.is_none() && n != 0.0 => {
                        if !(1.0..=1000.0).contains(&n) {
                            return Err(None);
                        }
                        weight = Some(FontWeightValue::Absolute(n as u16));
                        i.next();
                    }
                    _ => break,
                }
            }
            push(out, Decl::FontStyle(style.unwrap_or(FontStyle::Normal)));
            push(out, Decl::FontWeight(weight.unwrap_or(FontWeightValue::Absolute(400))));
            parse_into("font-size", i, out)?;
            if i.eat(Tok::Delim('/')) {
                parse_into("line-height", i, out)?;
            } else {
                push(out, Decl::LineHeight(LineHeightValue::Normal));
            }
            if i.at_end() {
                return Err(None);
            }
            parse_into("font-family", i, out)?;
            font_features::reset(caps.unwrap_or_default(), out);
            font_controls::reset(width.unwrap_or(100.0), out);
        }
        "line-height" => {
            let v = if i.eat_ident("normal") {
                LineHeightValue::Normal
            } else if let Some(n) = i.number() {
                LineHeightValue::Number(n.max(0.0))
            } else {
                LineHeightValue::Length(non_negative(i).ok_or(None)?)
            };
            push(out, Decl::LineHeight(v));
        }
        // The user agent's, for a `th`.
        "text-align" if i.eat_ident("-ruin-heading") => push(out, Decl::TextAlignHeading),
        "text-align" => push(
            out,
            Decl::TextAlign(
                kw!("start" => TextAlign::Start, "end" => TextAlign::End, "left" => TextAlign::Left,
            "right" => TextAlign::Right, "center" => TextAlign::Center,
            "-webkit-left" => TextAlign::LegacyLeft, "-moz-left" => TextAlign::LegacyLeft,
            "-webkit-right" => TextAlign::LegacyRight, "-moz-right" => TextAlign::LegacyRight,
            "-webkit-center" => TextAlign::LegacyCenter, "-moz-center" => TextAlign::LegacyCenter,
            "justify" => TextAlign::Justify),
            ),
        ),
        "direction" => push(
            out,
            Decl::Direction(kw!("ltr" => TextDirection::Ltr, "rtl" => TextDirection::Rtl)),
        ),
        "writing-mode" => push(
            out,
            Decl::WritingMode(kw!("horizontal-tb" => WritingMode::HorizontalTb,
            "vertical-rl" => WritingMode::VerticalRl, "vertical-lr" => WritingMode::VerticalLr,
            "sideways-rl" => WritingMode::SidewaysRl, "sideways-lr" => WritingMode::SidewaysLr)),
        ),
        "text-orientation" => push(
            out,
            Decl::TextOrientation(
                kw!("mixed" => TextOrientation::Mixed, "upright" => TextOrientation::Upright,
            "sideways" => TextOrientation::Sideways, "sideways-right" => TextOrientation::Sideways),
            ),
        ),
        "text-combine-upright" => push(
            out,
            Decl::TextCombine(kw!("none" => TextCombine::None, "all" => TextCombine::All)),
        ),
        "letter-spacing" => {
            let v = if i.eat_ident("normal") {
                Length::ZERO
            } else {
                i.length().ok_or(None)?
            };
            push(out, Decl::LetterSpacing(v));
        }
        "counter-reset" => push(out, Decl::CounterReset(counters::resets(i)?)),
        "counter-increment" => push(out, Decl::CounterIncrement(counters::changes(i, 1)?)),
        "counter-set" => push(out, Decl::CounterSet(counters::changes(i, 0)?)),
        "quotes" => {
            let value = if i.eat_ident("auto") {
                crate::style::quotes::Quotes::Auto
            } else if i.eat_ident("none") {
                crate::style::quotes::Quotes::None
            } else if i.eat_ident("match-parent") {
                return Err(Some(DeclError::UnsupportedValue {
                    reason: "draft quotes: match-parent is not implemented; use explicit quotation pairs",
                }));
            } else {
                let mut pairs = Vec::new();
                while let Some(Tok::Str(a)) = i.peek() {
                    let a: Arc<str> = unescape(a).into();
                    i.pos += 1;
                    let Some(Tok::Str(b)) = i.peek() else { return Err(None) };
                    let b: Arc<str> = unescape(b).into();
                    i.pos += 1;
                    pairs.push((a, b));
                }
                if pairs.is_empty() {
                    return Err(None);
                }
                crate::style::quotes::Quotes::Pairs(pairs.into())
            };
            push(out, Decl::Quotes(value));
        }
        "content" => {
            let content = if i.eat_ident("normal") {
                Content::Normal
            } else if i.eat_ident("none") {
                Content::None
            } else {
                let mut parts = Vec::new();
                while let Some(t) = i.peek() {
                    match t {
                        Tok::Str(s) => {
                            i.pos += 1;
                            parts.push(ContentPart::Text(unescape(s).into()));
                        }
                        // What a screen reader says in place of what came before.
                        Tok::Delim('/') if !parts.is_empty() => {
                            i.pos += 1;
                            let (mut alt, start) = (String::new(), i.pos);
                            while let Some(Tok::Str(s)) = i.peek() {
                                i.pos += 1;
                                alt += &unescape(s);
                            }
                            if i.pos == start || !i.at_end() {
                                return Err(None);
                            }
                            parts.push(ContentPart::Alt(alt.as_str().into()));
                        }
                        Tok::Function(f) if crate::style::token::name_eq(f, "attr") => {
                            i.pos += 1;
                            let mut args = i.args().ok_or(None)?;
                            let name = args.ident().ok_or(None)?;
                            if !args.at_end() {
                                return Err(None);
                            }
                            parts.push(ContentPart::Attr(lowercase(name).as_str().into()));
                        }
                        Tok::Ident(q) => {
                            use crate::style::quotes::Quote;
                            let q = match lowercase(q).as_str() {
                                "open-quote" => Quote::Open,
                                "close-quote" => Quote::Close,
                                "no-open-quote" => Quote::NoOpen,
                                "no-close-quote" => Quote::NoClose,
                                _ => return Err(None),
                            };
                            i.pos += 1;
                            parts.push(ContentPart::Quote(q));
                        }
                        Tok::Function(f)
                            if crate::style::token::name_eq(f, "counter")
                                || crate::style::token::name_eq(f, "counters") =>
                        {
                            i.pos += 1;
                            let mut args = i.args().ok_or(None)?;
                            parts.push(ContentPart::Counter(counters::reference(
                                &mut args,
                                crate::style::token::name_eq(f, "counters"),
                            )?));
                        }
                        _ => return Err(None),
                    }
                }
                if parts.is_empty() {
                    return Err(None);
                }
                Content::Parts(parts.into())
            };
            push(out, Decl::Content(content));
        }
        "vertical-align" => {
            let d = if matches!(i.peek(), Some(Tok::Ident(_))) {
                Decl::VerticalAlign(kw!("baseline" => VerticalAlign::Baseline, "sub" => VerticalAlign::Sub,
                    "super" => VerticalAlign::Super, "text-top" => VerticalAlign::TextTop,
                    "text-bottom" => VerticalAlign::TextBottom, "middle" => VerticalAlign::Middle,
                    "top" => VerticalAlign::Top, "bottom" => VerticalAlign::Bottom))
            } else {
                Decl::VerticalAlignLength(i.length().ok_or(None)?)
            };
            push(out, d);
        }
        "font-feature-settings"
        | "font-kerning"
        | "font-variant"
        | "font-variant-numeric"
        | "font-variant-ligatures"
        | "font-variant-caps"
        | "font-variant-position"
        | "font-variant-east-asian"
        | "font-variant-alternates"
        | "font-variant-emoji" => font_features::parse(name, i, out)?,
        "font-variation-settings"
        | "font-width"
        | "font-stretch"
        | "font-optical-sizing"
        | "font-synthesis"
        | "font-synthesis-weight"
        | "font-synthesis-style"
        | "font-synthesis-small-caps"
        | "font-size-adjust"
        | "font-palette" => font_controls::parse(name, i, out)?,
        "ruby-position" | "ruby-align" | "ruby-merge" => ruby::parse(name, i, out)?,
        "math-style" | "math-shift" | "math-depth" => math::parse(name, i, out)?,
        "text-box" | "text-box-trim" | "text-box-edge" => text_box::parse(name, i, out)?,
        "text-underline-offset"
        | "text-underline-position"
        | "text-decoration-skip-ink"
        | "text-emphasis"
        | "text-emphasis-style"
        | "text-emphasis-color"
        | "text-emphasis-position"
        | "caret-color" => decor::parse(name, i, out)?,
        "text-transform" => {
            if let Some(Tok::Ident(v)) = i.peek()
                && matches!(lowercase(v).as_str(), "full-width" | "full-size-kana")
            {
                return Err(Some(DeclError::UnsupportedValue {
                    reason: "Ruin's text transforms are none, uppercase, lowercase, capitalize and math-auto",
                }));
            }
            push(
                out,
                Decl::TextTransform(
                    kw!("none" => TextTransform::None, "uppercase" => TextTransform::Uppercase,
                "lowercase" => TextTransform::Lowercase, "capitalize" => TextTransform::Capitalize,
                "math-auto" => TextTransform::MathAuto),
                ),
            );
        }
        "text-decoration" => {
            let (mut lines, mut color, mut style, mut thickness) = (None, None, None, None);
            while !i.at_end() {
                if let Some(l) = decoration_lines_opt(i)? {
                    if lines.replace(l).is_some() {
                        return Err(None);
                    }
                } else if let Some(s) = decoration_style_opt(i) {
                    if style.replace(s).is_some() {
                        return Err(None);
                    }
                } else if let Some(c) = i.color() {
                    if color.replace(c).is_some() {
                        return Err(None);
                    }
                } else if let Some(value) = decoration_thickness_opt(i) {
                    if thickness.replace(value).is_some() {
                        return Err(None);
                    }
                } else {
                    return Err(None);
                }
            }
            push(out, Decl::TextDecorationLine(lines.unwrap_or_default()));
            push(
                out,
                Decl::TextDecorationColor(color.unwrap_or(ColorValue::CurrentColor)),
            );
            push(out, Decl::TextDecorationStyle(style.unwrap_or_default()));
            push(out, Decl::TextDecorationThickness(thickness.unwrap_or_default()));
        }
        "text-decoration-line" => push(out, Decl::TextDecorationLine(decoration_lines_opt(i)?.ok_or(None)?)),
        "text-decoration-color" => push(out, Decl::TextDecorationColor(i.color().ok_or(None)?)),
        "text-decoration-style" => push(out, Decl::TextDecorationStyle(decoration_style_opt(i).ok_or(None)?)),
        "text-decoration-thickness" => push(
            out,
            Decl::TextDecorationThickness(decoration_thickness_opt(i).ok_or(None)?),
        ),
        "text-fit" => {
            let mode = kw!("none" => FitMode::None, "grow" => FitMode::Grow, "shrink" => FitMode::Shrink);
            let lines = match i.peek() {
                Some(Tok::Ident(_)) => kw!(
                    "consistent" => FitLines::Consistent,
                    "per-line" => FitLines::PerLine,
                    "per-line-all" => FitLines::PerLineAll,
                    "box" => FitLines::Box
                ),
                _ => FitLines::Consistent,
            };
            let limit = match i.peek() {
                Some(Tok::Percentage(p)) => {
                    i.pos += 1;
                    let fits = match mode {
                        FitMode::Grow => p >= 100.0,
                        FitMode::Shrink => (0.0..=100.0).contains(&p),
                        FitMode::None => true,
                    };
                    if !fits {
                        return Err(Some(DeclError::UnsupportedValue {
                            reason: "a grow limit is 100% or more and a shrink limit 0% to 100%; past that it's no \
                                     limit, so leave it out",
                        }));
                    }
                    Some(p / 100.0)
                }
                _ => None,
            };
            push(out, Decl::TextFit(TextFit { mode, lines, limit }));
        }
        "line-clamp" | "-webkit-line-clamp" => {
            let clamp = if i.eat_ident("none") {
                None
            } else {
                let n = i.number().filter(|v| v.fract() == 0.0 && *v >= 1.0).ok_or(None)?;
                Some(n.min(f32::from(u16::MAX)) as u16)
            };
            push(out, Decl::LineClamp(clamp));
        }
        "text-overflow" => {
            if matches!(i.peek(), Some(Tok::Str(_))) {
                return Err(Some(DeclError::UnsupportedValue {
                    reason: "Ruin ends an overflowing line with `…` or nothing; use `ellipsis`",
                }));
            }
            push(
                out,
                Decl::TextOverflow(kw!("clip" => TextOverflow::Clip, "ellipsis" => TextOverflow::Ellipsis)),
            );
        }
        "white-space"
        | "white-space-collapse"
        | "text-wrap"
        | "text-wrap-mode"
        | "text-wrap-style"
        | "word-spacing"
        | "tab-size"
        | "text-indent"
        | "text-align-last"
        | "text-justify"
        | "hyphens"
        | "hyphenate-character"
        | "hyphenate-limit-chars"
        | "line-break" => text_spacing::parse(name, i, out)?,
        "overflow-wrap" | "word-wrap" => push(
            out,
            Decl::OverflowWrap(
                kw!("normal" => OverflowWrap::Normal, "break-word" => OverflowWrap::BreakWord,
            "anywhere" => OverflowWrap::Anywhere),
            ),
        ),
        "word-break" => push(
            out,
            Decl::WordBreak(kw!("normal" => WordBreak::Normal, "keep-all" => WordBreak::Normal,
            "break-all" => WordBreak::BreakAll, "break-word" => WordBreak::BreakWord)),
        ),
        "object-fit" | "object-position" | "image-rendering" | "image-orientation" => image::parse(name, i, out)?,
        "image-tint" => push(
            out,
            Decl::ImageTint(match i.eat_ident("none") {
                true => None,
                false => Some(i.color().ok_or(None)?),
            }),
        ),
        "visibility" => push(
            out,
            Decl::Visibility(
                kw!("visible" => Visibility::Visible, "hidden" => Visibility::Hidden, "collapse" => Visibility::Collapse),
            ),
        ),
        "cursor" => push(out, Decl::Cursor(lowercase(i.ident().ok_or(None)?).to_string().into())),
        "pointer-events" => push(
            out,
            Decl::PointerEvents(kw!("auto" => PointerEvents::Auto, "none" => PointerEvents::None)),
        ),
        "user-select" => push(
            out,
            Decl::UserSelect(kw!("auto" => None, "none" => Some(UserSelect::None), "text" => Some(UserSelect::Text))),
        ),
        "touch-action" => push(out, Decl::TouchAction(touch_action(i)?)),
        "scrollbar-width" => push(
            out,
            Decl::ScrollbarWidth(
                kw!("auto" => ScrollbarWidth::Auto, "thin" => ScrollbarWidth::Thin, "none" => ScrollbarWidth::None),
            ),
        ),
        "overscroll-behavior" | "overscroll-behavior-x" | "overscroll-behavior-y" => {
            let x = overscroll(i)?;
            match name {
                "overscroll-behavior-x" => push(out, Decl::Overscroll(0, x)),
                "overscroll-behavior-y" => push(out, Decl::Overscroll(1, x)),
                _ => {
                    let y = if i.at_end() { x } else { overscroll(i)? };
                    push(out, Decl::Overscroll(0, x));
                    push(out, Decl::Overscroll(1, y));
                }
            }
        }
        "scrollbar-color" => {
            let colors = if i.eat_ident("auto") {
                None
            } else {
                Some((i.color().ok_or(None)?, i.color().ok_or(None)?))
            };
            push(out, Decl::ScrollbarColor(colors))
        }
        _ => return Err(None),
    }
    Ok(())
}
