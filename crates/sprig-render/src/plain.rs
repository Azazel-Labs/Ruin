//! Plain clips: the clip records that can't cut anything drawn in them, which the shader then skips.
//!
//! What's drawn in a clip is drawn only inside its bounds (`sprig_vertex` in paint.wgsl clamps each quad to its
//! clip's bounds, rounded out to whole pixels), and a clip's bounds lie inside those around it. A clip whose
//! rectangle has whole-pixel edges in device pixels, no corners, and bounds inside that rectangle therefore covers
//! every pixel drawn in it wholly: its coverage is exactly 1 there, whatever the transform of what's drawn. Such a
//! clip is marked [`PLAIN`], with [`FADES`] beside it, so the shader passes it over as it does a fade's record
//! (nothing's `alpha` names it, so it's never read as one). The view's origin must be whole too: the shader's
//! pixels are page pixels from it.
//!
//! A plain clip stays plain only while what it was worked out from stays: its rectangle and transform, its bounds,
//! and the view. A patch that moves transforms works the clips inside out again ([`RenderCore::move_clips`]), a
//! splice marks the clips it adds, and a view whose origin stops or starts being whole marks them all again.

use super::*;

/// [`ClipRecord::flags`]' mark of a clip that can't cut what's drawn in it (see the module): it has [`FADES`]
/// too, so the shader skips it. The shader doesn't read this bit.
pub(crate) const PLAIN: u32 = 4;

/// The largest whole number an f32 holds with whole numbers past it: coordinates past it aren't exact.
const EXACT: f32 = 8_388_608.0;

impl ClipRecord {
    /// Whether it fades rather than clips: a fade's record, or one that ends the fades around it, but not a plain
    /// clip.
    #[inline]
    pub(crate) fn fades(&self) -> bool {
        self.flags & (FADES | PLAIN) == FADES
    }
}

fn whole(v: f32) -> bool {
    v.fract() == 0.0 && v.abs() < EXACT
}

/// Whether clip `c`, with transforms `info`, covers whatever's drawn in it wholly, when the view's origin is whole
/// (`whole_view`).
pub(crate) fn is_plain(c: &ClipRecord, info: &[XfInfo], whole_view: bool) -> bool {
    // A clip (not a fade, nor one whose corners a transition changes) with no corners, and no clip path.
    if !whole_view || (c.flags != 0 && c.flags != FADES | PLAIN) || c.radii != [0.0; 4] {
        return false;
    }
    if !c.rect.iter().all(|&v| whole(v)) {
        return false;
    }
    let (dx, dy) = match c.xform as usize {
        0 => (0.0, 0.0),
        k => {
            // A transition rewrites the transforms it moves each frame, with the clips' bounds as they are.
            let mut x = k;
            while x != 0 {
                if info[x].moving {
                    return false;
                }
                x = info[x].parent as usize;
            }
            let xf = xf_at(info, k);
            if !xf.moves_only() {
                return false;
            }
            (xf.fwd[4], xf.fwd[5])
        }
    };
    if !whole(dx) || !whole(dy) {
        return false;
    }
    let [x, y, w, h] = c.rect;
    let device = [x + dx, y + dy, x + w + dx, y + h + dy];
    if !device.iter().all(|&v| whole(v)) {
        return false;
    }
    let b = c.bounds;
    is_empty(b) || (b[0] >= device[0] && b[1] >= device[1] && b[2] <= device[2] && b[3] <= device[3])
}

/// Whether a view at `origin` has whole page pixels at its pixels.
pub(crate) fn whole_origin(view: Option<((u32, u32), (f32, f32))>) -> bool {
    view.is_none_or(|(_, (x, y))| whole(x) && whole(y))
}

/// Marks clip `k` [`PLAIN`] or not, as [`is_plain`] finds: whether it changed.
pub(crate) fn mark_plain(clips: &mut [ClipRecord], k: usize, info: &[XfInfo], whole_view: bool) -> bool {
    let c = &mut clips[k];
    let flags = match (is_plain(c, info, whole_view), c.flags) {
        (true, _) => FADES | PLAIN,
        (false, f) if f == FADES | PLAIN => 0,
        (false, f) => f,
    };
    let changed = flags != c.flags;
    c.flags = flags;
    changed
}

impl RenderCore {
    /// Marks clips `from..` plain or not (record 0 is the page's, and stays as it is), as the view is now.
    pub(crate) fn mark_plain_clips(&mut self, from: usize) {
        for k in from.max(1)..self.cpu_clips.len() {
            mark_plain(&mut self.cpu_clips, k, &self.xf_info, self.plain_view);
        }
    }

    /// After the view changed: marks every clip again, and writes those that changed, if the view's origin stopped
    /// or started being whole. Returns whether it did.
    pub(crate) fn view_moved(&mut self) -> bool {
        let whole = whole_origin(self.view);
        if whole == self.plain_view {
            return false;
        }
        self.plain_view = whole;
        for k in 1..self.cpu_clips.len() {
            if mark_plain(&mut self.cpu_clips, k, &self.xf_info, whole) {
                self.write(Src::Clips, k..k + 1);
            }
        }
        true
    }
}
