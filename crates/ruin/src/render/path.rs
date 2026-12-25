//! Paths covered exactly from their edges ([`ruin::paint::edges`]): a [`PATH`] instance over the rectangle its
//! program covers, the program in the stops. Nothing goes in the atlas, so a path stays sharp at any zoom and
//! through perspective, and one that changes (a morph) rewrites its program where it was when it fits.

use std::collections::HashMap;

use super::stats::{clip_holds, moved_by};
use super::*;
use crate::paint::edges;
use crate::paint::vector::{self, Path, PathStyle, Transform};

/// The room a program is given past its length, as a share of it, for a patched path to be rewritten in place.
const PROGRAM_SLACK: usize = 4;

/// The most pieces a mask is cut in around the corners of the clips it's in ([`Build::clip_cuts`]).
const MAX_CLIP_PIECES: usize = 32;

/// The fewest device pixels a mask's pieces must pass their clips whole over for it to be cut around them.
const CLIP_CUT_PIXELS: f32 = 4096.0;

/// A stretch of a band across a mask cut around its clips: where it starts and ends, and whether it passes them.
type Span = (f32, f32, bool);

impl Build {
    /// Draws `path` covered from its edges; `false`, having drawn nothing, when it isn't (a mask is as sharp and
    /// not too big nor nearly empty, and the path isn't live, [`edges::covers`] and [`edges::sparse`]; a tile would
    /// read too many edges; or it's too big a program): it's drawn from a mask then.
    /// Inside a transform a transition or an animation moves that magnifies it at any time, it's covered from its
    /// edges all along: only the transform's record is rewritten as it runs, so a mask would be stretched.
    /// Past the masks a build may draw ([`Build::path_texels`]), it's covered from its edges where a mask would do
    /// too.
    pub(crate) fn edge_path(&mut self, path: &Path, transform: &Transform, style: &PathStyle, brush: &Brush) -> bool {
        let xf = self.xf();
        let Some(bounds) = edges::bounds_through(path, transform) else {
            return false;
        };
        let units = self.units();
        self.mark_motion_paths();
        let snap = !matches!(units, edges::Units::Drawn);
        let covered = || edges::covers(path, &xf, bounds) || edges::sparse(path, transform, style, bounds);
        if !snap && self.index < self.edges_from && !covered() {
            self.path_texels += (bounds[2] - bounds[0]) * (bounds[3] - bounds[1]);
            if self.path_texels > self.path_budget {
                self.edges_from = self.index + 1;
            }
            return false;
        }
        let Some((unit, coarser)) = units.unit(&xf, transform, bounds) else {
            return false;
        };
        // Its program, or that it has none, holds for some scales: made for a zoomed transform's cut or a power of
        // two, those a build makes the same one for; otherwise those it covers as one made again would, within
        // rounding.
        if snap {
            self.keep_edge_scales(&units, coarser);
        } else {
            let [lo, hi] = edges::PROGRAM_SCALES;
            self.keep_scales(lo, hi);
        }
        let Some(prog) = self.programs.get(path, transform, style, unit) else {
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
        let pieces = match brush {
            // A gradient's pieces read the program everywhere: where it covers tiles whole, a plain fill can't
            // carry the gradient, and the gradient is the same at a pixel in any piece.
            _ if xf.persp.is_some() => None,
            b => {
                // A straight line's fill is antialiased by the pixel along each axis: only through a transform that
                // keeps its sides level and upright.
                let [_, tb, tc, ..] = vector::concat(&xf.fwd, transform);
                // One the clock scales may turn too.
                let solid = matches!(b, Brush::Solid(_));
                let level = tb == 0.0 && tc == 0.0 && !matches!(units, edges::Units::Motion(_));
                program_pieces(&prog, unit, solid, solid && level)
            }
        };
        let Some(pieces) = pieces else {
            self.push(inst, prog.bounds);
            return true;
        };
        let first = self.placed();
        for piece in &pieces {
            let [x0, y0, x1, y1] = piece.rect;
            let rect = [x0, y0, x1 - x0, y1 - y0];
            if let Some((r, joins)) = piece.line {
                // A straight line alone in the piece, as a plain fill of its body: joined where the piece cuts it.
                let mut fill = Instance {
                    kind: FILL,
                    rect: [r[0], r[1], r[2] - r[0], r[3] - r[1]],
                    color: inst.color,
                    ..Instance::default()
                };
                fill.aux1[0] = joins * FILL_JOIN_TOP;
                self.push(fill, r);
            } else if piece.fill {
                // Joined on every side, it covers whole the pixels whose centers are in it, as a path's piece does.
                let mut fill = Instance {
                    kind: FILL,
                    rect,
                    color: inst.color,
                    ..Instance::default()
                };
                fill.aux1[0] = 15 * FILL_JOIN_TOP;
                self.push(fill, piece.rect);
            } else {
                self.push(Instance { rect, ..inst }, piece.rect);
            }
        }
        // As many instances each time, each with its record, for a patch to write the pieces over them where they
        // were whether more or fewer of them show.
        let room = pieces.len().next_power_of_two().max(PIECES_ROOM);
        let mut spare = inst;
        spare.rect = [0.0; 4];
        for _ in self.placed().saturating_sub(first)..room {
            let (hot, cold) = spare.split(self.clip, self.xform);
            self.place(hot, cold, None, inst.color, [0.0; 4]);
        }
        true
    }

    /// Draws `inst`, a path's mask ([`GLYPH`]), in pieces by its mask's `tiles`, as [`pieces`] cuts a path's: its
    /// texels read only over the tiles it reaches. `false`, having drawn nothing, when that leaves nothing out. A
    /// mask over a map's sea that holds a few waves runs no fragments over the water between them.
    ///
    /// Every piece is the mask's own instance, a texel to a pixel as the whole is: none is a plain fill where the
    /// mask covers a tile whole, which would need a record of its own where a patch may find the bare glyph of
    /// another frame's piece. Through a transform, which filters the mask, a piece has the sides it shares with the
    /// rest of the mask in its param (`case GLYPH` in paint.wgsl): there it shades only the pixels whose centers
    /// are in it, as its neighbor shades the rest, and reads the mask's texels past it.
    pub(crate) fn mask_pieces(&mut self, inst: Instance, tiles: Option<&MaskTiles>) -> bool {
        let [x, y, w, h] = inst.rect;
        let whole = [x, y, x + w, y + h];
        // Only when they shade fewer pixels than it whole, counted in the device pixels each one's quad covers:
        // through a transform, a quad grows to whole pixels and more, and many small pieces may cover more.
        let shaded = |b: Bounds| {
            let d = device_bounds_at(&self.xf_info, self.xform as usize, b);
            (d[2].ceil() - d[0].floor()).max(0.0) * (d[3].ceil() - d[1].floor()).max(0.0)
        };
        let tiled = tiles.and_then(|tiles| {
            let side = tiles.side as f32;
            let grid = edges::TileGrid {
                cols: tiles.cols,
                rows: tiles.rows,
                xs: (0..=tiles.cols).map(|c| x + (c as f32 * side).min(w)).collect(),
                ys: (0..=tiles.rows).map(|r| y + (r as f32 * side).min(h)).collect(),
                covers: tiles.covers.clone(),
                entries: Vec::new(),
            };
            let rects: Vec<Bounds> = pieces(&grid, whole, false)?.iter().map(|p| p.rect).collect();
            (rects.iter().map(|&r| shaded(r)).sum::<f32>() < shaded(whole)).then_some(rects)
        });
        let mut pieces = tiled.unwrap_or_else(|| vec![whole]);
        // Cut again where the clips round their corners, so the pieces inside them test none.
        let cut: Vec<Bounds> = pieces
            .iter()
            .flat_map(|&r| self.clip_cuts(r).unwrap_or_else(|| vec![r]))
            .collect();
        if cut.len() <= MAX_CLIP_PIECES {
            pieces = cut;
        }
        if pieces == [whole] {
            return false;
        }
        // A patch writes them over the room a fresh frame gave it, or draws it whole in the first instance there:
        // through a transform, the pieces' records over pieces' (or their spares'), not a whole mask's bare glyph.
        if let Some(p) = &self.patch {
            let over = &self.hot[p.at..p.end.min(p.at + pieces.len())];
            let bare = |h: &Hot| h.kind & KIND == BARE_GLYPH || h.more == 0;
            if pieces.len() > p.end - p.at || (self.xform != 0 && over.iter().any(bare)) {
                return false;
            }
        }
        let first = self.placed();
        for &piece in &pieces {
            let [x0, y0, x1, y1] = piece;
            // Its texels from where the piece starts in the mask: the same texel at each pixel.
            let mut aux0 = inst.aux0;
            aux0[0] += x0 - x;
            aux0[1] += y0 - y;
            let mut param = 0.0;
            if self.xform != 0 {
                let open = [x0 > x, x1 < x + w, y0 > y, y1 < y + h];
                param = open.iter().enumerate().map(|(i, &o)| u32::from(o) << i).sum::<u32>() as f32;
            }
            self.push(
                Instance {
                    rect: [x0, y0, x1 - x0, y1 - y0],
                    aux0,
                    param,
                    ..inst
                },
                piece,
            );
        }
        // As many instances each time, for a patch to write the pieces over them, as `edge_path` keeps.
        let room = pieces.len().next_power_of_two().max(PIECES_ROOM);
        let mut spare = inst;
        spare.rect = [0.0; 4];
        if self.xform != 0 {
            // A record, as a piece's is, so a patch can write a piece over it.
            spare.param = 15.0;
        }
        for _ in self.placed().saturating_sub(first)..room {
            let (hot, cold) = spare.split(self.clip, self.xform);
            self.place(hot, cold, None, inst.color, [0.0; 4]);
        }
        true
    }

    /// Bounds `b` of what's drawn in the current clip and transform, cut where the clips around it end and round
    /// their corners, at whole device pixels: the pieces between the corners pass every clip whole, and the vertex
    /// stage has their fragments test none (`clips_hold` in paint.wgsl), where the whole of a mask as big as the
    /// rounded box it's in tests every clip at every pixel. `None` when that leaves too few pixels untested: a
    /// clip that isn't a plain rectangle (a mask's, a program's) or is turned is tested at every pixel anyway.
    fn clip_cuts(&self, b: Bounds) -> Option<Vec<Bounds>> {
        let d = moved_by(&self.xforms, self.xform)?;
        // Lines in the transform's coordinates, at whole device pixels inward of the clip's edges and corners.
        let (mut xs, mut ys) = (vec![b[0], b[2]], vec![b[1], b[3]]);
        let mut chain = Vec::new();
        let mut i = self.clip;
        while i != 0 {
            let c = &self.clips[i as usize];
            if c.flags & FADES == 0 {
                let t = moved_by(&self.xforms, c.xform)?;
                if c.is_path() {
                    return None;
                }
                let [tl, tr, br, bl] = c.radii.map(corner::radii);
                let (x0, y0) = (c.rect[0] + t[0], c.rect[1] + t[1]);
                let (x1, y1) = (x0 + c.rect[2], y0 + c.rect[3]);
                let (inward, outward) = (|v: f32, o: f32| v.ceil() - o, |v: f32, o: f32| v.floor() - o);
                xs.extend([inward(x0, d[0]), inward(x0 + tl[0].max(bl[0]), d[0])]);
                xs.extend([outward(x1 - tr[0].max(br[0]), d[0]), outward(x1, d[0])]);
                ys.extend([inward(y0, d[1]), inward(y0 + tl[1].max(tr[1]), d[1])]);
                ys.extend([outward(y1 - br[1].max(bl[1]), d[1]), outward(y1, d[1])]);
                chain.push(c);
            }
            i = c.parent;
        }
        let lines = |v: &mut Vec<f32>, lo: f32, hi: f32| {
            v.retain(|&l| l >= lo && l <= hi);
            v.sort_by(f32::total_cmp);
            v.dedup();
        };
        lines(&mut xs, b[0], b[2]);
        lines(&mut ys, b[1], b[3]);
        if chain.is_empty() || xs.len() * ys.len() <= 4 {
            return None;
        }
        // Whether a piece's quad, as the vertex stage takes it, passes every clip whole.
        let cb = self.clip_bounds();
        let holds = |p: Bounds| {
            let q = [
                (p[0] + d[0]).max(cb[0]).floor(),
                (p[1] + d[1]).max(cb[1]).floor(),
                (p[2] + d[0]).min(cb[2]).ceil(),
                (p[3] + d[1]).min(cb[3]).ceil(),
            ];
            chain.iter().all(|c| clip_holds(c, &self.xforms, &self.stops, q))
        };
        // Each band down cut across where its cells change from passing to not; a band cut as the one above it
        // joins it.
        let mut bands: Vec<(f32, f32, Vec<Span>)> = Vec::new();
        let mut held = 0.0;
        for row in ys.windows(2) {
            let (y0, y1) = (row[0], row[1]);
            let mut spans: Vec<Span> = Vec::new();
            for col in xs.windows(2) {
                let h = holds([col[0], y0, col[1], y1]);
                if h {
                    held += (col[1] - col[0]) * (y1 - y0);
                }
                match spans.last_mut() {
                    Some(s) if s.2 == h => s.1 = col[1],
                    _ => spans.push((col[0], col[1], h)),
                }
            }
            match bands.last_mut() {
                Some(band) if band.2 == spans => band.1 = y1,
                _ => bands.push((y0, y1, spans)),
            }
        }
        if held < CLIP_CUT_PIXELS {
            return None;
        }
        let cut: Vec<Bounds> = bands
            .iter()
            .flat_map(|(y0, y1, spans)| spans.iter().map(move |&(x0, x1, _)| [x0, *y0, x1, *y1]))
            .collect();
        (cut.len() > 1).then_some(cut)
    }

    /// Where the next instance goes: in a patch, the slot it writes over; otherwise the end.
    fn placed(&self) -> usize {
        match &self.patch {
            Some(p) => p.at,
            None => self.hot.len(),
        }
    }

    /// Paints a path's instance (a mask's [`GLYPH`] or a [`PATH`]) with `brush`: a gradient's matrix to unit space
    /// in radii and aux0.zw, its focal point and spread in aux1 (`path_paint` in paint.wgsl). `false` for a
    /// gradient that draws nothing through `transform`.
    pub(crate) fn path_brush(&mut self, inst: &mut Instance, brush: &Brush, transform: &Transform) -> bool {
        match brush {
            Brush::Solid(c) => inst.color = self.lights.pack(*c),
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

/// The fewest tiles a path's program has for it to be drawn in pieces, and the most pieces it's drawn in. Fewer
/// pieces than [`PIECES_ROOM`] keep room for that many.
const PIECE_TILES: usize = 16;
const MAX_PIECES: usize = 1024;
const PIECES_ROOM: usize = 8;
/// What a piece's draw costs over the pixels it shades, as a count of them, when a stroke's pieces are picked by
/// what they shade ([`slivers`]).
const PIECE_COST: f32 = 64.0;

/// A rectangle of a path drawn in pieces, in the command's coordinates (x0, y0, x1, y1): a plain fill where the
/// path covers it all, otherwise the path's program read over it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Piece {
    pub(crate) rect: [f32; 4],
    pub(crate) fill: bool,
    /// Where a stroke's straight line is the one piece of it that reaches the piece
    /// ([`edges::PathProgram::lone_line`]): the part of its body in the piece, drawn as a plain fill, and the sides
    /// of it the piece cuts, which it joins (top, right, bottom and left bits).
    pub(crate) line: Option<([f32; 4], u32)>,
}

/// The pieces a big path's program `prog`, made for pixels `unit` of its units across, is drawn in, with plain
/// fills where it covers tiles whole when `fills` ([`pieces`]); a stroke's are cut to where it may cover anything
/// ([`inked`], [`slivers`]), and where one holds a straight line alone it's a plain fill of it when `lines`
/// ([`Piece::line`]). `None` when it's drawn whole.
pub(crate) fn program_pieces(prog: &edges::PathProgram, unit: f32, fills: bool, lines: bool) -> Option<Vec<Piece>> {
    let g = prog.tiles()?;
    let mut out = pieces(&g, prog.bounds, fills)?;
    if let Some(ink) = prog.stroke_ink(&g, unit) {
        // A stroke's piece only where it may cover anything: a thin line across a row of tiles shades a sliver
        // of it, not the whole row.
        out.retain_mut(|p| match inked(&g, &ink, p.rect) {
            Some(r) => {
                p.rect = r;
                true
            }
            None => false,
        });
        // Lines that cross, as a grid's do, in a piece of their own each between the crossings.
        if let Some(slivers) = slivers(&g, &ink, prog.bounds)
            && shaded(&slivers) < shaded(&out)
        {
            out = slivers;
        }
        if lines {
            for p in &mut out {
                p.line = lone_line(prog, &g, p.rect, unit);
            }
        }
    }
    Some(out)
}

/// What of a stroke's piece `rect` a plain fill draws ([`Piece::line`]): where one straight line alone reaches
/// it, the part of the line's body in it. Each side of that is the line's own, antialiased, a pixel or more in
/// from the piece's, so the pixels it touches are the piece's; or the piece's own, joined, a pixel or more in from
/// the line's, so the pixels by it are covered whole along it. `None` for any other.
fn lone_line(prog: &edges::PathProgram, g: &edges::TileGrid, rect: [f32; 4], unit: f32) -> Option<([f32; 4], u32)> {
    let (body, px) = prog.lone_line(g, rect, unit)?;
    let mut out = body;
    let mut joins = 0;
    // Top, right, bottom and left, as the fill's join bits go; each side's distance into the piece from it.
    for (bit, k, inward) in [(1, 1, 1.0), (2, 2, -1.0), (4, 3, -1.0), (8, 0, 1.0)] {
        let px = px[k % 2];
        let past = (body[k] - rect[k]) * inward;
        if past >= px {
            continue;
        }
        if past > -px {
            return None;
        }
        out[k] = rect[k];
        joins |= bit;
    }
    (out[0] < out[2] && out[1] < out[3]).then_some((out, joins))
}

/// The pixels a stroke's pieces shade, counted as the area they cover and as many again for each, for the work
/// a draw takes whatever its size.
fn shaded(pieces: &[Piece]) -> f32 {
    pieces
        .iter()
        .map(|p| (p.rect[2] - p.rect[0]) * (p.rect[3] - p.rect[1]) + PIECE_COST)
        .sum()
}

/// A stroke's pieces cut to where it may cover anything in each tile (`PathProgram::stroke_ink`): in each row of
/// tiles, rectangles next to each other that span the same rows and meet join, as those of a line across them do,
/// and then those that span the same columns join those they meet above. A grid's lines are each a sliver between
/// their crossings. `None` for too many.
fn slivers(g: &edges::TileGrid, ink: &edges::StrokeInk, bounds: [f32; 4]) -> Option<Vec<Piece>> {
    if g.cols * g.rows < PIECE_TILES {
        return None;
    }
    let key = |a: f32, b: f32, c: f32| (a.to_bits(), b.to_bits(), c.to_bits());
    let mut done: Vec<[f32; 4]> = Vec::new();
    // By their columns and bottom: the pieces a rectangle below them joins.
    let mut above: HashMap<(u32, u32, u32), usize> = HashMap::new();
    // By their rows and right side: the rectangles of the row a rectangle right of them joins.
    let mut row_runs: Vec<[f32; 4]> = Vec::new();
    let mut left: HashMap<(u32, u32, u32), usize> = HashMap::new();
    for row in 0..g.rows {
        row_runs.clear();
        left.clear();
        for col in 0..g.cols {
            for &r in ink.of(row * g.cols + col) {
                match left.remove(&key(r[1], r[3], r[0])) {
                    Some(i) => {
                        row_runs[i][2] = r[2];
                        left.insert(key(r[1], r[3], r[2]), i);
                    }
                    None => {
                        left.insert(key(r[1], r[3], r[2]), row_runs.len());
                        row_runs.push(r);
                    }
                }
            }
        }
        row_runs.sort_by(|p, q| p[1].total_cmp(&q[1]).then(p[0].total_cmp(&q[0])));
        for &r in &row_runs {
            match above.remove(&key(r[0], r[2], r[1])) {
                Some(i) => {
                    done[i][3] = r[3];
                    above.insert(key(r[0], r[2], r[3]), i);
                }
                None => {
                    above.insert(key(r[0], r[2], r[3]), done.len());
                    done.push(r);
                }
            }
        }
        if done.len() > MAX_PIECES {
            return None;
        }
    }
    Some(
        done.into_iter()
            .filter_map(|r| {
                let rect = [
                    r[0].max(bounds[0]),
                    r[1].max(bounds[1]),
                    r[2].min(bounds[2]),
                    r[3].min(bounds[3]),
                ];
                (rect[0] < rect[2] && rect[1] < rect[3]).then_some(Piece {
                    rect,
                    fill: false,
                    line: None,
                })
            })
            .collect(),
    )
}

/// What of `rect`, a piece of a stroke over `g`'s tiles, they may cover anything in (`PathProgram::stroke_ink`):
/// `None` for none of it.
fn inked(g: &edges::TileGrid, ink: &edges::StrokeInk, rect: [f32; 4]) -> Option<[f32; 4]> {
    // The tiles it's over: those whose span crosses its own.
    let c0 = g.xs.partition_point(|&x| x <= rect[0]).saturating_sub(1);
    let c1 = g.xs.partition_point(|&x| x < rect[2]).min(g.cols);
    let r0 = g.ys.partition_point(|&y| y <= rect[1]).saturating_sub(1);
    let r1 = g.ys.partition_point(|&y| y < rect[3]).min(g.rows);
    let mut u = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
    for row in r0..r1 {
        for col in c0..c1 {
            for b in ink.of(row * g.cols + col) {
                u = [u[0].min(b[0]), u[1].min(b[1]), u[2].max(b[2]), u[3].max(b[3])];
            }
        }
    }
    let r = [
        u[0].max(rect[0]),
        u[1].max(rect[1]),
        u[2].min(rect[2]),
        u[3].min(rect[3]),
    ];
    (r[0] < r[2] && r[1] < r[3]).then_some(r)
}

/// A big path's pieces, when it has fewer than [`MAX_PIECES`] and leaves something out: the tiles its edges
/// reach, the program read over them; the tiles it covers whole, plain fills (which hide what's under them, as a
/// path can't) where `fills`, otherwise the program's too; the tiles it doesn't reach, nothing. A path read over
/// its whole rectangle runs its program at every pixel of it, and the ground of a map is as big as the screen.
/// Runs of tiles of a kind along a row make a piece, and the same runs on the rows below it join it; when that
/// makes too many, bands of rows do ([`rows`]). Pieces meet at the tiles' sides, each pixel the piece's its center
/// is in (paint.wgsl's `ruin_path_fragment`, a fill's joined sides); `bounds` cuts them.
pub(crate) fn pieces(g: &edges::TileGrid, bounds: [f32; 4], fills: bool) -> Option<Vec<Piece>> {
    if g.cols * g.rows < PIECE_TILES || !g.covers.iter().any(|c| *c != edges::TileCover::Edges) {
        return None;
    }
    let try_with = |fills: bool| {
        let kind = |c: edges::TileCover| match c {
            edges::TileCover::Outside => None,
            edges::TileCover::Inside if fills => Some(true),
            _ => Some(false),
        };
        // The pieces still growing down: first and last column, kind, first row.
        let mut open: Vec<(usize, usize, bool, usize)> = Vec::new();
        let mut done: Vec<(usize, usize, bool, usize, usize)> = Vec::new();
        let mut runs = Vec::new();
        for row in 0..=g.rows {
            runs.clear();
            if row < g.rows {
                let mut col = 0;
                while col < g.cols {
                    let k = kind(g.covers[row * g.cols + col]);
                    let start = col;
                    while col < g.cols && kind(g.covers[row * g.cols + col]) == k {
                        col += 1;
                    }
                    if let Some(fill) = k {
                        runs.push((start, col, fill));
                    }
                }
            }
            let mut next = Vec::with_capacity(runs.len());
            for &(c0, c1, fill) in &runs {
                let r0 = match open.iter().position(|o| (o.0, o.1, o.2) == (c0, c1, fill)) {
                    Some(i) => open.swap_remove(i).3,
                    None => row,
                };
                next.push((c0, c1, fill, r0));
            }
            done.extend(open.drain(..).map(|(c0, c1, fill, r0)| (c0, c1, fill, r0, row)));
            open = next;
            if done.len() > MAX_PIECES {
                return None;
            }
        }
        // The program's piece first: a patch finds where the program was from the first instance.
        done.sort_by_key(|p| p.2);
        Some(
            done.into_iter()
                .filter_map(|(c0, c1, fill, r0, r1)| {
                    let r = [g.xs[c0], g.ys[r0], g.xs[c1], g.ys[r1]];
                    let rect = [
                        r[0].max(bounds[0]),
                        r[1].max(bounds[1]),
                        r[2].min(bounds[2]),
                        r[3].min(bounds[3]),
                    ];
                    (rect[0] < rect[2] && rect[1] < rect[3]).then_some(Piece { rect, fill, line: None })
                })
                .collect(),
        )
    };
    fills
        .then(|| try_with(true))
        .flatten()
        .or_else(|| try_with(false))
        .or_else(|| rows(g, bounds))
}

/// A path's pieces when its runs make too many: each band of rows from the first tile its edges reach to the last,
/// the program read over it, so what's left and right of the path along its rows, and the rows it misses, are
/// still left out. Rows with the same span join. `None` when that's too many too, or leaves nothing out.
fn rows(g: &edges::TileGrid, bounds: [f32; 4]) -> Option<Vec<Piece>> {
    let mut bands: Vec<(usize, usize, usize, usize)> = Vec::new();
    for row in 0..g.rows {
        let tiles = &g.covers[row * g.cols..(row + 1) * g.cols];
        let reached = |c: &edges::TileCover| *c != edges::TileCover::Outside;
        let (Some(c0), Some(c1)) = (tiles.iter().position(reached), tiles.iter().rposition(reached)) else {
            continue;
        };
        match bands.last_mut() {
            Some(b) if (b.0, b.1, b.3) == (c0, c1 + 1, row) => b.3 = row + 1,
            _ => bands.push((c0, c1 + 1, row, row + 1)),
        }
    }
    let area: usize = bands.iter().map(|b| (b.1 - b.0) * (b.3 - b.2)).sum();
    if bands.len() > MAX_PIECES || area >= g.cols * g.rows {
        return None;
    }
    Some(
        bands
            .into_iter()
            .filter_map(|(c0, c1, r0, r1)| {
                let r = [g.xs[c0], g.ys[r0], g.xs[c1], g.ys[r1]];
                let rect = [
                    r[0].max(bounds[0]),
                    r[1].max(bounds[1]),
                    r[2].min(bounds[2]),
                    r[3].min(bounds[3]),
                ];
                (rect[0] < rect[2] && rect[1] < rect[3]).then_some(Piece {
                    rect,
                    fill: false,
                    line: None,
                })
            })
            .collect(),
    )
}
