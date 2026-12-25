//! 3D transforms seen in perspective on the CPU ([`Cmd::PushProjection`]). Most draw directly: the projection is
//! the transform what's inside is drawn through ([`Xf::project`]), each pixel taken back through its inverse. One
//! [`crate::paint::projection_layers`] puts in a layer draws what's inside into a layer as it would without the
//! projection, under the transforms around it, and the layer is shown through the projection, each page pixel
//! reading the layer where the projection takes it from (bilinearly, transparent outside the page), through the
//! clips and fade around. The GPU renderer does the same; this is what it's held to.

use super::*;
use crate::paint::vector::{self, Projective};

/// What a projection's layer set aside while it's open: what it's shown through, from page pixels to where
/// what's inside was drawn, and the clips, fade, limit and drawn region around it.
pub(crate) struct ProjectionLayer {
    /// From a page pixel to the layer's: `None` for one that shows nothing (flattened edge-on).
    from_page: Option<Projective>,
    clips: Vec<Clip>,
    alpha: f32,
    limit: Region,
    drawn: Option<Region>,
}

/// [`vector::projection_from_page`] under `xf`: `None` for a transform that flattens everything.
pub(crate) fn from_page(xf: &Xf, h: &Projective) -> Option<Projective> {
    if xf.scale <= 0.0 {
        return None;
    }
    vector::projection_from_page(&xf.fwd, &xf.inv, h)
}

/// Premultiplied `px` (a `w` by `h` page) at `(x, y)`, bilinearly between the four pixels around, those outside
/// the page transparent: as paint.wgsl's projected layer reads its pass.
pub(crate) fn sample(px: &[[f32; 4]], w: usize, h: usize, x: f32, y: f32) -> [f32; 4] {
    let (sx, sy) = (x - 0.5, y - 0.5);
    let (fx, fy) = (sx.floor(), sy.floor());
    let (tx, ty) = (sx - fx, sy - fy);
    let at = |i: f32, j: f32| -> [f32; 4] {
        if i < 0.0 || j < 0.0 || i >= w as f32 || j >= h as f32 {
            return [0.0; 4];
        }
        px[j as usize * w + i as usize]
    };
    let lerp = |a: [f32; 4], b: [f32; 4], t: f32| std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t);
    let top = lerp(at(fx, fy), at(fx + 1.0, fy), tx);
    let bottom = lerp(at(fx, fy + 1.0), at(fx + 1.0, fy + 1.0), tx);
    lerp(top, bottom, ty)
}

/// How an open projection is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Opened {
    /// Through its transform.
    Direct,
    /// Into a layer shown through it.
    Layer,
    /// Passed over, while finding where a change reaches: what's inside may show anywhere.
    Skipped,
}

impl Raster {
    /// Whether the next projection is drawn into a layer.
    pub(crate) fn next_projection_layered(&self) -> bool {
        self.projection_plan.get(self.projection_next).copied().unwrap_or(false)
    }

    /// Opens projection `h`, as planned.
    pub(crate) fn open_projection(&mut self, h: &Projective) {
        if self.next_projection_layered() {
            self.projection_next += 1;
            self.projections_open.push(Opened::Layer);
            self.layered_open += 1;
            self.push_projection(h);
        } else {
            self.projection_next += 1;
            self.projections_open.push(Opened::Direct);
            let xf = self.xf().project(h);
            self.xfs.push(xf);
        }
    }

    /// Passes over the next projection, drawn into a layer, until it closes.
    pub(crate) fn skip_projection(&mut self) {
        self.projection_next += 1;
        self.projections_open.push(Opened::Skipped);
        self.layered_open += 1;
    }

    /// Closes the innermost projection.
    pub(crate) fn close_projection(&mut self) {
        match self.projections_open.pop() {
            Some(Opened::Direct) => {
                if self.xfs.len() > 1 {
                    self.xfs.pop();
                }
            }
            Some(Opened::Layer) => {
                self.layered_open -= 1;
                self.pop_projection();
            }
            Some(Opened::Skipped) => self.layered_open -= 1,
            None => {}
        }
    }

    pub(crate) fn push_projection(&mut self, h: &Projective) {
        let from_page = from_page(&self.xf(), h);
        // What's inside isn't cut by the clips around (they cut what it comes to on the page) nor limited to
        // where the page changes (what it comes to there may be drawn anywhere).
        let clips = std::mem::take(&mut self.clips);
        let alpha = std::mem::replace(&mut self.alpha, 1.0);
        let drawn = self.drawn.replace(None);
        let limit = std::mem::replace(&mut self.limit, Region::all(self.w, self.h));
        let (px, written) = self.new_layer();
        self.layers.push(Layer {
            px,
            written: std::cell::Cell::new(written),
            opacity: 1.0,
            blend: BlendMode::Normal,
            mask: LayerMask::None,
            filter: None,
            projection: Some(Box::new(ProjectionLayer {
                from_page,
                clips,
                alpha,
                limit,
                drawn,
            })),
        });
    }

    /// Closes the innermost projection: shows its layer through it.
    pub(crate) fn pop_projection(&mut self) {
        if self.layers.len() < 2 || !matches!(self.layers.last(), Some(l) if l.projection.is_some()) {
            return;
        }
        let mut top = self.layers.pop().expect("a projection's layer");
        let p = top.projection.take().expect("a projection");
        (self.clips, self.alpha, self.limit) = (p.clips, p.alpha, p.limit);
        let inside = self.drawn.replace(p.drawn);
        if let (Some(area), Some(m)) = (inside, p.from_page)
            && let Some(to_page) = vector::invert_projective(&m)
        {
            let r = [area.x0 as f32, area.y0 as f32, area.x1 as f32, area.y1 as f32];
            if let Some(b) = vector::projective_bounds(&to_page, r)
                && let Some(out) = self.device_region(b)
            {
                let (w, h, alpha) = (self.w, self.h, self.alpha);
                for y in out.y0..out.y1 {
                    for x in out.x0..out.x1 {
                        let Some([sx, sy]) = vector::project(&m, [x as f32 + 0.5, y as f32 + 0.5]) else {
                            continue;
                        };
                        let c = sample(&top.px, w, h, sx, sy);
                        if c[3] > 0.0 {
                            let cov = alpha * self.clip_coverage(x, y);
                            if cov > 0.0 {
                                blend(&mut self.layers.last_mut().expect("base layer").px[y * w + x], c, cov);
                            }
                        }
                    }
                }
            }
        }
        self.keep(top);
    }
}
