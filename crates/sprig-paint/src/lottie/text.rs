//! Text layers set in the glyphs the file carries: its fonts' characters drawn as shapes, laid out a line at a
//! time, wrapped in a text box, aligned, tracked and stroked as the file says.

use super::*;

use sprig_text::{OutlineSegment, ParagraphParams, TextAlign, TextEngine, TextRun};

/// A font the file lists, and the glyphs it carries for it.
#[derive(Clone, Debug)]
pub(crate) struct Font {
    /// What a text document names it by.
    pub(crate) name: String,
    pub(crate) family: String,
    pub(crate) style: String,
    /// How far its glyphs reach above the baseline, at size 100.
    pub(crate) ascent: f32,
    pub(crate) glyphs: Vec<Glyph>,
    /// Whether its glyphs are the file's own, rather than made from a text engine's fonts.
    pub(crate) carried: bool,
}

/// A glyph the file carries: its character (or characters), its advance and its outline, at size 100.
#[derive(Clone, Debug)]
pub(crate) struct Glyph {
    pub(crate) ch: String,
    pub(crate) advance: f32,
    /// `None` for one that draws nothing, a space.
    pub(crate) path: Option<Arc<Path>>,
}

/// A text layer: its documents, each shown from its frame on.
#[derive(Clone, Debug)]
pub(crate) struct Text {
    pub(crate) docs: Vec<(f32, Doc)>,
}

/// What a text layer says, and how.
#[derive(Clone, Debug, Default)]
pub(crate) struct Doc {
    pub(crate) text: String,
    /// Its font's name.
    pub(crate) font: String,
    /// Its size over 100, which scales its font's glyphs.
    pub(crate) scale: f32,
    /// Where each line starts, as a share of the room the box leaves it: 0 at the left, 1 at the right.
    pub(crate) justify: f32,
    /// Whether lowercase letters are set as capitals, smaller ones when `small`.
    pub(crate) caps: bool,
    pub(crate) small: bool,
    /// Room added after each glyph, at size 100.
    pub(crate) tracking: f32,
    pub(crate) line_height: f32,
    /// How far its baseline is raised.
    pub(crate) shift: f32,
    pub(crate) fill: Option<Color>,
    pub(crate) stroke: Option<(Color, f32)>,
    /// Whether the stroke is drawn over the fill, as it is unless the file says otherwise.
    pub(crate) stroke_over: bool,
    /// Its text box's corner and size: a width of 0 sets each line on one line.
    pub(crate) pos: Point,
    pub(crate) size: Point,
}

/// The fonts of a file's `fonts`, with the glyphs of its `chars` that are theirs.
pub(crate) fn fonts(v: &Value, chars: &Value, w: &mut Warnings) -> Vec<Font> {
    let list = w.obj(v, &FONTS).at("list").items();
    let mut fonts: Vec<Font> = Vec::with_capacity(list.len());
    for f in list {
        let f = w.obj(f, &FONT);
        let s = |k: &str| f.str(k).unwrap_or_default().to_string();
        fonts.push(Font {
            name: s("fName"),
            family: s("fFamily"),
            style: s("fStyle"),
            ascent: f.num("ascent").unwrap_or(0.0),
            glyphs: Vec::new(),
            carried: false,
        });
    }
    for c in chars.items() {
        let c = w.obj(c, &CHAR);
        let (Some(ch), Some(family)) = (c.str("ch"), c.str("fFamily")) else {
            continue;
        };
        let style = c.str("style").unwrap_or_default();
        let Some(font) = fonts.iter_mut().find(|f| f.family == family && f.style == style) else {
            continue;
        };
        if ch.is_empty() {
            continue;
        }
        font.carried = true;
        font.glyphs.push(Glyph {
            ch: ch.to_string(),
            advance: c.num("w").unwrap_or(0.0),
            path: {
                let data = c.obj("data", &CHAR_DATA, w);
                outline(&items(data.at("shapes"), w), w)
            },
        });
    }
    fonts
}

/// A glyph's shapes as one path: the paths in its groups, as they are at the start.
fn outline(items: &[Item], w: &mut Warnings) -> Option<Arc<Path>> {
    fn add(items: &[Item], b: &mut PathBuilder, w: &mut Warnings) {
        for i in items {
            match i {
                Item::Group { items, .. } => add(items, b, w),
                Item::Geo { geo, reversed, .. } => {
                    if !geo.is_static() {
                        w.add("animated glyph shapes are drawn as they start");
                    }
                    geo.build(0.0, *reversed, b);
                }
                _ => {}
            }
        }
    }
    let mut b = PathBuilder::new();
    add(items, &mut b, w);
    let path = b.finish();
    (!path.is_empty()).then(|| Arc::new(path))
}

/// A text layer's `t`.
pub(crate) fn text(v: &Value, w: &mut Warnings) -> Text {
    let t = w.obj(v, &TEXT_DATA);
    if !t.at("a").items().is_empty() {
        w.add("text animators aren't drawn");
    }
    if t.at("p").get("m").is_some() {
        w.add("text on a path isn't drawn");
    }
    let d = t.obj("d", &TEXT_DOCUMENTS, w);
    if d.get("x").is_some() {
        w.add("expressions on text aren't run");
    }
    let mut docs: Vec<(f32, Doc)> = Vec::new();
    for k in d.at("k").items() {
        let k = w.obj(k, &TEXT_KEYFRAME);
        docs.push((k.num("t").unwrap_or(0.0), doc(k.at("s"), w)));
    }
    docs.sort_by(|a, b| a.0.total_cmp(&b.0));
    Text { docs }
}

/// A text document.
fn doc(v: &Value, w: &mut Warnings) -> Doc {
    let v = w.obj(v, &TEXT_DOCUMENT);
    let num = |k: &str| v.num(k);
    let rgb = |k: &str| {
        let n = nums(v.at(k));
        (n.len() >= 3).then(|| {
            // Old files write 0 to 255.
            let d = if n[..3].iter().any(|x| *x > 1.0) { 255.0 } else { 1.0 };
            Color::rgba(n[0] / d, n[1] / d, n[2] / d, 1.0)
        })
    };
    let justify = match v.at("j").as_f64() {
        Some(1.0) => 1.0,
        Some(2.0) => 0.5,
        Some(j) if j >= 3.0 => {
            w.add("justified text is drawn aligned to its start");
            0.0
        }
        _ => 0.0,
    };
    let caps = v.at("ca").as_f64().unwrap_or(0.0);
    let width = num("sw").unwrap_or(0.0);
    Doc {
        text: v.at("t").as_str().unwrap_or_default().to_string(),
        font: v.at("f").as_str().unwrap_or_default().to_string(),
        scale: num("s").unwrap_or(0.0) / 100.0,
        justify,
        caps: caps == 1.0 || caps == 2.0,
        small: caps == 2.0,
        tracking: num("tr").unwrap_or(0.0) / 10.0,
        line_height: num("lh").unwrap_or(0.0),
        shift: num("ls").unwrap_or(0.0),
        fill: rgb("fc"),
        stroke: rgb("sc").filter(|_| width > 0.0).map(|c| (c, width)),
        stroke_over: v.at("of").as_bool().or(v.at("of").as_f64().map(|n| n != 0.0)) != Some(false),
        pos: pair(v.at("ps")).unwrap_or([0.0; 2]),
        size: pair(v.at("sz")).unwrap_or([0.0; 2]),
    }
}

impl Text {
    /// The document shown at frame `f`: the last that starts by then, or the first.
    pub(crate) fn doc(&self, f: f32) -> Option<&Doc> {
        let i = self.docs.partition_point(|(t, _)| *t <= f);
        self.docs.get(i.saturating_sub(1)).map(|(_, d)| d)
    }
}

impl Font {
    /// The glyph `text` starts with, its scale (smaller for a small capital) and how many bytes of `text` it
    /// sets.
    fn glyph(&self, text: &str, doc: &Doc) -> (Option<&Glyph>, f32, usize) {
        let Some(c) = text.chars().next() else {
            return (None, 1.0, 0);
        };
        if doc.caps && c.is_ascii_lowercase() {
            let upper = c.to_ascii_uppercase();
            let g = self.glyphs.iter().find(|g| g.ch.len() == 1 && g.ch.starts_with(upper));
            return (g, if doc.small { 0.7 } else { 1.0 }, 1);
        }
        match self.glyphs.iter().find(|g| text.starts_with(g.ch.as_str())) {
            Some(g) => (Some(g), 1.0, g.ch.len()),
            None => (None, 1.0, c.len_utf8()),
        }
    }

    /// How far the word `text` starts with reaches, at size 100.
    fn word_width(&self, mut text: &str, doc: &Doc) -> f32 {
        let mut width = 0.0;
        while let Some(c) = text.chars().next() {
            if c == ' ' || breaks(c) {
                break;
            }
            let (g, k, n) = self.glyph(text, doc);
            if let Some(g) = g {
                width += (g.advance + doc.tracking) * k;
            }
            text = &text[n..];
        }
        width
    }
}

/// Whether `c` ends a line.
fn breaks(c: char) -> bool {
    matches!(c, '\r' | '\n' | '\u{3}')
}

/// Draws text layer `text` at its frame `f`, its glyphs mapped by `world` and faded to `opacity`.
pub(crate) fn draw_text(text: &Text, fonts: &[Font], f: f32, world: &Transform, opacity: f32, out: &mut Vec<Cmd>) {
    let Some(doc) = text.doc(f) else { return };
    let Some(font) = fonts.iter().find(|x| x.name == doc.font) else {
        return;
    };
    let s = doc.scale;
    let fade = |c: Color| c.with_alpha(c.a * opacity);
    let fill = doc.fill.map(fade).filter(|c| !c.is_transparent());
    let stroke = doc
        .stroke
        .map(|(c, w)| (fade(c), w))
        .filter(|(c, _)| !c.is_transparent());
    if s.is_nan() || s <= 0.0 || (fill.is_none() && stroke.is_none()) {
        return;
    }
    let [box_x, box_y] = doc.pos;
    let [box_w, box_h] = doc.size;
    // The first baseline: at the text's origin, or a font's ascent into its box.
    let baseline = box_y + (font.ascent * s).min(box_h) - doc.shift;
    let t = doc.text.as_str();
    let (mut p, mut line, mut x, mut start, mut wrapped) = (0, 0.0, 0.0f32, out.len(), false);
    loop {
        let c = t[p..].chars().next();
        if wrapped || c.is_none_or(breaks) {
            // The line is set: move it to where its alignment puts it.
            let dx = box_x + doc.justify * (box_w - x * s);
            let (mx, my) = (world[0] * dx, world[1] * dx);
            for c in &mut out[start..] {
                if let Cmd::Path { transform, .. } = c {
                    transform[4] += mx;
                    transform[5] += my;
                }
            }
            let Some(c) = c else { break };
            if !wrapped {
                p += c.len_utf8();
                if c == '\r' && t[p..].starts_with('\n') {
                    p += 1;
                }
            }
            (line, x, start, wrapped) = (line + 1.0, 0.0, out.len(), false);
            continue;
        }
        let (glyph, k, n) = font.glyph(&t[p..], doc);
        let advance = glyph.map_or(0.0, |g| (g.advance + doc.tracking) * k);
        // A space where the next word wouldn't fit any more ends the line.
        if c == Some(' ') && box_w > 0.0 && (x + advance + font.word_width(&t[p + 1..], doc)) * s >= box_w {
            p += 1;
            wrapped = true;
            continue;
        }
        let Some(g) = glyph else {
            p += n;
            continue;
        };
        // So does a glyph that doesn't fit, unless it's the line's first.
        if box_w > 0.0 && x > 0.0 && (x + advance) * s > box_w {
            wrapped = true;
            continue;
        }
        if let Some(path) = &g.path {
            let at = [s * k, 0.0, 0.0, s * k, s * x, baseline + line * doc.line_height];
            let transform = vector::concat(world, &at);
            let line = stroke.map(|(color, width)| Cmd::Path {
                path: Arc::clone(path),
                transform,
                style: PathStyle::Stroke(Stroke {
                    width: width / s,
                    join: LineJoin::Round,
                    ..Stroke::default()
                }),
                brush: Brush::Solid(color),
            });
            let fill = fill.map(|color| Cmd::Path {
                path: Arc::clone(path),
                transform,
                style: PathStyle::Fill(FillRule::NonZero),
                brush: Brush::Solid(color),
            });
            let (under, over) = if doc.stroke_over { (fill, line) } else { (line, fill) };
            out.extend(under);
            out.extend(over);
        }
        x += advance;
        p += n;
    }
}

/// What characters without a glyph are.
const NO_GLYPH: &str = "characters their font has no glyph for aren't drawn";

/// What text in a font without glyphs is until a text engine sets it ([`Animation::set_fonts`]).
const NO_GLYPHS: &str = "text in a font the file carries no glyphs for isn't drawn";

/// Names what text layers in `layers` show that their fonts' glyphs don't.
pub(crate) fn check<'l>(layers: impl Iterator<Item = &'l Layer>, fonts: &[Font], w: &mut Warnings) {
    for l in layers {
        let Content::Text(text) = &l.content else { continue };
        for (_, doc) in &text.docs {
            let Some(font) = fonts.iter().find(|f| f.name == doc.font) else {
                w.add("text in a font the file doesn't list isn't drawn");
                continue;
            };
            if !font.carried {
                w.add(NO_GLYPHS);
                continue;
            }
            let mut t = doc.text.as_str();
            while let Some(c) = t.chars().next() {
                let (g, _, n) = font.glyph(t, doc);
                if g.is_none() && !breaks(c) {
                    w.add(NO_GLYPH);
                }
                t = &t[n..];
            }
        }
    }
}

/// The weight and slant a font style names (`Bold Italic`, `SemiBold`, `Light`), regular by default.
fn weight_of(style: &str) -> (u16, bool) {
    let s = style.to_ascii_lowercase().replace([' ', '-'], "");
    let weight = [
        ("thin", 100),
        ("hairline", 100),
        ("extralight", 200),
        ("ultralight", 200),
        ("semibold", 600),
        ("demibold", 600),
        ("extrabold", 800),
        ("ultrabold", 800),
        ("light", 300),
        ("medium", 500),
        ("bold", 700),
        ("black", 900),
        ("heavy", 900),
    ]
    .iter()
    .find(|(name, _)| s.contains(name))
    .map_or(400, |&(_, w)| w);
    (weight, s.contains("italic") || s.contains("oblique"))
}

impl Animation {
    /// Whether it has text in fonts the file carries no glyphs for, which [`Animation::set_fonts`] sets.
    pub fn uses_fonts(&self) -> bool {
        self.layers
            .iter()
            .chain(self.comps.values().flatten())
            .any(|l| match &l.content {
                Content::Text(text) => text
                    .docs
                    .iter()
                    .any(|(_, d)| self.fonts.iter().any(|f| f.name == d.font && !f.carried)),
                _ => false,
            })
    }

    /// Sets the text that's in fonts the file carries no glyphs for in `engine`'s fonts, as a page's text is: each
    /// font by its family and style, its glyphs drawn from their outlines. Text in fonts the engine doesn't have
    /// is set in its default font. Call it again when the engine has new fonts; frames kept in a [`Scratch`] from
    /// before are drawn again.
    pub fn set_fonts(&mut self, engine: &mut TextEngine) {
        // The characters each font without glyphs sets.
        let mut wanted: Vec<Vec<char>> = vec![Vec::new(); self.fonts.len()];
        for l in self.layers.iter().chain(self.comps.values().flatten()) {
            let Content::Text(text) = &l.content else { continue };
            for (_, doc) in &text.docs {
                let Some(i) = self.fonts.iter().position(|f| f.name == doc.font && !f.carried) else {
                    continue;
                };
                for c in doc.text.chars().filter(|&c| !breaks(c)) {
                    wanted[i].push(if doc.caps { c.to_ascii_uppercase() } else { c });
                }
            }
        }
        if wanted.iter().all(Vec::is_empty) {
            return;
        }
        let params = ParagraphParams {
            width: None,
            wrap: false,
            break_words: sprig_text::BreakWords::Overflowing,
            align: TextAlign::Left,
            metrics: (None).into(),
            base_rtl: None,
            max_lines: None,
            fit: None,
        };
        let mut warnings = Vec::new();
        let mut text = String::new();
        for (font, mut chars) in self.fonts.iter_mut().zip(wanted) {
            if chars.is_empty() {
                continue;
            }
            chars.sort_unstable();
            chars.dedup();
            let (weight, italic) = weight_of(&font.style);
            let choice = engine.choose(&[font.family.as_str().into()], weight, italic);
            if choice.font == engine.choose(&["sans-serif".into()], weight, italic).font
                && !font.family.eq_ignore_ascii_case("inter")
                && !font.family.eq_ignore_ascii_case("sans-serif")
            {
                warnings.push(format!(
                    "text in font family `{}`, which isn't loaded, is set in the default font",
                    font.family
                ));
            }
            let skew = if choice.synthetic_italic {
                crate::text::ITALIC_SKEW
            } else {
                0.0
            };
            font.glyphs.clear();
            for c in chars {
                text.clear();
                text.push(c);
                let run = TextRun {
                    features: Default::default(),
                    line_height: None,
                    range: 0..text.len(),
                    font: choice.font,
                    size: 100.0,
                    style: 0,
                    letter_spacing: 0.0,
                    inline_box: None,
                    vertical_align: sprig_text::VerticalAlign::default(),
                    edges: [0.0; 2],
                    spaces: Default::default(),
                };
                let p = engine.layout(&text, &[run], &params);
                if p.glyphs.is_empty() || p.glyphs.iter().any(|g| g.glyph == 0) {
                    if c != ' ' {
                        warnings.push(NO_GLYPH.to_string());
                    }
                    continue;
                }
                let baseline = p.lines.first().map_or(0.0, |l| l.baseline);
                let mut b = PathBuilder::new();
                for g in &p.glyphs {
                    let outline = engine.outline(g.font, g.glyph);
                    // Em units, y up, to the glyph's at size 100, y down.
                    let at = |q: [f32; 2]| [g.x + (q[0] + skew * q[1]) * g.size, g.y - baseline - q[1] * g.size];
                    for contour in outline.iter() {
                        let start = match contour.first() {
                            Some(OutlineSegment::Line(q)) => q[0],
                            Some(OutlineSegment::Quad(q)) => q[0],
                            Some(OutlineSegment::Cubic(q)) => q[0],
                            None => continue,
                        };
                        b.move_to(at(start));
                        for seg in contour {
                            match *seg {
                                OutlineSegment::Line([_, q]) => b.line_to(at(q)),
                                OutlineSegment::Quad([_, k, q]) => b.quad_to(at(k), at(q)),
                                OutlineSegment::Cubic([_, k1, k2, q]) => b.cubic_to(at(k1), at(k2), at(q)),
                            }
                        }
                        b.close();
                    }
                }
                let path = b.finish();
                font.glyphs.push(Glyph {
                    ch: text.clone(),
                    advance: p.glyphs.iter().map(|g| g.advance).sum(),
                    path: (!path.is_empty()).then(|| Arc::new(path)),
                });
            }
            if font.ascent <= 0.0 {
                font.ascent = engine.metrics(choice.font).0 * 100.0;
            }
        }
        self.warnings.retain(|w| w != NO_GLYPHS);
        for w in warnings {
            if !self.warnings.contains(&w) {
                self.warnings.push(w);
            }
        }
        self.id = NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}
