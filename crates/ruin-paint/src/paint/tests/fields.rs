//! Big and scaled text, drawn from glyphs' distance fields.

use super::*;
use crate::fx::Polyline;
use crate::style::computed::FontStyle;
use crate::text::{
    FIELD_EM, FIELD_FROM, FIELD_RANGE, GlyphSource, OutlineSegment, TextFields, band_coverage, field_coverage,
    glyph_field, sized_field, stroke_field, stroke_from,
};

/// A wide stroke's field has fewer texels to the em, not more of them, and is where the whole field is.
#[test]
fn fields_of_wide_strokes_stay_small() {
    let square = |side: f32| {
        let p = [[0.0, 0.0], [side, 0.0], [side, side], [0.0, side]];
        vec![
            (0..4)
                .map(|i| OutlineSegment::Line([p[i], p[(i + 1) % 4]]))
                .collect::<Vec<_>>(),
        ]
    };
    let (field, em) = sized_field(&square(1.0), 0.0, 0.5, FIELD_EM);
    assert_eq!((field, em), (stroke_field(&square(1.0), 0.0, 0.5), FIELD_EM));
    for (side, stroke) in [(1.0, 40.0), (1.0, 240.0), (1.0, 1e30), (2000.0, 0.0), (2000.0, 3.0)] {
        let (field, em) = sized_field(&square(side), 0.0, stroke, FIELD_EM);
        assert!(em > 0.0 && em < FIELD_EM, "{side} {stroke}: {em}");
        assert!(
            field.w <= 1024 && field.h <= 1024,
            "{side} {stroke}: {} {}",
            field.w,
            field.h
        );
        // Half a texel inside its edges and out, in ems from the middle of the square.
        let (middle, reach) = (side / 2.0, side / 2.0 + stroke / 2.0);
        let covers = |x: f32| {
            let (u, v) = ((middle + x) * em - field.x as f32, -middle * em - field.y as f32);
            field_coverage(field.sample(u - 0.5, v - 0.5), 1.0)
        };
        assert!(covers(reach - 0.75 / em) > 0.9, "{side} {stroke}: inside");
        assert!(covers(reach + 0.75 / em) < 0.1, "{side} {stroke}: outside");
    }
    assert_eq!(sized_field(&square(1.0), 0.0, f32::INFINITY, FIELD_EM).0.w, 0);
}

/// A letter's mask is cut off where a path's is, and what's left of it is what it was.
#[test]
fn masks_of_huge_letters_are_cut_off() {
    let (list, _, mut engine) = draw_with_engine("<p>H</p>", BASE, 200.0, 50.0);
    let (font, _, glyphs) = first_run(&list);
    let glyph = glyphs[0].glyph;
    let whole = cpu::glyph_mask(&mut engine, font, glyph, 2000.0, 0.0, 0);
    let cut = cpu::glyph_mask(&mut engine, font, glyph, 9000.0, 0.0, 0);
    assert!(whole.w < cpu::MAX_PATH_MASK && whole.h < cpu::MAX_PATH_MASK);
    assert_eq!((cut.w, cut.h), (cpu::MAX_PATH_MASK, cpu::MAX_PATH_MASK));
    // The left stem fills its rows from one side to the other, with nothing before it.
    for row in cut.cov.chunks_exact(cut.w) {
        assert!(row[0] == 0.0 && row.iter().all(|c| (0.0..=1.0).contains(c)));
    }
    let last = &cut.cov[cut.w * (cut.h - 1)..];
    assert!(
        last[600] == 1.0 && last[cut.w - 1] == 0.0,
        "the stem, then the gap after it"
    );
}

/// Letters drawn one after another in kept room, from big to small and back and past an empty one, are as in new room.
#[test]
fn a_letter_in_the_last_ones_room_is_as_in_new_room() {
    let (list, _, mut engine) = draw_with_engine("<p>Wig</p>", BASE, 200.0, 50.0);
    let (font, _, glyphs) = first_run(&list);
    let [w, i, g] = [0, 1, 2].map(|n| glyphs[n].glyph);
    let mut room = cpu::MaskScratch::default();
    for (glyph, size) in [(w, 60.0), (i, 12.0), (w, 0.0), (g, 30.0), (w, 900.0), (g, 16.0)] {
        let new = cpu::glyph_mask(&mut engine, font, glyph, size, 0.0, 0);
        let kept = cpu::glyph_mask_with(&mut engine, font, glyph, size, 0.0, 0, &mut room);
        assert_eq!(kept, new, "glyph {glyph} at {size} px");
        room.reuse(kept);
    }
}

/// A letter as broken fonts can have them, millions of ems big, takes no more than another.
#[test]
fn masks_of_letters_that_start_too_far_away_are_empty() {
    struct Bar([f32; 4]);
    impl GlyphSource for Bar {
        fn outline(&mut self, _: FontId, _: u32) -> crate::text::Outline {
            let [x0, y0, x1, y1] = self.0;
            let p = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
            vec![(0..4).map(|i| OutlineSegment::Line([p[i], p[(i + 1) % 4]])).collect()].into()
        }
    }
    let font = TextEngine::new().choose(&[], 400, FontStyle::Normal).font;
    let most = cpu::MAX_PATH_MASK;
    for far in [1e7, 1e9, 1e12, 1e30] {
        for (bar, size) in [
            ([-far, -far, far, far], 0),
            ([0.0, 0.0, 1.0, far], 0),
            ([-far, 0.0, 1.0, 1.0], 0),
            ([far, 0.0, 2.0 * far, 1.0], 0),
            ([0.0, -far, far, 1.0], most),
        ] {
            let mask = cpu::glyph_mask(&mut Bar(bar), font, 0, 16.0, 0.0, 0);
            assert_eq!((mask.w, mask.h), (size, size), "{bar:?}");
            assert_eq!(mask.cov.len(), size * size);
            let mask = cpu::glyph_stroke_mask(&mut Bar(bar), font, 0, 16.0, 0.0, 2.0, 0);
            assert_eq!((mask.w, mask.h), (size, size), "{bar:?}, outlined");
        }
    }
}

#[test]
fn distant_control_points_are_bounded_before_the_glyph_is_clipped() {
    let mut room = cpu::LetterRoom::default();
    let (a, b) = ([-1e10, 0.0], [-1e10, 1.0]);
    for x in [-1e20, -1e38, -f32::MAX] {
        let far = [x, 0.5];
        for segment in [
            OutlineSegment::Quad([a, far, b]),
            OutlineSegment::Cubic([a, far, far, b]),
        ] {
            let mask = cpu::outline_mask(&[vec![segment]], 1.0, 0.0, 0, &mut room);
            assert_eq!(mask, cpu::GlyphMask::default());
        }
    }
}

/// The font and glyphs of the first glyph run in `list`.
fn first_run(list: &DisplayList) -> (FontId, f32, Vec<GlyphPos>) {
    list.cmds
        .iter()
        .find_map(|c| match c {
            Cmd::Glyphs { font, size, glyphs, .. } => Some((*font, *size, list.glyphs[glyphs.range()].to_vec())),
            _ => None,
        })
        .expect("a glyph run")
}

/// How far a glyph's field is from its mask: the coverage they cover, summed, how much they differ by, summed,
/// and the most they differ by at one pixel.
#[derive(Clone, Copy, Debug, Default)]
struct Off {
    total: f32,
    off: f32,
    worst: f32,
}

/// For each glyph of `text` at `size` px: its id and how far its field is from its mask, at each pixel of the mask
/// and one around it, the glyph's origin at 0, 0.
fn field_vs_mask(text: &str, size: f32) -> Vec<(u32, Off)> {
    let css = format!("{BASE} p {{ margin: 0; font-size: {size}px }}");
    let (list, _, mut engine) = draw_with_engine(&format!("<p>{text}</p>"), &css, 2000.0, size * 1.6);
    let (font, run_size, glyphs) = first_run(&list);
    assert_eq!(run_size, size);
    assert!(size >= FIELD_FROM);
    let k = size / FIELD_EM;
    let mut out = Vec::new();
    for g in &glyphs {
        let mask = cpu::glyph_mask(&mut engine, font, g.glyph, size, 0.0, 0);
        let field = glyph_field(&mut engine, font, g.glyph, 0.0);
        if mask.w == 0 {
            continue;
        }
        assert!(field.w > 0, "glyph {} has a mask but no field", g.glyph);
        let mut o = Off::default();
        for j in -1..mask.h as i32 + 1 {
            for i in -1..mask.w as i32 + 1 {
                let (x, y) = (mask.x + i, mask.y + j);
                let want = if i < 0 || j < 0 || i >= mask.w as i32 || j >= mask.h as i32 {
                    0.0
                } else {
                    mask.cov[j as usize * mask.w + i as usize]
                };
                let u = (x as f32 + 0.5 - field.x as f32 * k) / k - 0.5;
                let v = (y as f32 + 0.5 - field.y as f32 * k) / k - 0.5;
                let d = (field_coverage(field.sample(u, v), k) - want).abs();
                o.total += want;
                o.off += d;
                o.worst = o.worst.max(d);
            }
        }
        out.push((g.glyph, o));
    }
    out
}

#[test]
fn big_glyphs_from_fields_cover_what_their_masks_do() {
    let glyphs = field_vs_mask("Hag&amp;8@", 96.0);
    let total: f32 = glyphs.iter().map(|(_, o)| o.total).sum();
    let off: f32 = glyphs.iter().map(|(_, o)| o.off).sum();
    let worst = glyphs.iter().map(|(_, o)| o.worst).fold(0.0, f32::max);
    assert!(total > 1000.0, "the glyphs cover {total} pixels");
    // Edges are smooth either way; the field rounds corners a little, which a pixel's coverage barely shows.
    assert!(off / total < 0.02, "off by {off} of {total} pixels' coverage");
    assert!(worst < 0.5, "a pixel off by {worst}");
}

/// Glyphs whose strokes overlap (A's apex, the notch of M, W's crossing strokes, $'s bar): their fields are made
/// from the outline of what they fill, or the crossings show specks and holes.
#[test]
fn overlapping_strokes_leave_no_holes_in_fields() {
    for (glyph, o) in field_vs_mask("AMVWwk&amp;@$%", 160.0) {
        // & keeps a faint speck (about 0.6 at three pixels) where its strokes cross at a shallow angle.
        assert!(o.worst < 0.7, "glyph {glyph}: a pixel off by {}", o.worst);
        assert!(o.off / o.total < 0.02, "glyph {glyph}: off by {} of {}", o.off, o.total);
    }
}

/// Outlined text keeps its ink however thin the outline: as much as the same strokes' masks have, at each size, and drawn
/// tiny it isn't in a faint box.
#[test]
fn thin_outlines_of_big_text_keep_their_ink() {
    let ink = |size: f32, stroke: f32, fields: bool| {
        let (list, _, mut engine) = draw_with_engine("<p>Oak&amp;8</p>", BASE, 200.0, 50.0);
        let (font, _, glyphs) = first_run(&list);
        let mut total = 0.0;
        for g in &glyphs {
            if !fields {
                let mask = cpu::glyph_stroke_mask(&mut engine, font, g.glyph, size, 0.0, stroke, 0);
                total += mask.cov.iter().sum::<f32>();
                continue;
            }
            let (own, band) = stroke_from(stroke / size, FIELD_EM);
            let (field, em) = sized_field(&engine.outline(font, g.glyph), 0.0, own, FIELD_EM);
            let (k, half) = (size / em, band * em / 2.0 / FIELD_RANGE);
            let across = |n: u32| (n as f32 * k).ceil() as i32 + 1;
            for y in -1..across(field.h) {
                for x in -1..across(field.w) {
                    let rgb = field.sample((x as f32 + 0.5) / k - 0.5, (y as f32 + 0.5) / k - 0.5);
                    total += match half > 0.0 {
                        true => band_coverage(rgb, k, half),
                        false => field_coverage(rgb, k),
                    };
                }
            }
        }
        total
    };
    for size in [48.0, 96.0, 240.0] {
        for stroke in [0.25, 1.0, 2.0, 5.0, 8.0] {
            let (want, got) = (ink(size, stroke, false), ink(size, stroke, true));
            assert!(
                (got / want - 1.0).abs() < 0.05,
                "{stroke}px around {size}px: {got} of {want}"
            );
        }
    }
    let nothing = [0.0; 3];
    assert_eq!(band_coverage(nothing, 0.01, 0.125), 0.0);
    assert_eq!(band_coverage([1.0; 3], 0.01, 0.125), 0.0);
}

#[test]
fn big_text_draws_from_fields_and_small_text_from_masks() {
    let css = format!("{BASE} p {{ margin: 0; font-size: 96px; color: #000 }} b {{ font-size: 16px }}");
    let (list, img, mut engine) = draw_with_engine("<p>H<b>H</b></p>", &css, 200.0, 140.0);
    let mut r = cpu::Renderer::new();
    r.set_backdrop(Color::WHITE);
    r.render(&list, &mut engine, None);
    assert!(!r.raster.fields.is_empty(), "the big H's field");
    assert!(!r.raster.glyphs.is_empty(), "the small H's mask");
    // The big H's stem is solid black, and the page around it white.
    let dark = img.pixels.chunks(4).filter(|p| p[0] < 10).count();
    assert!(dark > 500, "{dark} dark pixels");
}

/// What's drawn from fields, and how fine they are, is as the page says, from one drawing to the next.
#[test]
fn a_page_says_which_text_draws_from_fields() {
    let css = format!("{BASE} p {{ margin: 0; font-size: 30px; color: #000 }} b {{ font-size: 16px }}");
    let (mut list, _, mut engine) = draw_with_engine("<p>H<b>H</b></p>", &css, 200.0, 60.0);
    let mut kept = cpu::Renderer::new();
    kept.render(&list, &mut engine, None);
    let texels = |r: &cpu::Renderer| r.raster.fields.values().map(|f| f.em).collect::<Vec<_>>();
    for (from, em, fields) in [
        (20.0, 64.0, &[64.0][..]),
        (0.0, 32.0, &[32.0, 32.0]),
        (f32::INFINITY, 48.0, &[]),
        (30.0, 48.0, &[48.0]),
    ] {
        list.text_fields = TextFields {
            from,
            em,
            ..TextFields::default()
        };
        // Nothing else changed.
        let live = kept.render(&list, &mut engine, Some(&[])).clone();
        let mut fresh = cpu::Renderer::new();
        assert!(
            live == *fresh.render(&list, &mut engine, None),
            "from {from}, {em} texels"
        );
        assert_eq!(texels(&fresh), fields, "from {from}, {em} texels");
    }
}

/// A letter's flat edges are as sharp from a field as from a mask, wherever its line is: on whole pixels.
#[test]
fn text_from_fields_stands_on_whole_pixels() {
    let glyph = GlyphPos {
        glyph: 1,
        x: 3.3,
        y: 20.4,
    };
    for (size, seen, y) in [
        (24.0, cpu::Seen::Flat, 30.0),
        (24.0, cpu::Seen::InPerspective, 30.65),
        (48.0, cpu::Seen::Flat, 30.65),
    ] {
        let at = cpu::field_at([5.5, 10.25], &glyph, size, seen);
        assert_eq!(at, [8.8, y], "{size}px, {seen:?}");
    }
}

#[test]
fn a_clips_mask_has_an_end_however_far_apart_its_parts_are() {
    use crate::paint::vector::{FillRule, PathBuilder};
    use crate::paint::{ClipPart, ClipPath};
    // More parts than are covered from their edges.
    let square = |x: f32, y: f32| {
        let mut b = PathBuilder::new();
        b.polyline(
            &[[x, y], [x + 40.0, y], [x + 40.0, y + 40.0], [x, y + 40.0]],
            Polyline::Closed,
        );
        ClipPart::new(Arc::new(b.finish()), FillRule::NonZero)
    };
    let mask = |at: &[[f32; 2]]| {
        let clip = ClipPath {
            parts: at.iter().map(|p| square(p[0], p[1])).collect(),
            transform: vector::IDENTITY,
        };
        cpu::clip_mask(&clip, [0, 0])
    };
    let covers = |m: &cpu::GlyphMask, x: i32, y: i32| m.cov[(y - m.y) as usize * m.w + (x - m.x) as usize];
    let m = mask(&[[-1e6, -1e6], [10.0, 20.0], [1e6, 1e6]]);
    assert!(m.w * m.h <= 1 << 24, "{} by {}", m.w, m.h);
    assert_eq!((covers(&m, 30, 40), covers(&m, 60, 40)), (1.0, 0.0));
    // One that's long one way alone keeps all of the other.
    let m = mask(&[[10.0, 20.0], [1e6, 1500.0]]);
    assert_eq!((covers(&m, 30, 40), covers(&m, 60, 40)), (1.0, 0.0));
    assert!(m.y <= 20 && m.y + m.h as i32 >= 1540);
    // One far from its origin is where it is.
    let m = mask(&[[5000.0, 0.0], [5100.0, 0.0]]);
    assert_eq!((covers(&m, 5120, 20), covers(&m, 5060, 20)), (1.0, 0.0));
}

/// Pixels far from a letter's outline are covered as their samples say, without taking them.
#[test]
fn a_row_is_covered_as_its_samples_say() {
    let (list, _, mut engine) = draw_with_engine("<p>OWg8.é</p>", BASE, 200.0, 50.0);
    let (font, _, glyphs) = first_run(&list);
    let mut far = 0;
    for g in glyphs {
        let field = glyph_field(&mut engine, font, g.glyph, 0.0);
        let depths = field.depths();
        far += depths.iter().filter(|d| **d != 0).count();
        // Letters of 5 to 130 pixels to the em, from half a pixel before the field to past its end.
        for px in [0.08, 0.3, 0.33, 0.71, 1.0, 2.03] {
            let at = |i: usize| (i as f32 - 0.37) / px;
            let columns: Vec<_> = (0..(field.w as f32 * px) as usize + 2)
                .map(|x| field.column(at(x)))
                .collect();
            for y in 0..(field.h as f32 * px) as usize + 2 {
                let texels = field.rows_at(at(y));
                let mut row = Vec::new();
                texels.coverage(&columns, &depths, px, &mut row);
                let sampled: Vec<_> = columns.iter().map(|x| field_coverage(texels.sample(x), px)).collect();
                assert_eq!(row, sampled, "glyph {}, {px} pixels to a texel, row {y}", g.glyph);
            }
        }
    }
    assert!(far > 5000, "texels far from an outline: {far}");
}
