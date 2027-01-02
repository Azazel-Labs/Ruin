use super::*;
use glyphux_gpu::shaping::ShapingFont;
use std::sync::Arc;

/// A subset of Inter (simple glyphs, composites, variations) as TrueType, and as WOFF2 with glyf and loca
/// transformed, and with hmtx too.
const TTF: &[u8] = include_bytes!("../../../../ruin/fonts/InterSubset.ttf");
// The same file packaged as WOFF 1 with zlib level 9, leaving tables raw
// wherever compression doesn't save space. Physical order differs from tag order.
const WOFF: &[u8] = include_bytes!("../../../../ruin/fonts/InterSubset.woff");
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
fn woff_rebuilds_the_original_sfnt_byte_for_byte() {
    assert_eq!(font_file(WOFF).unwrap().as_ref(), TTF);
    let mut raw = false;
    let mut compressed = false;
    for entry in WOFF[44..].as_chunks::<20>().0.iter().take(tables(TTF).len()) {
        raw |= entry[8..12] == entry[12..16];
        compressed |= entry[8..12] != entry[12..16];
    }
    assert!(raw && compressed);
}

#[test]
fn woff_rejects_bad_lengths_overlaps_and_damaged_streams() {
    for n in [4, 43, 44, 63, WOFF.len() - 1] {
        assert!(font_file(&WOFF[..n]).is_err());
    }
    for (at, v) in [
        (12, 0xffff_0000),
        (12, 1),
        (16, u32::MAX),
        (16, 20),
        (24, 44),
        (36, 52),
        (48, 20),
        (48, u32::MAX),
        (52, u32::MAX),
        (56, u32::MAX),
    ] {
        let mut file = WOFF.to_vec();
        file[at..at + 4].copy_from_slice(&v.to_be_bytes());
        assert!(font_file(&file).is_err(), "offset {at}, value {v}");
    }
    let mut overlaps = WOFF.to_vec();
    overlaps.copy_within(48..52, 68);
    assert!(font_file(&overlaps).is_err());
    for entry in WOFF[44..].as_chunks::<20>().0.iter().take(tables(TTF).len()) {
        let offset = u32::from_be_bytes(entry[4..8].try_into().unwrap()) as usize;
        let mut file = WOFF.to_vec();
        file[offset] ^= 0xff;
        assert!(font_file(&file).is_err(), "offset {offset}");
    }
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

/// `WOFF2` with `blocks` after its tables, as metadata and private data, each with how far from where it should be the
/// header says it is, and `after` at the end.
fn with_blocks(blocks: [Option<(&[u8], i32)>; 2], after: &[u8]) -> Vec<u8> {
    let mut file = WOFF2.to_vec();
    for (block, header) in blocks.into_iter().zip([28, 40]) {
        let Some((bytes, off)) = block else { continue };
        file.resize(file.len().next_multiple_of(4), 0);
        let at = file.len() as i32 + off;
        file.resize(file.len() + off.max(0) as usize, 0);
        file[header..header + 4].copy_from_slice(&at.to_be_bytes());
        file[header + 4..header + 8].copy_from_slice(&(bytes.len() as u32).to_be_bytes());
        file.extend_from_slice(bytes);
    }
    file.extend_from_slice(after);
    let length = file.len() as u32;
    file[8..12].copy_from_slice(&length.to_be_bytes());
    file
}

#[test]
fn a_woff2_files_parts_follow_each_other() {
    let (meta, own) = (&b"metadata."[..], &b"private"[..]);
    for blocks in [
        [None, None],
        [Some((meta, 0)), None],
        [None, Some((own, 0))],
        [Some((meta, 0)), Some((own, 0))],
    ] {
        assert!(font_file(&with_blocks(blocks, &[])).is_ok(), "{blocks:?}");
        let stray = font_file(&with_blocks(blocks, &[0; 4])).unwrap_err();
        assert!(stray.contains("something between"), "{stray}");
    }
    for blocks in [
        [Some((meta, 4)), None],
        [Some((meta, -4)), None],
        [None, Some((own, 4))],
        [None, Some((own, -4))],
        [Some((meta, 0)), Some((own, 4))],
        [Some((meta, 0)), Some((own, -4))],
    ] {
        assert!(font_file(&with_blocks(blocks, &[])).is_err(), "{blocks:?}");
    }
    // A length past any file's.
    let mut long = with_blocks([Some((meta, 0)), None], &[]);
    long[32..36].fill(0xFF);
    assert!(font_file(&long).is_err());
}

#[test]
fn a_woff2_file_is_as_long_as_it_says() {
    for off in [-4i32, 4] {
        let mut file = WOFF2.to_vec();
        file[8..12].copy_from_slice(&(WOFF2.len() as i32 + off).to_be_bytes());
        assert!(font_file(&file).unwrap_err().contains("as long as it says"), "{off}");
    }
}

#[test]
fn left_out_bearings_say_which() {
    // Two glyphs, one with an advance of its own: advance 500, then the bearings that are there.
    let made = |flags: u8, bearings: &[u8]| hmtx(&[&[flags, 1, 0xF4], bearings].concat(), 1, &[7, 9]);
    let whole = Some(vec![1, 0xF4, 0, 7, 0, 9]);
    assert_eq!(made(3, &[]), whole);
    assert_eq!(made(1, &[0, 9]), whole);
    assert_eq!(made(2, &[0, 7]), whole);
    assert_eq!(made(0, &[0, 7, 0, 9]), None, "nothing is left out");
    assert_eq!(made(0xFF, &[]), None, "bits that mean nothing yet");
}
