//! A big path drawn in pieces: each tile its edges reach in exactly one piece reading its program, each tile it
//! covers whole in exactly one plain fill (or, past the most pieces, in a program's piece), and none where it
//! covers nothing; pieces meet only at the tiles' sides. A small path is drawn whole.

use super::*;
use sprig_paint::cpu::Xf;
use sprig_paint::edges::{self, TileCover};
use sprig_paint::vector::{self, FillRule, PathStyle, parse_path_data};

fn program(d: &str, t: vector::Transform, rule: FillRule) -> edges::PathProgram {
    let (path, _) = parse_path_data(d);
    let style = PathStyle::Fill(rule);
    let b = edges::bounds_through(&path, &t).expect("bounds");
    let unit = edges::unit_of(&Xf::IDENTITY, &t, b).expect("a unit");
    edges::program(&path, &t, &style, unit).expect("a program")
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
        let pieces = path::pieces(&g, prog.bounds).expect("pieces");
        assert!(pieces.len() <= 32, "{name}: {} pieces", pieces.len());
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

#[test]
fn a_small_path_is_drawn_whole() {
    let prog = program("M2 2 H30 V20 H2 Z", vector::IDENTITY, FillRule::NonZero);
    let g = prog.tiles().expect("tiles");
    assert_eq!(path::pieces(&g, prog.bounds), None);
}
