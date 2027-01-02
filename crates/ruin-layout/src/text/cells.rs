//! The font of a character grid (`@media (grid)`), a terminal: each character is a cell wide, or two (Chinese,
//! Japanese and Korean, emoji), so text laid out in it is on the terminal's own grid.
//!
//! The terminal draws the characters, in a font of its own, so this one has no outlines: only how wide each is. A
//! glyph's id is its character's own number, by which what's laid out is read back ([`TextEngine::cell_char`]). It's
//! made here rather than kept as a file, as it's nothing but the table of widths.

use super::*;
use crate::style::cells::FAMILY;

mod widths;

/// The font's units per em, whose width is two cells.
const EM: u16 = 16;
/// Where the baseline is in a cell, from its top.
const ASCENT: i16 = 13;

/// The planes of Unicode with characters to draw: the first, emoji and symbols, and ideographs. A font has as many
/// glyphs as a plane has characters.
const PLANES: u32 = 4;

fn within(c: u32, ranges: &[(u32, u32)]) -> bool {
    let i = ranges.partition_point(|&(_, end)| end < c);
    ranges.get(i).is_some_and(|&(start, _)| start <= c)
}

/// East Asian Width W and F, also used when collapsing source line breaks.
pub(crate) fn wide(c: char) -> bool {
    within(c as u32, widths::WIDE)
}

/// How many cells `c` takes: 0 for one drawn with the character before it, 2 for a wide one.
pub fn cells_of(c: char) -> usize {
    if c < '\u{300}' {
        1
    } else if within(c as u32, widths::ZERO) {
        0
    } else if wide(c) {
        2
    } else {
        1
    }
}

/// The font file of one plane of Unicode: its characters' widths, and nothing to draw.
fn font(plane: u32) -> Vec<u8> {
    let first = plane << 16;
    let glyphs = u16::MAX;
    let u16s = |v: &[u16]| v.iter().flat_map(|v| v.to_be_bytes()).collect::<Vec<u8>>();
    let u32s = |v: &[u32]| v.iter().flat_map(|v| v.to_be_bytes()).collect::<Vec<u8>>();
    let descent = ASCENT - EM as i16;

    // Characters to glyphs, in runs: the glyph is the character's number in its plane. Not the first (the glyph for
    // none), controls, nor the halves of a pair.
    let groups: &[(u32, u32)] = match plane {
        0 => &[(0x20, 0x7e), (0xa0, 0xd7ff), (0xe000, 0xfffd)],
        _ => &[(1, 0xfffd)],
    };
    let mut cmap = u16s(&[0, 1, 3, 10]);
    cmap.extend(u32s(&[12]));
    cmap.extend(u16s(&[12, 0]));
    cmap.extend(u32s(&[16 + 12 * groups.len() as u32, 0, groups.len() as u32]));
    for &(a, b) in groups {
        cmap.extend(u32s(&[first + a, first + b, a]));
    }

    let mut head = u16s(&[1, 0, 1, 0]);
    head.extend(u32s(&[0, 0x5f0f_3cf5]));
    head.extend(u16s(&[0, EM]));
    // Dates, then the box around every glyph, the style, the smallest size it's read at, and its glyphs' format.
    head.extend([0; 16]);
    head.extend(u16s(&[0, descent as u16, EM, ASCENT as u16, 0, 8, 2, 0, 0]));

    let mut hhea = u16s(&[1, 0, ASCENT as u16, descent as u16, 0, EM]);
    hhea.extend([0; 22]);
    hhea.extend(u16s(&[glyphs]));

    let mut maxp = u32s(&[0x0000_5000]);
    maxp.extend(u16s(&[glyphs]));

    let hmtx = u16s(
        &(0..u32::from(glyphs))
            .flat_map(|g| {
                let cells = char::from_u32(first + g).map_or(1, cells_of);
                [cells as u16 * EM / 2, 0]
            })
            .collect::<Vec<u16>>(),
    );

    // The underline, just under the baseline and in the same row.
    let mut post = u32s(&[0x0003_0000, 0]);
    post.extend(u16s(&[(-1i16) as u16, 1]));
    post.extend([0; 20]);

    let tables = [
        (*b"cmap", cmap),
        (*b"head", head),
        (*b"hhea", hhea),
        (*b"hmtx", hmtx),
        (*b"maxp", maxp),
        (*b"post", post),
    ];
    let mut out = u32s(&[0x0001_0000]);
    out.extend(u16s(&[tables.len() as u16, 64, 2, 32]));
    let mut at = 12 + 16 * tables.len();
    for (tag, data) in &tables {
        out.extend(tag);
        out.extend(u32s(&[0, at as u32, data.len() as u32]));
        at += data.len().next_multiple_of(4);
    }
    for (_, data) in &tables {
        out.extend(data);
        out.resize(out.len().next_multiple_of(4), 0);
    }
    out
}

/// The fonts of each plane, made once.
fn planes() -> &'static [Arc<Vec<u8>>] {
    static FONTS: OnceLock<Vec<Arc<Vec<u8>>>> = OnceLock::new();
    FONTS.get_or_init(|| (0..PLANES).map(|p| Arc::new(font(p))).collect())
}

/// A character laid out on the grid, and how the terminal is to draw it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellChar {
    pub char: char,
    pub bold: bool,
    pub italic: bool,
}

impl TextEngine {
    /// Adds the fonts of a character grid, once: a family ([`FAMILY`]) of a cell a character, regular and bold,
    /// upright and italic.
    #[doc(hidden)]
    pub fn add_cells(&mut self) {
        if self.cells.is_some() {
            return;
        }
        self.cells = Some(self.faces.len());
        let planes = planes();
        for (weight, italic) in [(400, false), (700, false), (400, true), (700, true)] {
            let info = FaceInfo {
                weight,
                italic,
                variable_weight: None,
            };
            self.faces.push(Face {
                family: FAMILY.into(),
                data: planes[0].clone().into(),
                index: 0,
                info,
                reach: tuned::FaceReach::of(&planes[0], 0, &info),
                system: false,
                ranges: None,
            });
        }
        for font in &planes[1..] {
            self.add_fallback_face(&FallbackFont {
                data: font.clone(),
                info: FaceInfo::default(),
            });
        }
        self.forget_shaped();
    }

    /// The character glyph `glyph` of `font` is, for a font of the grid's; `None` for any other's.
    #[doc(hidden)]
    pub fn cell_char(&self, font: FontId, glyph: u32) -> Option<CellChar> {
        let (face, _) = *self.instance_of.get(font.0 as usize)?;
        let k = face.checked_sub(self.cells?)?;
        let plane = match k {
            0..4 => 0,
            4.. => (k - 3) as u32,
        };
        (plane < PLANES).then_some(())?;
        Some(CellChar {
            char: char::from_u32((plane << 16) + glyph)?,
            bold: plane == 0 && k & 1 == 1,
            italic: plane == 0 && k & 2 == 2,
        })
    }
}
