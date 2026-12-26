//! Layers' memory, kept for the next ([`Raster::spare`]) with where in it isn't transparent: a layer opened in it
//! clears only those pixels inside the limit, not the whole limit, so a small layer on a big page costs little.

use super::*;

/// A layer's memory and where in it pixels may not be transparent: none when it's all transparent. Every pixel
/// outside it is transparent, inside the limit and out.
pub(crate) type Memory = (Vec<[f32; 4]>, Option<Region>);

/// `written` grown to hold `r`, when `r` holds any pixel.
pub(crate) fn add(written: Option<Region>, r: Region) -> Option<Region> {
    match r.x0 < r.x1 && r.y0 < r.y1 {
        true => Region::union(written, Some(r)),
        false => written,
    }
}

impl Raster {
    /// A clear layer's memory: transparent within the limit (nothing draws outside it), and where it may not be
    /// transparent still, outside the limit, when what was drawn in it before reached past it.
    pub(crate) fn new_layer(&mut self) -> Memory {
        let (w, l) = (self.w, self.limit);
        match self.spare.pop() {
            Some((mut px, written)) if px.len() == w * self.h => {
                let Some(r) = written else {
                    return (px, None);
                };
                if let Some(c) = r.meet(l) {
                    for y in c.y0..c.y1 {
                        px[y * w + c.x0..y * w + c.x1].fill([0.0; 4]);
                    }
                }
                (px, (!l.holds(r)).then_some(r))
            }
            _ => (vec![[0.0; 4]; w * self.h], None),
        }
    }

    /// A layer's memory as it was left, not cleared: for what writes each pixel before reading it.
    pub(crate) fn scratch(&mut self) -> Memory {
        let len = self.w * self.h;
        match self.spare.pop() {
            Some((px, written)) if px.len() == len => (px, written),
            _ => (vec![[0.0; 4]; len], None),
        }
    }

    /// Keeps memory for the next layer, `written` where it may not be transparent.
    pub(crate) fn give(&mut self, (px, written): Memory) {
        #[cfg(test)]
        transparent_outside(&px, self.w, written);
        self.spare.push((px, written));
    }

    /// Keeps a closed layer's memory for the next.
    pub(crate) fn keep(&mut self, layer: Layer) {
        self.give((layer.px, layer.written.get()));
        if let LayerMask::Masked { px, written, .. } = layer.mask {
            self.give((px, written));
        }
    }

    /// Notes that pixels `r` of the innermost layer may no longer be transparent.
    pub(crate) fn wrote(&self, r: Region) {
        if let Some(top) = self.layers.last() {
            top.written.set(add(top.written.get(), r));
        }
    }
}

/// Fails unless every pixel of `px`, rows `w` long, outside `written` is transparent, bit for bit.
#[cfg(test)]
fn transparent_outside(px: &[[f32; 4]], w: usize, written: Option<Region>) {
    for (i, p) in px.iter().enumerate() {
        let (x, y) = (i % w, i / w);
        let inside = written.is_some_and(|r| r.x0 <= x && x < r.x1 && r.y0 <= y && y < r.y1);
        assert!(
            inside || p.iter().all(|v| v.to_bits() == 0),
            "pixel ({x}, {y}) of a layer's memory is {p:?}, outside {written:?}"
        );
    }
}
