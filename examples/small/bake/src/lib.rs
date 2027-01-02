//! Compiles a page for a small device, from the program's `build.rs`. Ruin parses it and computes its styles here:
//! plain, with each `tabindex` element focused, with each element's `data-alt` classes, and with both. The letters each
//! size of text uses are drawn as pictures. [`compile`] says what a page can have.
//!
//! It panics at layout the device has no code for. What only its painter lacks, pictures or shadows say, is left out.
use ruin::epaper::{Inks, Sheet};
use ruin::paint::cpu::Image;
use ruin::style::computed::*;
use ruin::style::values::*;
use ruin::text::OutlineSegment;
use ruin::{Document, FocusFrom, Frame, MediaScreen, NodeId, UpdateRate, User, Viewport};
use std::collections::BTreeSet;
use std::fmt::Write;
use std::path::Path;

const NONE: u8 = 255;
/// `ruin_small::PARTS`, the parts of a pixel text is measured in.
const PARTS: f32 = 16.0;

/// The kinds of color a screen can have. `CLEAR`, in the compiled page, is none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Format {
    /// Black and white, with patterns of dots for grays: how dark, from white at 0 to black at 16. The Playdate's.
    Dots,
    /// Blue in the top five bits, red in the bottom ones, and green between. The Game Boy Advance's.
    Bgr555,
    /// Red in the top five bits, then six of green and five of blue: what most small displays take.
    Rgb565,
    /// Two bits each of red, green and blue under two that are always 1. The Pebble's.
    Argb2222,
    /// Black and white electronic paper: how many dots of 64 are white. Pages have pictures on it too.
    Paper,
}

impl Format {
    fn color(self, c: Color) -> String {
        if c.a == 0.0 {
            return "CLEAR".into();
        }
        assert!(c.a == 1.0, "a color that's partly transparent");
        if self == Format::Paper {
            let mix = Inks::BLACK_AND_WHITE.mix([c.r, c.g, c.b].map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8));
            // A single ink, or a pattern of black and white.
            return if mix.inks[0] == mix.inks[1] {
                mix.inks[0] * 64
            } else {
                mix.part
            }
            .to_string();
        }
        let b = |v: f32, most: f32| (v.clamp(0.0, 1.0) * most).round() as u32;
        match self {
            Format::Dots => ((1.0 - (0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b)) * 16.0)
                .round()
                .to_string(),
            Format::Bgr555 => format!("{:#06x}", b(c.b, 31.0) << 10 | b(c.g, 31.0) << 5 | b(c.r, 31.0)),
            Format::Rgb565 => format!("{:#06x}", b(c.r, 31.0) << 11 | b(c.g, 63.0) << 5 | b(c.b, 31.0)),
            Format::Paper => unreachable!(),
            Format::Argb2222 => format!("{:#04x}", 0xc0 | b(c.r, 3.0) << 4 | b(c.g, 3.0) << 2 | b(c.b, 3.0)),
        }
    }

    /// Bits for how much of a pixel a letter covers.
    fn depth(self) -> usize {
        match self {
            Format::Dots | Format::Paper => 1,
            Format::Argb2222 => 2,
            Format::Bgr555 | Format::Rgb565 => 4,
        }
    }

    /// The type of a color, and the one that stands for none.
    fn names(self) -> (&'static str, &'static str) {
        match self {
            Format::Dots | Format::Paper => ("u8", "255"),
            Format::Bgr555 => ("u16", "0x8000"),
            // Every u16 is a color.
            Format::Rgb565 => ("i32", "-1"),
            Format::Argb2222 => ("u8", "0"),
        }
    }
}

struct Baked {
    view: Viewport,
    format: Format,
    nodes: Vec<Node>,
    styles: Vec<String>,
    texts: Vec<String>,
    ids: Vec<(String, usize)>,
    /// Each kind of text, and the letters it may show.
    faces: Vec<(FaceKey, BTreeSet<char>)>,
    /// The files of the page's pictures, with their sizes.
    pictures: Vec<(String, [i16; 2])>,
    /// The corners the page's boxes and the insides of their borders have.
    radii: BTreeSet<i16>,
}

/// A size and weight of text, and whether its letters are kerned.
#[derive(Clone, Copy, PartialEq)]
struct FaceKey {
    size: u16,
    weight: u16,
    kerned: bool,
}

struct Node {
    at: NodeId,
    first: u8,
    next: u8,
    text: u8,
    row: u8,
    flag: u8,
    picture: u8,
    styles: [u8; 4],
}

impl Baked {
    fn new(view: Viewport, format: Format) -> Baked {
        Baked {
            view,
            format,
            nodes: Vec::new(),
            styles: Vec::new(),
            texts: Vec::new(),
            ids: Vec::new(),
            faces: Vec::new(),
            pictures: Vec::new(),
            radii: BTreeSet::new(),
        }
    }

    /// `letters` are the ones the element itself may show, if it has text.
    fn style(&mut self, s: &ComputedStyle, letters: Option<&str>) -> u8 {
        let view = (self.view.width, self.view.height);
        let ctx = LengthCtx {
            font_size: s.font_size,
            line_height: s.font_size * 1.2,
            root_font_size: 16.0,
            root_line_height: 20.0,
            viewport: view,
            container: view,
            units: s.font_units(),
            root_units: FontUnits::DEFAULT,
        };
        let len = |l: Length| {
            let v = l.to_px(&ctx).expect("only lengths in pixels");
            assert!(v == v.round(), "a length of part of a pixel: {v}");
            v as i16
        };
        let size = |v: Size| match v {
            Size::Auto => i16::MIN,
            Size::Length(l) => len(l),
            v => panic!("{v:?}"),
        };
        let margin = s.margin.map(|m| match m {
            LengthAuto::Auto => i16::MIN,
            LengthAuto::Length(l) => len(l),
        });
        let row = s.display == Display::Flex && s.flex_direction == FlexDirection::Row;
        let items = match s.align_items.map(|a| a.keyword) {
            None => "NORMAL",
            Some(ItemAlign::Center) => "CENTER",
            Some(ItemAlign::Start | ItemAlign::FlexStart) => "FLEX_START",
            Some(ItemAlign::End | ItemAlign::FlexEnd) => "FLEX_END",
            a => panic!("{a:?}"),
        };
        let justify = match s.justify_content.map(|a| a.keyword) {
            None => "NORMAL",
            Some(ContentAlign::Center) => "CENTER",
            Some(ContentAlign::Start | ContentAlign::FlexStart) => "FLEX_START",
            Some(ContentAlign::End | ContentAlign::FlexEnd) => "FLEX_END",
            Some(ContentAlign::SpaceBetween) => "SPACE_BETWEEN",
            a => panic!("{a:?}"),
        };
        let line = match s.line_height {
            LineHeight::Px(v) => v,
            LineHeight::Number(n) => n * s.font_size,
            LineHeight::Normal => s.font_size * 1.25,
        };
        let border = [0, 1, 2, 3].map(|i| {
            if s.border_style[i] == BorderStyle::None {
                0
            } else {
                len(s.border_width[i])
            }
        });
        let edge = border.iter().position(|&w| w > 0);
        assert!(s.border_radius_down.is_none(), "a corner has one radius here");
        let radius = len(s.border_radius[0]);
        self.radii.extend([radius, (radius - border[3]).max(0)]);
        let color = |c| self.format.color(c);
        // What only text uses is the same for every element with none, so that more of them share a style.
        let (mut face, mut text_line, mut ink) = (0, 0, "CLEAR".to_string());
        if let Some(letters) = letters {
            (text_line, ink) = (line.round() as i16, color(s.color));
            let key = FaceKey {
                size: s.font_size.round() as u16,
                weight: s.font_weight,
                kerned: s.font_kerning != FontKerning::None,
            };
            face = self.faces.iter().position(|f| f.0 == key).unwrap_or_else(|| {
                self.faces.push((key, BTreeSet::new()));
                self.faces.len() - 1
            });
            self.faces[face].1.extend(letters.chars());
        }
        let made = format!(
            "St {{ row: {row}, border_box: {}, scrolls: {}, items: AlignItems::{items}, justify: AlignContent::{justify}, \
             grow: {:?}, shrink: {:?}, size: {:?}, pad: {:?}, margin: {margin:?}, gap: {:?}, border: {border:?}, \
             radius: {radius}, face: {face}, line: {text_line}, bg: {}, border_color: {}, color: {ink} }}",
            s.box_sizing == BoxSizing::BorderBox,
            s.overflow_y.scrolls(),
            s.flex_grow,
            s.flex_shrink,
            [size(s.width), size(s.height)],
            s.padding.map(len),
            [s.column_gap.map_or(0, len), s.row_gap.map_or(0, len)],
            color(s.background_color.resolve(s.color)),
            edge.map_or("CLEAR".into(), |i| color(s.border_color[i].resolve(s.color))),
        );
        let i = self.styles.iter().position(|t| *t == made).unwrap_or_else(|| {
            self.styles.push(made);
            self.styles.len() - 1
        });
        u8::try_from(i).expect("too many styles")
    }

    /// Parents come before their children.
    fn node(&mut self, doc: &Document, node: NodeId, row: u8, flag: u8) -> u8 {
        let me = self.nodes.len();
        assert!(me < NONE as usize, "too many nodes");
        self.nodes.push(Node {
            at: node,
            first: NONE,
            next: NONE,
            text: NONE,
            row,
            flag,
            picture: NONE,
            styles: [0; 4],
        });
        if let Some(t) = doc.tree().node(node).text() {
            self.nodes[me].text = self.texts.len() as u8;
            self.texts.push(t.trim().to_string());
            return me as u8;
        }
        if attr(doc, node, "tabindex").is_some() {
            self.nodes[me].row = me as u8;
        }
        if attr(doc, node, "data-alt").is_some() {
            self.nodes[me].flag = me as u8;
        }
        if let Some(id) = attr(doc, node, "id") {
            self.ids.push((id.to_uppercase().replace('-', "_"), me));
        }
        let (row, flag) = (self.nodes[me].row, self.nodes[me].flag);
        let children: Vec<NodeId> = doc.tree().children(node).collect();
        let mut last = None;
        for c in children {
            if doc.tree().node(c).text().is_some_and(|t| t.trim().is_empty()) {
                continue;
            }
            let i = self.node(doc, c, row, flag);
            match last.replace(i) {
                None => self.nodes[me].first = i,
                Some(before) => self.nodes[before as usize].next = i,
            }
        }
        me as u8
    }

    /// Reads the styles of the nodes that `wanted` picks, in one of the four states.
    fn state(&mut self, doc: &Document, frame: &Frame, state: usize, wanted: impl Fn(&Node) -> bool) {
        for i in 0..self.nodes.len() {
            if self.nodes[i].text != NONE || !wanted(&self.nodes[i]) {
                continue;
            }
            let mut letters = attr(doc, self.nodes[i].at, "data-also");
            let mut c = self.nodes[i].first;
            while c != NONE {
                let child = &self.nodes[c as usize];
                if child.text != NONE {
                    letters
                        .get_or_insert_default()
                        .push_str(&self.texts[child.text as usize]);
                }
                c = child.next;
            }
            let s = self.style(frame.styles.get(self.nodes[i].at).expect("a style"), letters.as_deref());
            self.nodes[i].styles[state] = s;
        }
    }
}

impl Baked {
    /// Finds the pictures each `img` shows, or may show later.
    fn find_pictures(&mut self, doc: &Document, frame: &Frame) {
        for n in &mut self.nodes {
            // Only an `img` has one.
            let Some(first) = attr(doc, n.at, "src") else {
                continue;
            };
            let style = frame.styles.get(n.at).expect("a style");
            let size = [style.width, style.height].map(|v| match v {
                Size::Length(Length::Px(v)) => v as i16,
                v => panic!("an img needs a width and a height in pixels, not {v:?}"),
            });
            let also = attr(doc, n.at, "data-also").unwrap_or_default();
            for (i, src) in [first.as_str()].into_iter().chain(also.split_whitespace()).enumerate() {
                let wanted = (src.to_string(), size);
                let at = self.pictures.iter().position(|p| *p == wanted).unwrap_or_else(|| {
                    self.pictures.push(wanted);
                    self.pictures.len() - 1
                });
                if i == 0 {
                    n.picture = u8::try_from(at).expect("too many pictures");
                }
            }
        }
    }
}

/// A picture in black and white, on white: its rows, packed.
fn draw_picture(src: &str, [width, height]: [i16; 2]) -> Vec<u8> {
    let html = format!(
        "<body style='margin: 0; background: white'>\
         <img src='{src}' style='display: block; width: {width}px; height: {height}px'></body>"
    );
    paper(&mut open(&html, Format::Paper), width as u32, height as u32)
        .bytes()
        .to_vec()
}

/// The page as electronic paper shows it.
fn paper(doc: &mut Document, width: u32, height: u32) -> Sheet {
    let inks = Inks::BLACK_AND_WHITE;
    let image = shown(doc, width, height);
    let mut sheet = Sheet::new(width, height, inks);
    sheet.draw(&image.pixels, inks, sheet.area());
    sheet
}

fn attr(doc: &Document, node: NodeId, name: &str) -> Option<String> {
    let name = doc.atoms().get(name)?;
    Some(doc.tree().node(node).element()?.attr(name)?.value.as_str().to_string())
}

type Line = [[f32; 2]; 2];

/// How much of each pixel the outline covers, by counting 16 by 16 points in each.
fn coverage(lines: &[Line], w: usize, h: usize) -> Vec<f32> {
    const N: usize = 16;
    let mut out = vec![0.0; w * h];
    for sy in 0..h * N {
        let y = (sy as f32 + 0.5) / N as f32;
        let mut hits: Vec<(f32, i32)> = lines
            .iter()
            .filter(|[a, b]| (a[1] <= y) != (b[1] <= y))
            .map(|[a, b]| {
                (
                    a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]),
                    if a[1] < b[1] { 1 } else { -1 },
                )
            })
            .collect();
        hits.sort_by(|a, b| a.0.total_cmp(&b.0));
        for sx in 0..w * N {
            let x = (sx as f32 + 0.5) / N as f32;
            if hits.iter().take_while(|h| h.0 <= x).map(|h| h.1).sum::<i32>() != 0 {
                out[sy / N * w + sx / N] += 1.0 / (N * N) as f32;
            }
        }
    }
    out
}

/// What letters are drawn with, for [`face`].
struct Letters {
    /// In em, as are their advances.
    outlines: Vec<Vec<Line>>,
    advances: Vec<f32>,
    /// How much further the pen moves from each letter to each other one.
    kerns: Vec<Vec<f32>>,
    ascent: f32,
    descent: f32,
}

/// Has Ruin set the letters, alone and before each other.
fn letters(weight: u16, kerned: bool, all: &[char]) -> Letters {
    let kerning = if kerned { "normal" } else { "none" };
    let mut html = format!(
        "<style>p {{ font: {weight} 100px Inter; font-kerning: {kerning}; font-feature-settings: 'calt' 0, 'liga' 0; \
         white-space: pre }}</style><body>"
    );
    for c in all {
        write!(html, "<p>&#{};</p>", *c as u32).unwrap();
    }
    for a in all {
        html.push_str("<p>");
        for b in all {
            write!(html, "&#{};&#{};", *a as u32, *b as u32).unwrap();
        }
        html.push_str("</p>");
    }
    let mut doc = Document::from_html("font.html", &html);
    let frame = doc.frame(Viewport {
        width: 400.0,
        height: 400.0,
        auto_height: false,
    });
    let texts: Vec<_> = frame.layout.texts.iter().map(|t| &t.paragraph.glyphs).collect();
    assert_eq!(texts.len(), all.len() * 2);
    let (alone, pairs) = texts.split_at(all.len());
    let advances: Vec<f32> = alone.iter().map(|g| g[0].advance / 100.0).collect();
    let kerns = pairs.iter().zip(&advances).map(|(glyphs, advance)| {
        assert_eq!(glyphs.len(), all.len() * 2);
        glyphs
            .as_chunks::<2>()
            .0
            .iter()
            .map(|[a, b]| (b.x - a.x) / 100.0 - advance)
            .collect()
    });
    let kerns = kerns.collect();
    let metrics = doc.engine_mut().metrics(alone[0][0].font);
    let mut outlines = Vec::new();
    for g in alone {
        let mut lines: Vec<Line> = Vec::new();
        for contour in doc.engine_mut().outline(g[0].font, g[0].glyph).iter() {
            for s in contour.iter() {
                match s {
                    OutlineSegment::Line(p) => lines.push([p[0], p[1]]),
                    OutlineSegment::Quad(p) => {
                        let on = |t: f32| {
                            [0, 1].map(|i| {
                                (1.0 - t) * (1.0 - t) * p[0][i] + 2.0 * t * (1.0 - t) * p[1][i] + t * t * p[2][i]
                            })
                        };
                        lines.extend((0..8).map(|i| [on(i as f32 / 8.0), on((i + 1) as f32 / 8.0)]));
                    }
                    OutlineSegment::Cubic(_) => panic!("a cubic"),
                }
            }
        }
        outlines.push(lines);
    }
    Letters {
        outlines,
        advances,
        kerns,
        ascent: metrics.0,
        descent: metrics.1,
    }
}

/// A size and weight's letters as pictures of how much of each pixel they cover, their heights fitted to whole pixels.
///
/// Small ones are drawn at each quarter of a pixel where a screen has the colors for edges that soft, so that the spaces
/// between them are as even as the font's own. Others are on whole pixels, each moved across by the part of one that leaves the fewest half-covered, and the whole
/// number of pixels to the next is what comes closest to the font's own space between those two.
fn face(key: FaceKey, chars: &BTreeSet<char>, format: Format, bits: &mut Vec<u8>) -> String {
    let FaceKey { size, weight, kerned } = key;
    let depth = format.depth();
    // The Playdate's painter takes a letter's row as one number.
    let widest = if format == Format::Dots { 24 } else { usize::MAX };
    let fine = if depth == 4 && size < 24 { 2 } else { 0 };
    // Two more, to measure by.
    let all: Vec<char> = chars.iter().copied().chain(['x', 'H']).collect();
    let font = letters(weight, kerned, &all);
    let size = size as f32;
    let top = |i: usize| font.outlines[i].iter().flatten().map(|p| p[1]).fold(0.0, f32::max);
    let (small, tall) = (top(all.len() - 2), top(all.len() - 1));
    let (small_px, tall_px) = ((small * size).round(), (tall * size).round());
    let height = |y: f32| {
        if y <= 0.0 {
            y * size
        } else if y <= small {
            y / small * small_px
        } else {
            small_px + (y - small) / (tall - small) * (tall_px - small_px)
        }
    };
    let most = ((1 << depth) - 1) as f32;
    let (w, h) = (size as usize * 2 + 4, size as usize * 2);
    let base = (size * 1.25).round();
    // How far each letter was moved across, and where its pictures start.
    let (mut shifts, mut starts) = (Vec::new(), Vec::new());
    for lines in font.outlines.iter().take(chars.len()) {
        let draw = |shift: f32| {
            let placed: Vec<Line> = lines
                .iter()
                .map(|l| l.map(|p| [p[0] * size + 2.0 + shift, base - height(p[1])]))
                .collect();
            coverage(&placed, w, h)
        };
        let pictures: Vec<Vec<f32>> = if fine > 0 {
            shifts.push(0.0);
            (0..1 << fine).map(|i| draw(i as f32 / (1 << fine) as f32)).collect()
        } else {
            let gray = |c: &Vec<f32>| c.iter().map(|c| c.min(1.0 - c)).sum::<f32>();
            let (shift, best) = (-4..=4)
                .map(|i| i as f32 / 8.0)
                .map(|shift| (shift, draw(shift)))
                .min_by(|a, b| gray(&a.1).total_cmp(&gray(&b.1)))
                .unwrap();
            shifts.push(if lines.is_empty() { 0.0 } else { shift });
            vec![best]
        };
        for picture in pictures {
            starts.push(u16::try_from(bits.len()).expect("more than 64 KB of letters"));
            let level = |x: usize, y: usize| (picture[y * w + x] * most).round() as u8;
            let rows: Vec<usize> = (0..h).filter(|&y| (0..w).any(|x| level(x, y) > 0)).collect();
            let cols: Vec<usize> = (0..w).filter(|&x| (0..h).any(|y| level(x, y) > 0)).collect();
            let (Some(&y0), Some(&y1), Some(&x0), Some(&x1)) = (rows.first(), rows.last(), cols.first(), cols.last())
            else {
                bits.extend([0; 4]);
                continue;
            };
            let (gw, gh) = (x1 - x0 + 1, y1 - y0 + 1);
            assert!(depth > 1 || gw <= widest, "a letter too wide to draw");
            bits.extend([
                (x0 as i8 - 2) as u8,
                (y0 as i32 - base as i32) as i8 as u8,
                gw as u8,
                gh as u8,
            ]);
            let per = 8 / depth;
            for y in y0..=y1 {
                for from in (0..gw).step_by(per) {
                    bits.push(
                        (0..per)
                            .filter(|i| from + i < gw)
                            .map(|i| level(x0 + from + i, y) << (8 - depth * (i + 1)))
                            .sum(),
                    );
                }
            }
        }
    }
    let advances: Vec<i16> = font.advances[..chars.len()]
        .iter()
        .map(|a| (a * size * PARTS).round() as i16)
        .collect();
    let mut kerns = Vec::new();
    for a in 0..chars.len() {
        for b in 0..chars.len() {
            let mut step = (font.advances[a] + font.kerns[a][b]) * size + shifts[a] - shifts[b];
            // A space has no edges, so what's left over there goes on to the letter after it.
            if fine == 0 && all[a] != ' ' && all[b] != ' ' {
                step = step.round();
            }
            // More than 8 pixels, which only the largest letters have, is as many as there's room for.
            kerns.push(((step * PARTS).round() - advances[a] as f32) as i8);
        }
    }
    format!(
        "Face {{ ascent: {}, descent: {}, letters: &{:?}, advances: &{advances:?}, kerns: &{kerns:?}, fine: {fine}, \
         starts: &{starts:?} }}",
        (font.ascent * size).round(),
        (font.descent * size).round(),
        chars.iter().collect::<Vec<_>>(),
    )
}

/// How much of each pixel, of 15, a rounded corner covers: rows from the top, and pixels from the left.
fn corner(radius: i16) -> Vec<u8> {
    let r = radius as f32;
    let covered = |x: i16, y: i16| {
        let point = |i: i16| (i % 16) as f32 / 16.0 + 1.0 / 32.0;
        let inside = |i: &i16| {
            let (dx, dy) = (r - x as f32 - point(*i), r - y as f32 - point(i / 16));
            dx * dx + dy * dy <= r * r
        };
        ((0..256).filter(inside).count() as f32 / 256.0 * 15.0).round() as u8
    };
    (0..radius * radius).map(|i| covered(i % radius, i / radius)).collect()
}

/// The page as Rust, for a program to include as a module. In it are:
/// - `Ui`, the page to give `ruin_small::Page`, and its tables: `NODES`, `STYLES`, `TEXTS`, `FACES` and `GLYPHS`.
/// - Each element's `id` in capitals, with its place in `NODES`. The one with the id `list` scrolls.
/// - `SUM`, which `ruin-small-inspect` knows the page by.
/// - `ROWS`, the elements with a `tabindex`, which can have the focus.
/// - `CORNERS`, how much of each pixel of a rounded corner is covered, of 15, by its radius.
///
/// - `PICTURES`, for `Format::Paper` alone, and the place of each by its file's name and width: `SUN_44`.
///
/// `data-alt` is a second set of classes that an element can switch to, and `data-also` lists letters it may show later,
/// or an `img`'s other files. Those are found from the folder the program is run in: the crate's own, in a `build.rs`.
pub fn compile(html: &str, width: u32, height: u32, format: Format) -> String {
    let view = Viewport {
        width: width as f32,
        height: height as f32,
        auto_height: false,
    };
    let mut doc = open(html, format);
    let frame = doc.frame(view);
    let body = doc.body().expect("a body");
    let mut b = Baked::new(view, format);
    b.node(&doc, body, NONE, NONE);
    if format == Format::Paper {
        b.find_pictures(&doc, &frame);
    }
    b.state(&doc, &frame, 0, |_| true);

    let user = User::FIRST;
    let rows: Vec<u8> = (0..b.nodes.len() as u8)
        .filter(|&i| b.nodes[i as usize].row == i)
        .collect();
    let flags: Vec<NodeId> = b
        .nodes
        .iter()
        .enumerate()
        .filter(|(i, n)| n.flag as usize == *i)
        .map(|(_, n)| n.at)
        .collect();
    let focused = |doc: &mut Document, b: &mut Baked, state: usize| {
        for &r in &rows {
            assert!(
                !doc.focus(user, Some(b.nodes[r as usize].at), FocusFrom::Keyboard)
                    .failed(),
                "a row that can't be focused"
            );
            let frame = doc.frame(view);
            b.state(doc, &frame, state, |n| n.row == r);
        }
        doc.focus(user, None, FocusFrom::Script);
    };
    focused(&mut doc, &mut b, 1);
    for &n in &flags {
        let alt = attr(&doc, n, "data-alt").unwrap();
        doc.set_attr(n, "class", Some(&alt));
    }
    let frame = doc.frame(view);
    b.state(&doc, &frame, 2, |_| true);
    focused(&mut doc, &mut b, 3);

    let mut bits = Vec::new();
    let faces: Vec<String> = b
        .faces
        .iter()
        .map(|(key, chars)| face(*key, chars, format, &mut bits))
        .collect();
    let most = b.radii.last().copied().unwrap_or(0);
    let corners: Vec<Vec<u8>> = (0..=most)
        .map(|r| if b.radii.contains(&r) { corner(r) } else { Vec::new() })
        .collect();

    let (color, clear) = format.names();
    let mut out = String::from("use ruin_small::{AlignContent, AlignItems, Compiled, Face, Node, St};\n");
    writeln!(out, "pub type Color = {color};\npub const CLEAR: Color = {clear};").unwrap();
    writeln!(out, "pub const SUM: u32 = {};", sum(html, width, height, format)).unwrap();
    if !b.ids.iter().any(|(id, _)| id == "LIST") {
        out.push_str("pub const LIST: usize = ruin_small::NONE as usize;\n");
    }
    for (id, i) in &b.ids {
        writeln!(out, "pub const {id}: usize = {i};").unwrap();
    }
    writeln!(out, "pub static ROWS: [u8; {}] = {rows:?};", rows.len()).unwrap();
    writeln!(out, "pub static NODES: [Node; {}] = [", b.nodes.len()).unwrap();
    for Node {
        first,
        next,
        text,
        row,
        flag,
        picture,
        styles,
        ..
    } in &b.nodes
    {
        writeln!(
            out,
            "Node {{ first: {first}, next: {next}, text: {text}, row: {row}, flag: {flag}, picture: {picture}, \
             styles: {styles:?} }},"
        )
        .unwrap();
    }
    writeln!(out, "];\npub static STYLES: [St<Color>; {}] = [", b.styles.len()).unwrap();
    for s in &b.styles {
        writeln!(out, "{s},").unwrap();
    }
    writeln!(out, "];\npub static TEXTS: [&str; {}] = {:?};", b.texts.len(), b.texts).unwrap();
    writeln!(
        out,
        "pub static FACES: [Face; {}] = [{}];",
        faces.len(),
        faces.join(", ")
    )
    .unwrap();
    writeln!(
        out,
        "/// How much of each pixel of a corner is covered, of 15, by its radius."
    )
    .unwrap();
    let corners_text: Vec<String> = corners.iter().map(|c| format!("&{c:?}")).collect();
    writeln!(
        out,
        "pub static CORNERS: [&[u8]; {}] = [{}];",
        corners.len(),
        corners_text.join(", ")
    )
    .unwrap();
    writeln!(out, "pub static GLYPHS: [u8; {}] = {bits:?};", bits.len()).unwrap();
    if format == Format::Paper {
        writeln!(
            out,
            "pub static PICTURES: [ruin_small::Picture; {}] = [",
            b.pictures.len()
        )
        .unwrap();
        for (src, size) in &b.pictures {
            let [width, height] = size;
            writeln!(
                out,
                "ruin_small::Picture {{ width: {width}, height: {height}, bits: &{:?} }},",
                draw_picture(src, *size)
            )
            .unwrap();
        }
        out.push_str("];\n");
        for (i, (src, [width, _])) in b.pictures.iter().enumerate() {
            let name = Path::new(src).file_stem().expect("a file's name").to_string_lossy();
            let name = name.to_uppercase().replace('-', "_");
            writeln!(out, "pub const {name}_{width}: u8 = {i};").unwrap();
        }
    }
    writeln!(
        out,
        "pub struct Ui;
impl Compiled for Ui {{
    type Color = Color;
    const WIDTH: i32 = {width};
    const HEIGHT: i32 = {height};
    const LIST: usize = LIST;
    const NODES: &'static [Node] = &NODES;
    const STYLES: &'static [St<Color>] = &STYLES;
    const TEXTS: &'static [&'static str] = &TEXTS;
    const FACES: &'static [Face] = &FACES;
    const GLYPHS: &'static [u8] = &GLYPHS;
    const CORNERS: &'static [&'static [u8]] = &CORNERS;
    const CLEAR: Color = CLEAR;
}}"
    )
    .unwrap();
    out
}

/// The page as Ruin has it, and the element or text that each of the compiled page's `NODES` is, for a tool that puts names
/// to what a device says of them.
pub fn original(html: &str, width: u32, height: u32, format: Format) -> (Document, Vec<NodeId>) {
    let view = Viewport {
        width: width as f32,
        height: height as f32,
        auto_height: false,
    };
    let doc = open(html, format);
    let mut b = Baked::new(view, format);
    b.node(&doc, doc.body().expect("a body"), NONE, NONE);
    let nodes = b.nodes.iter().map(|n| n.at).collect();
    (doc, nodes)
}

/// `SUM` in the compiled page: another for another page, size or screen.
pub fn sum(html: &str, width: u32, height: u32, format: Format) -> u32 {
    // FNV-1a.
    let rest = format!("{width}x{height}{format:?}");
    let bytes = html.bytes().chain(rest.bytes());
    bytes.fold(0x811c_9dc5, |sum, b| (sum ^ b as u32).wrapping_mul(0x0100_0193))
}

fn open(html: &str, format: Format) -> Document {
    let mut doc = Document::from_html("page.html", html);
    doc.load_images(Path::new("."));
    if format == Format::Paper {
        doc.set_media_screen(MediaScreen {
            update: UpdateRate::Slow,
            monochrome: 1,
            ..doc.media_screen()
        });
    }
    let problems = doc.diagnostics();
    assert!(problems.is_empty(), "{}", doc.render_diagnostics(&problems));
    doc
}

/// Ruin's own picture of the page, as a PPM file, to compare a device's with. Each change is `("alt", id)`, which gives an
/// element its `data-alt` classes, `("focus", id)`, or an id and its new text, or an `img`'s and its new file.
pub fn picture(html: &str, width: u32, height: u32, changes: &[(&str, &str)]) -> Vec<u8> {
    let mut doc = open(html, Format::Rgb565);
    change(&mut doc, changes);
    let image = shown(&mut doc, width, height);
    let mut ppm = format!("P6 {} {} 255\n", image.width, image.height).into_bytes();
    ppm.extend(image.pixels.chunks(4).flat_map(|p| &p[..3]));
    ppm
}

/// The same on black and white electronic paper.
pub fn sheet(html: &str, width: u32, height: u32, changes: &[(&str, &str)]) -> Sheet {
    let mut doc = open(html, Format::Paper);
    change(&mut doc, changes);
    paper(&mut doc, width, height)
}

fn change(doc: &mut Document, changes: &[(&str, &str)]) {
    for &(what, value) in changes {
        let id = if what == "alt" || what == "focus" { value } else { what };
        let node = doc.element_by_id(id).expect("an element with that id");
        match what {
            "alt" => {
                let alt = attr(doc, node, "data-alt").expect("a data-alt");
                doc.set_attr(node, "class", Some(&alt));
            }
            "focus" => assert!(!doc.focus(User::FIRST, Some(node), FocusFrom::Keyboard).failed()),
            _ => match doc.tree().node(node).first_child() {
                Some(text) => {
                    doc.set_text(text, value);
                }
                None => {
                    doc.set_attr(node, "src", Some(value));
                    doc.load_images(Path::new("."));
                }
            },
        }
    }
}

fn shown(doc: &mut Document, width: u32, height: u32) -> Image {
    let frame = doc.frame(Viewport {
        width: width as f32,
        height: height as f32,
        auto_height: false,
    });
    doc.render(&frame, 1.0)
}
