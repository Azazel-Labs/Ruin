//! `translate`, `rotate` and `scale`: each parsed as the transform functions it stands for, which apply in that
//! order before `transform`'s (see [`ComputedStyle::transforms`]).

use super::*;

fn none() -> Arc<[TransformFn]> {
    Arc::from([])
}

/// `none | <length-percentage> [<length-percentage> <length>?]?`
pub(super) fn translate(i: &mut Input<'_, '_>) -> Option<Arc<[TransformFn]>> {
    if i.eat_ident("none") {
        return Some(none());
    }
    let x = i.length()?;
    if i.at_end() {
        return Some(Arc::from([TransformFn::Translate(x, Length::ZERO)]));
    }
    let y = i.length()?;
    if i.at_end() {
        return Some(Arc::from([TransformFn::Translate(x, y)]));
    }
    // Along z there's no box to be a percentage of.
    let z = i.length().filter(|l| !matches!(l, Length::Percent(_)))?;
    Some(Arc::from([TransformFn::Translate(x, y), TransformFn::TranslateZ(z)]))
}

/// `none | <angle> | [x | y | z | <number>{3}] && <angle>`
pub(super) fn rotate(i: &mut Input<'_, '_>) -> Option<Arc<[TransformFn]>> {
    if i.eat_ident("none") {
        return Some(none());
    }
    let mut angle = None;
    let mut axis = None;
    while !i.at_end() {
        if axis.is_none() {
            let mut numbers = i.clone();
            if let (Some(x), Some(y), Some(z)) = (numbers.number(), numbers.number(), numbers.number()) {
                *i = numbers;
                axis = Some((x, y, z));
                continue;
            }
            let named = [("x", (1.0, 0.0, 0.0)), ("y", (0.0, 1.0, 0.0)), ("z", (0.0, 0.0, 1.0))]
                .into_iter()
                .find(|(name, _)| i.eat_ident(name));
            if let Some((_, a)) = named {
                axis = Some(a);
                continue;
            }
        }
        if angle.is_none()
            && let Some(a) = i.angle()
        {
            angle = Some(a);
            continue;
        }
        return None;
    }
    let a = angle?;
    let turn = match axis.unwrap_or((0.0, 0.0, 1.0)) {
        // About z alone, it's a turn in the plane.
        (0.0, 0.0, z) if z != 0.0 => TransformFn::Rotate(if z > 0.0 { a } else { -a }),
        (x, y, z) => TransformFn::Rotate3d(x, y, z, a),
    };
    Some(Arc::from([turn]))
}

/// `none | [<number> | <percentage>]{1,3}`
pub(super) fn scale(i: &mut Input<'_, '_>) -> Option<Arc<[TransformFn]>> {
    if i.eat_ident("none") {
        return Some(none());
    }
    let mut factor = || match i.peek()? {
        Tok::Percentage(p) => {
            i.next();
            Some(p / 100.0)
        }
        _ => i.number(),
    };
    let x = factor()?;
    let Some(y) = factor() else {
        return Some(Arc::from([TransformFn::Scale(x, x)]));
    };
    let Some(z) = factor() else {
        return Some(Arc::from([TransformFn::Scale(x, y)]));
    };
    Some(Arc::from([TransformFn::Scale(x, y), TransformFn::ScaleZ(z)]))
}
