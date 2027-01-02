//! Letters that join: in Arabic, each reaches under the next, and a word is one stroke with no seam in it.

use super::*;
use crate::text::FallbackFont;

/// How many separate patches of `image` are darker than half (`dark`), or lighter, of those bigger than nothing.
fn patches(image: &cpu::Image, dark: bool) -> usize {
    let (w, h) = (image.width as usize, image.height as usize);
    let mut left: Vec<bool> = image.pixels.chunks(4).map(|p| (p[0] < 128) == dark).collect();
    let (mut count, mut open) = (0, Vec::new());
    for start in 0..w * h {
        if !left[start] {
            continue;
        }
        count += 1;
        left[start] = false;
        open.push(start);
        while let Some(i) = open.pop() {
            let (x, y) = (i % w, i / w);
            let near = [
                (x > 0).then(|| i - 1),
                (x + 1 < w).then(|| i + 1),
                (y > 0).then(|| i - w),
                (y + 1 < h).then(|| i + w),
            ];
            for n in near.into_iter().flatten() {
                if std::mem::take(&mut left[n]) {
                    open.push(n);
                }
            }
        }
    }
    count
}

/// "Play" in Arabic: alef stands alone, and lam, ain and beh are one stroke, with a dot under it and a hole in the ain.
/// It's drawn from masks when small and from distance fields when big, light and heavy: nothing shows where two letters
/// meet, and no speck where the strokes of one cross.
#[test]
fn joined_letters_have_no_seam() {
    let word = "\u{0627}\u{0644}\u{0639}\u{0628}";
    for weight in [400, 700, 900] {
        for size in [24.0f32, 40.0, 64.0, 96.0, 160.0, 220.0] {
            let what = format!("{size}px at weight {weight}");
            let mut engine = TextEngine::new();
            let font = include_bytes!("../../../../ruin/fonts/NotoSansArabic.woff2");
            assert!(engine.add_fallback_face(&FallbackFont::new(font.to_vec())));
            let css = format!(
                "{BASE} p {{ margin: 0; padding: 0 9px; font-size: {size}px; font-weight: {weight}; color: #000 }}"
            );
            let (list, image, _) = draw_in(
                &format!("<p>{word}</p>"),
                &css,
                (size * 3.0 + 18.0, size * 2.4).into(),
                engine,
            );
            let (origin, glyphs) = list
                .cmds
                .iter()
                .find_map(|c| match c {
                    Cmd::Glyphs { origin, glyphs, .. } => Some((*origin, &list.glyphs[glyphs.range()])),
                    _ => None,
                })
                .expect("a glyph run");
            assert_eq!(glyphs.len(), 4, "{what}");
            // From left to right: beh, ain, lam, alef. Beh meets ain where ain starts, and ain lam where lam does.
            for g in &glyphs[1..3] {
                let (x, y) = (origin[0] + g.x, origin[1] + g.y);
                for j in (y - 0.06 * size).ceil() as u32..(y - 0.02 * size).floor() as u32 {
                    for i in (x - 0.02 * size).floor() as u32..=(x + 0.02 * size).ceil() as u32 {
                        let v = image.pixel(i, j)[0];
                        assert!(v < 40, "{what}: the join at {x}, {y} shows {v} at {i}, {j}");
                    }
                }
            }
            assert_eq!(patches(&image, true), 3, "{what}: the alef, the rest and its dot");
            // The hole in a small ain is less than a pixel wide.
            if size >= 64.0 {
                assert_eq!(patches(&image, false), 2, "{what}: around the word, and in the ain");
            }
        }
    }
}
