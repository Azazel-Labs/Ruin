//! Scrolling by moving pixels: when a transform that changed moved what it holds by whole pixels, and nothing
//! else changed but what's in it or after it, the pixels it drew are moved in the last drawing, and only what that
//! leaves out is drawn again.
//!
//! What it holds draws the same pixels, moved, when it's drawn through whole-pixel moves alone, exactly: a box of
//! one color at coordinates that move exactly ([`exact`]), or glyphs from their masks, which land on whole pixels
//! ([`Raster::mask`]). The rest of what's in it, what changed in it, and what's drawn after it, is drawn again where
//! it was, where it was moved to and where it is. What's under it, where the pixels move from and to, must be one
//! color, painted over whole by one box ([`Raster::cover`]) or the canvas, and the clips around it must cover those
//! pixels whole ([`Whole`]).

use std::sync::{Mutex, PoisonError};

use crate::jobs::Jobs;

use super::*;

/// Where a transform put what it holds, as drawn last: its translation, when it only moves, and the drawing.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Placed {
    drawing: u32,
    at: Option<[f32; 2]>,
}

/// Notes where the transform `i`, just opened in `r`, puts what it holds, in `drawing`.
pub(super) fn place(placed: &mut [Placed], i: usize, r: &Raster, drawing: u32) {
    let xf = r.xf();
    placed[i] = Placed {
        drawing,
        at: xf.moves_only().then_some([xf.fwd[4], xf.fwd[5]]),
    };
}

/// The fewest pixels worth moving rather than drawing again.
const LEAST_MOVED: usize = 16 * 1024;

/// Coordinates below this move by whole pixels exactly, and stay whole.
const WHOLE_LIMIT: f32 = 4_194_304.0;

/// A transform that may have moved what it holds by whole pixels, found while working out what changed.
#[derive(Debug)]
pub(super) struct Shift {
    /// The transform, and the command that closes it (or the list's end).
    t: usize,
    close: usize,
    /// How far it moved, once it's opened.
    d: Option<(isize, isize)>,
    /// The pixels the clips around it cover whole, before and after it moved.
    view: Region,
    /// For each group open inside it, whether what's in it changed on its own or is clipped inside it.
    open: Vec<bool>,
    /// Where what it holds that moved with it drew, and draws.
    was: Option<Region>,
    now: Option<Region>,
}

impl Shift {
    /// The transform that may have moved what it holds: the first of `list`'s commands that changed, if it's a
    /// transform that only moved, last drawing (`placed` from `drawing`). It keeps `open`, cleared, until
    /// [`Shift::recycle`].
    pub(super) fn find(
        list: &DisplayList,
        changed: &[bool],
        (placed, drawing): (&[Placed], u32),
        open: &mut Vec<bool>,
    ) -> Option<Shift> {
        let t = changed.iter().position(|&c| c)?;
        if !matches!(list.cmds[t], Cmd::PushTransform(_)) || placed.get(t)?.drawing != drawing.wrapping_sub(1) {
            return None;
        }
        placed[t].at?;
        let mut depth = 0usize;
        let mut close = list.cmds.len();
        for (i, cmd) in list.cmds.iter().enumerate().skip(t) {
            if opens(cmd) {
                depth += 1;
            } else if closes(cmd) {
                depth -= 1;
                if depth == 0 {
                    close = i;
                    break;
                }
            }
        }
        Some(Shift {
            t,
            close,
            d: None,
            view: Region::NONE,
            open: {
                open.clear();
                std::mem::take(open)
            },
            was: None,
            now: None,
        })
    }

    /// Notes command `i`, as `r` draws it ([`Raster::cmd`] done), which `changed` on its own: the transform, which
    /// it works out how far moved, or a group opening or closing inside it. False if it can't be scrolled.
    pub(super) fn note(&mut self, i: usize, cmd: &Cmd, changed: bool, r: &Raster, placed: &[Placed]) -> bool {
        if i == self.t {
            let xf = r.xf();
            let (Some([e0, f0]), true) = (placed[i].at, xf.moves_only()) else {
                return false;
            };
            let (dx, dy) = (
                f64::from(xf.fwd[4]) - f64::from(e0),
                f64::from(xf.fwd[5]) - f64::from(f0),
            );
            if dx.fract() != 0.0 || dy.fract() != 0.0 || (dx, dy) == (0.0, 0.0) || dx.abs().max(dy.abs()) > 65_536.0 {
                return false;
            }
            let d = (dx as isize, dy as isize);
            self.d = Some(d);
            // The pixels every clip around it covers whole, before and after.
            let mut view = Region::all(r.w, r.h);
            for clip in &r.clips {
                let Whole::Rect(w) = clip.whole else { return false };
                match view.meet(w) {
                    Some(v) => view = v,
                    None => return false,
                }
            }
            match moved(view, d).and_then(|m| m.meet(view)) {
                Some(v) => self.view = v,
                None => return false,
            }
        } else if i > self.t && i < self.close {
            if opens(cmd) {
                let clips = matches!(cmd, Cmd::PushClip(_) | Cmd::PushClipPath(_));
                let apart = self.open.last().copied().unwrap_or(false);
                self.open.push(apart || changed || clips);
            } else if closes(cmd) {
                self.open.pop();
            }
        }
        true
    }

    /// Whether `cmd`, command `i`, which changed (on its own, if `changed`), draws in the view what it drew,
    /// moved, drawn through `xf`: it's in the transform, not changed or clipped inside it, and draws whole-pixel
    /// moves exactly, and where it drew (`before`) moved is where it draws (`after`), in the view (outside it, the
    /// clips cut it). Those pixels are moved, not drawn again.
    pub(super) fn moves(
        &mut self,
        i: usize,
        cmd: &Cmd,
        changed: bool,
        xf: &Xf,
        [before, after]: [Option<Region>; 2],
    ) -> bool {
        let Some(d) = self.d else { return false };
        if i <= self.t || i >= self.close || changed || self.open.last().copied().unwrap_or(false) {
            return false;
        }
        let [_, _, _, _, e, f] = xf.fwd;
        if !xf.whole_pixels() || e.abs() >= WHOLE_LIMIT || f.abs() >= WHOLE_LIMIT {
            return false;
        }
        let exact = match cmd {
            // From masks, which are on whole pixels, or from fields, read at the same places in them.
            Cmd::Glyphs { .. } => true,
            Cmd::Fill {
                shape,
                paint: Paint::Solid(_),
                joins,
            } => {
                let r = shape.rect;
                *joins == [false; 4]
                    && [r.x, r.y, r.right(), r.bottom()]
                        .iter()
                        .chain(&shape.radii)
                        .all(|&v| exact(v))
            }
            _ => false,
        };
        let seen = |b: Option<Region>| b.and_then(|b| b.meet(self.view));
        if !exact || seen(before.and_then(|b| moved(b, d))) != seen(after) {
            return false;
        }
        self.was = Region::union(self.was, before);
        self.now = Region::union(self.now, after);
        true
    }

    /// `b` where the pixels moved to, if they did: pixels only move in the view, so what's past it (and the image's
    /// edge) has none.
    pub(super) fn moved(&self, b: Region) -> Option<Region> {
        moved(b, self.d?)?.meet(self.view)
    }

    /// Where to move pixels to, and how far, once every command that changed is noted ([`Shift::moves`]), adding
    /// to `rects` what's to be drawn again besides: what moved, where it isn't moved to, and what's after it,
    /// where it was moved to. Adds all that moved to `rects` instead, if it can't be scrolled.
    pub(super) fn finish(
        &self,
        list: &DisplayList,
        (bounds, covers): (&[Option<Region>], &[Option<Region>]),
        rects: &mut Vec<Region>,
    ) -> Option<(Region, (isize, isize))> {
        let to = self.to(list, bounds, covers);
        let Some(to) = to else {
            rects.extend(self.was);
            rects.extend(self.now);
            return None;
        };
        let d = self.d?;
        // What's after it, where it draws and where the pixels it drew are moved to.
        for (i, cmd) in list.cmds.iter().enumerate().skip(self.close + 1) {
            if let (true, Some(b)) = (draws(cmd), bounds[i]) {
                rects.extend(b.meet(to));
                rects.extend(moved(b, d).and_then(|b| b.meet(to)));
            }
        }
        // What moved, where it isn't moved to.
        if let Some(all) = Region::union(self.was, self.now) {
            rects.extend(minus(all, to));
        }
        Some((to, d))
    }

    /// What it kept from [`Shift::find`], to keep for the next.
    pub(super) fn recycle(self) -> Vec<bool> {
        self.open
    }

    /// Where pixels are moved to, if anywhere: where both what moved is, moved, and the view is, before and after,
    /// over what's one color.
    fn to(&self, list: &DisplayList, bounds: &[Option<Region>], covers: &[Option<Region>]) -> Option<Region> {
        let d = self.d?;
        let all = Region::union(self.was.and_then(|w| moved(w, d)), self.now)?;
        let to = self.view.meet(all)?;
        if to.area() < LEAST_MOVED {
            return None;
        }
        // Under it, where pixels move from and to: one box of one color (or the canvas), nothing over it.
        let from = moved_back(to, d)?;
        let both = Region::union(Some(to), Some(from))?;
        for i in (0..self.t).rev() {
            if !draws(&list.cmds[i]) || !bounds[i].is_some_and(|b| b.meets(both)) {
                continue;
            }
            return covers[i].filter(|c| c.holds(both)).map(|_| to);
        }
        Some(to)
    }
}

/// Whether `v` is a multiple of 1/256 small enough that moving it by whole pixels below [`WHOLE_LIMIT`] is exact.
fn exact(v: f32) -> bool {
    let s = v * 256.0;
    v.abs() < 16_384.0 && s as i32 as f32 == s
}

/// `b` moved by `d`, cut to the pixels below `usize`'s.
fn moved(b: Region, (dx, dy): (isize, isize)) -> Option<Region> {
    let at = |v: usize, by: isize| v.checked_add_signed(by);
    let r = Region {
        x0: at(b.x0, dx).unwrap_or(0),
        y0: at(b.y0, dy).unwrap_or(0),
        x1: at(b.x1, dx)?,
        y1: at(b.y1, dy)?,
    };
    (r.x0 < r.x1 && r.y0 < r.y1).then_some(r)
}

fn moved_back(b: Region, (dx, dy): (isize, isize)) -> Option<Region> {
    moved(b, (-dx, -dy))
}

/// The pixels of `a` that aren't `b`'s, in up to four rectangles.
fn minus(a: Region, b: Region) -> impl Iterator<Item = Region> {
    let parts = match a.meet(b) {
        None => [Some(a), None, None, None],
        Some(b) => [
            Region { y1: b.y0, ..a },
            Region { y0: b.y1, ..a },
            Region {
                y0: b.y0,
                y1: b.y1,
                x1: b.x0,
                ..a
            },
            Region {
                y0: b.y0,
                y1: b.y1,
                x0: b.x1,
                ..a
            },
        ]
        .map(|r| (r.x0 < r.x1 && r.y0 < r.y1).then_some(r)),
    };
    parts.into_iter().flatten()
}

/// The fewest bytes worth moving on several threads.
const LEAST_THREADED: usize = 256 * 1024;
/// The most bands of rows moved at once.
const MOST_BANDS: usize = 32;

/// Moves the pixels of `image` that are `d` from `to` to `to`, on `jobs`' threads, in bands of rows: the rows a
/// band reads that another band writes are kept in `spare` first.
pub(crate) fn shift(jobs: &dyn Jobs, image: &mut Image, to: Region, (dx, dy): (isize, isize), spare: &mut Vec<u8>) {
    let stride = image.width as usize * 4;
    let (x0, len) = (to.x0 * 4, (to.x1 - to.x0) * 4);
    let sx = to.x0.checked_add_signed(-dx).expect("moved from the image") * 4;
    let rows = to.y1 - to.y0;
    let count = match rows * len >= LEAST_THREADED {
        true => jobs.threads().min(rows / 8).clamp(1, MOST_BANDS),
        false => 1,
    };
    let per = rows.div_ceil(count);
    let count = rows.div_ceil(per);
    let from = |y: usize| y.checked_add_signed(-dy).expect("moved from the image");
    // The rows of band `k` read from where another band writes: a run of them, kept in `spare` first.
    let kept = |k: usize| {
        let (a, e) = (to.y0 + k * per, (to.y0 + (k + 1) * per).min(to.y1));
        // Those read from `to` (`lo..hi`) but not from the band itself, which is `dy` up or down: one run.
        let (lo, hi) = (
            a.max(to.y0.saturating_add_signed(dy)),
            e.min(to.y1.saturating_add_signed(dy)),
        );
        let (lo, hi) = match dy >= 0 {
            true => (lo, hi.min(a.saturating_add_signed(dy))),
            false => (lo.max(e.saturating_add_signed(dy)), hi),
        };
        match lo < hi {
            true => (lo, hi - lo),
            false => (a, 0),
        }
    };
    // Where each band's kept rows start in `spare`.
    let start = |k: usize| (0..k).map(|j| kept(j).1 * len).sum::<usize>();
    let total = start(count);
    spare.clear();
    spare.resize(total, 0);
    {
        let pixels = &image.pixels;
        let mut chunks: [Mutex<&mut [u8]>; MOST_BANDS] = std::array::from_fn(|_| Mutex::default());
        let mut rest = spare.as_mut_slice();
        for (k, at) in chunks.iter_mut().enumerate().take(count) {
            let (chunk, more) = rest.split_at_mut(kept(k).1 * len);
            *at.get_mut().unwrap_or_else(PoisonError::into_inner) = chunk;
            rest = more;
        }
        jobs.run(count, &|k| {
            let mut chunk = chunks[k].lock().unwrap_or_else(PoisonError::into_inner);
            let (first, n) = kept(k);
            for (j, y) in (first..first + n).enumerate() {
                let s = from(y) * stride + sx;
                chunk[j * len..(j + 1) * len].copy_from_slice(&pixels[s..s + len]);
            }
        });
    }
    let (top, rest) = image.pixels.split_at_mut(to.y0 * stride);
    let (middle, bottom) = rest.split_at_mut(rows * stride);
    let (top, bottom, spare) = (&*top, &*bottom, &*spare);
    let mut bands: [Mutex<&mut [u8]>; MOST_BANDS] = std::array::from_fn(|_| Mutex::default());
    for (at, band) in bands.iter_mut().zip(middle.chunks_mut(per * stride)) {
        *at.get_mut().unwrap_or_else(PoisonError::into_inner) = band;
    }
    jobs.run(count, &|k| {
        let mut band = bands[k].lock().unwrap_or_else(PoisonError::into_inner);
        let (a, e) = (to.y0 + k * per, (to.y0 + (k + 1) * per).min(to.y1));
        let (first, n) = kept(k);
        let begin = start(k);
        let mut put = |y: usize| {
            let at = (y - a) * stride + x0;
            let s = from(y);
            if (first..first + n).contains(&y) {
                let j = begin + (y - first) * len;
                band[at..at + len].copy_from_slice(&spare[j..j + len]);
            } else if (a..e).contains(&s) {
                let j = (s - a) * stride + sx;
                band.copy_within(j..j + len, at);
            } else if s < to.y0 {
                band[at..at + len].copy_from_slice(&top[s * stride + sx..s * stride + sx + len]);
            } else {
                let j = (s - to.y1) * stride + sx;
                band[at..at + len].copy_from_slice(&bottom[j..j + len]);
            }
        };
        // Rows read from below are read before they're written, top down; from above, bottom up.
        match dy <= 0 {
            true => (a..e).for_each(&mut put),
            false => (a..e).rev().for_each(&mut put),
        }
    });
}
