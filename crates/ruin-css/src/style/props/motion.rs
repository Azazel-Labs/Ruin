//! Parsing CSS Motion Path's `offset-*` properties and `offset`, and `transform-box`.

use super::*;

/// Parses motion property `name` into `out`.
pub(super) fn parse(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<(), Option<DeclError>> {
    match name {
        "offset-path" => {
            let (path, coord_box) = offset_path(i)?.ok_or(None)?;
            out.push(Decl::OffsetPath(path, coord_box));
        }
        "offset-distance" => out.push(Decl::OffsetDistance(i.length().ok_or(None)?)),
        "offset-rotate" => out.push(Decl::OffsetRotate(rotate(i).ok_or(None)?)),
        "offset-anchor" => out.push(Decl::OffsetAnchor(anchor(i).ok_or(None)?)),
        "offset-position" => out.push(Decl::OffsetPosition(position(i).ok_or(None)?)),
        "transform-box" => {
            let v = match lowercase(i.ident().ok_or(None)?).as_str() {
                "content-box" => TransformBox::ContentBox,
                "border-box" => TransformBox::BorderBox,
                "fill-box" => TransformBox::FillBox,
                "stroke-box" => TransformBox::StrokeBox,
                "view-box" => TransformBox::ViewBox,
                _ => return Err(None),
            };
            out.push(Decl::TransformBox(v));
        }
        _ => shorthand(i, out)?,
    }
    Ok(())
}

/// `offset`: `[ <'offset-position'>? [ <'offset-path'> [ <'offset-distance'> || <'offset-rotate'> ]? ]? ]!
/// [ / <'offset-anchor'> ]?`, what it leaves out initial.
fn shorthand(i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<(), Option<DeclError>> {
    let mut head = i.until_slash();
    let tail = i.pos > 0 && i.toks[i.pos - 1].tok == Tok::Delim('/');
    let initial = MotionPath::default();
    let position = position(&mut head);
    let mut path = (OffsetPath::None, CoordBox::BorderBox);
    let (mut distance, mut rotate) = (None, None);
    match offset_path(&mut head)? {
        Some(p) => {
            path = p;
            while !head.at_end() {
                if distance.is_none()
                    && let Some(l) = head.length()
                {
                    distance = Some(l);
                } else if rotate.is_none()
                    && let Some(r) = self::rotate(&mut head)
                {
                    rotate = Some(r);
                } else {
                    return Err(None);
                }
            }
        }
        None if position.is_none() => return Err(None),
        None => {}
    }
    if !head.at_end() {
        return Err(None);
    }
    let anchor = if tail {
        let a = anchor(i).ok_or(None)?;
        if !i.at_end() {
            return Err(None);
        }
        a
    } else {
        initial.anchor
    };
    out.extend([
        Decl::OffsetPosition(position.unwrap_or(initial.position)),
        Decl::OffsetPath(path.0, path.1),
        Decl::OffsetDistance(distance.unwrap_or(initial.distance)),
        Decl::OffsetRotate(rotate.unwrap_or(initial.rotate)),
        Decl::OffsetAnchor(anchor),
    ]);
    Ok(())
}

fn coord_box(i: &mut Input<'_, '_>) -> Option<CoordBox> {
    let mut next = i.clone();
    let b = match lowercase(next.ident()?).as_str() {
        "content-box" => CoordBox::ContentBox,
        "padding-box" => CoordBox::PaddingBox,
        "border-box" => CoordBox::BorderBox,
        "fill-box" => CoordBox::FillBox,
        "stroke-box" => CoordBox::StrokeBox,
        "view-box" => CoordBox::ViewBox,
        _ => return None,
    };
    *i = next;
    Some(b)
}

/// `none | <offset-path> || <coord-box>`, if one is next.
pub(crate) fn offset_path(i: &mut Input<'_, '_>) -> Result<Option<(OffsetPath, CoordBox)>, Option<DeclError>> {
    if i.eat_ident("none") {
        return Ok(Some((OffsetPath::None, CoordBox::BorderBox)));
    }
    let (mut path, mut coord) = (None, None);
    loop {
        if coord.is_none()
            && let Some(b) = coord_box(i)
        {
            coord = Some(b);
            continue;
        }
        if path.is_none() {
            let mut next = i.clone();
            if take_url(&mut next).is_some() {
                return Err(Some(DeclError::UnsupportedValue {
                    reason: "offset-path doesn't take url() yet; write the shape's path data in path()",
                }));
            }
            if let Some(Tok::Function(f)) = next.next() {
                let f = lowercase(f);
                if f.as_str() == "ray" {
                    let mut args = next.args().ok_or(None)?;
                    path = Some(OffsetPath::Ray(ray(&mut args).ok_or(None)?));
                    *i = next;
                    continue;
                }
                // A circle or an ellipse that names no center takes `offset-position`'s.
                let at = next
                    .args()
                    .is_some_and(|mut a| a.any(|t| matches!(t, Tok::Ident(s) if s.eq_ignore_ascii_case("at"))));
                let mut shape = i.clone();
                if let Some(ClipPathValue::Shape(s)) = clip_path(&mut shape) {
                    path = Some(match &*s {
                        BasicShape::Path { d, .. } => OffsetPath::Path(d.clone()),
                        _ => OffsetPath::Shape { shape: s, at },
                    });
                    *i = shape;
                    continue;
                }
                return Err(None);
            }
        }
        break;
    }
    Ok(match (path, coord) {
        (None, None) => None,
        (None, Some(b)) => Some((OffsetPath::Box, b)),
        (Some(p), b) => Some((p, b.unwrap_or_default())),
    })
}

/// `ray()`'s arguments: `<angle> && <ray-size>? && contain? && [at <position>]?`.
fn ray(i: &mut Input<'_, '_>) -> Option<Ray> {
    let (mut angle, mut size, mut contain, mut at) = (None, None, false, None);
    while !i.at_end() {
        if angle.is_none()
            && let Some(a) = i.angle()
        {
            angle = Some(a);
            continue;
        }
        if !contain && i.eat_ident("contain") {
            contain = true;
            continue;
        }
        if at.is_none() && i.eat_ident("at") {
            at = Some(crate::style::position::position(i)?);
            continue;
        }
        if size.is_some() {
            return None;
        }
        size = Some(match lowercase(i.ident()?).as_str() {
            "closest-side" => RaySize::ClosestSide,
            "closest-corner" => RaySize::ClosestCorner,
            "farthest-side" => RaySize::FarthestSide,
            "farthest-corner" => RaySize::FarthestCorner,
            "sides" => RaySize::Sides,
            _ => return None,
        });
    }
    Some(Ray {
        angle: angle?,
        size: size.unwrap_or_default(),
        contain,
        at,
    })
}

/// `[ auto | reverse ] || <angle>`.
fn rotate(i: &mut Input<'_, '_>) -> Option<OffsetRotate> {
    let (mut follow, mut angle) = (None, None);
    loop {
        if follow.is_none() {
            if i.eat_ident("auto") {
                follow = Some(RotateFollow::Auto);
                continue;
            }
            if i.eat_ident("reverse") {
                follow = Some(RotateFollow::Reverse);
                continue;
            }
        }
        if angle.is_none()
            && let Some(a) = i.angle()
        {
            angle = Some(a);
            continue;
        }
        break;
    }
    if follow.is_none() && angle.is_none() {
        return None;
    }
    Some(OffsetRotate {
        follow: follow.unwrap_or(RotateFollow::Fixed),
        angle: angle.unwrap_or(0.0),
    })
}

/// `offset-anchor`: `auto | <position>`, `None` for `auto`.
fn anchor(i: &mut Input<'_, '_>) -> Option<Option<(Length, Length)>> {
    if i.eat_ident("auto") {
        return Some(None);
    }
    crate::style::position::position(i).map(Some)
}

/// `offset-position`: `normal | auto | <position>`.
fn position(i: &mut Input<'_, '_>) -> Option<OffsetPosition> {
    if i.eat_ident("normal") {
        return Some(OffsetPosition::Normal);
    }
    if i.eat_ident("auto") {
        return Some(OffsetPosition::Auto);
    }
    crate::style::position::position(i).map(|(x, y)| OffsetPosition::At(x, y))
}
