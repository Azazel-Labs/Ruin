//! Sampling command bindings, with joint corner geometry for independent radius clocks.
use super::*;
use crate::style::transition::AnimatedValue;

/// Applies every binding of one command. Corner samples are gathered before geometry is reduced,
/// so independent clocks cannot overwrite another corner or repeatedly shrink the same shape.
/// `bindings` must contain only this command's entries, in display-list order.
pub fn animated_tracks(cmd: &Cmd, tracks: &[Track], bindings: &[(u32, u32)], time: f64) -> Cmd {
    let mut now = None;
    let mut radius_done = false;
    for &(_, k) in bindings {
        let track = &tracks[k as usize];
        let current = now.as_ref().unwrap_or(cmd);
        if matches!(track.to, AnimatedValue::Radii(_)) {
            if radius_done {
                continue;
            }
            radius_done = true;
            let AnimatedValue::Radii(mut radii) = track.at(time) else {
                unreachable!()
            };
            for &(_, other) in bindings {
                if other == k {
                    continue;
                }
                let other = &tracks[other as usize];
                if let Some(corner) = other.property.radius_corner()
                    && let AnimatedValue::Radii(values) = other.at(time)
                {
                    radii[corner] = values[corner];
                }
            }
            now = Some(apply_animated(current, track, AnimatedValue::Radii(radii)));
        } else {
            now = Some(animated(current, track, time));
        }
    }
    now.unwrap_or_else(|| cmd.clone())
}

/// `cmd` as transition `track` draws it at `time`: its color, opacity or transform the track's value then.
pub fn animated(cmd: &Cmd, track: &Track, time: f64) -> Cmd {
    apply_animated(cmd, track, track.at(time))
}

fn apply_animated(cmd: &Cmd, track: &Track, value: AnimatedValue) -> Cmd {
    use crate::style::transition::AnimatedValue as V;
    let mut c = cmd.clone();
    let radius = |r, rect| radius_at(r, track.pivot, rect, track.radii_mask);
    match (&mut c, value) {
        (Cmd::PushFilter(steps) | Cmd::Backdrop { steps, .. }, V::Filters(values)) => {
            *steps = computed_filter_steps(&values);
        }
        (Cmd::AnimatedShadow(shadow), V::ShadowItem(value)) => return shadow.draw(value),
        (Cmd::AnimatedShadow(shadow), V::Radii(r)) => {
            let shadow = Arc::make_mut(shadow);
            shadow.base.radii = radius(r, shadow.base.rect);
            shadow.clip_out.radii = radius(r, shadow.clip_out.rect);
        }
        (
            Cmd::Fill {
                paint: Paint::Solid(color),
                ..
            }
            | Cmd::Glyphs { color, .. },
            V::Colors(v),
        ) => *color = v[0],
        (Cmd::Border { colors, light, .. }, V::Colors(v)) => {
            let packed = Rgba8::pack4(v);
            if let Some(side) = track.property.border_side() {
                if light.is_some() || v[0].is_past_white() {
                    let mut now = light.as_deref().copied().unwrap_or(colors.map(Rgba8::color));
                    now[side] = v[0];
                    *light = border_light(&now);
                }
                colors[side] = packed[0];
            } else {
                *light = border_light(&v);
                *colors = packed;
            }
        }
        (Cmd::PushLayer { opacity, .. } | Cmd::PushOpacity { opacity }, V::Opacity(o)) => *opacity = o,
        (Cmd::PushTransform(m), V::Transform(v)) => *m = track.pivoted(&v.matrix()),
        (
            Cmd::Fill { shape, .. }
            | Cmd::Image { shape, .. }
            | Cmd::Host { shape, .. }
            | Cmd::Effect { shape, .. }
            | Cmd::PushClip(shape)
            | Cmd::Border { outer: shape, .. },
            V::Radii(r),
        ) => {
            shape.radii = radius(r, shape.rect);
        }
        (Cmd::Shadow { shape, clip_out, .. }, V::Radii(r)) => {
            let [x, y, w, h] = track.pivot;
            let rect = Rect::new(x, y, w, h);
            let base = RRect::new(rect, radius(r, rect));
            shape.radii = base.outset((shape.rect.w - w) * 0.5).radii;
            clip_out.radii = radius(r, clip_out.rect);
        }
        (Cmd::InsetShadow { shape, hole, .. }, V::Radii(r)) => {
            shape.radii = radius(r, shape.rect);
            hole.radii = shape.outset((hole.rect.w - shape.rect.w) * 0.5).radii;
        }
        (Cmd::SeamUnderlay(seam), V::Radii(r)) => {
            let seam = Arc::make_mut(seam);
            seam.bound.radii = radius(r, seam.bound.rect);
            seam.hole.radii = radius(r, seam.hole.rect);
        }
        _ => {}
    }
    c
}

/// Corners of an inset or outset of the animated border box. Square corners remain square on an outset.
fn radius_at(r: [f32; 4], [x, y, w, h]: [f32; 4], rect: Rect, mask: u8) -> [f32; 4] {
    let r = corner::fit(r, (w, h));
    let s = [rect.y - y, x + w - rect.right(), y + h - rect.bottom(), rect.x - x];
    let inset = [[s[3], s[0]], [s[1], s[0]], [s[1], s[2]], [s[3], s[2]]];
    std::array::from_fn(|i| {
        if mask & (1 << i) != 0 {
            corner::grow(r[i], inset[i].map(|v| -v))
        } else {
            0.0
        }
    })
}
