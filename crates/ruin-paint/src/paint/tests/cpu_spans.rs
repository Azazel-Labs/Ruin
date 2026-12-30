//! The CPU renderer's runs of pixels covered whole ([`cpu::Renderer`]) draw what it draws pixel by pixel.

use super::cpu_redrawn::assert_told;
use super::*;
use crate::paint::cpu::Region;

/// `list` drawn pixel by pixel, the reference, and as the renderer draws it, fresh.
fn both(list: &DisplayList, engine: &mut TextEngine) -> (cpu::Image, cpu::Image) {
    let mut reference = cpu::Renderer::new();
    reference.raster.per_pixel = true;
    let expected = reference.render(list, engine, None).clone();
    let actual = cpu::render(list, engine);
    (expected, actual)
}

pub(super) fn assert_same(expected: &cpu::Image, actual: &cpu::Image, what: &str) {
    assert_eq!(
        (expected.width, expected.height),
        (actual.width, actual.height),
        "{what}"
    );
    if let Some(i) = (0..expected.pixels.len()).find(|&i| expected.pixels[i] != actual.pixels[i]) {
        let p = i / 4;
        let (x, y) = (p % expected.width as usize, p / expected.width as usize);
        panic!(
            "{what}: pixel ({x}, {y}) is {:?}, drawn pixel by pixel {:?}",
            actual.pixel(x as u32, y as u32),
            expected.pixel(x as u32, y as u32)
        );
    }
}

/// A small random generator, the same every run.
struct Rng(u32);

impl Rng {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    fn below(&mut self, n: u32) -> u32 {
        self.next() % n
    }

    /// A coordinate: whole, a quarter, a 256th, or anything.
    fn coord(&mut self, max: f32) -> f32 {
        let v = (self.next() % 1_000_000) as f32 / 1_000_000.0 * max;
        match self.below(4) {
            0 => v.floor(),
            1 => (v * 4.0).floor() / 4.0,
            2 => (v * 256.0).floor() / 256.0,
            _ => v,
        }
    }
}

/// Text, its shadow and shapes placed billions of pixels off the page draw nothing, whichever way they're off, and what
/// a transform brings back from there is drawn where it is.
#[test]
fn what_is_billions_of_pixels_away_draws_nothing() {
    let (list, _, mut engine) = draw_with_engine("<p>near</p>", BASE, 60.0, 30.0);
    let near = both(&list, &mut engine).1;
    for side in ["left", "top"] {
        for far in ["3e9px", "-3e9px", "2147483520px", "1e30px", "-1e30px"] {
            for style in [
                "",
                "text-shadow: 2px 2px 3px red",
                "-webkit-text-stroke: 1px red",
                "font-size: 90px",
            ] {
                for turned in ["", "transform: translate(5px, 5px)", "transform: rotate(3deg)"] {
                    let css = format!("{BASE} i {{ position: absolute; {side}: {far}; {style}; {turned} }}");
                    let (list, _, mut engine) = draw_with_engine("<p>near</p><i>far</i>", &css, 60.0, 30.0);
                    let (reference, image) = both(&list, &mut engine);
                    assert_same(&near, &image, &css);
                    assert_same(&reference, &image, &css);
                }
            }
        }
    }
    // Past 2^24, a `f32` holds only every other pixel's place, and further out fewer: a letter still starts on one.
    for far in [16_777_216.0f32, 16_777_218.0, 1e9] {
        let css = format!(
            "{BASE} div {{ transform: translateX({}px) }} i {{ position: absolute; left: {far}px }}",
            -far
        );
        let (list, _, mut engine) = draw_with_engine("<div><i>far</i></div>", &css, 60.0, 30.0);
        let (reference, image) = both(&list, &mut engine);
        assert_same(&reference, &image, &css);
    }
}

/// A clip too long for a mask is cut into a program once, however often it's opened and wherever it's moved, and so is
/// one with too many edges side by side to make one, which draws from its mask.
#[test]
fn a_long_clip_is_cut_once_for_all_it_clips() {
    use crate::paint::edges::CUT;
    for (edges, exact) in [(40, true), (1000, false)] {
        let zigzag: String = (0..edges)
            .map(|k| format!("L{} {}", k * 2100 / edges, k % 2 * 20))
            .collect();
        let page = |uses: usize| {
            format!(
                "<svg width='80' height='80'><clipPath id='c'><path d='M0 0{zigzag}L2100 60L0 60Z'/></clipPath>{}</svg>",
                (0..uses)
                    .map(|k| {
                        let x = k % 7 * 10;
                        format!(
                            "<g transform='translate({x})'><rect clip-path='url(#c)' width='9' height='70' fill='red' /></g>"
                        )
                    })
                    .collect::<String>()
            )
        };
        let cut = |uses: usize| {
            let before = CUT.get();
            let (list, image) = draw(&page(uses), "", 80.0, 80.0);
            assert_eq!(
                list.cmds.iter().filter(|c| matches!(c, Cmd::PushClipPath(_))).count(),
                uses
            );
            (CUT.get() - before, image)
        };
        assert_eq!((cut(1).0, cut(100).0), (1, 1), "{edges} edges");
        // Each is as it is made on its own.
        let (list, _) = draw(&page(8), "", 80.0, 80.0);
        let mut cuts = cpu::Cuts::default();
        for c in &list.cmds {
            let Cmd::PushClipPath(c) = c else { continue };
            let alone = cpu::exact_clip(c, &cpu::Xf::IDENTITY);
            let kept = cpu::exact_clip_snapped(c, &cpu::Xf::IDENTITY, &edges::Units::Drawn, &mut cuts);
            assert_eq!(alone.is_some(), exact, "{edges} edges");
            let parts = |e: Option<cpu::ExactClip<'_>>| e.map(|e| (e.parts().collect::<Vec<_>>(), e.bounds()));
            assert_eq!(parts(alone), parts(kept));
        }
    }
}

/// A clip's exact parts covered a run of pixels at a time ([`cpu::exact_coverage_run`]) cover each as it's
/// covered alone ([`cpu::exact_coverage`]), bit for bit: polygons, circles and ellipses, rounded boxes turned and
/// not, alone and combined, moved, scaled and turned, the pixels in runs with gaps.
#[test]
fn exact_clip_runs_are_covered_as_pixels() {
    use crate::paint::ClipOp;
    use crate::paint::vector::FillRule;
    let mut rng = Rng(0x5eed_c11b);
    let turn = |a: f32| [a.cos(), a.sin(), -a.sin(), a.cos(), 3.0, -2.0];
    for _ in 0..600 {
        let xf = match rng.below(4) {
            0 => cpu::Xf::IDENTITY,
            1 => cpu::Xf::new([1.0, 0.0, 0.0, 1.0, rng.coord(20.0) - 10.0, rng.coord(20.0)]),
            2 => cpu::Xf::new([1.5, 0.0, 0.0, 1.5, rng.coord(20.0), 0.0]),
            _ => cpu::Xf::new([1.2, 0.3, -0.3, 1.2, rng.coord(20.0), 4.0]),
        };
        let mut parts = Vec::new();
        for k in 0..1 + rng.below(3) {
            let to_shape = (rng.below(2) == 0).then(|| turn(rng.coord(3.0)));
            let geom = match rng.below(3) {
                0 => cpu::ExactGeom::Ellipse {
                    center: [rng.coord(80.0), rng.coord(40.0)],
                    radii: [1.0 + rng.coord(40.0), 1.0 + rng.coord(30.0)],
                    to_shape,
                },
                1 => cpu::ExactGeom::Rounded {
                    shape: RRect::new(
                        Rect::new(rng.coord(60.0), rng.coord(30.0), rng.coord(60.0), rng.coord(30.0)),
                        [rng.coord(12.0); 4],
                    ),
                    to_shape,
                },
                _ => {
                    let mut points = [[0.0; 2]; cpu::MAX_EXACT_EDGES];
                    let len = 3 + rng.below(8) as usize;
                    for p in &mut points[..len] {
                        *p = [rng.coord(100.0), rng.coord(50.0)];
                    }
                    cpu::ExactGeom::Polygon { points, len }
                }
            };
            let part = cpu::ExactPart {
                geom,
                rule: [FillRule::NonZero, FillRule::EvenOdd][rng.below(2) as usize],
                op: match k {
                    0 => ClipOp::Union,
                    _ => {
                        [ClipOp::Union, ClipOp::Subtract, ClipOp::Intersect, ClipOp::Difference][rng.below(4) as usize]
                    }
                },
                inverted: rng.below(5) == 0,
                alpha: [1.0, 1.0, 0.5][rng.below(3) as usize],
                whole: false,
                edges: 0,
            };
            parts.push(part.placed(&xf));
        }
        for y in 0..50 {
            let mut x = rng.below(4) as usize;
            while x < 100 {
                let mut xs = Vec::new();
                while xs.len() < 1 + rng.below(cpu::RUN as u32) as usize && x < 100 {
                    xs.push(x);
                    x += 1 + rng.below(3) as usize;
                }
                let mut out = vec![0.0; xs.len()];
                cpu::exact_coverage_run(&parts, &xf, y, &xs, &mut out);
                for (&x, &c) in xs.iter().zip(&out) {
                    let alone = cpu::exact_coverage(&parts, &xf, x, y);
                    assert_eq!(c.to_bits(), alone.to_bits(), "{parts:?} through {xf:?}, at ({x}, {y})");
                }
            }
        }
    }
}

#[test]
fn interior_pixels_are_covered_whole() {
    let mut rng = Rng(0x1234_5678);
    let reg = Region {
        x0: 0,
        y0: 0,
        x1: 120,
        y1: 120,
    };
    let mut found = 0;
    for _ in 0..4000 {
        let rect = Rect::new(
            rng.coord(60.0) - 10.0,
            rng.coord(60.0) - 10.0,
            rng.coord(90.0),
            rng.coord(90.0),
        );
        let radii = match rng.below(3) {
            0 => [0.0; 4],
            1 => [rng.coord(12.0); 4],
            _ => [rng.coord(30.0), rng.coord(3.0), 0.0, rng.coord(60.0)],
        };
        let shape = RRect::new(rect, radii);
        let xf = match rng.below(4) {
            0 => cpu::Xf::IDENTITY,
            1 => cpu::Xf::new([1.0, 0.0, 0.0, 1.0, rng.coord(20.0), rng.coord(20.0)]),
            2 => cpu::Xf::new([1.0, 0.0, 0.0, 1.0, rng.coord(20.0) - 10.0, rng.coord(20.0) - 10.0]),
            _ => cpu::Xf::new([2.0, 0.0, 0.0, 2.0, rng.coord(20.0), 0.0]),
        };
        for y in reg.y0..reg.y1 {
            let (a, b) = cpu::interior(&shape, &xf, y, reg);
            for x in a..b {
                found += 1;
                let cov = cpu::coverage(&shape, &xf, x, y);
                assert_eq!(cov, 1.0, "{shape:?} through {xf:?}, at ({x}, {y})");
            }
        }
    }
    assert!(found > 1_000_000, "only {found} interior pixels");
}

/// Random polygons and circles cut exactly ([`cpu::exact_coverage`]), alone and combined, moved by whole pixels,
/// quarters and anything and scaled: what [`cpu::exact_interior`] finds they cover whole they cover whole.
#[test]
fn exact_clip_interiors_are_covered_whole() {
    use crate::paint::ClipOp;
    use crate::paint::vector::FillRule;
    let mut rng = Rng(0x0bad_cafe);
    let reg = Region {
        x0: 0,
        y0: 0,
        x1: 100,
        y1: 100,
    };
    let mut found = 0;
    for _ in 0..1500 {
        let xf = match rng.below(4) {
            0 => cpu::Xf::IDENTITY,
            1 => cpu::Xf::new([1.0, 0.0, 0.0, 1.0, rng.coord(20.0), rng.coord(20.0)]),
            2 => cpu::Xf::new([1.0, 0.0, 0.0, 1.0, rng.coord(20.0) - 10.0, rng.coord(20.0) - 10.0]),
            _ => cpu::Xf::new([1.5, 0.0, 0.0, 1.5, rng.coord(20.0), 0.0]),
        };
        let mut parts = Vec::new();
        for k in 0..1 + rng.below(3) {
            let geom = match rng.below(3) {
                0 => cpu::ExactGeom::Ellipse {
                    center: [rng.coord(100.0), rng.coord(100.0)],
                    radii: [rng.coord(60.0); 2],
                    to_shape: None,
                },
                _ => {
                    let mut points = [[0.0; 2]; cpu::MAX_EXACT_EDGES];
                    let len = 3 + rng.below(10) as usize;
                    let (cx, cy, r) = (rng.coord(100.0), rng.coord(100.0), 10.0 + rng.coord(60.0));
                    for (i, p) in points[..len].iter_mut().enumerate() {
                        let (t, d) = (
                            i as f32 / len as f32 * std::f32::consts::TAU,
                            r * (0.5 + rng.coord(0.5)),
                        );
                        *p = [cx + d * t.cos(), cy + d * t.sin()];
                    }
                    cpu::ExactGeom::Polygon { points, len }
                }
            };
            let part = cpu::ExactPart {
                geom,
                rule: [FillRule::NonZero, FillRule::EvenOdd][rng.below(2) as usize],
                op: match k {
                    0 => ClipOp::Union,
                    _ => {
                        [ClipOp::Union, ClipOp::Subtract, ClipOp::Intersect, ClipOp::Difference][rng.below(4) as usize]
                    }
                },
                inverted: rng.below(5) == 0,
                alpha: [1.0, 1.0, 1.0, 0.5][rng.below(4) as usize],
                whole: false,
                edges: 0,
            };
            parts.push(part.placed(&xf));
        }
        for y in reg.y0..reg.y1 {
            let (a, b) = cpu::exact_interior(&parts, &xf, y, reg);
            for x in a..b {
                found += 1;
                let cov = cpu::exact_coverage(&parts, &xf, x, y);
                assert_eq!(cov, 1.0, "{parts:?} through {xf:?}, at ({x}, {y})");
            }
        }
    }
    assert!(found > 1_000_000, "only {found} interior pixels");
}

/// A row's coverage worked out at once ([`cpu::coverage_row`]) is each pixel's ([`cpu::coverage`]), bit for bit:
/// plain and rounded boxes, of any corners, big and small, flat and empty, moved by any amount, far out and past
/// the page, and with NaN and infinite sizes and corners.
#[test]
fn rows_of_coverage_are_each_pixels() {
    let mut rng = Rng(0x0dd_ba11);
    let odd = [0.0, -0.0, -3.0, f32::NAN, f32::INFINITY, 1e30, 0.5];
    let pick = |rng: &mut Rng, max: f32| match rng.below(12) {
        0 => odd[rng.below(odd.len() as u32) as usize],
        _ => rng.coord(max),
    };
    let mut row = vec![0.0; 200];
    let mut checked = 0;
    for round in 0..6000 {
        let rect = Rect::new(
            pick(&mut rng, 140.0) - 20.0,
            pick(&mut rng, 60.0) - 10.0,
            pick(&mut rng, 150.0),
            pick(&mut rng, 60.0),
        );
        let radii = match rng.below(4) {
            0 => [0.0; 4],
            1 => [rng.coord(12.0); 4],
            2 => [pick(&mut rng, 30.0), pick(&mut rng, 3.0), 0.0, pick(&mut rng, 60.0)],
            _ => [rng.coord(40.0), rng.coord(40.0), rng.coord(40.0), rng.coord(40.0)],
        };
        let shape = RRect::new(rect, radii);
        let far = if rng.below(8) == 0 { 30_000.0 } else { 0.0 };
        let xf = cpu::Xf::new([1.0, 0.0, 0.0, 1.0, rng.coord(20.0) - 10.0 - far, rng.coord(20.0) - 10.0]);
        for y in 0..70 {
            let (x0, len) = (rng.below(40) as usize, rng.below(160) as usize);
            cpu::coverage_row(&shape, &xf, y, x0, &mut row[..len]);
            for (k, &v) in row[..len].iter().enumerate() {
                let each = cpu::coverage(&shape, &xf, x0 + k, y);
                let same = v.to_bits() == each.to_bits() || (v.is_nan() && each.is_nan());
                assert!(
                    same,
                    "round {round}: {shape:?} through {xf:?} at ({}, {y}): {v} for {each}",
                    x0 + k
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 10_000_000, "{checked}");
}

/// A plain rectangle clip's pixels covered whole, worked out once as it's opened, are those [`cpu::interior`] finds
/// row by row, within any region.
#[test]
fn clip_interiors_are_worked_out_once() {
    let mut rng = Rng(0x5eed_c11b);
    let (w, h) = (140, 130);
    let mut found = 0;
    for _ in 0..3000 {
        let rect = Rect::new(
            rng.coord(80.0) - 10.0,
            rng.coord(80.0) - 10.0,
            rng.coord(90.0),
            rng.coord(90.0),
        );
        let shape = RRect::new(rect, [0.0; 4]);
        let xf = match rng.below(4) {
            0 => cpu::Xf::IDENTITY,
            1 => cpu::Xf::new([1.0, 0.0, 0.0, 1.0, rng.coord(20.0), rng.coord(20.0)]),
            2 => cpu::Xf::new([1.0, 0.0, 0.0, 1.0, rng.coord(20.0) - 10.0, rng.coord(20.0) - 10.0]),
            _ => cpu::Xf::new([2.0, 0.0, 0.0, 2.0, rng.coord(20.0), 0.0]),
        };
        let cpu::Whole::Rect(whole) = cpu::Whole::of(&cpu::ClipShape::Rect(shape), &xf, w, h) else {
            panic!("a plain rectangle's is worked out once");
        };
        let x0 = rng.below(w as u32) as usize;
        let reg = Region {
            x0,
            y0: 0,
            x1: x0 + 1 + rng.below((w - x0) as u32) as usize,
            y1: h,
        };
        for y in 0..h {
            let (a, b) = cpu::interior(&shape, &xf, y, reg);
            let expected = if a < b { (a, b) } else { (0, 0) };
            let (a, b) = (reg.x0.max(whole.x0), reg.x1.min(whole.x1));
            let actual = if a < b && whole.y0 <= y && y < whole.y1 {
                (a, b)
            } else {
                (0, 0)
            };
            assert_eq!(actual, expected, "{shape:?} through {xf:?}, row {y} of {reg:?}");
            found += expected.1 - expected.0;
        }
    }
    assert!(found > 500_000, "only {found} interior pixels");
}

/// What a page's first box paints over whole, worked out once a drawing, holds a piece just where the box covers
/// the piece's first and last rows whole, as [`cpu::interior`] finds them.
#[test]
fn first_covers_are_worked_out_once() {
    let mut rng = Rng(0x1f83_d9ab);
    let (w, h) = (140, 130);
    let mut held = 0;
    for _ in 0..3000 {
        let rect = Rect::new(
            rng.coord(40.0) - 10.0,
            rng.coord(40.0) - 10.0,
            rng.coord(150.0),
            rng.coord(150.0),
        );
        let shape = RRect::new(rect, [0.0; 4]);
        let list = DisplayList {
            size: (w as f32, h as f32),
            cmds: vec![Cmd::Fill {
                shape,
                paint: Paint::Solid(Color::WHITE),
                joins: [false; 4],
            }],
            ..DisplayList::default()
        };
        let xf = match rng.below(3) {
            0 => cpu::Xf::IDENTITY,
            1 => cpu::Xf::new([1.0, 0.0, 0.0, 1.0, rng.coord(20.0), rng.coord(20.0)]),
            _ => cpu::Xf::new([1.0, 0.0, 0.0, 1.0, rng.coord(20.0) - 10.0, rng.coord(20.0) - 10.0]),
        };
        let first = cpu::first_cover(&list, &xf, (w, h));
        for _ in 0..20 {
            let (x0, y0) = (rng.below(w as u32) as usize, rng.below(h as u32) as usize);
            let piece = Region {
                x0,
                y0,
                x1: x0 + 1 + rng.below((w - x0) as u32) as usize,
                y1: y0 + 1 + rng.below((h - y0) as u32) as usize,
            };
            let rows = [piece.y0, piece.y1 - 1];
            let expected = rows
                .iter()
                .all(|&y| cpu::interior(&shape, &xf, y, piece) == (piece.x0, piece.x1));
            assert_eq!(
                first.is_some_and(|f| f.holds(piece)),
                expected,
                "{shape:?} {xf:?} {piece:?}"
            );
            held += usize::from(expected);
        }
    }
    assert!(held > 3000, "only {held} pieces held");
}

/// Every pixel of a row's flat runs is covered as its run says, bit for bit, and the runs that cover nothing
/// cover nothing.
#[test]
fn flat_runs_are_covered_alike() {
    let mut rng = Rng(0x0bad_cafe);
    let reg = Region {
        x0: 0,
        y0: 0,
        x1: 120,
        y1: 120,
    };
    let (mut found, mut partly) = (0, 0);
    for _ in 0..4000 {
        let rect = Rect::new(
            rng.coord(60.0) - 10.0,
            rng.coord(60.0) - 10.0,
            rng.coord(90.0),
            rng.coord(90.0),
        );
        let radii = match rng.below(3) {
            0 => [0.0; 4],
            1 => [rng.coord(12.0); 4],
            _ => [rng.coord(30.0), rng.coord(3.0), 0.0, rng.coord(60.0)],
        };
        let shape = RRect::new(rect, radii);
        let xf = match rng.below(4) {
            0 => cpu::Xf::IDENTITY,
            1 => cpu::Xf::new([1.0, 0.0, 0.0, 1.0, rng.coord(20.0), rng.coord(20.0)]),
            2 => cpu::Xf::new([1.0, 0.0, 0.0, 1.0, rng.coord(20.0) - 10.0, rng.coord(20.0) - 10.0]),
            _ => cpu::Xf::new([2.0, 0.0, 0.0, 2.0, rng.coord(20.0), 0.0]),
        };
        for y in reg.y0..reg.y1 {
            for run in cpu::flat::flat(&shape, &xf, y, reg).as_slice() {
                for x in run.a..run.b {
                    let cov = cpu::coverage(&shape, &xf, x, y);
                    match run.cov > 0.0 {
                        true => assert_eq!(cov, run.cov, "{shape:?} through {xf:?}, at ({x}, {y})"),
                        false => assert!(cov <= 0.0, "{shape:?} through {xf:?}, at ({x}, {y}): {cov}"),
                    }
                    found += 1;
                    partly += usize::from(run.cov > 0.0 && run.cov < 1.0);
                }
            }
        }
    }
    assert!(
        found > 1_000_000 && partly > 20_000,
        "only {found} pixels in runs, {partly} partly covered"
    );
}

/// Middle rows with the same key are covered alike, pixel for pixel, bit for bit.
#[test]
fn middle_rows_are_covered_alike() {
    let mut rng = Rng(0x5eed_1e55);
    let (mut rows, mut shapes) = (0, 0);
    for _ in 0..4000 {
        let rect = Rect::new(
            rng.coord(60.0) - 10.0,
            rng.coord(60.0) - 10.0,
            rng.coord(90.0),
            rng.coord(90.0),
        );
        let radii = match rng.below(3) {
            0 => [0.0; 4],
            1 => [rng.coord(12.0); 4],
            _ => [rng.coord(30.0), rng.coord(3.0), 0.0, rng.coord(60.0)],
        };
        let shape = RRect::new(rect, radii);
        let xf = match rng.below(3) {
            0 => cpu::Xf::IDENTITY,
            1 => cpu::Xf::new([1.0, 0.0, 0.0, 1.0, rng.coord(20.0), rng.coord(20.0)]),
            _ => cpu::Xf::new([1.0, 0.0, 0.0, 1.0, rng.coord(20.0) - 10.0, rng.coord(20.0) - 10.0]),
        };
        let mut seen: Vec<([u32; 2], Vec<f32>)> = Vec::new();
        for y in 0..120 {
            let Some(key) = cpu::flat::middle(&shape, &xf, y) else {
                continue;
            };
            let row: Vec<f32> = (0..120).map(|x| cpu::coverage(&shape, &xf, x, y)).collect();
            // The run covered whole, found without working out each: all of them, for a rounded box (a plain
            // rectangle's may be fewer, where it isn't moved exactly).
            let reg = Region {
                x0: 3,
                y0: y,
                x1: 117,
                y1: y + 1,
            };
            let (a, b) = cpu::flat::whole(&shape, &xf, y, reg);
            let whole: Vec<usize> = (reg.x0..reg.x1).filter(|&x| row[x] == 1.0).collect();
            assert!(
                (a..b).all(|x| row[x] == 1.0),
                "{shape:?} through {xf:?}: row {y}'s run {a}..{b} isn't whole"
            );
            if !shape.is_rect() {
                let all = whole.first().map_or((0, 0), |&a| (a, whole.last().unwrap() + 1));
                assert_eq!(whole.len(), all.1 - all.0, "{shape:?} through {xf:?}: row {y} has gaps");
                assert!(
                    a >= b && whole.is_empty() || (a, b) == all,
                    "{shape:?} through {xf:?}: row {y}'s run {a}..{b}, not {all:?}"
                );
            }
            match seen.iter().find(|(k, _)| *k == key) {
                Some((_, first)) => {
                    let same = first.iter().zip(&row).all(|(a, b)| a.to_bits() == b.to_bits());
                    assert!(
                        same,
                        "{shape:?} through {xf:?}: row {y} isn't covered as the first like it"
                    );
                    rows += 1;
                }
                None => {
                    seen.push((key, row));
                    shapes += 1;
                }
            }
        }
    }
    assert!(rows > 100_000 && shapes > 2000, "only {rows} rows of {shapes} shapes");
}

/// Boxes of every kind, rounded, bordered, clipped, faded, moved by fractions and turned, with text: drawn in
/// runs as pixel by pixel, at three scales.
#[test]
fn runs_draw_what_pixels_do() {
    let css = "body{margin:0;background:#f4f5f7;font-family:Inter;font-size:14px}
        .b{display:inline-block;width:61.3px;height:23.7px;margin:2.25px;background:#fff;border:1px solid #dde0e8;border-radius:4px}
        .r{border-radius:12px 0 3px 40px;border-width:3px 0.5px 7px 2px;background:#2a6}
        .o{overflow:hidden;border-radius:9px;width:150px;height:70px;background:#eee;opacity:0.6}
        .t{transform:translate(3.3px,1.7px)}
        .s{transform:rotate(7deg)}
        .h{overflow:hidden;width:83.5px;height:40.25px}
        .f{opacity:0.5}";
    let body = r#"<div class="b">One</div><div class="b r">Two</div><div class="b t">Three</div>
        <div class="o"><div class="b">Four</div><div class="b r t">Five</div><div class="b s">Six</div></div>
        <div class="h"><div class="b f">Seven</div><div class="b">Eight</div><div class="b r">Nine</div></div>
        <div class="b s r">Ten</div>"#;
    let (list, _, mut engine) = draw_with_engine(body, css, 330.0, 260.0);
    for scale in [1.0, 1.5, 2.0] {
        let list = list.scaled(scale);
        let (expected, actual) = both(&list, &mut engine);
        assert_same(&expected, &actual, &format!("at {scale}x"));
    }
}

/// Filters, backdrops, text and shapes turned inside rounded clips, which skip working out the clips' coverage
/// where they cover a row whole, draw as pixel by pixel.
#[test]
fn filters_and_masks_in_rounded_clips_draw_as_pixels_do() {
    let css = "body{margin:0;background:#f4f5f7;font-family:Inter;font-size:15px}
        .o{overflow:hidden;border-radius:14px 3px 22px 9px;width:170px;height:84px;margin:3.25px;background:#dde}
        .t{transform:rotate(4deg) translate(0.3px,1.6px)}
        .b{filter:blur(2.5px);background:#2a6;width:90px;height:40px}
        .s{filter:drop-shadow(3px 5px 4px rgba(20,30,60,0.6));width:110px;height:30px;background:#fc3;border-radius:6px}
        .f{backdrop-filter:blur(3px) grayscale(1);width:120px;height:50px;margin-top:-30px}
        .g{opacity:0.7}
        svg{display:block}";
    let body = r##"<div class="o"><div class="b">Blurred</div><div class="f">Frosted</div></div>
        <div class="o g"><div class="s t">Shadow, turned</div><p class="t">Text turned in a clip</p></div>
        <div class="o t"><svg width="160" height="80"><path d="M5 70 C40 -20 90 120 155 10 L150 75 Z" fill="#a3c"
            style="transform:rotate(9deg)"/></svg></div>"##;
    let (list, _, mut engine) = draw_with_engine(body, css, 220.0, 290.0);
    for scale in [1.0, 1.5, 2.0] {
        let list = list.scaled(scale);
        let (expected, actual) = both(&list, &mut engine);
        assert_same(&expected, &actual, &format!("at {scale}x"));
    }
}

/// Random fills, borders and clips, moved by whole pixels, quarters, 256ths and anything, drawn in runs as pixel
/// by pixel.
#[test]
fn random_boxes_draw_as_pixels_do() {
    let mut rng = Rng(0x9e37_79b9);
    let mut engine = TextEngine::new();
    for round in 0..40 {
        let list = random_list(&mut rng);
        let (expected, actual) = both(&list, &mut engine);
        assert_same(&expected, &actual, &format!("round {round}"));
    }
}

/// Changes in place drawn again where they were and are, apart, as a fresh drawing has them.
#[test]
fn changes_apart_draw_as_fresh() {
    let mut rng = Rng(0x2545_f491);
    let mut engine = TextEngine::new();
    for round in 0..40 {
        let mut list = random_list(&mut rng);
        let mut renderer = cpu::Renderer::new();
        renderer.render(&list, &mut engine, None);
        for step in 0..4 {
            let mut changed = Vec::new();
            for i in 0..list.cmds.len() {
                if rng.below(5) != 0 {
                    continue;
                }
                let (dx, dy) = (rng.coord(8.0) - 4.0, rng.coord(8.0) - 4.0);
                match &mut list.cmds[i] {
                    Cmd::Fill { shape, .. } | Cmd::Border { outer: shape, .. } => {
                        shape.rect.x += dx;
                        shape.rect.y += dy;
                    }
                    _ => continue,
                }
                changed.push(i..i + 1);
            }
            let before = renderer.image().clone();
            let actual = renderer.render(&list, &mut engine, Some(&changed)).clone();
            let expected = cpu::render(&list, &mut engine);
            assert_same(&expected, &actual, &format!("round {round}, step {step}"));
            assert_told(&before, &renderer, &format!("round {round}, step {step}"));
        }
    }
}

/// A page blended in linear light is the same drawn whole, in bands, and again where it changed; and a renderer told
/// to blend so after drawing in sRGB draws it whole again.
#[test]
fn linear_light_draws_as_fresh_however_its_drawn() {
    let mut rng = Rng(0x1f83_d9ab);
    let mut engine = TextEngine::new();
    let fresh =
        |list: &DisplayList, engine: &mut TextEngine| cpu::render_blended(list, engine, Blend::Linear, &mut |_| None);
    for round in 0..12 {
        let scale = if round % 2 == 0 { 1.0 } else { 8.0 };
        let mut list = random_list(&mut rng).scaled(scale);
        for mut renderer in [cpu::Renderer::new(), banded()] {
            let in_srgb = renderer.render(&list, &mut engine, None).clone();
            assert_same(
                &cpu::render(&list, &mut engine),
                &in_srgb,
                &format!("round {round}, in sRGB"),
            );
            renderer.set_blend(Blend::Linear);
            let actual = renderer.render(&list, &mut engine, Some(&[])).clone();
            assert_same(&fresh(&list, &mut engine), &actual, &format!("round {round}, in light"));
            let boxes = list.cmds.iter().position(|c| matches!(c, Cmd::Fill { .. }));
            if let Some(i) = boxes
                && let Cmd::Fill { shape, .. } = &mut list.cmds[i]
            {
                shape.rect.x += 3.25 * scale;
                let moved = i..i + 1;
                let actual = renderer.render(&list, &mut engine, Some(&[moved])).clone();
                assert_same(&fresh(&list, &mut engine), &actual, &format!("round {round}, moved"));
            }
        }
    }
}

/// Layers, masks, filters and backdrops opened again in memory earlier ones drew in, by the same renderer, and
/// drawn again where boxes inside them move, draw as a fresh drawing has them: a layer opened in kept memory is
/// cleared only where what was drawn in it before reached.
#[test]
fn layers_in_kept_memory_draw_as_fresh() {
    use crate::paint::filter::FilterStep;
    let mut rng = Rng(0x6c07_8965);
    let mut engine = TextEngine::new();
    let mut renderer = cpu::Renderer::new();
    for round in 0..24 {
        let mut cmds = Vec::new();
        for _ in 0..3 {
            let inner = random_list(&mut rng).cmds;
            let (x, y) = (rng.coord(70.0), rng.coord(70.0));
            let rect = Rect::new(x, y, rng.coord(40.0) + 1.0, rng.coord(40.0) + 1.0);
            let blur: Arc<[FilterStep]> = Arc::from([FilterStep::Blur(rng.coord(4.0) + 0.5)]);
            let shadow: Arc<[FilterStep]> = Arc::from([FilterStep::Shadow {
                offset: [rng.coord(6.0) - 3.0, rng.coord(6.0)],
                sigma: rng.coord(3.0),
                color: Color::rgba(0.1, 0.2, 0.4, 0.7),
            }]);
            let layer = Cmd::PushLayer {
                opacity: rng.below(256) as f32 / 255.0,
                blend: [BlendMode::Normal, BlendMode::Multiply][rng.below(2) as usize],
            };
            let (open, close) = match rng.below(6) {
                0 => (vec![layer], vec![Cmd::PopLayer]),
                1 => (vec![Cmd::PushFilter(blur)], vec![Cmd::PopFilter]),
                2 => (vec![Cmd::PushFilter(shadow)], vec![Cmd::PopFilter]),
                3 => {
                    let mask = random_list(&mut rng).cmds;
                    let push = Cmd::PushMask {
                        luminance: rng.below(2) == 0,
                        inverted: rng.below(2) == 0,
                    };
                    let open = [vec![push], mask, vec![Cmd::MaskContent]].concat();
                    (open, vec![Cmd::PopMask])
                }
                4 => {
                    // Of some of the layers around it, or none.
                    let own = rng.below(3) as u8;
                    (Vec::new(), vec![Cmd::Backdrop { rect, steps: blur, own }])
                }
                _ => (Vec::new(), Vec::new()),
            };
            cmds.extend(open.into_iter().chain(inner).chain(close));
        }
        let mut list = DisplayList {
            size: (100.0, 100.0),
            canvas: Color::WHITE,
            cmds,
            ..DisplayList::default()
        };
        let actual = renderer.render(&list, &mut engine, None).clone();
        assert_same(&cpu::render(&list, &mut engine), &actual, &format!("round {round}"));
        for step in 0..3 {
            let mut changed = Vec::new();
            for (i, cmd) in list.cmds.iter_mut().enumerate() {
                if let Cmd::Fill { shape, .. } = cmd
                    && rng.below(6) == 0
                {
                    shape.rect.x += rng.coord(8.0) - 4.0;
                    shape.rect.y += rng.coord(8.0) - 4.0;
                    changed.push(i..i + 1);
                }
            }
            let before = renderer.image().clone();
            let actual = renderer.render(&list, &mut engine, Some(&changed)).clone();
            let expected = cpu::render(&list, &mut engine);
            assert_same(&expected, &actual, &format!("round {round}, step {step}"));
            assert_told(&before, &renderer, &format!("round {round}, step {step}"));
        }
    }
}

/// Pages whose first box covers them, or nearly, drawn in bands and changed in places, serially and in bands, as
/// fresh drawings have them: the pixels under a box that covers them whole needn't be cleared, but all others do.
#[test]
fn first_boxes_paint_over_what_was_there() {
    let mut rng = Rng(0x9b05_688c);
    let mut engine = TextEngine::new();
    for round in 0..24 {
        let mut list = random_list(&mut rng);
        let (x, w) = match rng.below(3) {
            0 => (0.0, 100.0),
            1 => (-3.0, 200.0),
            _ => (rng.coord(1.0), 100.0 - rng.coord(2.0)),
        };
        let a = if rng.below(4) == 0 { 0.5 } else { 1.0 };
        list.cmds.insert(
            0,
            Cmd::Fill {
                shape: RRect::new(Rect::new(x, x, w, w), [0.0; 4]),
                paint: Paint::Solid(Color::rgba(0.2, 0.6, 0.3, a)),
                joins: [false; 4],
            },
        );
        let scale = if round % 2 == 0 { 1.0 } else { 8.0 };
        let mut list = list.scaled(scale);
        for mut renderer in [cpu::Renderer::new(), banded()] {
            let first = renderer.render(&list, &mut engine, None).clone();
            assert_same(&cpu::render(&list, &mut engine), &first, &format!("round {round}"));
            for step in 0..3 {
                let mut changed = Vec::new();
                for i in 1..list.cmds.len() {
                    let (dx, dy) = (
                        rng.coord(8.0 * scale) - 4.0 * scale,
                        rng.coord(8.0 * scale) - 4.0 * scale,
                    );
                    if let Cmd::Fill { shape, .. } | Cmd::Border { outer: shape, .. } = &mut list.cmds[i] {
                        shape.rect.x += dx;
                        shape.rect.y += dy;
                        changed.push(i..i + 1);
                    }
                }
                let actual = renderer.render(&list, &mut engine, Some(&changed)).clone();
                let expected = cpu::render(&list, &mut engine);
                assert_same(&expected, &actual, &format!("round {round}, step {step}"));
            }
        }
    }
}

/// A renderer that draws big pages in bands on four threads.
pub(super) fn banded() -> cpu::Renderer {
    let mut renderer = cpu::Renderer::new();
    renderer.set_jobs(crate::jobs::Pool::new(crate::jobs::Scoped(4)));
    renderer
}

/// Pages drawn in bands on several threads as on one: boxes, text, clips and transforms, at two scales, and
/// random boxes made big.
#[test]
fn bands_draw_as_one() {
    let css = "body{margin:0;background:#f4f5f7;font-family:Inter;font-size:14px}
        .b{display:inline-block;width:61.3px;height:23.7px;margin:2.25px;background:#fff;border:1px solid #dde0e8;border-radius:4px}
        .o{overflow:hidden;border-radius:9px;width:150px;height:70px;background:#eee;opacity:0.6}
        .s{transform:rotate(7deg)}
        .c{clip-path:polygon(0 0,100% 20%,60% 100%);width:90px;height:60px;background:#c42}";
    let body = r#"<p>Some text, wrapped across a line or two, to draw in bands of rows.</p>
        <div class="b">One</div><div class="b s">Two</div><div class="o"><div class="b">Three</div></div>
        <div class="c">Four</div><div class="b">Five</div>"#;
    let (list, _, mut engine) = draw_with_engine(body, css, 330.0, 260.0);
    for scale in [1.5, 2.0] {
        let list = list.scaled(scale);
        let expected = cpu::render(&list, &mut engine);
        let mut renderer = banded();
        let actual = renderer.render(&list, &mut engine, None).clone();
        assert_same(&expected, &actual, &format!("at {scale}x"));
        assert_eq!(renderer.banded, 1, "drawn in bands");
    }
    let mut rng = Rng(0x7f4a_7c15);
    for round in 0..10 {
        let list = random_list(&mut rng).scaled(4.0);
        let expected = cpu::render(&list, &mut engine);
        let mut renderer = banded();
        let actual = renderer.render(&list, &mut engine, None).clone();
        assert_same(&expected, &actual, &format!("round {round}"));
        assert_eq!(renderer.banded, 1, "round {round} drawn in bands");
    }
}

/// Fills whose colors and transforms whose offsets move with time, drawn in bands as in one, at times along the way.
#[test]
fn moving_bands_draw_as_one() {
    use crate::style::transition::{AnimatedValue, Easing, Ops};

    let ctx = LengthCtx {
        font_size: 16.0,
        line_height: 19.2,
        root_font_size: 16.0,
        root_line_height: 19.2,
        viewport: (400.0, 400.0),
        container: (400.0, 400.0),
        units: crate::style::values::FontUnits::DEFAULT,
        root_units: crate::style::values::FontUnits::DEFAULT,
    };
    let matrix = |m| AnimatedValue::Transform(Ops::of(&[TransformFn::Matrix(m)], (0.0, 0.0), &ctx).value());
    let track = |property, from, to| Track {
        node: NodeId::from_bits(1 << 32).unwrap(),
        property,
        from,
        to,
        start: 0.0,
        duration: 1.0,
        easing: Easing::LINEAR,
        pivot: [0.0; 4],
        perspective: [0.0; 3],
        radii_mask: 15,
        scale: 1.0,
        animation: None,
    };
    let mut rng = Rng(0x3c6e_f372);
    let mut engine = TextEngine::new();
    for round in 0..10 {
        let mut list = random_list(&mut rng).scaled(4.0);
        list.tracks.push(track(
            Animatable::BackgroundColor,
            AnimatedValue::Colors([Color::rgba(1.0, 0.0, 0.0, 1.0); 4]),
            AnimatedValue::Colors([Color::rgba(0.0, 0.0, 1.0, 0.5); 4]),
        ));
        let (fills, moves) = (list.cmds.iter(), list.cmds.iter());
        let fills = fills.enumerate().filter(|(_, c)| matches!(c, Cmd::Fill { .. }));
        let moves = moves.enumerate().filter(|(_, c)| matches!(c, Cmd::PushTransform(_)));
        let mut animated: Vec<(u32, u32)> = fills.step_by(2).map(|(i, _)| (i as u32, 0)).collect();
        for (i, _) in moves {
            let from = list.cmds[i].clone();
            let Cmd::PushTransform(t) = from else { continue };
            let mut far = t;
            far[4] += rng.coord(200.0) - 100.0;
            list.tracks.push(track(Animatable::Transform, matrix(t), matrix(far)));
            animated.push((i as u32, list.tracks.len() as u32 - 1));
        }
        animated.sort_unstable();
        list.animated = animated;
        for time in [0.0, 0.4, 1.0] {
            list.time = time;
            let expected = cpu::render(&list, &mut engine);
            let mut renderer = banded();
            let actual = renderer.render(&list, &mut engine, None).clone();
            assert_same(&expected, &actual, &format!("round {round} at {time}"));
            assert_eq!(renderer.banded, 1, "round {round} drawn in bands");
        }
    }
}

/// Many changes in place, drawn again in bands on several threads, as a fresh drawing has them.
#[test]
fn changes_in_bands_draw_as_fresh() {
    let mut rng = Rng(0x6a09_e667);
    let mut engine = TextEngine::new();
    let (mut drawn, mut banded_too) = (0, 0);
    for round in 0..10 {
        let mut list = random_list(&mut rng).scaled(8.0);
        let mut renderer = banded();
        renderer.render(&list, &mut engine, None);
        for step in 0..3 {
            let mut changed = Vec::new();
            for i in 0..list.cmds.len() {
                let (dx, dy) = (rng.coord(64.0) - 32.0, rng.coord(64.0) - 32.0);
                match &mut list.cmds[i] {
                    Cmd::Fill { shape, .. } | Cmd::Border { outer: shape, .. } => {
                        shape.rect.x += dx;
                        shape.rect.y += dy;
                    }
                    _ => continue,
                }
                changed.push(i..i + 1);
            }
            let actual = renderer.render(&list, &mut engine, Some(&changed)).clone();
            let expected = cpu::render(&list, &mut engine);
            assert_same(&expected, &actual, &format!("round {round}, step {step}"));
            drawn += 1;
        }
        // The first drawing, fresh, and the changes big enough.
        banded_too += renderer.banded - 1;
    }
    assert!(banded_too > drawn / 2, "{banded_too} of {drawn} changes drawn in bands");
}

/// Four threads that note how many tasks each batch has, all but the first slow to start.
struct Counted(std::sync::Mutex<Vec<usize>>);

impl crate::jobs::Jobs for Counted {
    fn threads(&self) -> usize {
        4
    }

    fn run(&self, count: usize, task: &(dyn Fn(usize) + Sync)) {
        self.0.lock().unwrap().push(count);
        crate::jobs::Scoped(4).run(count, &|i| {
            if i > 0 {
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            task(i);
        });
    }
}

/// Each raster's task draws bands until none are left, a page and changes to it, which draw as a fresh drawing
/// does whichever task takes which band, the first taking more while the rest are slow to start.
#[test]
fn bands_draw_as_fresh_whichever_task_takes_them() {
    let fill = |x: f32, w: f32, color: Color| Cmd::Fill {
        shape: RRect::new(Rect::new(x, x, w, w), [w / 8.0; 4]),
        paint: Paint::Solid(color),
        joins: [false; 4],
    };
    let mut list = DisplayList {
        size: (1000.0, 1000.0),
        canvas: Color::WHITE,
        cmds: vec![
            fill(0.0, 1000.0, Color::rgba(0.9, 0.9, 0.95, 1.0)),
            fill(100.0, 200.0, Color::rgba(0.2, 0.4, 0.8, 0.8)),
            fill(500.0, 400.0, Color::rgba(0.8, 0.3, 0.2, 1.0)),
        ],
        ..DisplayList::default()
    };
    let mut engine = TextEngine::new();
    let jobs = Arc::new(Counted(std::sync::Mutex::new(Vec::new())));
    let mut renderer = cpu::Renderer::new();
    renderer.set_jobs(crate::jobs::Pool::new(Shared(jobs.clone())));
    let first = renderer.render(&list, &mut engine, None).clone();
    assert_same(&cpu::render(&list, &mut engine), &first, "fresh");
    assert_eq!(
        *jobs.0.lock().unwrap(),
        [5],
        "a whole page on every thread and the calling one"
    );
    // The small box moved a little, then the big one far.
    for (i, x, w) in [(1, 110.0, 200.0), (2, 300.0, 600.0)] {
        jobs.0.lock().unwrap().clear();
        list.cmds[i] = fill(x, w, Color::rgba(0.1, 0.7, 0.3, 0.9));
        let actual = renderer
            .render(&list, &mut engine, Some(std::slice::from_ref(&(i..i + 1))))
            .clone();
        assert_same(&cpu::render(&list, &mut engine), &actual, &format!("box {i} moved"));
        assert_eq!(*jobs.0.lock().unwrap(), [5], "box {i}'s tasks");
    }
    // Drawn in bands alone, the page's own pixels were never needed.
    assert_eq!(renderer.raster.layers[0].px.capacity(), 0, "the page's pixels");
    // What draws into a layer isn't drawn in bands: its pixels are made, and what changes draws as fresh.
    list.cmds.insert(
        2,
        Cmd::PushLayer {
            opacity: 0.5,
            blend: BlendMode::Normal,
        },
    );
    list.cmds.push(Cmd::PopLayer);
    for x in [0.0, 40.0, 80.0] {
        let first = renderer.render(&list, &mut engine, None).clone();
        assert_same(&cpu::render(&list, &mut engine), &first, "layered");
        list.cmds[1] = fill(120.0 + x, 200.0, Color::rgba(0.7, 0.1, 0.3, 0.9));
        list.cmds[3] = fill(320.0 + x, 300.0, Color::rgba(0.3, 0.2, 0.6, 1.0));
        let actual = renderer.render(&list, &mut engine, Some(&[1..2, 3..4])).clone();
        assert_same(
            &cpu::render(&list, &mut engine),
            &actual,
            &format!("layered, moved {x}"),
        );
    }
}

/// A [`crate::jobs::Jobs`] shared with the test that looks at it.
struct Shared(Arc<Counted>);

impl crate::jobs::Jobs for Shared {
    fn threads(&self) -> usize {
        self.0.threads()
    }

    fn run(&self, count: usize, task: &(dyn Fn(usize) + Sync)) {
        self.0.run(count, task);
    }
}

/// Clips, plain and rounded, moved and reshaped from drawing to drawing, drawn again in bands as a fresh drawing
/// has them: what each covers whole, kept from piece to piece of a drawing, is never kept into the next.
#[test]
fn clips_moved_in_bands_draw_as_fresh() {
    let mut rng = Rng(0x510e_527f);
    let mut engine = TextEngine::new();
    let (mut drawn, mut clips) = (0, 0);
    for round in 0..10 {
        let mut list = random_list(&mut rng).scaled(8.0);
        let mut renderer = banded();
        let first = renderer.render(&list, &mut engine, None).clone();
        assert_same(&cpu::render(&list, &mut engine), &first, &format!("round {round}"));
        for step in 0..3 {
            let mut changed = Vec::new();
            for i in 0..list.cmds.len() {
                let Cmd::PushClip(shape) = &mut list.cmds[i] else {
                    continue;
                };
                shape.rect.x += rng.coord(64.0) - 32.0;
                shape.rect.y += rng.coord(64.0) - 32.0;
                shape.rect.w = (shape.rect.w + rng.coord(64.0) - 32.0).max(1.0);
                if rng.below(2) == 0 {
                    shape.radii = [rng.coord(40.0); 4];
                }
                // Closed where it's opened, so all between draws again.
                let close = list.cmds[i..].iter().scan(0i32, |open, c| {
                    *open += match c {
                        Cmd::PushClip(_) => 1,
                        Cmd::PopClip => -1,
                        _ => 0,
                    };
                    Some(*open)
                });
                let end = i + close.take_while(|&o| o > 0).count() + 1;
                changed.push(i..end.min(list.cmds.len()));
                clips += 1;
            }
            let actual = renderer.render(&list, &mut engine, Some(&changed)).clone();
            let expected = cpu::render(&list, &mut engine);
            assert_same(&expected, &actual, &format!("round {round}, step {step}"));
            drawn += 1;
        }
    }
    assert!(clips > drawn, "{clips} clips moved in {drawn} drawings");
}

/// Thirty random fills, borders, clips, fades and transforms over a white 100 by 100 page.
fn random_list(rng: &mut Rng) -> DisplayList {
    {
        let mut cmds = Vec::new();
        let mut open = Vec::new();
        for _ in 0..30 {
            let shape = RRect::new(
                Rect::new(rng.coord(70.0), rng.coord(70.0), rng.coord(50.0), rng.coord(50.0)),
                match rng.below(3) {
                    0 => [0.0; 4],
                    1 => [rng.coord(10.0); 4],
                    _ => [rng.coord(20.0), 0.0, rng.coord(5.0), rng.coord(20.0)],
                },
            );
            let color = Color::rgba(
                rng.below(256) as f32 / 255.0,
                rng.below(256) as f32 / 255.0,
                rng.below(256) as f32 / 255.0,
                if rng.below(2) == 0 {
                    1.0
                } else {
                    rng.below(256) as f32 / 255.0
                },
            );
            match rng.below(9) {
                0..=2 => cmds.push(Cmd::Fill {
                    shape,
                    paint: Paint::Solid(color),
                    joins: [false; 4],
                }),
                3 => cmds.push(Cmd::Border {
                    outer: shape,
                    widths: [rng.coord(4.0), rng.coord(4.0), rng.coord(4.0), rng.coord(4.0)],
                    colors: Rgba8::pack4([color; 4]),
                    dash: [Dash::Solid; 4],
                }),
                4 => {
                    cmds.push(Cmd::PushClip(shape));
                    open.push(Cmd::PopClip);
                }
                5 => {
                    cmds.push(Cmd::PushOpacity {
                        opacity: rng.below(256) as f32 / 255.0,
                    });
                    open.push(Cmd::PopOpacity);
                }
                6 => {
                    let t = match rng.below(3) {
                        0 => [1.0, 0.0, 0.0, 1.0, rng.coord(10.0) - 5.0, rng.coord(10.0) - 5.0],
                        1 => [1.0, 0.0, 0.0, 1.0, rng.coord(10.0), rng.coord(10.0)],
                        _ => [0.9, 0.2, -0.2, 0.9, rng.coord(10.0), 0.0],
                    };
                    cmds.push(Cmd::PushTransform(t));
                    open.push(Cmd::PopTransform);
                }
                _ => {
                    if let Some(close) = open.pop() {
                        cmds.push(close);
                    }
                }
            }
        }
        cmds.extend(open.into_iter().rev());
        DisplayList {
            size: (100.0, 100.0),
            canvas: Color::WHITE,
            cmds,
            ..DisplayList::default()
        }
    }
}
