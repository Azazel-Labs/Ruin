//! Parsing CSS Shapes: basic shapes, which `clip-path` and `offset-path` take too, and the properties that wrap lines
//! around a float's shape.

use super::*;
use crate::style::computed::{BasicShape, GeometryBox, ShapeBox, ShapeOutside, ShapeRadius};
use crate::style::shape::{ArcRadii, Control, ControlFrom, End, Pair, ShapeCommand, ShapePath};
use crate::style::token::name_eq;

/// A shape longhand's value (see [`FloatShape`](crate::style::computed::FloatShape)).
#[derive(Clone, Debug, PartialEq)]
pub enum ShapeDecl {
    Outside(ShapeOutside),
    Margin(Length),
    Threshold(f32),
}

impl ShapeDecl {
    pub(super) fn name(&self) -> &'static str {
        match self {
            Self::Outside(_) => "shape-outside",
            Self::Margin(_) => "shape-margin",
            Self::Threshold(_) => "shape-image-threshold",
        }
    }

    /// On a screen of `density`.
    pub(super) fn apply(&self, s: &mut ComputedStyle, density: f32) {
        s.set_float_shape(|f| match self {
            Self::Outside(ShapeOutside::Image(i)) if matches!(**i, BgImage::Set(_)) => {
                f.outside = ShapeOutside::Image(Arc::new(i.picked(density)));
            }
            Self::Outside(v) => f.outside = v.clone(),
            Self::Margin(v) => f.margin = *v,
            Self::Threshold(v) => f.threshold = *v,
        });
    }
}

/// Parses shape property `name`.
pub(super) fn parse(name: &str, i: &mut Input<'_, '_>) -> Result<ShapeDecl, Option<DeclError>> {
    Ok(match name {
        "shape-outside" => ShapeDecl::Outside(outside(i)?),
        "shape-margin" => ShapeDecl::Margin(i.length_at_least_zero().ok_or(None)?),
        "shape-image-threshold" => ShapeDecl::Threshold(opacity_value(i).ok_or(None)?),
        _ => return Err(None),
    })
}

/// `none`, an image, or a basic shape and the box it's in, either of which may be alone.
fn outside(i: &mut Input<'_, '_>) -> Result<ShapeOutside, Option<DeclError>> {
    match take_image(i)? {
        Some(None) => return Ok(ShapeOutside::None),
        Some(Some(image)) => return Ok(ShapeOutside::Image(Arc::new(image))),
        None => {}
    }
    let (mut shape, mut place) = (None, None);
    while !i.at_end() {
        if place.is_none()
            && let Some(b) = shape_box(i)
        {
            place = Some(b);
        } else if shape.is_none() {
            shape = Some(basic_shape(i).ok_or(None)?);
        } else {
            return Err(None);
        }
    }
    let place_or = place.unwrap_or_default();
    match (shape, place) {
        (Some(shape), _) => Ok(ShapeOutside::Shape(Arc::new(shape), place_or)),
        (None, Some(place)) => Ok(ShapeOutside::Box(place)),
        (None, None) => Err(None),
    }
}

fn shape_box(i: &mut Input<'_, '_>) -> Option<ShapeBox> {
    [
        ("margin-box", ShapeBox::Margin),
        ("border-box", ShapeBox::Border),
        ("half-border-box", ShapeBox::HalfBorder),
        ("padding-box", ShapeBox::Padding),
        ("content-box", ShapeBox::Content),
    ]
    .into_iter()
    .find_map(|(name, b)| i.eat_ident(name).then_some(b))
}

/// The box a `clip-path` is, or its shape is in, if one is next.
pub(super) fn geometry_box(i: &mut Input<'_, '_>) -> Option<GeometryBox> {
    if let Some(b) = shape_box(i) {
        return Some(match b {
            ShapeBox::Margin => GeometryBox::Margin,
            ShapeBox::Border => GeometryBox::Border,
            ShapeBox::HalfBorder => GeometryBox::HalfBorder,
            ShapeBox::Padding => GeometryBox::Padding,
            ShapeBox::Content => GeometryBox::Content,
        });
    }
    [
        ("fill-box", GeometryBox::Fill),
        ("stroke-box", GeometryBox::Stroke),
        ("view-box", GeometryBox::View),
    ]
    .into_iter()
    .find_map(|(name, b)| i.eat_ident(name).then_some(b))
}

/// A `clip` value: `None` for `auto`, or the edges of its `rect()`, with commas between all of them or none.
pub(super) fn clip(i: &mut Input<'_, '_>) -> Option<Option<Arc<[LengthAuto; 4]>>> {
    if i.eat_ident("auto") {
        return Some(None);
    }
    if !matches!(i.next(), Some(Tok::Function(f)) if name_eq(f, "rect")) {
        return None;
    }
    let mut a = i.args()?;
    let mut edges = [LengthAuto::Auto; 4];
    let mut commas = false;
    for (k, e) in edges.iter_mut().enumerate() {
        if k > 0 {
            let comma = a.eat(Tok::Comma);
            if k > 1 && comma != commas {
                return None;
            }
            commas = comma;
        }
        if !a.eat_ident("auto") {
            *e = LengthAuto::Length(a.length_no_percent()?);
        }
    }
    a.at_end().then(|| Some(Arc::new(edges)))
}

/// A `<basic-shape>`.
pub(crate) fn basic_shape(i: &mut Input<'_, '_>) -> Option<BasicShape> {
    let Some(Tok::Function(f)) = i.next() else {
        return None;
    };
    let mut a = i.args()?;
    let shape = match lowercase(f).as_str() {
        "inset" => BasicShape::Inset {
            insets: up_to_four(&mut a, true)?,
            radii: round(&mut a)?,
        },
        // Both compute to the `inset()` they are.
        "xywh" => {
            let (x, y) = (a.length()?, a.length()?);
            let (w, h) = (a.length_at_least_zero()?, a.length_at_least_zero()?);
            let past = crate::style::calc::left_after;
            BasicShape::Inset {
                insets: [y, past(x, w)?, past(y, h)?, x],
                radii: round(&mut a)?,
            }
        }
        "rect" => {
            // Its edges, from the top and the left of the box.
            let mut edges = [None; 4];
            for e in &mut edges {
                *e = match a.length_auto()? {
                    LengthAuto::Auto => None,
                    LengthAuto::Length(l) => Some(l),
                };
            }
            let near = |e: Option<Length>| e.unwrap_or(Length::ZERO);
            let far = |e: Option<Length>| e.map_or(Some(Length::ZERO), crate::style::calc::from_end);
            BasicShape::Inset {
                insets: [near(edges[0]), far(edges[1])?, far(edges[2])?, near(edges[3])],
                radii: round(&mut a)?,
            }
        }
        "circle" => BasicShape::Circle {
            radius: shape_radius(&mut a).unwrap_or(ShapeRadius::ClosestSide),
            at: at_position(&mut a)?,
        },
        "ellipse" => {
            let (rx, ry) = match shape_radius(&mut a) {
                Some(rx) => (rx, shape_radius(&mut a)?),
                None => (ShapeRadius::ClosestSide, ShapeRadius::ClosestSide),
            };
            BasicShape::Ellipse {
                rx,
                ry,
                at: at_position(&mut a)?,
            }
        }
        "polygon" => {
            let (rule, round) = polygon_start(&mut a)?;
            let mut points = Vec::new();
            loop {
                points.push((a.length()?, a.length()?));
                if !a.eat(Tok::Comma) {
                    break;
                }
            }
            BasicShape::Polygon {
                rule,
                round,
                points: points.into(),
            }
        }
        "path" => {
            let rule = shape_rule(&mut a)?;
            let Some(Tok::Str(d)) = a.next() else {
                return None;
            };
            BasicShape::Path {
                rule,
                d: unescape(d).into(),
            }
        }
        "shape" => {
            // No comma follows its rule, as one does `path()`'s.
            let rule = if a.eat_ident("evenodd") {
                FillRule::EvenOdd
            } else {
                a.eat_ident("nonzero");
                FillRule::NonZero
            };
            BasicShape::Shape {
                rule,
                path: Arc::new(shape_path(&mut a)?),
            }
        }
        _ => return None,
    };
    a.at_end().then_some(shape)
}

/// A polygon's fill rule and the radius of its corners, either of which may be left out, and the comma after them.
fn polygon_start(a: &mut Input<'_, '_>) -> Option<(FillRule, Length)> {
    let rule = if a.eat_ident("evenodd") {
        Some(FillRule::EvenOdd)
    } else {
        a.eat_ident("nonzero").then_some(FillRule::NonZero)
    };
    let mut round = None;
    if a.eat_ident("round") {
        round = Some(a.length_at_least_zero().filter(|l| !l.has_percent())?);
    }
    if (rule.is_some() || round.is_some()) && !a.eat(Tok::Comma) {
        return None;
    }
    Some((rule.unwrap_or(FillRule::NonZero), round.unwrap_or(Length::ZERO)))
}

/// The corner radii after `round`: square ones without it.
fn round(a: &mut Input<'_, '_>) -> Option<[[Length; 2]; 4]> {
    if a.eat_ident("round") {
        corner_pairs(a)
    } else {
        Some([[Length::ZERO; 2]; 4])
    }
}

/// `shape()`'s `from` and its commands.
fn shape_path(a: &mut Input<'_, '_>) -> Option<ShapePath> {
    if !a.eat_ident("from") {
        return None;
    }
    let from = position(a)?;
    let mut commands = Vec::new();
    while a.eat(Tok::Comma) {
        commands.push(command(a)?);
    }
    (!commands.is_empty()).then_some(ShapePath { from, commands })
}

fn command(a: &mut Input<'_, '_>) -> Option<ShapeCommand> {
    Some(match lowercase(a.ident()?).as_str() {
        "move" => ShapeCommand::Move(end(a)?),
        "line" => ShapeCommand::Line(end(a)?),
        "hline" => {
            let (by, x) = along(a, ["left", "right", "x-start", "x-end"])?;
            ShapeCommand::HLine { by, x }
        }
        "vline" => {
            let (by, y) = along(a, ["top", "bottom", "y-start", "y-end"])?;
            ShapeCommand::VLine { by, y }
        }
        "curve" => {
            let end = end(a)?;
            if !a.eat_ident("with") {
                return None;
            }
            let first = control(a, end.by)?;
            let second = match a.eat(Tok::Delim('/')) {
                true => Some(control(a, end.by)?),
                false => None,
            };
            ShapeCommand::Curve { end, first, second }
        }
        "smooth" => {
            let end = end(a)?;
            let control = match a.eat_ident("with") {
                true => Some(control(a, end.by)?),
                false => None,
            };
            ShapeCommand::Smooth { end, control }
        }
        "arc" => arc(a)?,
        "close" => ShapeCommand::Close,
        _ => return None,
    })
}

/// Whether a command is `by` an offset, rather than `to` a point.
fn is_by(a: &mut Input<'_, '_>) -> Option<bool> {
    if a.eat_ident("by") {
        Some(true)
    } else {
        a.eat_ident("to").then_some(false)
    }
}

fn pair(a: &mut Input<'_, '_>) -> Option<Pair> {
    Some((a.length()?, a.length()?))
}

fn end(a: &mut Input<'_, '_>) -> Option<End> {
    let by = is_by(a)?;
    let at = if by { pair(a)? } else { position(a)? };
    Some(End { by, at })
}

/// Where an `hline` or a `vline` ends: `edges` are the names of the box's near and far edges, twice.
fn along(a: &mut Input<'_, '_>, edges: [&str; 4]) -> Option<(bool, Length)> {
    let by = is_by(a)?;
    if !by {
        if a.eat_ident("center") {
            return Some((false, Length::Percent(50.0)));
        }
        if let Some(k) = edges.iter().position(|e| a.eat_ident(e)) {
            return Some((false, Length::Percent(if k % 2 == 1 { 100.0 } else { 0.0 })));
        }
    }
    Some((by, a.length()?))
}

/// A curve's control point: two lengths, from what `from` says or else from where a `by` command starts, or a
/// position in the box.
fn control(a: &mut Input<'_, '_>, by: bool) -> Option<Control> {
    let mut lengths = a.clone();
    if let Some(at) = pair(&mut lengths) {
        *a = lengths;
        let from = if !a.eat_ident("from") {
            if by { ControlFrom::Start } else { ControlFrom::Origin }
        } else if a.eat_ident("start") {
            ControlFrom::Start
        } else if a.eat_ident("end") {
            ControlFrom::End
        } else if a.eat_ident("origin") {
            ControlFrom::Origin
        } else {
            return None;
        };
        return Some(Control { from, at });
    }
    if by {
        return None;
    }
    Some(Control {
        from: ControlFrom::Origin,
        at: position(a)?,
    })
}

fn arc(a: &mut Input<'_, '_>) -> Option<ShapeCommand> {
    let end = end(a)?;
    let (mut radii, mut clockwise, mut large, mut rotate) = (None, None, None, None);
    while !a.at_end() && a.peek() != Some(Tok::Comma) {
        if radii.is_none() && a.eat_ident("of") {
            let x = a.length()?;
            radii = Some(match a.length() {
                Some(y) => ArcRadii::Ellipse((x, y)),
                None => ArcRadii::Circle(x),
            });
        } else if clockwise.is_none() && a.eat_ident("cw") {
            clockwise = Some(true);
        } else if clockwise.is_none() && a.eat_ident("ccw") {
            clockwise = Some(false);
        } else if large.is_none() && a.eat_ident("large") {
            large = Some(true);
        } else if large.is_none() && a.eat_ident("small") {
            large = Some(false);
        } else if rotate.is_none() && a.eat_ident("rotate") {
            rotate = Some(a.angle()?);
        } else {
            return None;
        }
    }
    Some(ShapeCommand::Arc {
        end,
        radii: radii?,
        clockwise: clockwise.unwrap_or(false),
        large: large.unwrap_or(false),
        rotate: rotate.unwrap_or(0.0),
    })
}
