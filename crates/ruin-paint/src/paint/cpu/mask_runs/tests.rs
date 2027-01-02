use super::*;
use crate::paint::vector::{IDENTITY, LineCap, LineJoin, Stroke, parse_path_data};

/// The mask with every texel summed one after another, and nothing passed over.
fn one_by_one(path: &Path, t: &Transform, style: &PathStyle, sub: [u8; 2]) -> GlyphMask {
    let mut scratch = MaskScratch::default();
    let rule = polygons(path, t, style, sub, &mut scratch);
    let points = scratch.polys.points();
    let least = |k: usize| points.iter().fold(f32::INFINITY, |a, p| a.min(p[k]));
    let most = |k: usize| points.iter().fold(f32::NEG_INFINITY, |a, p| a.max(p[k]));
    if !(least(0) < most(0) && least(1) < most(1)) {
        return GlyphMask::default();
    }
    let [x, y] = corner(least(0), least(1)).unwrap();
    let (w, h) = (side(x, most(0), 2), side(y, most(1), 1));
    let mut acc = vec![0.0; (w + 2) * h + 2];
    for (poly, _) in scratch.polys.iter().filter(|(p, _)| p.len() > 1) {
        for (i, a) in poly.iter().enumerate() {
            let [a, b] = [*a, poly[(i + 1) % poly.len()]].map(|p| [(p[0] - x as f32).min(w as f32), p[1] - y as f32]);
            accumulate_line(&mut acc, w + 2, h, a, b, |_, _, _| {});
        }
    }
    let (mut sum, mut cov) = (0.0f32, Vec::new());
    for (i, d) in acc[..(w + 2) * h].iter().enumerate() {
        sum += d;
        if i % (w + 2) < w {
            cov.push(match rule {
                FillRule::NonZero => sum.abs().min(1.0),
                FillRule::EvenOdd => match sum.abs() % 2.0 {
                    s if s > 1.0 => 2.0 - s,
                    s => s,
                },
            });
        }
    }
    GlyphMask { x, y, w, h, cov }
}

#[test]
fn a_mask_in_runs_is_one_summed_texel_by_texel() {
    let stroke = |width, cap, join| {
        PathStyle::Stroke(Stroke {
            width,
            cap,
            join,
            ..Stroke::default()
        })
    };
    let styles = [
        PathStyle::Fill(FillRule::NonZero),
        PathStyle::Fill(FillRule::EvenOdd),
        stroke(3.0, LineCap::Round, LineJoin::Round),
        stroke(40.0, LineCap::Square, LineJoin::Miter),
    ];
    let paths = [
        "M0 0H15V9H0Z",
        "M1 1L400 30L380 420L20 300Z",
        "M200 10C420 90 380 400 190 390S-20 120 200 10ZM200 90L120 300H290Z",
        "M0 0L300 300L0 300L300 0ZM50 5H51V290H50Z",
        "M10 200C100 -100 200 400 300 90S380 300 390 20",
        // Past the biggest mask, and nothing at all.
        "M0 0L5000 40L60 3000Z",
        "M5 5H90",
        "",
    ];
    let turned = [0.8, 0.35, -0.35, 0.8, 0.0, 0.0];
    // The same room for each, which the one before is to leave empty.
    let mut room = MaskScratch::default();
    for d in paths {
        let path = parse_path_data(d).0;
        for style in &styles {
            for (t, sub) in [(IDENTITY, [0, 0]), (IDENTITY, [1, 3]), (turned, [2, 0])] {
                let whole = one_by_one(&path, &t, style, sub);
                let runs = path_runs_with(&path, &t, style, sub, &mut room).clone();
                let mask = path_mask_with(&path, &t, style, sub, &mut room);
                let bits = |m: &GlyphMask| m.cov.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
                assert!(
                    (mask.x, mask.y, mask.w, mask.h) == (whole.x, whole.y, whole.w, whole.h),
                    "{d}"
                );
                assert!(bits(mask) == bits(&whole), "{d} {style:?} {t:?} {sub:?}");
                let kept = runs.runs.len() * size_of::<Run>() + runs.cov.len() * 4;
                let big = whole.cov.len() > 9_000 && matches!(style, PathStyle::Fill(_));
                assert!(!big || kept < whole.cov.len() * 2, "{d} takes {kept} bytes");
            }
        }
    }
    assert!(room.sums.acc.iter().all(|v| *v == 0.0) && room.sums.marks.iter().all(|m| *m == 0));
}
