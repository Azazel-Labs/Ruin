//! Paths covered exactly from their edges, as the GPU renderer covers them (paths.wgsl): the same program
//! ([`crate::paint::edges::program`]), made at the same scale, read per pixel by [`crate::paint::edges::coverage`]
//! near its edges. A fill's rows are covered alike between those ([`FillRows`]); a stroke's tiles that no edge reaches are
//! passed over.

use super::ink::{CHUNK, Ink};
use super::*;
use crate::paint::edges::{self, FillRows, Flat, TileCover};

/// What a path's program is kept by: the path, its style, its transform and the scale it's made for.
pub(super) type ProgramKey = (vector::MaskKey, [u32; 3]);

/// The key of the program that `path`, drawn through `t` inside `xf`, is covered from: none when a mask is as sharp and not
/// too big nor nearly empty, and the path isn't live ([`edges::covers`], [`edges::sparse`]).
pub(super) fn key(path: &Path, t: &Transform, style: &PathStyle, xf: &Xf) -> Option<ProgramKey> {
    let bounds = edges::bounds_through(path, t)?;
    if !edges::covers(path, t, style, xf, bounds) && !edges::sparse(path, t, style, bounds) {
        return None;
    }
    let unit = edges::unit_of(xf, t, bounds)?;
    let place = [t[4].to_bits(), t[5].to_bits(), unit.to_bits()];
    Some((vector::mask_key(path, t, [0; 2], style), place))
}

/// Paths made into programs, kept while a page is drawn and for the next time. `None` for one that makes none.
#[derive(Clone, Default)]
pub(crate) struct Programs {
    made: SlimMap<ProgramKey, Option<Program>>,
    /// The stops they all have.
    stops: usize,
}

/// How many stops are kept from drawing to drawing, 8 MB of them.
const MOST_STOPS: usize = 1 << 20;

impl Programs {
    /// Starts over when there are many, before a drawing.
    pub(super) fn trim(&mut self) {
        if self.stops > MOST_STOPS {
            *self = Programs::default();
        }
    }

    pub(super) fn has(&self, key: &ProgramKey) -> bool {
        self.made.contains_key(key)
    }

    pub(super) fn keep(&mut self, key: ProgramKey, program: Option<Program>) {
        self.stops += program.as_ref().map_or(0, |p| p.prog.stops.len());
        self.made.insert(key, program);
    }
}

/// A path's program and its tiles ([`edges::PathProgram::tiles`]).
#[derive(Clone)]
pub(super) struct Program {
    prog: edges::PathProgram,
    tiles: Option<edges::TileGrid>,
}

impl Program {
    /// The program of `path`, drawn through `t`, that `key` keeps.
    pub(super) fn new(path: &Path, t: &Transform, style: &PathStyle, key: &ProgramKey) -> Option<Program> {
        let prog = edges::program(path, t, style, f32::from_bits(key.1[2]))?;
        Some(Program {
            tiles: prog.tiles(),
            prog,
        })
    }
}

impl Raster {
    /// Draws `path` covered from its edges, by the program that `key` keeps; `false`, having drawn nothing, when it makes
    /// none (it's drawn from a mask then, as the GPU renderer draws it).
    pub(super) fn edge_path(
        &mut self,
        path: &Path,
        t: &Transform,
        style: &PathStyle,
        key: ProgramKey,
        ink: &Ink<'_>,
    ) -> bool {
        let programs = Arc::clone(&self.programs);
        let kept = programs.made.get(&key);
        let fresh = match kept {
            Some(_) => None,
            None => Some(Program::new(path, t, style, &key)),
        };
        let made = fresh.as_ref().or(kept).expect("made");
        if let Some(program) = made {
            self.edges(program, ink);
        }
        let makes = made.is_some();
        if let Some(fresh) = fresh
            && !self.shared
        {
            drop(programs);
            Arc::make_mut(&mut self.programs).keep(key, fresh);
        }
        makes
    }

    #[inline(never)]
    fn edges(&mut self, Program { prog, tiles }: &Program, ink: &Ink<'_>) {
        if prog.is_empty() {
            return;
        }
        let Some(reg) = self.region(prog.bounds) else {
            return;
        };
        let xf = &self.xf();
        let (x0, y0) = (reg.x0, reg.y0);
        let flat = match xf.persp {
            None => Some(Flat::new(&prog.stops, xf.axes(x0, y0))),
            Some(_) => None,
        };
        let flat = match flat.map(FillRows::new) {
            Some(Ok(rows)) => return self.fill_rows(rows, reg, xf, ink),
            Some(Err(flat)) => Some(flat),
            None => None,
        };
        let covered = |x: usize, y: usize| match &flat {
            Some(flat) => flat.coverage(local(xf, x, y)),
            None => edges::coverage(&prog.stops, local(xf, x, y), xf.axes(x, y)),
        };
        let mut reached = tiles.as_ref().and_then(|g| Reached::new(g, xf));
        let all = [(reg.x1, TileCover::Edges)];
        for y in reg.y0..reg.y1 {
            let inside = self.inside(y, reg);
            let mut from = reg.x0;
            for &(to, cover) in reached.as_mut().map_or(&all[..], |r| r.row(y)) {
                let to = to.min(reg.x1);
                if from >= to {
                    continue;
                }
                let run = std::mem::replace(&mut from, to)..to;
                match cover {
                    TileCover::Outside => {}
                    TileCover::Inside => self.ink_flat(y, run, 1.0, ink, inside),
                    TileCover::Edges => self.ink_covered(y, run, ink, inside, |x| covered(x, y)),
                }
            }
        }
    }

    /// Fills `reg` with what `rows` covers of it, a row at a time: the pixels near an edge each as it's covered, and those
    /// between them as the first.
    fn fill_rows(&mut self, mut rows: FillRows<'_>, reg: Region, xf: &Xf, ink: &Ink<'_>) {
        let mut near = Vec::new();
        for y in reg.y0..reg.y1 {
            let inside = self.inside(y, reg);
            near.clear();
            near.extend_from_slice(rows.near(local(xf, reg.x0, y), reg.x1 - reg.x0));
            let covered = |x: usize| rows.flat.coverage(local(xf, x, y));
            let mut from = reg.x0;
            for edge in near
                .iter()
                .map(|r| reg.x0 + r.start..reg.x0 + r.end)
                .chain(std::iter::once(reg.x1..reg.x1))
            {
                if from < edge.start {
                    self.ink_flat(y, from..edge.start, covered(from), ink, inside);
                }
                from = edge.end;
                self.ink_covered(y, edge, ink, inside, covered);
            }
        }
    }

    /// Blends `ink` over pixels `run` of row `y`, covered as `covered` has each ([`Raster::ink_each`]).
    fn ink_covered(
        &mut self,
        y: usize,
        run: Range<usize>,
        ink: &Ink<'_>,
        inside: (usize, usize),
        covered: impl Fn(usize) -> f32,
    ) {
        let mut cov = [0.0; CHUNK];
        for x0 in run.clone().step_by(CHUNK) {
            let cov = &mut cov[..CHUNK.min(run.end - x0)];
            for (x, v) in (x0..).zip(cov.iter_mut()) {
                *v = covered(x);
            }
            self.ink_each(y, x0, cov, ink, inside);
        }
    }
}

/// A program's tiles in device pixels, seen upright: a chart's line reaches few of the tiles it's drawn over, and a big
/// shape covers most of its own whole. An edge is a pixel or more from a tile it doesn't reach, so a pixel whose center is
/// within rounding of their border is covered as its neighbor is.
struct Reached<'a> {
    tiles: &'a edges::TileGrid,
    /// From the tiles' coordinates to the device's: across, and down.
    across: [f32; 2],
    down: [f32; 2],
    /// The row of tiles `spans` are of.
    row: Option<usize>,
    /// Its tiles, those alike side by side as one: where each ends, from the start of the row on, in order.
    spans: Vec<(usize, TileCover)>,
}

impl<'a> Reached<'a> {
    /// `None` through a transform that turns or mirrors the tiles, or in perspective.
    fn new(tiles: &'a edges::TileGrid, xf: &Xf) -> Option<Reached<'a>> {
        let [a, b, c, d, e, f] = xf.fwd;
        if xf.persp.is_some() || b != 0.0 || c != 0.0 || !(a > 0.0 && d > 0.0) {
            return None;
        }
        Some(Reached {
            tiles,
            across: [a, e],
            down: [d, f],
            row: None,
            spans: Vec::new(),
        })
    }

    /// What the tiles at row `y` of pixels cover: where each stretch ends, and what of it.
    fn row(&mut self, y: usize) -> &[(usize, TileCover)] {
        let g = self.tiles;
        let [d, f] = self.down;
        let row = g.ys[1..].partition_point(|at| d * at + f <= y as f32 + 0.5);
        if self.row != Some(row) {
            self.row = Some(row);
            self.spans.clear();
            // The first pixel whose center is at or past the tile's end.
            let pixel = |at: f32| (self.across[0] * at + self.across[1] - 0.5).ceil().max(0.0) as usize;
            self.spans.push((pixel(g.xs[0]), TileCover::Outside));
            let covers = g.covers.chunks(g.cols).nth(row).unwrap_or(&[]);
            for (&cover, &end) in covers.iter().zip(&g.xs[1..]) {
                match self.spans.last_mut() {
                    Some(last) if last.1 == cover => last.0 = pixel(end),
                    _ => self.spans.push((pixel(end), cover)),
                }
            }
        }
        &self.spans
    }
}

#[cfg(test)]
mod tests;
