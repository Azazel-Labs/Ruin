//! What a scissor rectangle keeps of another.

/// Where scissor rectangles `a` and `b` (x, y, width, height) meet, if they do.
pub(crate) fn meet(a: (u32, u32, u32, u32), b: (u32, u32, u32, u32)) -> Option<(u32, u32, u32, u32)> {
    let (x0, y0) = (a.0.max(b.0), a.1.max(b.1));
    let (x1, y1) = ((a.0 + a.2).min(b.0 + b.2), (a.1 + a.3).min(b.1 + b.3));
    (x1 > x0 && y1 > y0).then(|| (x0, y0, x1 - x0, y1 - y0))
}

/// `scissor` kept inside the root target when it's for the root (`target` 0): the root's frame is the list's
/// bounds when no view was set, and they can run past a target smaller than the page. `None` when nothing is left.
pub(crate) fn keep_to(scissor: [u32; 4], target: usize, root: wgpu::Extent3d) -> Option<[u32; 4]> {
    let [x, y, mut w, mut h] = scissor;
    if target == 0 {
        w = w.min(root.width.saturating_sub(x));
        h = h.min(root.height.saturating_sub(y));
    }
    (w > 0 && h > 0).then_some([x, y, w, h])
}
