//! Draws the page on a sheet of black and white dots. A gray is a pattern of them, the same one Ruin itself makes.
use crate::page::{CLEAR, CORNERS, Color, FACES, GLYPHS, NODES, PICTURES, Ui};
use ruin_small::epaper::{Inks, Mix, Sheet, is_lit};
use ruin_small::{Area, Compiled, Face, NONE, Page, Picture, St, lines};

const SCREEN: Area = Area([0, 0, Ui::WIDTH, Ui::HEIGHT]);

pub fn blank() -> Sheet {
    Sheet::new(Ui::WIDTH as u32, Ui::HEIGHT as u32, Inks::BLACK_AND_WHITE)
}

fn put(sheet: &mut Sheet, x: i32, y: i32, color: Color) {
    sheet.set(x as u32, y as u32, u8::from(is_lit(color, x as u32, y as u32)));
}

fn fill(sheet: &mut Sheet, [from, to]: [i32; 2], y: i32, color: Color) {
    let (from, to) = (from.max(0), to.min(SCREEN.0[2]));
    if from < to && color != CLEAR {
        let mix = Mix {
            inks: [0, 1],
            part: color,
        };
        sheet.fill(from as u32..to as u32, y as u32, mix);
    }
}

/// The dots of a box with rounded corners that are on a row: from the first to past the last.
fn across(Area([l, t, r, b]): Area, radius: i32, y: i32) -> [i32; 2] {
    if y < t || y >= b {
        return [r, r];
    }
    // How many rows it is from the box's nearer edge.
    let down = (y - t).min(b - 1 - y);
    // The dots at each end that the corner covers less than half of.
    let inset = if down < radius {
        let row = &CORNERS[radius as usize][(down * radius) as usize..][..radius as usize];
        row.iter().take_while(|c| **c < 8).count() as i32
    } else {
        0
    };
    [l + inset, r - inset]
}

fn rect(sheet: &mut Sheet, area: Area, st: &St<Color>) {
    let [l, t, r, b] = area.0;
    let [top, right, bottom, left] = st.border.map(i32::from);
    let radius = st.radius as i32;
    let inside = Area([l + left, t + top, r - right, b - bottom]);
    for y in t.max(0)..b.min(SCREEN.0[3]) {
        let [from, to] = across(area, radius, y);
        let [in_from, in_to] = across(inside, (radius - left).max(0), y);
        // With nothing inside on this row, all of it is border.
        let [in_from, in_to] = if in_from < in_to { [in_from, in_to] } else { [to; 2] };
        fill(sheet, [from, in_from], y, st.border_color);
        fill(sheet, [in_from, in_to], y, st.bg);
        fill(sheet, [in_to, to], y, st.border_color);
    }
}

/// Calls `f` with the place of each dot that's on, of some packed rows put at `x` and `y`, that's on the screen.
fn dots(rows: &[u8], [x, y]: [i32; 2], [w, h]: [i32; 2], mut f: impl FnMut(i32, i32, bool)) {
    let wide = (w as usize).div_ceil(8);
    for i in (-y).max(0)..h.min(SCREEN.0[3] - y) {
        let row = &rows[i as usize * wide..][..wide];
        for j in (-x).max(0)..w.min(SCREEN.0[2] - x) {
            f(x + j, y + i, row[j as usize / 8] & 0x80 >> (j & 7) != 0);
        }
    }
}

fn letter(sheet: &mut Sheet, face: &Face, letter: usize, x: i32, base: i32, color: Color) {
    let start = face.starts[letter] as usize;
    let [left, top, w, h] = [0, 1, 2, 3].map(|i| GLYPHS[start + i]);
    let at = [x + left as i8 as i32, base + top as i8 as i32];
    dots(&GLYPHS[start + 4..], at, [w as i32, h as i32], |x, y, on| {
        if on {
            put(sheet, x, y, color);
        }
    });
}

fn picture(sheet: &mut Sheet, Area([l, t, ..]): Area, p: &Picture) {
    dots(p.bits, [l, t], [p.width as i32, p.height as i32], |x, y, on| {
        sheet.set(x as u32, y as u32, u8::from(on));
    });
}

/// Draws the whole page. Its body covers the sheet, so nothing of what was there is left.
pub fn draw(page: &Page<Ui>, sheet: &mut Sheet) {
    for (i, node) in NODES.iter().enumerate() {
        let area = page.area(i);
        if let Some(st) = page.style(i) {
            if st.bg != CLEAR || st.border != [0; 4] {
                rect(sheet, area, st);
            }
            if node.picture != NONE {
                picture(sheet, area, &PICTURES[page.pictures[i] as usize]);
            }
            continue;
        }
        let Area([l, t, r, _]) = area;
        let st = page.style(page.owner[i] as usize).unwrap();
        let face = &FACES[st.face as usize];
        let (ascent, descent, line) = (face.ascent as i32, face.descent as i32, st.line as i32);
        // The half of a dot that's left over goes above the letters, which is where Ruin's own rounding puts it.
        let mut base = t + (line - ascent - descent + 1).div_euclid(2) + ascent;
        lines::<Ui>(page.text(i), st, r - l, |text, _| {
            let mut x = l;
            for at in text.chars().filter_map(|c| face.index(c)) {
                letter(sheet, face, at, x, base, st.color);
                x += face.advances[at] as i32;
            }
            base += line;
        });
    }
}
