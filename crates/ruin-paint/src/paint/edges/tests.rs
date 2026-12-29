use super::*;
use crate::paint::cpu::Xf;
use crate::paint::vector::{Polylines, Stroke, flatten, parse_path_data};

/// The fraction of each pixel's 16 x 16 samples the polygons cover by `rule`, through `t` (device pixels).
fn supersampled(polys: &Polylines, rule: FillRule, t: &Transform, w: usize, h: usize) -> Vec<f32> {
    let edges: Vec<(Point, Point)> = polys
        .iter()
        .flat_map(|(l, _)| {
            let n = l.len();
            (0..n).map(move |i| (vector::apply(t, l[i]), vector::apply(t, l[(i + 1) % n])))
        })
        .collect();
    let mut out = vec![0.0; w * h];
    const N: usize = 16;
    for y in 0..h {
        for x in 0..w {
            let mut hits = 0;
            for sy in 0..N {
                for sx in 0..N {
                    let p = [
                        x as f32 + (sx as f32 + 0.5) / N as f32,
                        y as f32 + (sy as f32 + 0.5) / N as f32,
                    ];
                    let mut wn = 0;
                    for &(a, b) in &edges {
                        if (a[1] <= p[1]) != (b[1] <= p[1]) {
                            let xc = a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
                            if xc > p[0] {
                                wn += if b[1] > a[1] { 1 } else { -1 };
                            }
                        }
                    }
                    let inside = match rule {
                        FillRule::NonZero => wn != 0,
                        FillRule::EvenOdd => wn % 2 != 0,
                    };
                    hits += usize::from(inside);
                }
            }
            out[y * w + x] = hits as f32 / (N * N) as f32;
        }
    }
    out
}

/// Each pixel's coverage from the program made for `path` drawn with `style` through `t`, at `made` times the
/// scale it's drawn at (a zoomed transform's cut, [`Units::Cut`]).
fn covered(path: &Path, style: &PathStyle, t: &Transform, w: usize, h: usize, made: f32) -> Vec<f32> {
    let xf = Xf::IDENTITY;
    let unit = unit_of(&xf, t, [0.0, 0.0, w as f32, h as f32]).expect("a unit") / made;
    let prog = program(path, t, style, unit).expect("a program");
    let mut out = vec![0.0; w * h];
    for y in 0..h {
        for x in 0..w {
            out[y * w + x] = coverage(&prog.stops, [x as f32 + 0.5, y as f32 + 0.5], [1.0, 0.0, 0.0, 1.0]);
        }
    }
    out
}

/// The polygons `style` fills, drawn through `t`: a fill's subpaths, or a stroke's outlines, in the path's units.
fn outline(path: &Path, style: &PathStyle, t: &Transform) -> (Polylines, FillRule) {
    let fine = [16.0, 0.0, 0.0, 16.0, 0.0, 0.0];
    let mut lines = Polylines::default();
    match style {
        PathStyle::Fill(rule) => {
            flatten(path, &fine, &vector::IDENTITY, &mut lines);
            (lines, *rule)
        }
        PathStyle::Stroke(s) => {
            let dashes = s.dash.as_ref().map(|d| dashed(path, t, d));
            flatten(dashes.as_ref().unwrap_or(path), &fine, &vector::IDENTITY, &mut lines);
            let mut polys = Polylines::default();
            vector::stroke(&lines, s, 16.0, &mut polys);
            for i in 0..polys.len() {
                let p = polys.get_mut(i);
                if vector::signed_area(p) < 0.0 {
                    p.reverse();
                }
            }
            (polys, FillRule::NonZero)
        }
    }
}

/// Asserts the program covers `path` as a supersampled reference does: within `mean` on average and `most` at
/// any pixel (corners, where the nearest edge stands for two, differ most), and wholly inside and out.
fn check(name: &str, d: &str, style: PathStyle, t: Transform, size: usize, mean: f32, most: f32) {
    check_made(name, d, style, t, size, [mean, most], 1.0);
}

/// [`check`], for a program made for `made` times the scale it's drawn at.
fn check_made(name: &str, d: &str, style: PathStyle, t: Transform, size: usize, [mean, most]: [f32; 2], made: f32) {
    let (path, ok) = parse_path_data(d);
    assert!(ok, "{name}: path data");
    let got = covered(&path, &style, &t, size, size, made);
    let (polys, rule) = outline(&path, &style, &t);
    let want = supersampled(&polys, rule, &t, size, size);
    let (mut sum, mut worst, mut at) = (0.0, 0.0f32, 0);
    for (i, (g, w)) in got.iter().zip(&want).enumerate() {
        let e = (g - w).abs();
        sum += e;
        if e > worst {
            (worst, at) = (e, i);
        }
        if *w == 1.0 || *w == 0.0 {
            assert!(
                (g - w).abs() < most.max(0.02),
                "{name}: pixel {} {} is {g}, not {w}",
                i % size,
                i / size
            );
        }
    }
    let avg = sum / got.len() as f32;
    assert!(
        avg <= mean && worst <= most,
        "{name}: mean error {avg}, worst {worst} at pixel {} {} ({} vs {})",
        at % size,
        at / size,
        got[at],
        want[at]
    );
}

#[test]
fn fills_cover_as_supersampling_does() {
    let fill = PathStyle::Fill(FillRule::NonZero);
    let odd = PathStyle::Fill(FillRule::EvenOdd);
    let id = vector::IDENTITY;
    check(
        "square",
        "M3.3 4.6 H27.2 V26.9 H3.3 Z",
        fill.clone(),
        id,
        32,
        0.002,
        0.15,
    );
    let turned = [0.8, 0.6, -0.6, 0.8, 16.0, 2.0];
    check("turned", "M0 0 H20 V20 H0 Z", fill.clone(), turned, 32, 0.004, 0.2);
    let circle = "M16 4 C22.6 4 28 9.4 28 16 C28 22.6 22.6 28 16 28 C9.4 28 4 22.6 4 16 C4 9.4 9.4 4 16 4 Z";
    check("circle", circle, fill.clone(), id, 32, 0.003, 0.05);
    let quads = "M4 16 Q16 -4 28 16 Q16 36 4 16 Z";
    check("quads", quads, fill.clone(), id, 32, 0.003, 0.05);
    let star = "M16 2 L24 28 L3 11 H29 L8 28 Z";
    check("star nonzero", star, fill.clone(), id, 32, 0.006, 0.3);
    check("star even-odd", star, odd, id, 32, 0.006, 0.3);
    // Two squares overlapping, wound the same way: no seam where one's edge crosses the other.
    let overlap = "M4 4 H20 V20 H4 Z M12 12 H28 V28 H12 Z";
    check("overlap", overlap, fill.clone(), id, 32, 0.004, 0.3);
    // A ring: a hole wound the other way.
    let ring = "M2 2 H30 V30 H2 Z M8 8 V24 H24 V8 Z";
    check("ring", ring, fill, id, 32, 0.002, 0.02);
}

#[test]
fn zoomed_fills_stay_sharp() {
    let fill = PathStyle::Fill(FillRule::NonZero);
    let zoom = [24.0, 0.0, 0.0, 24.0, -120.0, -100.0];
    let circle = "M8 2 C11.3 2 14 4.7 14 8 C14 11.3 11.3 14 8 14 C4.7 14 2 11.3 2 8 C2 4.7 4.7 2 8 2 Z";
    check("zoomed circle", circle, fill, zoom, 96, 0.002, 0.05);
}

/// A program made for a zoomed transform's cut covers its path as one made where it's drawn does, zoomed out to
/// [`PROGRAM_SCALES`]' least of the cut, and in to its most.
#[test]
fn programs_cover_as_well_across_the_scales_a_cut_holds_for() {
    let fill = PathStyle::Fill(FillRule::NonZero);
    let zoom = [6.0, 0.0, 0.0, 6.0, -10.0, -8.0];
    let circle = "M8 2 C11.3 2 14 4.7 14 8 C14 11.3 11.3 14 8 14 C4.7 14 2 11.3 2 8 C2 4.7 4.7 2 8 2 Z";
    let star = "M8 1 L12 14 L1.5 5.5 H14.5 L4 14 Z";
    let [lo, hi] = PROGRAM_SCALES;
    for made in [1.0 / lo, 1.0 / hi] {
        check_made("cut circle", circle, fill.clone(), zoom, 80, [0.003, 0.08], made);
        check_made("cut star", star, fill.clone(), zoom, 80, [0.006, 0.3], made);
    }
}

/// Inside a zoomed transform cut for a scale, a path's program is made the same whatever the scale a patch zooms
/// it to (so a patched frame draws as a fresh one told the cut does), and the cut picked as it zooms leaves it
/// room to go on that way.
#[test]
fn a_cut_makes_the_same_program_at_every_zoom_it_holds_for() {
    let (path, ok) = parse_path_data("M8 2 C11.3 2 14 4.7 14 8 C14 11.3 11.3 14 8 14 C4.7 14 2 11.3 2 8 Z");
    assert!(ok);
    let fill = PathStyle::Fill(FillRule::NonZero);
    let t = [1.5, 0.0, 0.0, 1.5, 3.0, 4.0];
    let bounds = bounds_through(&path, &t).unwrap();
    let cut = 2.5;
    let units = Units::Cut(cut, [1.0, 0.0, 0.0, 1.0, 20.0, 10.0]);
    let made = |s: f32| {
        let xf = Xf::new([s, 0.0, 0.0, s, -7.0 * s, 3.0]);
        let (unit, _) = units.unit(&xf, &t, bounds).unwrap();
        (unit, program(&path, &t, &fill, unit).unwrap().stops)
    };
    let want = made(cut);
    for s in [cut * 0.75, cut * 0.9, cut * 1.3, cut * 1.99] {
        assert!(keeps_cut(s, cut), "{s}");
        let got = made(s);
        assert!(got.0.to_bits() == want.0.to_bits() && got.1 == want.1, "zoomed to {s}");
    }
    assert!(!keeps_cut(cut * 0.7, cut) && !keeps_cut(cut * 2.1, cut));
    // Cut where it's drawn, it's patched as far as 1.6 times in or out.
    let s = 3.0;
    let cut = cut_for(s);
    assert!([1.0 / 1.6, 1.0, 1.6].iter().all(|z| keeps_cut(s * z, cut)), "{cut}");
    assert!(!keeps_cut(s / 1.7, cut) && !keeps_cut(s * 1.7, cut), "{cut}");
    // Only a transform that scales evenly is cut.
    assert_eq!(even_scale(&[0.0, 2.0, -2.0, 0.0, 5.0, 5.0]), Some(2.0));
    assert_eq!(even_scale(&[2.0, 0.0, 0.0, 1.0, 0.0, 0.0]), None);
}

/// Cut for where an ease is going, a map that flies from its continent into a zone, out and into another patches
/// the whole flight with its first cut; one zooming on steadily keeps the range ahead, and one that turned back is
/// cut in the middle.
#[test]
fn a_zoom_is_cut_for_where_it_is_going() {
    // Eased a ninth of the way each frame, as a map's view eases toward a zone's.
    let ease = |from: f32, to: f32, frames: usize| {
        let mut at = vec![from];
        for _ in 0..frames {
            let s = *at.last().unwrap();
            at.push(s + (to - s) * 0.11);
        }
        at
    };
    let flight = ease(0.946, 2.35, 3);
    let cut = cut_toward([flight[1], flight[2]], flight[3]);
    let mut rest = ease(flight[3], 2.35, 90);
    rest.extend(ease(*rest.last().unwrap(), 0.946, 90));
    rest.extend(ease(*rest.last().unwrap(), 2.19, 90));
    assert!(rest.iter().all(|&s| keeps_cut(s, cut)), "{cut}");
    // Cut in the middle, it's cut again before the zone.
    assert!(!rest.iter().all(|&s| keeps_cut(s, cut_for(flight[3]))));
    // Zooming in steadily, or out, it keeps the most of the range ahead.
    let [lo, hi] = PROGRAM_SCALES;
    let ahead = cut_toward([1.0, 1.1], 1.2);
    assert!(
        keeps_cut(1.2, ahead) && keeps_cut(1.2 * hi / lo * 0.95, ahead),
        "{ahead}"
    );
    let ahead = cut_toward([1.2, 1.1], 1.0);
    assert!(keeps_cut(1.0, ahead) && keeps_cut(lo / hi * 1.05, ahead), "{ahead}");
    // Turned back, or not known, in the middle.
    assert_eq!(cut_toward([1.0, 1.2], 1.1), cut_for(1.1));
    assert_eq!(cut_toward([0.0, 1.2], 1.1), cut_for(1.1));
}

#[test]
fn strokes_cover_as_supersampling_does() {
    let s = |width: f32, cap, join| {
        PathStyle::Stroke(Stroke {
            width,
            cap,
            join,
            miter_limit: 4.0,
            dash: None,
        })
    };
    let id = vector::IDENTITY;
    let zig = "M4 26 L12 6 L20 26 L28 6";
    check("miter", zig, s(3.0, LineCap::Butt, LineJoin::Miter), id, 32, 0.008, 0.3);
    check(
        "round",
        zig,
        s(3.0, LineCap::Round, LineJoin::Round),
        id,
        32,
        0.008,
        0.3,
    );
    check(
        "bevel",
        zig,
        s(3.0, LineCap::Square, LineJoin::Bevel),
        id,
        32,
        0.008,
        0.3,
    );
    let curve = "M4 20 C8 2 24 2 28 20";
    check(
        "curve",
        curve,
        s(4.0, LineCap::Round, LineJoin::Round),
        id,
        32,
        0.006,
        0.2,
    );
    check(
        "closed",
        "M6 6 H26 V26 H6 Z",
        s(3.0, LineCap::Butt, LineJoin::Miter),
        id,
        32,
        0.004,
        0.3,
    );
    // Crossing itself, covered once.
    let cross = "M4 4 L28 28 M28 4 L4 28";
    check(
        "cross",
        cross,
        s(4.0, LineCap::Butt, LineJoin::Miter),
        id,
        32,
        0.006,
        0.3,
    );
}

/// A flat end stays flat however short the piece at it is: a dash along a curve is short lines, and the round ends they
/// join with would stand out past it. So would the end of a path's long line before a short last one.
#[test]
fn flat_ends_are_flat_after_a_short_piece() {
    let s = |width: f32, join, dash: &[f32]| {
        PathStyle::Stroke(Stroke {
            width,
            cap: LineCap::Butt,
            join,
            miter_limit: 4.0,
            dash: vector::Dash::new(dash, 0.0).map(std::sync::Arc::new),
        })
    };
    let id = vector::IDENTITY;
    let (miter, round, bevel) = (LineJoin::Miter, LineJoin::Round, LineJoin::Bevel);
    let ring = "M56 32A24 24 0 0 1 8 32A24 24 0 0 1 56 32Z";
    for (dash, join) in [
        ([17.0, 11.0], miter),
        ([13.0, 9.0], round),
        ([7.3, 5.1], bevel),
        ([3.0, 4.0], miter),
    ] {
        check(
            &format!("ring {dash:?}"),
            ring,
            s(8.0, join, &dash),
            id,
            64,
            0.006,
            0.35,
        );
    }
    let wave = "M6 40C20 -10 34 80 58 20";
    check("wave", wave, s(8.0, miter, &[13.0, 8.0]), id, 64, 0.006, 0.35);
    let zoomed = [2.0, 0.0, 0.0, 2.0, 0.0, 0.0];
    check(
        "wave zoomed",
        wave,
        s(8.0, miter, &[13.0, 8.0]),
        zoomed,
        128,
        0.006,
        0.35,
    );
    for (name, d) in [
        ("a short end", "M8 20H40L42 21"),
        ("a short start", "M24 21L22 20H56"),
        ("short pieces", "M10 20L12 20.5L14 21.5L15 22.5"),
        ("a corner by the end", "M12 50V14H15"),
        ("a corner by the start", "M12 47H15V14"),
    ] {
        for join in [miter, round, bevel] {
            check(&format!("{name} {join:?}"), d, s(12.0, join, &[]), id, 64, 0.006, 0.35);
        }
    }
}

/// Dashes shorter than the stroke is wide, of a curve, end flat wherever they're cut from the lines it's made of.
#[test]
fn short_dashes_of_a_curve_end_flat() {
    let ring = "M48 28 A20 20 0 0 1 8 28 A20 20 0 0 1 48 28 Z";
    for (dash, offset) in [
        ([1.5, 9.0], 0.0),
        ([1.5, 9.0], 4.3),
        ([4.0, 7.3], 1.1),
        ([0.4, 5.0], 2.0),
    ] {
        for cap in [LineCap::Butt, LineCap::Square] {
            for made in [1.0, 1.0 / PROGRAM_SCALES[0]] {
                let style = PathStyle::Stroke(Stroke {
                    width: 10.0,
                    cap,
                    dash: Some(vector::Dash::new(&dash, offset).unwrap().into()),
                    ..Stroke::default()
                });
                let name = format!("{dash:?} from {offset}, {cap:?}, made for {made}");
                // Their ends turn with the lines the curve is made of, a little off its own.
                check_made(&name, ring, style, vector::IDENTITY, 56, [0.02, 0.7], made);
            }
        }
    }
}

#[test]
fn thin_strokes_cover_their_width() {
    let s = PathStyle::Stroke(Stroke {
        width: 0.25,
        ..Stroke::default()
    });
    let (path, _) = parse_path_data("M2 8.5 H30");
    let got = covered(&path, &s, &vector::IDENTITY, 32, 16, 1.0);
    for x in 4..28 {
        let c = got[8 * 32 + x];
        assert!((c - 0.25).abs() < 0.02, "pixel {x}: {c}");
    }
}

#[test]
fn a_tile_over_its_budget_makes_no_program() {
    // Hundreds of slivers through one spot.
    let mut d = String::new();
    for i in 0..400 {
        let a = i as f32 * 0.0157;
        let (s, c) = a.sin_cos();
        d += &format!(
            "M{} {} L{} {} L{} {} Z ",
            16.0 + 15.0 * c,
            16.0 + 15.0 * s,
            16.0 - 15.0 * c,
            16.0 - 15.0 * s,
            16.0 - 15.0 * c + 0.01,
            16.0 - 15.0 * s
        );
    }
    let (path, _) = parse_path_data(&d);
    let style = PathStyle::Fill(FillRule::NonZero);
    assert_eq!(program(&path, &vector::IDENTITY, &style, 1.0), None);
}

/// The fill of lines meant to be stroked (a map's grid: no fill given, so black) covers nothing, and its
/// program is empty, where its edges would have every tile they cross shaded; beside a shape, it adds nothing to
/// the shape's program. A sliver a little wider still covers what it does.
#[test]
fn a_fill_along_lines_makes_no_program() {
    let style = PathStyle::Fill(FillRule::NonZero);
    let prog = |d: &str| program(&parse_path_data(d).0, &vector::IDENTITY, &style, 1.0).expect("a program");
    let lines = "M10 0V200M120 0V200M0 30H300M0 150H300M5 5L95 185Q140 275 185 365";
    assert_eq!(prog(lines), PathProgram::EMPTY);
    assert_eq!(prog(&format!("M40 40H80V80H40Z{lines}")), prog("M40 40H80V80H40Z"));
    assert_ne!(prog("M10 0L10.01 200L10 200Z"), PathProgram::EMPTY);
}

/// A program's tiles say where it covers nothing and where everything: every pixel center in a tile it calls
/// outside is covered by nothing, and in one it calls inside, wholly, for a fill with a hole by either rule and
/// for a stroke (which is inside nowhere); and they're where the program reads them, moved and zoomed.
#[test]
fn a_programs_tiles_say_where_it_covers_nothing_and_everything() {
    let ring = "M20 20 H230 V170 H20 Z M90 60 C140 40 170 80 160 120 S100 150 80 110 Z";
    let (path, _) = parse_path_data(ring);
    let stroke = PathStyle::Stroke(Stroke {
        width: 9.0,
        ..Stroke::default()
    });
    let moved = [1.5, 0.0, 0.0, 1.25, 7.3, -3.1];
    for (name, style, t) in [
        ("nonzero", PathStyle::Fill(FillRule::NonZero), vector::IDENTITY),
        ("evenodd", PathStyle::Fill(FillRule::EvenOdd), vector::IDENTITY),
        ("evenodd moved", PathStyle::Fill(FillRule::EvenOdd), moved),
        ("stroke", stroke, vector::IDENTITY),
    ] {
        let (w, h) = (400, 260);
        let unit = unit_of(&Xf::IDENTITY, &t, [0.0, 0.0, w as f32, h as f32]).expect("a unit");
        let prog = program(&path, &t, &style, unit).expect("a program");
        let g = prog.tiles().expect("tiles");
        assert_eq!(
            (g.xs.len(), g.ys.len(), g.covers.len()),
            (g.cols + 1, g.rows + 1, g.cols * g.rows)
        );
        let mut seen = [0; 3];
        for y in 0..h {
            for x in 0..w {
                let p = [x as f32 + 0.5, y as f32 + 0.5];
                let (Some(col), Some(row)) = (
                    g.xs.windows(2).position(|s| p[0] >= s[0] && p[0] < s[1]),
                    g.ys.windows(2).position(|s| p[1] >= s[0] && p[1] < s[1]),
                ) else {
                    continue;
                };
                let c = coverage(&prog.stops, p, [1.0, 0.0, 0.0, 1.0]);
                let cover = g.covers[row * g.cols + col];
                match cover {
                    TileCover::Outside => assert_eq!(c, 0.0, "{name} ({x}, {y})"),
                    TileCover::Inside => assert_eq!(c, 1.0, "{name} ({x}, {y})"),
                    TileCover::Edges => {}
                }
                seen[cover as usize] += 1;
            }
        }
        // The hole is outside by the even-odd rule, and a stroke is inside nowhere.
        let want = match name {
            "nonzero" => [false, true, true],
            "stroke" => [true, false, true],
            _ => [true, true, true],
        };
        assert_eq!(seen.map(|n| n > 0), want, "{name}: {seen:?}");
    }
}

/// A wide path keeps small tiles: 8 pixels across up to 96 of them a side, and no more than 16 past that. A sea
/// of rings, filled by either rule, with edges across many tiles' rows that change only their winding numbers,
/// and its waves stroked thin. Its tiles still say where it covers nothing and everything.
#[test]
fn a_wide_paths_tiles_stay_small() {
    let mut sea = String::new();
    for i in 0..14 {
        let x = 20.0 + i as f32 * 98.0;
        sea += &format!("M{x} 30 h50 v240 h-50 Z M{} 60 h26 v{} h-26 Z ", x + 12.0, 60 + i * 9);
    }
    let mut waves = String::new();
    for i in 0..9 {
        let y = 25.0 + i as f32 * 30.0;
        waves += &format!("M10 {y} C300 {} 600 {} 1390 {y} ", y - 20.0, y + 20.0);
    }
    let thin = PathStyle::Stroke(Stroke {
        width: 1.2,
        ..Stroke::default()
    });
    for (name, d, style) in [
        ("nonzero", &sea, PathStyle::Fill(FillRule::NonZero)),
        ("evenodd", &sea, PathStyle::Fill(FillRule::EvenOdd)),
        ("waves", &waves, thin),
    ] {
        let (path, _) = parse_path_data(d);
        let prog = program(&path, &vector::IDENTITY, &style, 1.0).expect("a program");
        let g = prog.tiles().expect("tiles");
        assert!(g.xs[1] - g.xs[0] <= 16.0, "{name}: tiles {} across", g.xs[1] - g.xs[0]);
        assert!(g.cols > 64, "{name}: {} columns", g.cols);
        let mut seen = [0; 3];
        for y in (0..300).step_by(3) {
            for x in (0..1400).step_by(3) {
                let p = [x as f32 + 0.5, y as f32 + 0.5];
                let (Some(col), Some(row)) = (
                    g.xs.windows(2).position(|s| p[0] >= s[0] && p[0] < s[1]),
                    g.ys.windows(2).position(|s| p[1] >= s[0] && p[1] < s[1]),
                ) else {
                    continue;
                };
                let c = coverage(&prog.stops, p, [1.0, 0.0, 0.0, 1.0]);
                let cover = g.covers[row * g.cols + col];
                match cover {
                    TileCover::Outside => assert_eq!(c, 0.0, "{name} ({x}, {y})"),
                    TileCover::Inside => assert_eq!(c, 1.0, "{name} ({x}, {y})"),
                    TileCover::Edges => {}
                }
                seen[cover as usize] += 1;
            }
        }
        let want = match name {
            "waves" => [true, false, true],
            _ => [true, true, true],
        };
        assert_eq!(seen.map(|n| n > 0), want, "{name}: {seen:?}");
    }
}

/// An edge just a margin past a tile's side changes the winding number of the pixels there: squares half a tile,
/// one and two tiles wide, whose right sides fall a margin past a tile's, are covered wholly inside and not at
/// all outside.
#[test]
fn an_edge_a_margin_past_a_tile_still_winds_it() {
    let fill = PathStyle::Fill(FillRule::NonZero);
    let id = vector::IDENTITY;
    // The grid starts a margin before the path, so the right side of a square as wide as a tile, or two, is a
    // margin past a tile's.
    check("square 16", "M4 4 H20 V20 H4 Z", fill.clone(), id, 32, 0.002, 0.02);
    check("square 32", "M4 4 H36 V36 H4 Z", fill.clone(), id, 48, 0.002, 0.02);
    check("square 8", "M4 4 H12 V12 H4 Z", fill, id, 16, 0.002, 0.02);
}

/// Shapes scattered over a fill, as a zone's woods and fields are, and one inside another's hole, as an island in a
/// lake: each contour's edges are left out of the tiles wholly to its side, and they still cover as supersampling
/// does, by either rule.
#[test]
fn scattered_fills_cover_as_supersampling_does() {
    let mut d = String::new();
    let trees = [
        (6.0, 7.0, 4.0),
        (31.0, 6.0, 3.5),
        (57.0, 8.0, 5.0),
        (15.0, 22.0, 4.5),
        (50.0, 24.0, 3.0),
    ];
    for (cx, cy, r) in trees {
        let w = 2.0 * r;
        d += &format!("M{} {cy}a{r} {r} 0 1 0 {w} 0a{r} {r} 0 1 0 -{w} 0Z", cx - r);
    }
    // A lake in a field, an island in the lake, and a pond wound the other way over the field's top edge.
    d += "M2 34 H62 V62 H2 Z M10 40 V56 H54 V40 Z M20 44 H30 V52 H20 Z M58 36 V30 H52 V36 Z";
    // As in the overlap above, the most error is where the pond's sides cross the field's top.
    let (fill, odd) = (PathStyle::Fill(FillRule::NonZero), PathStyle::Fill(FillRule::EvenOdd));
    let id = vector::IDENTITY;
    check("scattered nonzero", &d, fill.clone(), id, 64, 0.005, 0.3);
    check("scattered even-odd", &d, odd, id, 64, 0.005, 0.3);
    let zoom = [3.0, 0.0, 0.0, 2.5, -20.0, -11.0];
    check("scattered zoomed", &d, fill, zoom, 128, 0.005, 0.3);
}

/// Trees along two diagonals of a fill: in the rows of tiles where a tree starts or ends, the tiles between it
/// and the next one along list none of their edges (each tree winds nothing past it), so every tile a few
/// pixels clear of every tree is outside.
#[test]
fn the_gaps_between_a_fills_shapes_are_outside() {
    let mut d = String::new();
    let mut trees = Vec::new();
    for i in 0..12u8 {
        let k = 40.0 + 70.0 * f32::from(i);
        for (cx, cy) in [(k, k), (900.0 - k, k)] {
            d += &format!("M{} {cy}a22 22 0 1 0 44 0a22 22 0 1 0 -44 0Z", cx - 22.0);
            trees.push([cx - 22.0, cy - 22.0, cx + 22.0, cy + 22.0]);
        }
    }
    let (path, _) = parse_path_data(&d);
    for rule in [FillRule::NonZero, FillRule::EvenOdd] {
        let style = PathStyle::Fill(rule);
        let prog = program(&path, &vector::IDENTITY, &style, 1.0).expect("a program");
        let g = prog.tiles().expect("tiles");
        let mut clear = 0;
        for row in 0..g.rows {
            for col in 0..g.cols {
                let t = [g.xs[col], g.ys[row], g.xs[col + 1], g.ys[row + 1]];
                // Clear of a tree's box by more than the margin and how far its curves' pieces reach past it.
                let m = 4.0 * MARGIN_PX;
                let far = |b: &[f32; 4]| t[2] < b[0] - m || t[0] > b[2] + m || t[3] < b[1] - m || t[1] > b[3] + m;
                let cover = g.covers[row * g.cols + col];
                if trees.iter().all(far) {
                    assert_eq!(cover, TileCover::Outside, "{rule:?}: tile ({col}, {row}) {t:?}");
                    clear += 1;
                }
            }
        }
        let tiles = g.cols * g.rows;
        assert!(clear * 2 > tiles, "{rule:?}: {clear} of {tiles} tiles clear");
    }
}

/// A program made for an animation's whole range of scales is made the same at each of them, one that draws
/// nothing yet included, and covers its path as one made where it's drawn does, at both ends of the range.
#[test]
fn a_motion_makes_one_program_for_all_its_scales() {
    let (path, ok) = parse_path_data("M8 2 C11.3 2 14 4.7 14 8 C14 11.3 11.3 14 8 14 C4.7 14 2 11.3 2 8 Z");
    assert!(ok);
    let t = [1.5, 0.0, 0.0, 1.5, 3.0, 4.0];
    let bounds = bounds_through(&path, &t).unwrap();
    let units = Units::Motion(motion_cut([0.0, 1.4]));
    let made = |s: f32| units.unit(&Xf::new([s, 0.0, 0.0, s, 5.0, 5.0]), &t, bounds).unwrap().0;
    assert!(
        [0.0, 0.3, 1.0, 1.4]
            .iter()
            .all(|&s| made(s).to_bits() == made(1.0).to_bits())
    );
    // Its margin and its tolerance hold at both ends of a range as wide as a cut's.
    for [least, most] in [[0.9, 1.3], [1.0, 1.0001], [0.7, 1.8], [1.2, 1.2]] {
        let cut = motion_cut([least, most]);
        assert!(
            keeps_cut(least, cut) && keeps_cut(most, cut),
            "{least} to {most}: {cut}"
        );
    }
}

/// A stroke is covered from its edges for the texels it would leave empty: a chart's line is, at a phone's size, and
/// neither a small one is, nor one that fills much of its box, thick or doubling back, nor any fill.
#[test]
fn a_big_stroke_that_leaves_its_mask_empty_is_sparse() {
    let stroke = |width: f32| {
        PathStyle::Stroke(Stroke {
            width,
            ..Stroke::default()
        })
    };
    let chart = "M0 50C40 -20 80 120 120 50S200 100 300 0L300 140";
    let hatch: String = (0..60)
        .map(|i| format!("{}{} {}", if i == 0 { 'M' } else { 'L' }, i * 5, 140 * (i % 2)))
        .collect();
    let at = |scale: f32| [scale, 0.0, 0.0, scale, 3.5, -8.0];
    for (name, d, style, scale, want) in [
        ("a line", chart, stroke(2.0), 3.0, true),
        ("a small line", chart, stroke(2.0), 1.0, false),
        ("a thick line", chart, stroke(30.0), 3.0, false),
        ("a hatch", hatch.as_str(), stroke(2.0), 3.0, false),
        ("a closed box", "M0 0H300V140H0Z", stroke(1.0), 3.0, true),
        ("a fill", chart, PathStyle::Fill(FillRule::NonZero), 3.0, false),
    ] {
        let (path, _) = parse_path_data(d);
        let t = at(scale);
        let bounds = bounds_through(&path, &t).expect("bounds");
        assert_eq!(sparse(&path, &t, &style, bounds), want, "{name}");
    }
}

/// A path's bounds go round all of its points, a curve's control points too, and leave out a coordinate that isn't a
/// number.
#[test]
fn bounds_go_round_every_point() {
    let nan = f32::NAN;
    let path = Path::from_segs(vec![
        Seg::Move([3.0, 4.0]),
        Seg::Cubic([-7.0, nan], [5.0, 40.0], [6.0, 5.0]),
        Seg::Quad([nan, -9.0], [8.0, 6.0]),
        Seg::Line([21.0, 7.0]),
        Seg::Close,
    ]);
    assert_eq!(path_bounds(&path), Some([-7.0, -9.0, 21.0, 40.0]));
    // Turned by a quarter, then moved.
    let turned = [0.0, 1.0, -1.0, 0.0, 100.0, 200.0];
    assert_eq!(bounds_through(&path, &turned), Some([60.0, 193.0, 109.0, 221.0]));
    assert_eq!(path_bounds(&Path::from_segs(vec![Seg::Close])), None);
    assert_eq!(path_bounds(&Path::from_segs(vec![Seg::Line([nan, nan])])), None);
}
