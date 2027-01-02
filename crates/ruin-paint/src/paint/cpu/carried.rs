//! Filters whose shadow is a long way from what casts it: `drop-shadow(5000px 0 red)` on an icon 5,000 pixels left of the
//! page, the usual way to color one. The page's pixels with all of what's between it and the icon would be gigabytes, and
//! none of that shows. So the icon is drawn where its shadow lands, and the filter draws only the shadow, right there.

use super::viewport::{Size, reach_past};
use super::*;
use crate::paint::filter::{FilterStep, filter_room, filter_scale, scaled_filter_reach};
use ruin_css::sort::Sort as _;

/// A filter drawn this way: its command, and which of its steps are the shadows that are far off.
pub(crate) type Carried = (usize, Vec<usize>);

/// The most far shadows of one filter drawn this way: whether each shows from where the others leave it is looked at.
const MOST_FAR: usize = 4;

/// Which steps of the filter that command `at` opens are drawn this way, of `carried`, which is in order.
pub(super) fn steps_of(carried: &[Carried], at: usize) -> Option<&[usize]> {
    let k = carried.binary_search_by_key(&at, |c| c.0).ok()?;
    Some(&carried[k].1)
}

/// `steps` where the shadows of steps `far` are drawn in place of what casts them, not moved.
pub(super) fn in_place(steps: &[FilterStep], far: &[usize]) -> Arc<[FilterStep]> {
    let mut steps: Arc<[FilterStep]> = steps.into();
    for &k in far {
        if let FilterStep::Shadow { sigma, color, .. } | FilterStep::ShadowOnly { sigma, color, .. } = steps[k] {
            Arc::make_mut(&mut steps)[k] = FilterStep::ShadowOnly {
                offset: [0.0; 2],
                sigma,
                color,
            };
        }
    }
    steps
}

/// How far steps `far` move their shadows together, in whole pixels, where lengths are `scale` times as long.
pub(super) fn moved_by(steps: &[FilterStep], far: impl IntoIterator<Item = usize>, scale: f32) -> [f32; 2] {
    far.into_iter().fold([0.0; 2], |[x, y], k| match steps[k] {
        FilterStep::Shadow { offset, .. } | FilterStep::ShadowOnly { offset, .. } => {
            [x + (offset[0] * scale).round(), y + (offset[1] * scale).round()]
        }
        _ => [x, y],
    })
}

/// The steps of `steps` that move a shadow, the furthest first, each with how far.
fn furthest(steps: &[FilterStep], scale: f32) -> Vec<(usize, f32)> {
    let mut far: Vec<_> = (0..steps.len())
        .map(|k| {
            let [x, y] = moved_by(steps, [k], scale);
            (k, x.abs().max(y.abs()))
        })
        .filter(|f| f.1 >= 1.0)
        .collect();
    far.order_by(|a, b| b.1.total_cmp(&a.1));
    far
}

impl Xf {
    /// The same, with what it draws `x` and `y` whole pixels further along.
    pub(super) fn shifted(&self, [x, y]: [f32; 2]) -> Xf {
        let m = self.fwd;
        Xf {
            motion: self.motion,
            keeps_pixels: self.keeps_pixels,
            ..Xf::new([m[0], m[1], m[2], m[3], m[4] + x, m[5] + y])
        }
    }
}

/// How many pixels of what's around the page `list`'s filters need, and in `r` which of them are drawn where their shadow
/// lands: those that would need more than there's room for, and can be.
pub(super) fn room(r: &mut Raster, list: &DisplayList, size: Size, engine: &mut dyn GlyphSource) -> usize {
    r.carried.clear();
    let most = filter_room(size.0, size.1);
    let past = reach_past(list, &[]);
    if past <= most as f32 {
        return past.ceil() as usize;
    }
    let was = (r.w, r.h);
    r.carried = find(r, list, size, most, engine);
    r.finish();
    (r.w, r.h) = was;
    // With a pixel around it, a page drawn like this is never taken for one that a change can be drawn on alone.
    let least = usize::from(!r.carried.is_empty());
    (reach_past(list, &r.carried).ceil() as usize).clamp(least, most)
}

/// The filters to draw where their shadow lands, looking `most` pixels around the page.
fn find(r: &mut Raster, list: &DisplayList, (w, h): Size, most: usize, engine: &mut dyn GlyphSource) -> Vec<Carried> {
    let mut found = Vec::new();
    r.measure(w + 2 * most, h + 2 * most);
    viewport::set_origin(r, most, (0.0, 0.0));
    let page = Region {
        x0: most,
        y0: most,
        x1: r.w - most,
        y1: r.h - most,
    };
    // The filters open: how far each reaches, and the transform to go back to after one that moved it. And what shows of
    // where things are drawn: the page, and in each projection open, what that shows on it.
    let (mut open, mut seen): (Vec<(f32, Option<Xf>)>, Vec<Region>) = (Vec::new(), vec![page]);
    for_each_drawn(list, |i, cmd| match cmd {
        Cmd::PushTransform(_) | Cmd::PopTransform => r.draw(list, i, cmd, engine),
        Cmd::PushProjection(p) => seen.push(shown_through(r, p, *seen.last().expect("the page"))),
        Cmd::PopProjection => {
            if seen.len() > 1 {
                seen.pop();
            }
        }
        Cmd::PushFilter(steps) => {
            let xf = r.xf();
            let scale = filter_scale(xf.scale);
            let around = open.iter().map(|o| o.0).sum::<f32>();
            let past = |far: &[usize]| around + scaled_filter_reach(&in_place(steps, far), scale);
            let far = furthest(steps, scale);
            let order: Vec<usize> = far.iter().map(|f| f.0).collect();
            let seen = *seen.last().expect("the page");
            // As few of them as leave the rest room. One more when those can't be: how far the rest reach counts on
            // every side of each place, and is less then.
            let few = (1..=order.len().min(MOST_FAR)).map(|n| &order[..n]).find(|far| {
                let past = past(far);
                past <= most as f32 && can_be_moved(r, list, (i, steps, far), (most, past, seen), engine)
            });
            let Some(few) = few else {
                // What it moves by more than there's room for doesn't show, so what's in it needs no room for that.
                let lost: Vec<usize> = far.iter().filter(|f| f.1 > most as f32).map(|f| f.0).collect();
                open.push((scaled_filter_reach(&in_place(steps, &lost), scale), None));
                return;
            };
            found.push((i, few.to_vec()));
            *r.xfs.last_mut().expect("page transform") = xf.shifted(moved_by(steps, few.iter().copied(), scale));
            open.push((scaled_filter_reach(&in_place(steps, few), scale), Some(xf)));
        }
        Cmd::PopFilter => {
            if let (Some((_, Some(xf))), Some(last)) = (open.pop(), r.xfs.last_mut()) {
                *last = xf;
            }
        }
        _ => {}
    });
    found
}

/// What projection `p`, opened now, shows in `seen` of the layer that's drawn in it, which is as the page would be without it.
fn shown_through(r: &Raster, p: &Projective, seen: Region) -> Region {
    let [x0, y0, x1, y1] = [seen.x0, seen.y0, seen.x1, seen.y1].map(|v| v as f32);
    let shown = projection::from_page(&r.xf(), p).and_then(|m| vector::projective_bounds(&m, [x0, y0, x1, y1]));
    let Some([x0, y0, x1, y1]) = shown else {
        return Region::NONE;
    };
    // A pixel more, as each reads those around it.
    let within = |v: f32, most: usize| v.clamp(0.0, most as f32) as usize;
    Region {
        x0: within(x0.floor() - 1.0, r.w),
        y0: within(y0.floor() - 1.0, r.h),
        x1: within(x1.ceil() + 1.0, r.w),
        y1: within(y1.ceil() + 1.0, r.h),
    }
}

/// Whether what's in the filter that command `at` opens can be drawn where its steps `far` together move it: a host doesn't
/// draw in it, and nothing of it shows from anywhere else those steps have it, which is where it is and where only some of
/// them move it. `seen` is what shows, and the rest as [`shows`] has it.
fn can_be_moved(
    r: &mut Raster,
    list: &DisplayList,
    (at, steps, far): (usize, &[FilterStep], &[usize]),
    (most, past, seen): (usize, f32, Region),
    engine: &mut dyn GlyphSource,
) -> bool {
    let mut open = 0usize;
    for cmd in &list.cmds[at..] {
        match cmd {
            Cmd::PushFilter(_) => open += 1,
            Cmd::PopFilter => open -= 1,
            Cmd::Host { .. } => return false,
            _ => {}
        }
        if open == 0 {
            break;
        }
    }
    let (xf, scale) = (r.xf(), filter_scale(r.xf().scale));
    let picked = |some: usize| {
        far.iter()
            .enumerate()
            .filter(move |f| some & (1 << f.0) != 0)
            .map(|f| *f.1)
    };
    let can = (0..(1usize << far.len()) - 1).all(|some| {
        // One that draws its shadow alone always moves what's in it.
        let moves =
            |f: (usize, &usize)| some & (1 << f.0) != 0 || !matches!(steps[*f.1], FilterStep::ShadowOnly { .. });
        if !far.iter().enumerate().all(moves) {
            return true;
        }
        *r.xfs.last_mut().expect("page transform") = xf.shifted(moved_by(steps, picked(some), scale));
        !shows(r, list, at, (most, past, seen), engine)
    });
    *r.xfs.last_mut().expect("page transform") = xf;
    can
}

/// Whether what's in the filter that command `at` opens is so near `seen` that it would show, by `past` pixels and what
/// filters in it reach. `r` measures `most` pixels around the page.
fn shows(
    r: &mut Raster,
    list: &DisplayList,
    at: usize,
    (most, past, seen): (usize, f32, Region),
    engine: &mut dyn GlyphSource,
) -> bool {
    let depth = r.xfs.len();
    // What shows of where things are drawn, and how far the filters open there reach, from the one it is.
    let mut open = vec![(seen, vec![past])];
    let mut shows = false;
    for i in at + 1..list.cmds.len() {
        let now = drawn_at(list, i);
        let cmd = now.as_ref().unwrap_or(&list.cmds[i]);
        let nested = open.len() > 1;
        let (seen, spread) = open.last_mut().expect("the filter's");
        let by: f32 = spread.iter().sum();
        match cmd {
            Cmd::PushProjection(p) => {
                let seen = shown_through(r, p, seen.grown(by, r.w, r.h));
                open.push((seen, Vec::new()));
            }
            Cmd::PopProjection => {
                if nested {
                    open.pop();
                }
            }
            Cmd::PushFilter(steps) => spread.push(scaled_filter_reach(steps, filter_scale(r.xf().scale))),
            Cmd::PopFilter => {
                spread.pop();
                if spread.is_empty() && !nested {
                    break;
                }
            }
            Cmd::PushTransform(_) | Cmd::PopTransform | Cmd::PushClip(_) | Cmd::PushClipPath(_) | Cmd::PopClip => {
                r.draw(list, i, cmd, engine);
            }
            _ if draws(cmd) => {
                r.touched.set(None);
                r.draw(list, i, cmd, engine);
                shows = by > most as f32 || r.touched.get().is_some_and(|t| t.grown(by, r.w, r.h).meets(*seen));
            }
            _ => {}
        }
        if shows {
            break;
        }
    }
    // Stopped early, some of them are open.
    r.xfs.truncate(depth);
    while !r.clips.is_empty() {
        r.cmd(&Cmd::PopClip, &[], engine);
    }
    shows
}
