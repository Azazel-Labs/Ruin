//! Filters whose shadow is a long way from what casts it: `drop-shadow(5000px 0 red)` on an icon 5,000 pixels left of the
//! page, the usual way to color one. The page's pixels with all of what's between it and the icon would be gigabytes, and
//! none of that shows. So the icon is drawn where its shadow lands, and the filter draws only the shadow, right there.

use super::viewport::{Size, reach_past};
use super::*;
use crate::paint::filter::{FilterStep, filter_room, filter_scale, scaled_filter_reach};

/// A filter drawn this way: its command, and which of its steps is the shadow that's far off.
pub(crate) type Carried = (usize, usize);

/// `steps` where step `k`'s shadow is drawn in place of what casts it, not moved.
pub(super) fn in_place(steps: &[FilterStep], k: usize) -> Arc<[FilterStep]> {
    let mut steps: Arc<[FilterStep]> = steps.into();
    if let FilterStep::Shadow { sigma, color, .. } | FilterStep::ShadowOnly { sigma, color, .. } = steps[k] {
        Arc::make_mut(&mut steps)[k] = FilterStep::ShadowOnly {
            offset: [0.0; 2],
            sigma,
            color,
        };
    }
    steps
}

/// How far step `k` moves its shadow, in whole pixels, where lengths are `scale` times as long.
pub(super) fn moved_by(steps: &[FilterStep], k: usize, scale: f32) -> [f32; 2] {
    match steps[k] {
        FilterStep::Shadow { offset, .. } | FilterStep::ShadowOnly { offset, .. } => {
            offset.map(|v| (v * scale).round())
        }
        _ => [0.0; 2],
    }
}

/// The step of `steps` whose shadow is moved the furthest, if one is moved.
fn furthest(steps: &[FilterStep], scale: f32) -> Option<usize> {
    let far = |k: usize| {
        let [x, y] = moved_by(steps, k, scale);
        x.abs().max(y.abs())
    };
    let k = (0..steps.len()).max_by(|&a, &b| far(a).total_cmp(&far(b)))?;
    (far(k) >= 1.0).then_some(k)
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
    // The filters open: how far each reaches, and the transform to go back to after one that moved it. A projection's
    // inside is somewhere else than where it shows.
    let (mut open, mut projected): (Vec<(f32, Option<Xf>)>, usize) = (Vec::new(), 0);
    for_each_drawn(list, |i, cmd| match cmd {
        Cmd::PushTransform(_) | Cmd::PopTransform => r.draw(list, i, cmd, engine),
        Cmd::PushProjection(_) => projected += 1,
        Cmd::PopProjection => projected = projected.saturating_sub(1),
        Cmd::PushFilter(steps) => {
            let xf = r.xf();
            let scale = filter_scale(xf.scale);
            let far = furthest(steps, scale).filter(|&k| {
                let past = open.iter().map(|o| o.0).sum::<f32>() + scaled_filter_reach(&in_place(steps, k), scale);
                // Around one that only moves what's in it, nothing else of it shows.
                let alone = matches!(steps[k], FilterStep::ShadowOnly { .. });
                projected == 0 && can_be_moved(r, list, i, (most, past, alone), engine)
            });
            let Some(k) = far else {
                open.push((scaled_filter_reach(steps, scale), None));
                return;
            };
            found.push((i, k));
            *r.xfs.last_mut().expect("page transform") = xf.shifted(moved_by(steps, k, scale));
            open.push((scaled_filter_reach(&in_place(steps, k), scale), Some(xf)));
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

/// Whether what's in the filter that command `at` opens can be drawn somewhere else: a host doesn't draw in it, nothing
/// in it reads what's around, and, unless only its shadow shows (`alone`), none of it is so near the page that it would
/// show itself, by `past` pixels and what filters in it reach. `r` measures `most` pixels around the page.
fn can_be_moved(
    r: &mut Raster,
    list: &DisplayList,
    at: usize,
    (most, past, alone): (usize, f32, bool),
    engine: &mut dyn GlyphSource,
) -> bool {
    let page = Region {
        x0: most,
        y0: most,
        x1: r.w - most,
        y1: r.h - most,
    };
    let depth = r.xfs.len();
    // The filters open in it, from the one it is.
    let mut spread = vec![past];
    let mut can = true;
    for i in at + 1..list.cmds.len() {
        let now = drawn_at(list, i);
        let cmd = now.as_ref().unwrap_or(&list.cmds[i]);
        match cmd {
            Cmd::Host { .. } | Cmd::Backdrop { .. } => can = false,
            Cmd::PushProjection(_) => can &= alone,
            Cmd::PushFilter(steps) => spread.push(scaled_filter_reach(steps, r.xf().scale)),
            Cmd::PopFilter => {
                spread.pop();
                if spread.is_empty() {
                    break;
                }
            }
            Cmd::PushTransform(_) | Cmd::PopTransform | Cmd::PushClip(_) | Cmd::PushClipPath(_) | Cmd::PopClip => {
                r.draw(list, i, cmd, engine);
            }
            _ if draws(cmd) && !alone => {
                r.touched.set(None);
                r.draw(list, i, cmd, engine);
                let by: f32 = spread.iter().sum();
                can &= by <= most as f32 && r.touched.get().is_none_or(|t| !t.grown(by, r.w, r.h).meets(page));
            }
            _ => {}
        }
        if !can {
            break;
        }
    }
    // Stopped early, some of them are open.
    r.xfs.truncate(depth);
    while !r.clips.is_empty() {
        r.cmd(&Cmd::PopClip, &[], engine);
    }
    can
}
