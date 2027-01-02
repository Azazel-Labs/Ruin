//! How much of the page a run of commands may draw on, for filters, which need to be told, and pictures, which are only
//! made where there is something.

use super::*;
use vector::Projective;

/// What's drawn inside a projection, which shows it through a map that isn't affine.
struct Plane {
    /// From this plane to the one it's in: the page, for the outermost.
    out: Projective,
    /// From the coordinates inside each transform that's open to the plane's.
    at: Vec<Transform>,
    /// How far each filter that's open spreads what's in it.
    spread: Vec<f32>,
}

/// The bounds on the page of what `cmds` draw from coordinates that `at` takes there, without what clips cut off.
/// `None` when nothing is.
pub(super) fn of(cmds: &[Cmd], list: &DisplayList, at: &Transform) -> Option<[f32; 4]> {
    let mut planes = vec![Plane {
        out: vector::projective_of(&vector::IDENTITY),
        at: vec![*at],
        spread: Vec::new(),
    }];
    let mut all: Option<[f32; 4]> = None;
    for cmd in cmds {
        let plane = planes.last_mut()?;
        let now = *plane.at.last()?;
        match cmd {
            Cmd::PushTransform(t) => plane.at.push(vector::concat(&now, t)),
            Cmd::PopTransform => drop(plane.at.pop()),
            Cmd::PushFilter(steps) => {
                plane
                    .spread
                    .push(paint::scaled_filter_reach(steps, vector::max_scale(&now)));
            }
            Cmd::PopFilter => drop(plane.spread.pop()),
            Cmd::PushProjection(h) => {
                let out = vector::concat_projective(&vector::projective_of(&now), h);
                // Flattened, it shows nothing wherever it's seen from.
                let back = vector::invert(&now).unwrap_or([0.; 6]);
                planes.push(Plane {
                    out: vector::concat_projective(&out, &vector::projective_of(&back)),
                    at: vec![now],
                    spread: Vec::new(),
                });
            }
            Cmd::PopProjection => drop(planes.pop()),
            _ => {
                let Some(r) = drawn(cmd, list) else { continue };
                let mut r = vector::bounds(&now, r);
                let mut shown = true;
                for plane in planes.iter().rev() {
                    let by = plane.spread.iter().sum::<f32>();
                    let grown = [r[0] - by, r[1] - by, r[2] + by, r[3] + by];
                    match vector::projective_bounds(&plane.out, grown) {
                        Some(out) => r = out,
                        None => shown = false,
                    }
                }
                if shown {
                    all = Some(all.map_or(r, |a| [a[0].min(r[0]), a[1].min(r[1]), a[2].max(r[2]), a[3].max(r[3])]));
                }
            }
        }
    }
    all
}

/// The bounds of what one command draws, in its own coordinates.
fn drawn(cmd: &Cmd, list: &DisplayList) -> Option<[f32; 4]> {
    let grown = |r: Rect, by: f32| Some([r.x - by, r.y - by, r.right() + by, r.bottom() + by]);
    match cmd {
        Cmd::Fill { shape, .. }
        | Cmd::Border { outer: shape, .. }
        | Cmd::InsetShadow { shape, .. }
        | Cmd::Image { shape, .. }
        | Cmd::Host { shape, .. } => grown(shape.rect, 0.),
        Cmd::Backdrop { rect, .. } => grown(*rect, 0.),
        Cmd::SeamUnderlay(s) => grown(s.shape().rect, 0.),
        Cmd::Shadow { shape, sigma, .. } => grown(shape.rect, 4. * sigma + 1.),
        Cmd::AnimatedShadow(s) => drawn(&s.draw(s.value), list),
        Cmd::Effect { shape, scale, call, .. } => {
            // It reaches as far as it says at the page's own size.
            let r = shape.rect;
            grown(r, (r.x - call.bounds(shape)[0]) * scale)
        }
        Cmd::Path {
            path, transform, style, ..
        } => {
            let [x0, y0, x1, y1] = paint::edges::bounds_through(path, transform)?;
            let by = match style {
                vector::PathStyle::Fill(_) => 0.,
                vector::PathStyle::Stroke(s) => s.width * s.miter_limit.max(1.5) * vector::max_scale(transform),
            };
            Some([x0 - by, y0 - by, x1 + by, y1 + by])
        }
        Cmd::Glyphs {
            size,
            blur,
            stroke,
            origin: [x, y],
            glyphs,
            ..
        } => {
            // Few letters go further than this from where they start, and none of an ordinary font do.
            let by = 2. * size + 3. * blur + stroke;
            list.glyphs
                .get(glyphs.range())?
                .iter()
                .map(|g| [x + g.x - by, y + g.y - by, x + g.x + by, y + g.y + by])
                .reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])
        }
        _ => None,
    }
}
