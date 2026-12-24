//! Paths covered exactly from their edges, as the GPU renderer covers them (paths.wgsl): the same program
//! ([`crate::paint::edges::program`]), made at the same scale, read per pixel by [`crate::paint::edges::coverage`].

use super::*;
use crate::paint::edges;

impl Raster {
    /// Draws `path` covered from its edges; `false`, having drawn nothing, when a mask is as sharp and not too
    /// big and the path isn't live ([`edges::covers`]) or it makes no program (it's drawn from a mask then, as the GPU renderer
    /// draws it).
    pub(crate) fn edge_path(&mut self, path: &Path, t: &Transform, style: &PathStyle, brush: &Brush) -> bool {
        let xf = self.xf();
        let Some(bounds) = edges::bounds_through(path, t) else {
            return false;
        };
        if !edges::covers(path, &xf, bounds) {
            return false;
        }
        let Some(prog) = edges::unit_of(&xf, t, bounds).and_then(|unit| edges::program(path, t, style, unit)) else {
            return false;
        };
        if prog.is_empty() {
            return true;
        }
        let gradient = match brush {
            Brush::Solid(_) => None,
            Brush::Gradient(g) => match g.to_unit_through(t) {
                Some(to_unit) => Some(PathGradient {
                    to_unit,
                    ..(**g).clone()
                }),
                // A gradient that draws nothing.
                None => return true,
            },
        };
        let c = match brush {
            Brush::Solid(c) => self.space.ink(premul(*c)),
            Brush::Gradient(_) => [0.0; 4],
        };
        let Some(reg) = self.region(prog.bounds) else {
            return true;
        };
        for y in reg.y0..reg.y1 {
            for x in reg.x0..reg.x1 {
                let l = local(&xf, x, y);
                let a = edges::coverage(&prog.stops, l, xf.axes(x, y));
                if a > 0.0 {
                    let color = match &gradient {
                        None => c,
                        Some(g) => self.space.ink(sample(&g.stops, g.t(l))),
                    };
                    self.put(x, y, color, a);
                }
            }
        }
        true
    }
}
