//! The whole of a text drawn very small, as in VS Code's minimap: which of its lines there's room for, where what's on
//! screen is among them, and the pixels.

/// How many of the screen's pixels are free before the first character of each line.
const BEFORE: usize = 8;

/// How many characters of a line there's room for at most.
const MOST_COLUMNS: f64 = 120.0;

/// How wide the scrollbar beside it is, in the page's pixels.
pub(crate) const BAR: f64 = 14.0;

/// How many characters there are pictures of.
const LETTERS: usize = 96;

/// How much of each pixel the characters from the space on cover, one pixel wide and two tall, and then two wide and four
/// tall. These are VS Code's (MIT: see `editor/LICENSE`).
static SMALL: [u8; LETTERS * 2] = bytes(
    "0000511d6300cf609c709645a78432005642574171487021003c451900274d35d762755e8b629c5ba856af57ba649530c167d1512a272a3f\
     6038604460398526bca2a968db6f8957c768be5fbe2fb467cf5d8d5b795dc7625b5dff50de64c466db2fc47cd860a65e9a2eb96cb54ce06d\
     a763ab2ea26860524d3763536601005116008177a8705e53ab738e6a982f88baa35b5f5b626d9c636b449b737e5b7b678598869a662f6b5b\
     8542706c704c80736a607578685b70594a49715a4522e792",
);
static LARGE: [u8; LETTERS * 8] = bytes(
    "000000000000000055394f383d2800008b8b1f210002000081b1cbcbcc820000847aaf6b9aaf2119be08b8881ad60000a44fd07dccf10701\
     5338130c00000000385972265f390b406e2437634b4b48031b12b8a0847000001e15b29a402f0000000000004b33460b00007a752c2a0000\
     000000004d3900000084394b82013400aba5cfc7ad9c0302a45a3e5a98ab000089a43382d97900008ba54aa087a70a0248a6a7ae6dbe0000\
     bf6f94987ea40a01a06dcfa7a7a9030496c32f77891d0000a99fb1a0afa80603b29ab9ca75930d010c0948354d3900000c0948354f37460d\
     0028be673d8400000000af9d7b6e00002b007aa8933400007aa642675c2700007984cfb9c3985b768772a8a6b7b20000caaecaafc4b70000\
     9f94a6009f840009d09f9ba4ca9c0000cc8fc76dc87f0000c991c472a2000000a894a48ca7b501079ba2c9c69ba20000b19a5d3fa8900000\
     5ca6009da2960901b0a7f0669fb200009d009e00b7890000dad0f5d092820000d294d4c48bd10000b5a7a4a3b1a50402cab6cba6a2000000\
     b5a7a4a3b1a8044fcdadd19d9cb00000b7778f7b8aae0803c9ab5d3f5d3f00009ea09ea0bab006039ea0989a8c7900009b9ef4d6b7c00000\
     a9a7816caca80000abac84705d3f000096da635cdc8c00006f486f266f263d4784006124097b00374f6d2d6d2d6d4a3a9587232200000003\
     0000000000008d8939130000000000002e22a5c9cbc70600ab25c0b5c9b400061a2db04ca67001082aa6bebebfc606002321dacbc19e0308\
     7aa08b6768380000282fbac0b8ca7a88ad25bba5a29900004c396c5894a6000040485a6e356e9442a32cd17eada70000b423792362860000\
     3e2de9c1d7b500002f25bba5a2990000231db6afb4a804023025c0b5cab588062b2cbdbec0c706882435a75ca20000002326bd6a82a90804\
     8b4b9a5a668000002423a09cb4bb060025259c9d8a7900001c1fcab2c7c700002a2a9387aba200002626a4a47d6e9d14333163a0c8750000\
     4b6f9c2d643a257049364936493647358a34438355497f1a0000a24c1d590000d38dffbdd4cd3126",
);

/// Reads two hexadecimal digits for each byte.
const fn bytes<const N: usize>(digits: &str) -> [u8; N] {
    let digits = digits.as_bytes();
    assert!(digits.len() == N * 2);
    let mut out = [0; N];
    let mut i = 0;
    while i < N {
        out[i] = digit(digits[i * 2]) << 4 | digit(digits[i * 2 + 1]);
        i += 1;
    }
    out
}

const fn digit(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => c - b'a' + 10,
        _ => panic!("not a hexadecimal digit"),
    }
}

/// How large it is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Size {
    /// How wide it is on the page.
    pub(crate) wide: f64,
    /// Its picture's size, in the screen's pixels.
    pub(crate) pixels: (usize, usize),
    /// How many of those a character is wide. It's twice as tall, and so is a line.
    pub(crate) letter: usize,
    /// How many of them one of the page's pixels is.
    pub(crate) ratio: f64,
}

impl Size {
    /// How large it is beside text that's `tall` pixels tall and has `room` for both, when a character is `letter` wide and
    /// the screen has `ratio` pixels for one of the page's.
    pub(crate) fn of(room: f64, tall: f64, letter: f64, ratio: f64) -> Size {
        let scale = if ratio >= 2.0 {
            2.0
        } else {
            (ratio + 0.125).floor().max(1.0)
        };
        let small = scale / ratio;
        // As much of the text's columns as there are in view.
        let columns = ((room - BAR - 2.0) * small / (letter + small)).floor().max(0.0);
        let wide = (columns + BEFORE as f64).min((MOST_COLUMNS * small).floor());
        Size {
            wide,
            pixels: ((ratio * wide) as usize, (ratio * tall) as usize),
            letter: scale as usize,
            ratio,
        }
    }

    /// How tall a line is on the page.
    fn line(&self) -> f64 {
        (self.letter * 2) as f64 / self.ratio
    }
}

/// Where the text is scrolled to, and how much of it there is. All of it in the page's pixels, but for the count of lines.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Scrolled {
    pub(crate) top: f64,
    /// How tall what's on screen is, and all that there is to scroll to.
    pub(crate) tall: f64,
    pub(crate) all: f64,
    /// How tall a line is, and how many there are.
    pub(crate) line: f64,
    pub(crate) lines: usize,
}

/// Which lines it has, and where it marks what's on screen.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Layout {
    /// The first line, and the one after the last.
    pub(crate) first: usize,
    pub(crate) end: usize,
    /// How far down the mark is, and how tall. `None` when all of the text is on screen.
    pub(crate) mark: Option<(f64, f64)>,
    /// How far the mark goes for each pixel that the text is scrolled by.
    per: f64,
    /// Where the text was scrolled to for it, and how tall all of that was.
    top: f64,
    all: f64,
}

impl Layout {
    /// What a minimap of this size has, after it was as in `before`.
    pub(crate) fn of(size: &Size, at: &Scrolled, before: &Layout) -> Layout {
        let line = size.line();
        let fit = size.pixels.1 / (size.letter * 2);
        let tall = (at.tall / at.line * line).floor();
        let lowest = (at.lines as f64 * line - tall).max(0.0).min(at.tall - tall);
        let per = if at.all > at.tall {
            lowest / (at.all - at.tall)
        } else {
            0.0
        };
        let down = at.top * per;
        let all = Layout {
            first: 0,
            end: at.lines,
            mark: (lowest > 0.0).then_some((down, tall)),
            per,
            top: at.top,
            all: at.all,
        };
        if fit >= at.lines {
            return all;
        }
        let row = (at.top / at.line).floor();
        // From 1, as it is in VS Code, where the first line in view counts as one less while it's the first of all.
        let from = if row > 0.0 {
            row + 1.0
        } else {
            (at.top / at.line).max(1.0)
        };
        let mut first = (from - down / line).floor().max(1.0) as usize - 1;
        // It never goes back a line while the text goes on.
        if before.all == at.all {
            if before.top > at.top {
                first = first.min(before.first);
            } else if before.top < at.top {
                first = first.max(before.first);
            }
        }
        Layout {
            first,
            end: at.lines.min(first + fit),
            mark: Some(((at.top / at.line - first as f64) * line, tall)),
            ..all
        }
    }

    /// The line that's so far down in it.
    pub(crate) fn line_at(&self, size: &Size, down: f64) -> usize {
        let line = (down / size.line()).floor().max(0.0) as usize + self.first;
        line.min(self.end.saturating_sub(1))
    }

    /// Where the text is scrolled to when the mark was pulled so far down from where it is.
    pub(crate) fn pulled(&self, by: f64) -> f64 {
        if self.per > 0.0 {
            (self.top + by / self.per).round()
        } else {
            self.top
        }
    }

    /// Where the text is scrolled to for the mark's middle to be so far down.
    pub(crate) fn centered(&self, down: f64) -> f64 {
        let tall = self.mark.map_or(0.0, |mark| mark.1);
        if self.per > 0.0 {
            ((down - tall / 2.0) / self.per).round().max(0.0)
        } else {
            self.top
        }
    }
}

/// How the letters are drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Ink {
    /// They're on light paper, where they're drawn a little thinner.
    pub(crate) light: bool,
    /// How much of them is seen, from 0 to 1.
    pub(crate) opacity: f32,
}

/// The picture: pixels whose colors are multiplied by their alpha.
pub(crate) struct Picture {
    pub(crate) size: Size,
    pub(crate) pixels: Vec<u8>,
    tab: usize,
}

impl Picture {
    pub(crate) fn new(size: Size, tab: usize) -> Picture {
        Picture {
            size,
            pixels: vec![0; size.pixels.0 * size.pixels.1 * 4],
            tab: tab.max(1),
        }
    }

    /// Draws the `row`th line of the picture: `pieces` says where each part of it ends, and its color.
    pub(crate) fn line(&mut self, row: usize, text: &str, pieces: impl Iterator<Item = (usize, [u8; 4])>, ink: Ink) {
        let letter = self.size.letter;
        let letters: &[u8] = if letter == 1 { &SMALL } else { &LARGE };
        let softer = if ink.light { 50.0 / 60.0 } else { 12.0 / 15.0 };
        let softened = |covered: u8| (f64::from(covered) * softer) as u8;
        let mut pieces = pieces.peekable();
        for (x, at, c) in columns(text, self.tab, letter, self.size.pixels.0) {
            while pieces.next_if(|piece| piece.0 <= at).is_some() {}
            let Some(&(_, [r, g, b, a])) = pieces.peek() else {
                return;
            };
            if matches!(c, ' ' | '\t') {
                continue;
            }
            // The half of a character past the first 65,536 that VS Code draws last would do as well.
            let mut units = [0; 2];
            for (i, unit) in c.encode_utf16(&mut units).iter().enumerate() {
                let picture = (usize::from(*unit) + LETTERS - 32) % LETTERS;
                let from = &letters[picture * letter * letter * 2..][..letter * letter * 2];
                let times = if is_wide(c) { 2 } else { 1 };
                for copy in 0..times {
                    let x = x + (i + copy) * letter;
                    if x + letter > self.size.pixels.0 {
                        return;
                    }
                    for (y, covered) in from.chunks_exact(letter).enumerate() {
                        let start = ((row * letter * 2 + y) * self.size.pixels.0 + x) * 4;
                        let Some(to) = self.pixels.get_mut(start..start + letter * 4) else {
                            return;
                        };
                        for (to, &covered) in to.as_chunks_mut::<4>().0.iter_mut().zip(covered) {
                            let a = f32::from(softened(covered)) / 255.0 * ink.opacity * f32::from(a) / 255.0;
                            *to = [r, g, b, 255].map(|c| (f32::from(c) * a).round() as u8);
                        }
                    }
                }
            }
        }
    }

    /// Marks all of the `row`th line faintly.
    pub(crate) fn mark_line(&mut self, row: usize, color: [u8; 4]) {
        self.fill(row, (BEFORE, self.size.pixels.0), color, 0.5);
    }

    /// Marks what's between `from` and `to` in the `row`th line.
    pub(crate) fn mark(&mut self, row: usize, text: &str, (from, to): (usize, usize), color: [u8; 4]) {
        let wide = self.size.pixels.0;
        let (mut start, mut end) = (None, None);
        for (x, at, _) in columns(text, self.tab, self.size.letter, wide) {
            if at >= from && start.is_none() {
                start = Some(x);
            }
            if at >= to && end.is_none() {
                end = Some(x);
            }
        }
        // A space stands for the end of the line.
        let (start, end) = (start.unwrap_or(wide), end.unwrap_or(wide));
        self.fill(row, (start, end), color, 1.0);
    }

    fn fill(&mut self, row: usize, (from, to): (usize, usize), color: [u8; 4], much: f32) {
        let wide = self.size.pixels.0;
        let (from, to) = (from.min(wide), to.min(wide));
        let a = f32::from(color[3]) / 255.0 * much;
        let over = [color[0], color[1], color[2], 255].map(|c| f32::from(c) * a);
        let tall = self.size.letter * 2;
        for y in row * tall..(row + 1) * tall {
            let line = (y * wide + from) * 4..(y * wide + to.max(from)) * 4;
            for to in self.pixels.get_mut(line).unwrap_or_default().as_chunks_mut::<4>().0 {
                for (to, over) in to.iter_mut().zip(over) {
                    *to = (f32::from(*to) * (1.0 - a) + over).round() as u8;
                }
            }
        }
    }
}

/// Each character of a line that there's room for, and a space after the last one: how far to the right it is, where it is
/// in the text, and it.
fn columns(text: &str, tab: usize, letter: usize, wide: usize) -> impl Iterator<Item = (usize, usize, char)> + '_ {
    // VS Code has a tab end where it would if no character were wide.
    let (mut column, mut narrow) = (0, 0);
    let end = std::iter::once((text.len(), ' '));
    text.char_indices().chain(end).map_while(move |(at, c)| {
        let x = BEFORE + column * letter;
        let wide_as = match c {
            '\t' => tab - narrow % tab,
            _ => c.len_utf16(),
        };
        narrow += wide_as;
        column += if is_wide(c) { 2 } else { wide_as };
        (x + letter <= wide).then_some((x, at, c))
    })
}

/// Whether VS Code has a character take up two columns.
fn is_wide(c: char) -> bool {
    matches!(c, '\u{2e80}'..='\u{d7af}' | '\u{f900}'..='\u{faff}' | '\u{ff01}'..='\u{ff5e}' | '\u{ffe0}'..='\u{ffe6}')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::code::json::Json;
    use crate::code::recorded::{number, views};

    /// Does what `conform/code/monaco/record.mjs --what view` did in Monaco, and compares the minimap's size, its lines, its
    /// mark and its letters.
    #[test]
    fn it_is_the_one_that_monaco_has() {
        let (mut count, mut wrong) = (0, Vec::new());
        for (i, (case, editor)) in views().into_iter().enumerate() {
            let of = |name| number(case.get(name).unwrap());
            let size = Size::of(of("room"), of("tall"), of("letter"), of("ratio"));
            let found = [
                size.wide,
                size.letter as f64,
                size.pixels.0 as f64,
                size.pixels.1 as f64,
            ];
            let expected: Vec<f64> = case.get("size").unwrap().list().iter().map(number).collect();
            if found != expected[..] {
                wrong.push(format!("case {i}: size {found:?} and not {expected:?}"));
                continue;
            }
            let rows = editor.rows();
            let mut layout = Layout::default();
            for place in case.get("places").unwrap().list() {
                let [top, _, _, _, first, end, down, tall] = place.list() else {
                    panic!("{place:?}")
                };
                let at = Scrolled {
                    top: number(top),
                    tall: of("tall"),
                    all: (rows as f64 * 20.0).max(of("tall")),
                    line: 20.0,
                    lines: rows,
                };
                layout = Layout::of(&size, &at, &layout);
                let found = (layout.first, layout.end, layout.mark);
                let mark = (number(down) >= 0.0).then_some((number(down), number(tall)));
                let expected = (number(first) as usize, number(end) as usize, mark);
                let near = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 0.01 && a.1 == b.1;
                let same = match (found.2, expected.2) {
                    (Some(a), Some(b)) => near(a, b),
                    (a, b) => a == b,
                };
                count += 1;
                if (found.0, found.1) != (expected.0, expected.1) || !same {
                    wrong.push(format!("case {i} at {top:?}: {found:?} and not {expected:?}"));
                }
            }
            let text = case.text_of("text").unwrap();
            for (picture, light) in case.get("pictures").unwrap().list().iter().zip([true, false]) {
                let Json::Text(picture) = picture else {
                    panic!("{picture:?}")
                };
                // The colors that Monaco's own two themes have for text and behind it.
                let (ink, paper) = if light { (0x00u8, 0xffu8) } else { (0xd4, 0x1e) };
                let mut drawn = Picture::new(size, 2);
                for row in 0..rows.min(size.pixels.1 / (2 * size.letter)) {
                    let text = text.split('\n').nth(editor.line_on_row(row)).unwrap();
                    let pieces = std::iter::once((text.len(), [ink, ink, ink, 255]));
                    drawn.line(row, text, pieces, Ink { light, opacity: 1.0 });
                }
                for (at, expected) in picture.as_bytes().as_chunks::<2>().0.iter().enumerate() {
                    let expected = u8::from_str_radix(std::str::from_utf8(expected).unwrap(), 16).unwrap();
                    let found = &drawn.pixels[at * 4..][..4];
                    let found = f32::from(found[0]) + f32::from(paper) * (1.0 - f32::from(found[3]) / 255.0);
                    if (found - f32::from(expected)).abs() > 1.5 {
                        let (x, y) = (at % size.pixels.0, at / size.pixels.0);
                        wrong.push(format!(
                            "case {i}, light {light}: {found} and not {expected} at {x}, {y}"
                        ));
                        break;
                    }
                }
            }
        }
        assert!(count > 0);
        assert!(wrong.is_empty(), "{} of {count}:\n{}", wrong.len(), wrong.join("\n"));
    }
}
