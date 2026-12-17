//! Paths covered exactly from their edges ([`sprig_paint::edges`]): a [`PATH`] instance over the rectangle its
//! program covers, the program in the stops. Nothing goes in the atlas, so a path stays sharp at any zoom and
//! through perspective, and one that changes (a morph) rewrites its program where it was when it fits.

use super::*;
use sprig_paint::edges;
use sprig_paint::vector::{Path, PathStyle, Transform};

/// The room a program is given past its length, as a share of it, for a patched path to be rewritten in place.
const PROGRAM_SLACK: usize = 4;

impl Build {
    /// Draws `path` covered from its edges; `false`, having drawn nothing, when it isn't (a mask is as sharp and
    /// not too big and the path isn't live, [`edges::covers`], a tile would read too many edges, or it's too big a program): it's
    /// drawn from a mask then.
    pub(crate) fn edge_path(&mut self, path: &Path, transform: &Transform, style: &PathStyle, brush: &Brush) -> bool {
        let xf = self.xf();
        let Some(bounds) = edges::bounds_through(path, transform) else {
            return false;
        };
        if !edges::covers(path, &xf, bounds) {
            return false;
        }
        let Some(prog) =
            edges::unit_of(&xf, transform, bounds).and_then(|unit| edges::program(path, transform, style, unit))
        else {
            return false;
        };
        if prog.is_empty() {
            // Always one instance, so a path that comes to draw something is patched in place.
            self.push_spare(1);
            return true;
        }
        let [x0, y0, x1, y1] = prog.bounds;
        let mut inst = Instance {
            kind: PATH,
            rect: [x0, y0, x1 - x0, y1 - y0],
            ..Instance::default()
        };
        if !self.path_brush(&mut inst, brush, transform) {
            self.push_spare(1);
            return true;
        }
        let (at, room) = self.program(&prog.stops);
        inst.aux0[0] = at as f32;
        inst.aux0[1] = room as f32;
        self.push(inst, prog.bounds);
        true
    }

    /// Paints a path's instance (a mask's [`GLYPH`] or a [`PATH`]) with `brush`: a gradient's matrix to unit space
    /// in radii and aux0.zw, its focal point and spread in aux1 (`path_paint` in paint.wgsl). `false` for a
    /// gradient that draws nothing through `transform`.
    pub(crate) fn path_brush(&mut self, inst: &mut Instance, brush: &Brush, transform: &Transform) -> bool {
        match brush {
            Brush::Solid(c) => inst.color = pack(*c),
            Brush::Gradient(g) => {
                let Some(u) = g.to_unit_through(transform) else {
                    return false;
                };
                inst.radii = [u[0], u[1], u[2], u[3]];
                inst.aux0[2..].copy_from_slice(&u[4..]);
                let [fx, fy] = g.focal.unwrap_or([0.0; 2]);
                let spread = match g.spread {
                    Spread::Pad => 0,
                    Spread::Reflect => 1,
                    Spread::Repeat => 2,
                };
                inst.aux1 = [fx.to_bits(), fy.to_bits(), u32::from(g.focal.is_some()), spread];
                (inst.stops, inst.flags) = self.stops(&g.stops);
            }
        }
        true
    }

    /// Where a program goes in the stops: its first stop and the room it has. A patched path whose program fits
    /// in the room its instance had is written over it (nothing, when it's the same), so a path that changes
    /// uploads only its program; otherwise it's appended, with room to grow.
    fn program(&mut self, prog: &[[f32; 2]]) -> (usize, usize) {
        let len = prog.len();
        let start = self.stops.len();
        self.stops.extend(prog.iter().map(|&[a, b]| StopRecord {
            offset: a,
            color: b.to_bits(),
        }));
        let old = self
            .patch
            .as_ref()
            .filter(|p| p.at < p.end)
            .and_then(|p| self.hot.get(p.at))
            .filter(|h| h.kind & KIND == PATH && h.more != 0)
            .and_then(|h| self.colds.get(h.more as usize))
            .map(|c| (c.aux0[0] as usize, c.aux0[1] as usize))
            .filter(|&(at, room)| len <= room && at + room <= start);
        if let Some((at, room)) = old {
            if bytemuck::cast_slice::<_, u32>(&self.stops[at..at + len])
                != bytemuck::cast_slice::<_, u32>(&self.stops[start..])
            {
                self.stops.copy_within(start.., at);
                self.stops_written.push(at..at + len);
            }
            self.stops.truncate(start);
            return (at, room);
        }
        let room = len + len / PROGRAM_SLACK;
        self.stops.resize(start + room, StopRecord { offset: 0.0, color: 0 });
        (start, room)
    }
}
