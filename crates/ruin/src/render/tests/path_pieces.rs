//! A big path drawn in pieces: each tile its edges reach in exactly one piece reading its program, each tile it
//! covers whole in exactly one plain fill (or, past the most pieces, in a program's piece), and none where it
//! covers nothing; pieces meet only at the tiles' sides. A small path is drawn whole.

use super::*;
use crate::paint::cpu::Xf;
use crate::paint::edges::{self, TileCover};
use crate::paint::vector::{self, FillRule, PathStyle, parse_path_data};

/// Reference by scattering each uploaded texel to the tiles whose filtering can reach it.
#[test]
fn mask_tiles_include_exactly_the_ink_and_its_one_texel_border() {
    use crate::render::atlas::mask_tiles;
    for (w, h) in [
        (64usize, 64usize),
        (65, 79),
        (512, 33),
        (517, 181),
        (1031, 7),
        (11, 1027),
    ] {
        let side = 16.max(w.max(h).div_ceil(32));
        let (cols, rows) = (w.div_ceil(side), h.div_ceil(side));
        for stride in [1, 17, 241, 65537] {
            let mut pixels = vec![0; w * h];
            for i in (0..w * h).step_by(stride) {
                pixels[i] = 1;
            }
            pixels[w * h - 1] = 255;
            if w > side && h > side {
                pixels[(side - 1) * w + side - 1] = 1;
                pixels[side * w + side] = 1;
            }
            let mut expected = vec![TileCover::Outside; rows * cols];
            for (i, &v) in pixels.iter().enumerate() {
                if v == 0 {
                    continue;
                }
                let (x, y) = (i % w, i / w);
                for dy in y.saturating_sub(1)..=(y + 1).min(h - 1) {
                    for dx in x.saturating_sub(1)..=(x + 1).min(w - 1) {
                        expected[dy / side * cols + dx / side] = TileCover::Edges;
                    }
                }
            }
            let tiles = mask_tiles(w, h, &pixels);
            if expected.contains(&TileCover::Outside) {
                let tiles = tiles.unwrap();
                assert_eq!((tiles.cols, tiles.rows, tiles.side as usize), (cols, rows, side));
                assert_eq!(tiles.covers, expected, "{w} × {h} at stride {stride}");
            } else {
                assert!(tiles.is_none());
            }
        }
    }
    assert!(mask_tiles(15, 16, &[0; 240]).is_none());
}

fn program(d: &str, t: vector::Transform, rule: FillRule) -> edges::PathProgram {
    let (path, _) = parse_path_data(d);
    let style = PathStyle::Fill(rule);
    let b = edges::bounds_through(&path, &t).expect("bounds");
    let unit = edges::unit_of(&Xf::IDENTITY, &t, b).expect("a unit");
    edges::program(&path, &t, &style, unit).expect("a program")
}

/// A stroke's pieces ([`path::program_pieces`]) hold every pixel it covers, each in one piece, and shade a
/// sliver around each of a grid's lines, not the rows and columns of tiles they cross; so do a dashed diagonal
/// with square caps and a curve with miters, moved and zoomed.
#[test]
fn a_strokes_pieces_hold_what_it_covers() {
    let grid = "M10 -400V700M90 -400V700M170 -400V700M250 -400V700M-400 20H700M-400 110H700M-400 200H700";
    let style = |w: f32, dash: Option<Vec<f32>>, cap: vector::LineCap| {
        PathStyle::Stroke(vector::Stroke {
            width: w,
            dash: dash.and_then(|d| vector::Dash::new(&d, 3.0)).map(Arc::new),
            cap,
            ..vector::Stroke::default()
        })
    };
    for (name, d, s, t) in [
        ("grid", grid, style(1.0, None, vector::LineCap::Butt), vector::IDENTITY),
        (
            "grid moved",
            grid,
            style(1.5, None, vector::LineCap::Butt),
            [1.0, 0.0, 0.0, 1.0, 7.3, 4.6],
        ),
        (
            "grid zoomed",
            grid,
            style(1.0, None, vector::LineCap::Butt),
            [2.5, 0.0, 0.0, 2.5, -30.0, -20.0],
        ),
        (
            "dashes",
            "M-300 -300L600 600M600 -300L-300 600",
            style(4.0, Some(vec![30.0, 9.0]), vector::LineCap::Square),
            vector::IDENTITY,
        ),
        (
            "curve",
            "M20 300C120 -100 220 500 320 100S500 300 280 290L40 120",
            style(7.0, None, vector::LineCap::Round),
            [1.3, 0.0, 0.0, 0.8, 5.0, 9.0],
        ),
    ] {
        let (path, _) = parse_path_data(d);
        let b = edges::bounds_through(&path, &t).expect("bounds");
        let unit = edges::unit_of(&Xf::IDENTITY, &t, b).expect("a unit");
        let prog = edges::program(&path, &t, &s, unit).expect("a program");
        let pieces = path::program_pieces(&prog, unit, true, false).expect("pieces");
        assert!(pieces.iter().all(|p| !p.fill), "{name}: a stroke covers no tile whole");
        let (mut shaded, mut covered) = (0usize, 0usize);
        for y in 0..400 {
            for x in 0..400 {
                let c = [x as f32 + 0.5, y as f32 + 0.5];
                let inside = |r: &[f32; 4]| c[0] >= r[0] && c[0] < r[2] && c[1] >= r[1] && c[1] < r[3];
                let n = pieces.iter().filter(|p| inside(&p.rect)).count();
                assert!(n <= 1, "{name}: pixel ({x}, {y}) in {n} pieces");
                shaded += n;
                if edges::coverage(&prog.stops, c, [1.0, 0.0, 0.0, 1.0]) > 0.0 {
                    assert_eq!(n, 1, "{name}: pixel ({x}, {y}) is covered");
                    covered += 1;
                }
            }
        }
        if name.starts_with("grid") {
            assert!(
                shaded < covered * 3,
                "{name}: slivers: {shaded} pixels shaded for {covered} covered"
            );
        }
    }
}

#[test]
fn a_big_path_is_drawn_in_pieces_that_meet_at_its_tiles() {
    let ring = "M20 20 H930 V700 H20 Z M300 200 C500 100 700 300 640 480 S300 600 260 420 Z";
    for (name, t, rule) in [
        ("evenodd", vector::IDENTITY, FillRule::EvenOdd),
        ("nonzero moved", [1.0, 0.0, 0.0, 1.0, 33.3, 12.7], FillRule::NonZero),
        ("star", vector::IDENTITY, FillRule::NonZero),
    ] {
        let d = if name == "star" {
            "M480 10 L590 330 930 340 660 540 760 880 480 680 200 880 300 540 30 340 370 330 Z"
        } else {
            ring
        };
        let prog = program(d, t, rule);
        let g = prog.tiles().expect("tiles");
        // A gradient's pieces (no fills) are checked as a color's are.
        for with_fills in [true, false] {
            let name = &format!("{name}, fills {with_fills}");
            let pieces = path::pieces(&g, prog.bounds, with_fills).expect("pieces");
            assert!(with_fills || pieces.iter().all(|p| !p.fill), "{name}");
            assert!(pieces.len() <= 128, "{name}: {} pieces", pieces.len());
            // The program's pieces come first.
            assert!(!pieces[0].fill, "{name}");
            assert!(pieces.windows(2).all(|w| w[0].fill <= w[1].fill), "{name}");
            let fills = pieces.iter().any(|p| p.fill);
            for row in 0..g.rows {
                for col in 0..g.cols {
                    let c = [(g.xs[col] + g.xs[col + 1]) / 2.0, (g.ys[row] + g.ys[row + 1]) / 2.0];
                    let inside = |r: &[f32; 4]| c[0] >= r[0] && c[0] < r[2] && c[1] >= r[1] && c[1] < r[3];
                    let found: Vec<_> = pieces.iter().filter(|p| inside(&p.rect)).collect();
                    let at = format!("{name}: tile ({col}, {row})");
                    // A tile past the path's bounds (the grid's last row or column, 8 pixels across, can reach
                    // past them) is in no piece: no pixel there is covered.
                    let [bx0, by0, bx1, by1] = prog.bounds;
                    if !(c[0] >= bx0 && c[0] < bx1 && c[1] >= by0 && c[1] < by1) {
                        assert!(found.is_empty(), "{at}: {found:?}");
                        continue;
                    }
                    match g.covers[row * g.cols + col] {
                        TileCover::Outside => assert!(found.is_empty(), "{at}: {found:?}"),
                        TileCover::Inside => {
                            assert_eq!(found.len(), 1, "{at}");
                            assert_eq!(found[0].fill, fills, "{at}");
                        }
                        TileCover::Edges => {
                            assert_eq!(found.len(), 1, "{at}");
                            assert!(!found[0].fill, "{at}");
                        }
                    }
                }
            }
            // Their sides are the tiles' (or the path's bounds).
            let on = |v: f32, lines: &[f32], lo: f32, hi: f32| v == lo || v == hi || lines.contains(&v);
            for p in &pieces {
                let [x0, y0, x1, y1] = p.rect;
                let [bx0, by0, bx1, by1] = prog.bounds;
                assert!(on(x0, &g.xs, bx0, bx1) && on(x1, &g.xs, bx0, bx1), "{name}: {p:?}");
                assert!(on(y0, &g.ys, by0, by1) && on(y1, &g.ys, by0, by1), "{name}: {p:?}");
            }
        }
    }
}

#[test]
fn a_small_path_is_drawn_whole() {
    let prog = program("M2 2 H30 V20 H2 Z", vector::IDENTITY, FillRule::NonZero);
    let g = prog.tiles().expect("tiles");
    assert_eq!(path::pieces(&g, prog.bounds, true), None);
}

#[test]
fn a_path_with_too_many_runs_is_drawn_in_bands_of_rows_from_its_first_reached_tile_to_its_last() {
    // A stroke along slanted lines, each starting lower than the last, as a coast's outline runs: its runs shift
    // from row to row, too many to join, so each band of rows reads the program from the first tile the lines
    // reach to the last, and the top rows leave out the right, where no line
    // has started yet.
    let mut d = String::new();
    for i in 0..10u8 {
        let (x, top) = (900.0 + 130.0 * f32::from(i), 100.0 + 30.0 * f32::from(i));
        d += &format!("M{x} {top} L{} 900 ", x - (900.0 - top));
    }
    let (path, _) = parse_path_data(&d);
    let style = PathStyle::Stroke(vector::Stroke {
        width: 4.0,
        ..vector::Stroke::default()
    });
    let b = edges::bounds_through(&path, &vector::IDENTITY).expect("bounds");
    let unit = edges::unit_of(&Xf::IDENTITY, &vector::IDENTITY, b).expect("a unit");
    let prog = edges::program(&path, &vector::IDENTITY, &style, unit).expect("a program");
    let g = prog.tiles().expect("tiles");
    let pieces = path::pieces(&g, prog.bounds, true).expect("pieces");
    assert!(
        pieces.len() <= 128 && pieces.iter().all(|p| !p.fill),
        "{} pieces",
        pieces.len()
    );
    let mut left_out = 0;
    for row in 0..g.rows {
        let tiles = &g.covers[row * g.cols..(row + 1) * g.cols];
        let reached = |c: &TileCover| *c != TileCover::Outside;
        let span = tiles.iter().position(reached).zip(tiles.iter().rposition(reached));
        for col in 0..g.cols {
            let c = [(g.xs[col] + g.xs[col + 1]) / 2.0, (g.ys[row] + g.ys[row + 1]) / 2.0];
            let inside = |r: &[f32; 4]| c[0] >= r[0] && c[0] < r[2] && c[1] >= r[1] && c[1] < r[3];
            let found = pieces.iter().filter(|p| inside(&p.rect)).count();
            // A tile past the path's bounds (the grid's last row or column can reach past them) is in no piece.
            let [bx0, by0, bx1, by1] = prog.bounds;
            let kept = c[0] >= bx0 && c[0] < bx1 && c[1] >= by0 && c[1] < by1;
            let within = kept && span.is_some_and(|(a, b)| col >= a && col <= b);
            assert_eq!(found, usize::from(within), "tile ({col}, {row})");
            left_out += usize::from(!within);
        }
    }
    assert!(left_out > 0);
}

/// A fill of trees scattered along two diagonals, as a zone's woods are: the tiles between them list none of their
/// edges, so its pieces hold each tile it reaches once and leave out the gaps, shading far less than bands of rows
/// from each row's first reached tile to its last.
#[test]
fn a_scattered_fills_pieces_leave_out_the_gaps_between_its_shapes() {
    let mut d = String::new();
    for i in 0..12u8 {
        let k = 40.0 + 70.0 * f32::from(i);
        for (cx, cy) in [(k, k), (900.0 - k, k)] {
            d += &format!("M{} {cy}a22 22 0 1 0 44 0a22 22 0 1 0 -44 0Z", cx - 22.0);
        }
    }
    let prog = program(&d, vector::IDENTITY, FillRule::NonZero);
    let g = prog.tiles().expect("tiles");
    let pieces = path::pieces(&g, prog.bounds, true).expect("pieces");
    let mut bands = 0;
    for row in 0..g.rows {
        let tiles = &g.covers[row * g.cols..(row + 1) * g.cols];
        let reached = |c: &TileCover| *c != TileCover::Outside;
        if let (Some(a), Some(b)) = (tiles.iter().position(reached), tiles.iter().rposition(reached)) {
            bands += b + 1 - a;
        }
        for col in 0..g.cols {
            let c = [(g.xs[col] + g.xs[col + 1]) / 2.0, (g.ys[row] + g.ys[row + 1]) / 2.0];
            let found = pieces
                .iter()
                .filter(|p| c[0] >= p.rect[0] && c[0] < p.rect[2] && c[1] >= p.rect[1] && c[1] < p.rect[3])
                .count();
            // A tile past the path's bounds (the grid's last row or column can reach past them) is in no piece.
            let [bx0, by0, bx1, by1] = prog.bounds;
            let kept = c[0] >= bx0 && c[0] < bx1 && c[1] >= by0 && c[1] < by1;
            let want = usize::from(kept && tiles[col] != TileCover::Outside);
            assert_eq!(found, want, "tile ({col}, {row})");
        }
    }
    let area = |r: &[f32; 4]| (r[2] - r[0]) * (r[3] - r[1]);
    let tile = area(&[g.xs[0], g.ys[0], g.xs[1], g.ys[1]]);
    let shaded = pieces.iter().map(|p| area(&p.rect)).sum::<f32>() / tile;
    assert!(
        shaded * 2.0 < bands as f32,
        "{shaded} tiles shaded, {bands} in bands of rows"
    );
}
