//! Names for what a renderer records, so a frame debugger (RenderDoc, PIX, Xcode, a browser's WebGPU tools) shows
//! each frame blocked out: a debug group for the frame, the uploads, each render pass into a target, each pass in
//! it, each backdrop, canvas, composite and effect, with the draws inside them, and labels on every pass, pipeline,
//! buffer and texture. A frame's GPU timings ([`crate::gpu::GpuFrameTime::names`]) go by the same names.  The
//! groups are recorded whatever the device: a few short strings a target, which costs next to nothing. wgpu hands
//! them and the labels to the driver on Direct3D 12 and Metal always, and on Vulkan only with
//! `wgpu::InstanceFlags::DEBUG` (`WGPU_DEBUG=1` where the instance is made from the environment).

use std::fmt::{self, Write};

use crate::render::{PassKind, RenderCore};

/// Writes `args` into `buf`, emptied first, and returns it.
pub(crate) fn name<'a>(buf: &'a mut String, args: fmt::Arguments<'_>) -> &'a str {
    buf.clear();
    let _ = buf.write_fmt(args);
    buf
}

/// The kinds a pass can be, in the order target names list them.
const KINDS: [PassKind; 10] = [
    PassKind::Root,
    PassKind::Layer,
    PassKind::Mask,
    PassKind::Masked,
    PassKind::Filter,
    PassKind::FilterStep,
    PassKind::Blur,
    PassKind::Canvas,
    PassKind::Projection,
    PassKind::BackdropCopy,
];

/// Target `t`'s name ([`RenderCore::targets`] index `t - 1`, or the frame's own for 0), `size` in pixels: "frame
/// 1920x1080", or "target 2: layer x3, blur (512x256)", the kinds of the passes drawn into it.
pub(crate) fn target_name<'a>(buf: &'a mut String, core: &RenderCore, t: usize, size: (u32, u32)) -> &'a str {
    buf.clear();
    if t == 0 {
        let _ = write!(buf, "frame ({}x{})", size.0, size.1);
        return buf;
    }
    let mut counts = [0u32; KINDS.len()];
    for p in core
        .passes()
        .iter()
        .filter(|p| p.target == t && p.composited && !p.late)
    {
        if let Some(k) = KINDS.iter().position(|&k| k == p.kind) {
            counts[k] += 1;
        }
    }
    let _ = write!(buf, "target {t}:");
    let mut first = true;
    for (k, &n) in KINDS.iter().zip(&counts).filter(|(_, n)| **n > 0) {
        let _ = write!(buf, "{} {}", if first { "" } else { "," }, k.name());
        if n > 1 {
            let _ = write!(buf, " x{n}");
        }
        first = false;
    }
    let _ = write!(buf, " ({}x{})", size.0, size.1);
    buf
}

/// Pass `i`'s name ([`RenderCore::passes`]): "pass 7: blur 200x100 at 10,20", and how many pieces of the frame
/// it draws again when only those changed (`pieces`, for the root pass).
pub(crate) fn pass_name<'a>(buf: &'a mut String, core: &RenderCore, i: usize, pieces: Option<usize>) -> &'a str {
    buf.clear();
    let Some(p) = core.passes().get(i) else {
        let _ = write!(buf, "pass {i}");
        return buf;
    };
    let (w, h) = p.size();
    let _ = write!(
        buf,
        "pass {i}: {} {w}x{h} at {},{}",
        p.kind.name(),
        p.bounds[0],
        p.bounds[1]
    );
    if let Some(n) = pieces {
        let _ = write!(buf, ", {n} damaged pieces");
    }
    buf
}

/// What composites pass `child` into its parent: "composite pass 4: layer".
pub(crate) fn composite_name<'a>(buf: &'a mut String, core: &RenderCore, child: usize, mask: Option<usize>) -> &'a str {
    let kind = core.passes().get(child).map_or("", |p| p.kind.name());
    match mask {
        Some(m) => name(buf, format_args!("composite pass {child}: {kind}, masked by pass {m}")),
        None => name(buf, format_args!("composite pass {child}: {kind}")),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_kind_is_listed() {
        use crate::render::PassKind;
        for k in super::KINDS {
            assert!(!k.name().is_empty());
        }
        assert_eq!(super::KINDS.iter().filter(|&&k| k == PassKind::Root).count(), 1);
    }
}
