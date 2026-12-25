//! What an `@font-face` rule changes of its font file, written into the file's own tables: its glyphs' size, its ascent,
//! descent and line gap, and a palette's colors. Everything that reads the font then agrees on them, whether it shapes,
//! measures or draws.

use super::axes::table_range;

/// The units an em may have in a font file.
const UNITS: std::ops::RangeInclusive<f32> = 16.0..=16384.0;

/// Draws the font's glyphs `scale` times their size, its metrics with them (`size-adjust`), by making its em that much
/// smaller. To a whole unit of the font's: 1000 or 2048 of them are an em, so within a twentieth of a percent. A scale
/// an em can't have the units for goes as far as it can.
pub(crate) fn scale(font: &mut [u8], scale: f32) {
    if let Some(head) = table_range(font, 0, b"head")
        && let Some(em) = read(font, head.start + 18)
        && scale.is_finite()
    {
        let units = (f32::from(em) / scale.max(1e-6))
            .round()
            .clamp(*UNITS.start(), *UNITS.end());
        write(font, head.start + 18, units as u16);
    }
}

/// Sets the font's ascent, descent and line gap to shares of its em (`ascent-override` and the others), those that
/// aren't `None`. Read before [`scale`]: they're shares of the size its glyphs are drawn at.
pub(crate) fn metrics(font: &mut [u8], ascent: Option<f32>, descent: Option<f32>, line_gap: Option<f32>) {
    let (Some(head), Some(hhea)) = (table_range(font, 0, b"head"), table_range(font, 0, b"hhea")) else {
        return;
    };
    let em = f32::from(read(font, head.start + 18).unwrap_or(1000));
    let units = |share: f32| (share * em).round().clamp(0.0, 32767.0) as i16;
    let os2 = table_range(font, 0, b"OS/2").filter(|t| t.len() >= 78);
    // Which of the two tables a font's metrics are read from: `USE_TYPO_METRICS`, or where the first says 0.
    let typographic = os2
        .as_ref()
        .is_some_and(|t| read(font, t.start + 62).unwrap_or(0) & (1 << 7) != 0);
    let old: [i16; 3] = match &os2 {
        Some(t) if typographic => [68, 70, 72].map(|at| read(font, t.start + at).unwrap_or(0) as i16),
        _ => [4, 6, 8].map(|at| read(font, hhea.start + at).unwrap_or(0) as i16),
    };
    let new = [
        ascent.map_or(old[0], units),
        descent.map_or(old[1], |d| -units(d)),
        line_gap.map_or(old[2], units),
    ];
    for (i, v) in new.into_iter().enumerate() {
        write(font, hhea.start + 4 + 2 * i, v as u16);
        if let Some(t) = &os2 {
            write(font, t.start + 68 + 2 * i, v as u16);
        }
    }
    if let Some(t) = &os2 {
        write(font, t.start + 74, new[0].max(0) as u16);
        write(font, t.start + 76, (-new[1]).max(0) as u16);
    }
    // A variable font's changes to them with its axes would be on top of what's set.
    rename(font, b"MVAR", b"mvar");
}

/// Puts `colors` in the place of palette `palette`'s entries, sRGB: in the font's face `index`.
pub(crate) fn palette(font: &mut [u8], index: u32, palette: u16, colors: &[(u16, [u8; 4])]) {
    let Some(cpal) = table_range(font, index, b"CPAL").map(|t| t.start) else {
        return;
    };
    let (Some(entries), Some(first)) = (read(font, cpal + 2), read(font, cpal + 12 + 2 * usize::from(palette))) else {
        return;
    };
    let Some(records) = font
        .get(cpal + 8..cpal + 12)
        .and_then(|b| Some(u32::from_be_bytes(b.try_into().ok()?) as usize))
    else {
        return;
    };
    for &(entry, [r, g, b, a]) in colors {
        let at = cpal + records + 4 * (usize::from(first) + usize::from(entry));
        if entry < entries
            && let Some(record) = font.get_mut(at..at + 4)
        {
            record.copy_from_slice(&[b, g, r, a]);
        }
    }
}

fn read(font: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(font.get(at..at + 2)?.try_into().ok()?))
}

fn write(font: &mut [u8], at: usize, v: u16) {
    if let Some(b) = font.get_mut(at..at + 2) {
        b.copy_from_slice(&v.to_be_bytes());
    }
}

/// Renames table `from`, so nothing reads it.
fn rename(font: &mut [u8], from: &[u8; 4], to: &[u8; 4]) {
    let count = usize::from(read(font, 4).unwrap_or(0));
    for r in (0..count).map(|i| 12 + 16 * i) {
        if let Some(tag) = font.get_mut(r..r + 4)
            && tag == from
        {
            tag.copy_from_slice(to);
        }
    }
}
