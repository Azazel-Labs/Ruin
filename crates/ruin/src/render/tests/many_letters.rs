//! A page with more different letters drawn from distance fields than the image atlas holds, as a Chinese one can have,
//! draws every one of them.

use super::*;
use crate::paint::GlyphRun;
use crate::style::computed::FontStyle;
use crate::text::{Outline, OutlineSegment, TextEngine};

/// Letters as big and as full of strokes as Chinese ones, each glyph id another: seven strokes across and down, as long as
/// its bits say.
struct Strokes;

impl GlyphSource for Strokes {
    fn outline(&mut self, _: FontId, glyph: u32) -> Outline {
        let stroke = |i: u32| {
            let long = [0.52, 0.92][(glyph >> (2 * i) & 1) as usize];
            let from = [0.0, 0.92 - long][(glyph >> (2 * i + 1) & 1) as usize];
            let (x, y) = (0.04 + from, 0.13 * i as f32 - 0.1);
            // Four across and three down.
            let [x0, y0, x1, y1] = match i % 2 {
                0 => [x, y, x + long, y + 0.07],
                _ => [y + 0.1, x - 0.14, y + 0.17, x - 0.14 + long],
            };
            let p = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
            (0..4).map(|k| OutlineSegment::Line([p[k], p[(k + 1) % 4]])).collect()
        };
        (0..7).map(stroke).collect::<Vec<_>>().into()
    }
}

/// A page in a scene of `count` different letters, `first` the first, in lines of 60.
fn page(count: u32, first: u32) -> DisplayList {
    let font = TextEngine::new().choose(&[], 400, FontStyle::Normal).font;
    let mut list = DisplayList {
        size: (2000.0, 2000.0),
        in_world: true,
        ..DisplayList::default()
    };
    for line in (0..count).step_by(60) {
        let start = list.glyphs.len() as u32;
        let letters = line..(line + 60).min(count);
        list.glyphs.extend(letters.map(|i| GlyphPos {
            glyph: first + i,
            x: (i - line) as f32 * 32.0,
            ..GlyphPos::default()
        }));
        list.cmds.push(Cmd::Glyphs {
            font,
            size: 32.0,
            color: Color::BLACK,
            skew: 0.0,
            blur: 0.0,
            stroke: 0.0,
            mask: false,
            origin: [0.0, 30.0 + line as f32 / 60.0 * 36.0],
            glyphs: GlyphRun {
                start,
                end: list.glyphs.len() as u32,
            },
        });
    }
    list
}

/// Prepares `list`, and checks that each of its letters is drawn, from texels that are its own and that hold its field.
fn draws_all(core: &mut RenderCore, texels: &mut Texels, list: &DisplayList) {
    core.prepare(list, &mut Strokes);
    texels.take(core);
    let fields: Vec<[u32; 2]> = (core.cpu_hot.iter())
        .filter(|h| h.kind & KIND == FIELD)
        .map(|h| core.cpu_colds[h.more as usize].aux1)
        .map(|a| [a[0], a[1]])
        .collect();
    assert!(!core.left_out());
    assert_eq!(fields.len(), list.glyphs.len(), "every letter is drawn");
    let mut taken = vec![false; texels.rgba.len()];
    for (g, [uv, size]) in list.glyphs.iter().zip(fields) {
        let (x, y) = ((uv & 0xffff) as usize, (uv >> 16) as usize);
        let (w, h) = ((size & 0xffff) as usize, (size >> 16) as usize);
        let em = core.atlas.field_em();
        let outline = Strokes.outline(list_font(list), g.glyph);
        // One in sixteen, as making them takes most of the test's time.
        let field = (g.glyph % 16 == 0).then(|| crate::text::sized_field(&outline, 0.0, 0.0, em).0.rgba);
        for j in 0..h {
            let at = (y + j) * texels.side + x;
            assert!(
                !taken[at..at + w].contains(&true),
                "letter {} shares its texels",
                g.glyph
            );
            taken[at..at + w].fill(true);
            if let Some(field) = &field {
                let row = field[j * w * 4..][..w * 4].as_chunks::<4>().0;
                assert!(texels.rgba[at..at + w] == *row, "letter {}'s own field", g.glyph);
            }
        }
    }
}

fn list_font(list: &DisplayList) -> FontId {
    match list.cmds[0] {
        Cmd::Glyphs { font, .. } => font,
        _ => unreachable!("a page of text"),
    }
}

/// The image atlas, as a backend has it.
#[derive(Default)]
struct Texels {
    side: usize,
    rgba: Vec<[u8; 4]>,
}

impl Texels {
    fn take(&mut self, core: &mut RenderCore) {
        let side = core.image_atlas_size() as usize;
        if self.side != side {
            (self.side, self.rgba) = (side, vec![[0; 4]; side * side]);
        }
        for w in core.image_writes() {
            for (j, row) in w.pixels.as_chunks::<4>().0.chunks_exact(w.width as usize).enumerate() {
                let at = (w.y as usize + j) * side + w.x as usize;
                self.rgba[at..at + row.len()].copy_from_slice(row);
            }
        }
        core.clear_writes();
    }
}

#[test]
fn a_page_of_three_thousand_different_letters_draws_them_all() {
    let mut core = RenderCore::new(8192);
    let mut texels = Texels::default();
    draws_all(&mut core, &mut texels, &page(300, 0));
    assert_eq!(core.atlas.field_em(), 64.0, "they fit as they are");
    draws_all(&mut core, &mut texels, &page(3000, 0));
    assert_eq!(core.atlas.field_em(), 32.0, "they fit half as fine");
    // The same page again, and others as big, draw from what they have.
    core.prepare(&page(3000, 0), &mut Strokes);
    assert_eq!(core.image_writes().count(), 0, "nothing to send again");
    draws_all(&mut core, &mut texels, &page(3000, 700));
    assert_eq!(core.atlas.field_em(), 32.0);
    // Once few letters are left, they're as fine as they were.
    draws_all(&mut core, &mut texels, &page(100, 0));
    draws_all(&mut core, &mut texels, &page(100, 0));
    assert_eq!(core.atlas.field_em(), 64.0);
}

#[test]
fn letters_get_softer_before_any_is_missing_in_little_memory() {
    let mut core = RenderCore::new(8192);
    // An atlas of a megabyte: 36 letters as fine as they're asked for, 400 or so at a quarter of that.
    core.set_image_budget(2 << 20);
    let mut texels = Texels::default();
    draws_all(&mut core, &mut texels, &page(300, 0));
    assert_eq!(core.atlas.field_em(), 16.0);
    // Past that nothing more can be done but to say so.
    core.prepare(&page(2000, 0), &mut Strokes);
    assert!(core.left_out());
    core.set_image_budget(IMAGE_BUDGET);
    draws_all(&mut core, &mut Texels::default(), &page(300, 0));
    assert_eq!(core.atlas.field_em(), 64.0, "with more room, as fine again");
}
