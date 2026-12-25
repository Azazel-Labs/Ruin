use super::*;
use glyphux_gpu::shaping::ShapingFont;
use std::sync::Arc;

/// A subset of Inter (simple glyphs, composites, variations) as TrueType, and as WOFF2 with glyf and loca
/// transformed, and with hmtx too.
const TTF: &[u8] = include_bytes!("../../../../ruin/fonts/InterSubset.ttf");
const WOFF2: &[u8] = include_bytes!("../../../../ruin/fonts/InterSubset.woff2");
const WOFF2_HMTX: &[u8] = include_bytes!("../../../../ruin/fonts/InterSubset-hmtx.woff2");

/// An sfnt's tables by tag.
fn tables(font: &[u8]) -> Vec<([u8; 4], &[u8])> {
    let n = usize::from(u16::from_be_bytes([font[4], font[5]]));
    (0..n)
        .map(|i| {
            let r = &font[12 + 16 * i..];
            let at = u32::from_be_bytes(r[8..12].try_into().unwrap()) as usize;
            let len = u32::from_be_bytes(r[12..16].try_into().unwrap()) as usize;
            (r[..4].try_into().unwrap(), &font[at..at + len])
        })
        .collect()
}

#[test]
fn truetype_and_opentype_files_are_read_as_they_are() {
    assert!(matches!(font_file(TTF), Ok(Cow::Borrowed(_))));
    assert!(font_file(b"wOFF....").unwrap_err().contains("WOFF 1"));
    assert!(font_file(b"<svg></svg>").is_err());
}

#[test]
fn a_woff2_file_is_the_font_it_was_made_from() {
    for file in [WOFF2, WOFF2_HMTX] {
        let decoded = font_file(file).unwrap().into_owned();
        let (want, got) = (tables(TTF), tables(&decoded));
        assert_eq!(
            want.iter().map(|t| t.0).collect::<Vec<_>>(),
            got.iter().map(|t| t.0).collect::<Vec<_>>()
        );
        for ((tag, a), (_, b)) in want.iter().zip(&got) {
            // glyf is rebuilt (its padding and flag runs may differ), and head's adjustment and loca with it.
            if !matches!(tag, b"glyf" | b"loca" | b"head") {
                assert_eq!(a, b, "{}", String::from_utf8_lossy(tag));
            }
        }
        // Every glyph's outline, as drawn and at another weight through the variations.
        let font = |bytes: &[u8]| ShapingFont::new(0, Arc::new(bytes.to_vec()), 0).unwrap();
        let (a, b) = (font(TTF), font(&decoded));
        let (a7, b7) = (
            font(TTF).with_variations(1, &[("wght", 700.0)]),
            font(&decoded).with_variations(1, &[("wght", 700.0)]),
        );
        let glyphs = u16::from_be_bytes(
            tables(TTF).iter().find(|t| &t.0 == b"maxp").unwrap().1[4..6]
                .try_into()
                .unwrap(),
        );
        assert!(glyphs > 30);
        for g in 0..u32::from(glyphs) {
            assert_eq!(a.outline(g), b.outline(g), "glyph {g}");
            assert_eq!(a7.outline(g), b7.outline(g), "glyph {g} at 700");
        }
    }
}

#[test]
fn a_broken_woff2_file_is_reported_not_read() {
    for cut in [10, 60, WOFF2.len() / 2, WOFF2.len() - 40] {
        assert!(font_file(&WOFF2[..cut]).is_err(), "cut at {cut}");
    }
    let mut flipped = WOFF2.to_vec();
    let mid = flipped.len() / 2;
    flipped[mid] ^= 0xFF;
    // Whatever it decodes to, it doesn't panic.
    let _ = font_file(&flipped);
}
