//! A capture includes filter input outside its viewport, then crops the result back to the requested image.

use super::*;

#[derive(Clone, Copy, PartialEq)]
pub(super) struct View {
    pub size: (u32, u32),
    pub origin: (f32, f32),
}

pub(super) fn set_origin(r: &mut Raster, margin: usize, origin: (f32, f32)) {
    r.xfs[0] = page_xf(margin, origin);
}

/// The page's transform, with its pixel `origin` in from the top-left corner by `margin` each way.
pub(super) fn page_xf(margin: usize, origin: (f32, f32)) -> Xf {
    Xf::new([1.0, 0.0, 0.0, 1.0, margin as f32 - origin.0, margin as f32 - origin.1])
}

/// A page's width and height in pixels.
pub(super) type Size = (usize, usize);

/// The furthest input may lie outside the capture, where the filters `carried` are drawn where their shadow lands
/// ([`carried`]). Independent filters share the margin; nested filters accumulate it.
/// So do a filter's backdrops, each of which may read what one before it made. One in no filter reads nothing past the
/// page's edges ([`Raster::backdrop`]), so it needs no margin.
pub(crate) fn reach_past(list: &DisplayList, carried: &[carried::Carried]) -> f32 {
    if !list
        .cmds
        .iter()
        .any(|c| matches!(c, Cmd::PushFilter(_) | Cmd::Backdrop { .. }))
    {
        return 0.0;
    }
    let mut xfs = vec![vector::IDENTITY];
    let mut filters = Vec::new();
    // How far the filters open reach, the furthest that those in the outermost one open do, what its backdrops add, and
    // the furthest that any outermost one needs.
    let (mut active, mut nested, mut backdrops, mut most) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for_each_drawn(list, |i, cmd| match cmd {
        Cmd::PushTransform(m) => xfs.push(vector::concat(xfs.last().expect("root transform"), m)),
        Cmd::PopTransform => {
            if xfs.len() > 1 {
                xfs.pop();
            }
        }
        Cmd::PushFilter(steps) => {
            let scale = Xf::new(*xfs.last().expect("root transform")).scale;
            let reach = match carried::steps_of(carried, i) {
                Some(far) => crate::paint::scaled_filter_reach(&carried::in_place(steps, far), scale),
                None => crate::paint::scaled_filter_reach(steps, scale),
            };
            filters.push(reach);
            active += reach;
            nested = nested.max(active);
        }
        Cmd::PopFilter => {
            active -= filters.pop().unwrap_or(0.0);
            if filters.is_empty() {
                most = most.max(nested + backdrops);
                (active, nested, backdrops) = (0.0, 0.0, 0.0);
            }
        }
        Cmd::Backdrop { steps, .. } if !filters.is_empty() => {
            let scale = Xf::new(*xfs.last().expect("root transform")).scale;
            backdrops += crate::paint::scaled_filter_reach(steps, scale);
        }
        _ => {}
    });
    most.max(nested + backdrops)
}

pub(super) fn start_capture(r: &mut Raster, w: usize, h: usize, base: Color, margin: usize) {
    let (width, height) = (w + 2 * margin, h + 2 * margin);
    r.start(width, height, base, Region::all(width, height));
    r.page = Region {
        x0: margin,
        y0: margin,
        x1: margin + w,
        y1: margin + h,
    };
    set_origin(r, margin, (0.0, 0.0));
}

/// Host callbacks keep viewport coordinates and unsigned, viewport-clipped regions. Padding stays
/// transparent for host content outside that contract; it must not shift an existing host's drawing.
pub(super) fn host_capture(
    slot: &HostSlot,
    margin: usize,
    size: (usize, usize),
    host: &mut dyn FnMut(&HostSlot) -> Option<Image>,
) -> Option<Image> {
    if margin == 0 {
        return host(slot);
    }
    let (x, y, w, h) = slot.region;
    let pad = margin as u32;
    let (left, top) = (x.max(pad), y.max(pad));
    let (right, bottom) = ((x + w).min(pad + size.0 as u32), (y + h).min(pad + size.1 as u32));
    if right <= left || bottom <= top {
        return None;
    }
    let requested = HostSlot {
        node: slot.node,
        shape: slot.shape.translate(-(margin as f32), -(margin as f32)),
        region: (left - pad, top - pad, right - left, bottom - top),
    };
    let source = host(&requested)?;
    if (source.width, source.height) != (right - left, bottom - top) {
        return None;
    }
    let mut image = Image {
        width: w,
        height: h,
        pixels: vec![0; (w * h * 4) as usize],
    };
    for row in 0..source.height {
        let dest = (((top - y + row) * w + left - x) * 4) as usize;
        let from = (row * source.width * 4) as usize;
        let len = (source.width * 4) as usize;
        image.pixels[dest..dest + len].copy_from_slice(&source.pixels[from..from + len]);
    }
    Some(image)
}
