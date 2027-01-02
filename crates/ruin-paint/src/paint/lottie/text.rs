//! Text layers set in the glyphs the file carries: its fonts' characters drawn as shapes, laid out a line at a
//! time, wrapped in a text box, aligned, tracked and stroked as the file says.

use super::*;
use crate::style::computed::FontStyle;
use ruin_css::Change;
use ruin_css::sort::Sort as _;

use crate::text::{FontId, OutlineSegment, ParagraphParams, TextAlign, TextEngine, TextRun};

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
    pub(crate) animators: Vec<Animator>,
    /// Where its animators turn a glyph from (`m`'s `a`).
    pub(crate) anchor: Option<Prop>,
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
    /// Its text shaped in a text engine's fonts by [`Animation::set_fonts`], when its font is one the file carries no
    /// glyphs for: its clusters in order.
    pub(crate) shaped: Option<Arc<[Cluster]>>,
}

/// A cluster of shaped text: the bytes of its document's text it sets, how far it advances (kerned) and its
/// glyphs as one path, at size 100.
#[derive(Clone, Debug)]
pub(crate) struct Cluster {
    start: u32,
    len: u32,
    advance: f32,
    path: Option<Arc<Path>>,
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
    let animators = animators(t.at("a"), w);
    let m = t.obj("m", &TEXT_ALIGNMENT, w);
    if !animators.is_empty() && matches!(m.int("g"), Some(2 | 3)) {
        w.add("text animators grouped by word or line are applied glyph by glyph");
    }
    let anchor = m.prop("a", w);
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
    docs.order_by(|a, b| a.0.total_cmp(&b.0));
    Text {
        docs,
        animators,
        anchor,
    }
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
        shaped: None,
    }
}

impl Text {
    /// The document shown at frame `f`: the last that starts by then, or the first.
    pub(crate) fn doc(&self, f: f32) -> Option<&Doc> {
        let i = self.docs.partition_point(|(t, _)| *t <= f);
        self.docs.get(i.saturating_sub(1)).map(|(_, d)| d)
    }
}

/// What sets `doc`'s text from byte `p` on in `font`: its outline and advance at size 100 (`None` where nothing
/// sets it), its scale (smaller for a small capital) and how many bytes it sets.
type Piece<'a> = (Option<(Option<&'a Arc<Path>>, f32)>, f32, usize);

fn piece<'a>(font: &'a Font, doc: &'a Doc, p: usize) -> Piece<'a> {
    let text = &doc.text[p..];
    let Some(c) = text.chars().next() else {
        return (None, 1.0, 0);
    };
    if let Some(shaped) = &doc.shaped {
        let k = if doc.caps && doc.small && c.is_ascii_lowercase() {
            0.7
        } else {
            1.0
        };
        return match shaped.binary_search_by_key(&(p as u32), |c| c.start) {
            Ok(i) => (
                Some((shaped[i].path.as_ref(), shaped[i].advance)),
                k,
                shaped[i].len as usize,
            ),
            Err(_) => (None, 1.0, c.len_utf8()),
        };
    }
    let found = |g: &'a Glyph| (g.path.as_ref(), g.advance);
    if doc.caps && c.is_ascii_lowercase() {
        let upper = c.to_ascii_uppercase();
        let g = font.glyphs.iter().find(|g| g.ch.len() == 1 && g.ch.starts_with(upper));
        return (g.map(found), if doc.small { 0.7 } else { 1.0 }, 1);
    }
    match font.glyphs.iter().find(|g| text.starts_with(g.ch.as_str())) {
        Some(g) => (Some(found(g)), 1.0, g.ch.len()),
        None => (None, 1.0, c.len_utf8()),
    }
}

/// How far the word starting at byte `p` of `doc`'s text reaches, at size 100.
fn word_width(font: &Font, doc: &Doc, mut p: usize) -> f32 {
    let mut width = 0.0;
    while let Some(c) = doc.text[p..].chars().next() {
        if c == ' ' || breaks(c) {
            break;
        }
        let (g, k, n) = piece(font, doc, p);
        if let Some((_, advance)) = g {
            width += (advance + doc.tracking) * k;
        }
        p += n;
    }
    width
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
    let fade = |c: Color, o: f32| Some(c.with_alpha(c.a * o)).filter(|c| !c.is_transparent());
    let fill = doc.fill.and_then(|c| fade(c, opacity));
    let stroke = doc.stroke.and_then(|(c, w)| Some((fade(c, opacity)?, w)));
    let animated = !text.animators.is_empty();
    if s.is_nan() || s <= 0.0 || (fill.is_none() && stroke.is_none() && !animated) {
        return;
    }
    let anchor = opt2(&text.anchor, f, [0.0; 2]);
    let [box_x, box_y] = doc.pos;
    let [box_w, box_h] = doc.size;
    // The first baseline: at the text's origin, or a font's ascent into its box.
    let baseline = box_y + (font.ascent * s).min(box_h) - doc.shift;
    let t = doc.text.as_str();
    let (mut p, mut line, mut x, mut start, mut wrapped) = (0, 0.0, 0.0f32, out.len(), false);
    // Where animators count each glyph from, and the line spacing they add.
    let mut place = Place {
        total: t.len(),
        ..Place::default()
    };
    let (mut spaced, mut spacing) = (0.0, 0.0f32);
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
            (spaced, spacing) = (spaced + spacing, 0.0);
            place.line += 1;
            continue;
        }
        let (glyph, k, n) = piece(font, doc, p);
        let advance = glyph.map_or(0.0, |(_, a)| (a + doc.tracking) * k);
        if c == Some(' ') {
            // A space where the next word wouldn't fit any more ends the line.
            if box_w > 0.0 && (x + advance + word_width(font, doc, p + 1)) * s >= box_w {
                p += 1;
                wrapped = true;
                continue;
            }
            place.spaces += 1;
        }
        let Some((path, _)) = glyph else {
            p += n;
            place.index += n;
            continue;
        };
        // So does a glyph that doesn't fit, unless it's the line's first.
        if box_w > 0.0 && x > 0.0 && (x + advance) * s > box_w {
            wrapped = true;
            continue;
        }
        let y = line * doc.line_height + spaced;
        let change = if animated {
            animate(&text.animators, f, place, doc.fill, doc.stroke.map(|(c, _)| c))
        } else {
            None
        };
        let (at, fill, stroke) = match change {
            None => ([s * k, 0.0, 0.0, s * k, s * x, baseline + y], fill, stroke),
            Some(m) => {
                x += m.tracking;
                spacing = spacing.max(m.line_spacing);
                // Turned about a point the anchor sets, as ThorVG turns it, and scaled about the glyph's origin.
                let (sin, cos) = m.turn.to_radians().sin_cos();
                let [sx, sy] = [m.scale[0] * k, m.scale[1] * k];
                let d = [anchor[0] * (1.0 - cos + sin), anchor[1] * (1.0 - sin - cos)];
                let tx = x + m.offset[0] / s + d[0] - (cos * d[0] - sin * d[1]);
                let ty = y / s + m.offset[1] / s + d[1] - (sin * d[0] + cos * d[1]);
                let at = [
                    s * cos * sx,
                    s * sin * sx,
                    -s * sin * sy,
                    s * cos * sy,
                    s * tx,
                    s * ty + baseline,
                ];
                let o = opacity * m.opacity;
                let width = m.stroke_width.or(doc.stroke.map(|(_, w)| w)).filter(|w| *w > 0.0);
                let stroke = m.stroke.and_then(|c| Some((fade(c, o)?, width?)));
                (at, m.fill.and_then(|c| fade(c, o)), stroke)
            }
        };
        if let Some(path) = path {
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
        place.index += n;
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
            let mut p = 0;
            while let Some(c) = doc.text[p..].chars().next() {
                let (g, _, n) = piece(font, doc, p);
                if g.is_none() && !breaks(c) {
                    w.add(NO_GLYPH);
                }
                p += n;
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
    /// font by its family and style, each line of a document shaped as one run, so it's kerned and its ligatures
    /// and marks are joined, a cluster of glyphs drawn from their outlines as one path. Text in fonts the engine
    /// doesn't have is set in its default font. Call it again when the engine has new fonts; frames kept in a
    /// [`Scratch`] from before are drawn again.
    pub fn set_fonts(&mut self, engine: &mut TextEngine) -> Change {
        let mut warnings = Vec::new();
        // Each font's choice in the engine, its skew when the engine slants it, chosen when a document needs it.
        let mut chosen: Vec<Option<(FontId, f32)>> = vec![None; self.fonts.len()];
        // The outlines of clusters of one glyph, slanted or not, shared by every document.
        let mut paths: SlimMap<(FontId, u32, bool), Option<Arc<Path>>> = SlimMap::default();
        let mut set = false;
        let fonts = &mut self.fonts;
        for l in self.layers.iter_mut().chain(self.comps.values_mut().flatten()) {
            let Content::Text(text) = &mut l.content else { continue };
            for (_, doc) in &mut text.docs {
                let Some(i) = fonts.iter().position(|f| f.name == doc.font && !f.carried) else {
                    continue;
                };
                let (font, skew) = *chosen[i].get_or_insert_with(|| {
                    let f = &mut fonts[i];
                    let (weight, italic) = weight_of(&f.style);
                    let choice = engine.choose(&[f.family.as_str().into()], weight, FontStyle::when(italic));
                    if choice.font
                        == engine
                            .choose(&["sans-serif".into()], weight, FontStyle::when(italic))
                            .font
                        && !f.family.eq_ignore_ascii_case("inter")
                        && !f.family.eq_ignore_ascii_case("sans-serif")
                    {
                        warnings.push(format!(
                            "text in font family `{}`, which isn't loaded, is set in the default font",
                            f.family
                        ));
                    }
                    if f.ascent <= 0.0 {
                        f.ascent = engine.metrics(choice.font).0 * 100.0;
                    }
                    let skew = if choice.synthetic_italic {
                        crate::paint::text::ITALIC_SKEW
                    } else {
                        0.0
                    };
                    (choice.font, skew)
                });
                doc.shaped = Some(shape(doc, font, skew, engine, &mut paths, &mut warnings).into());
                set = true;
            }
        }
        if !set {
            return Change::Unchanged;
        }
        self.warnings.retain(|w| w != NO_GLYPHS);
        for w in warnings {
            if !self.warnings.contains(&w) {
                self.warnings.push(w);
            }
        }
        self.id = NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Change::Changed
    }
}

/// `doc`'s text shaped in `font` at size 100, each line as one left-to-right run: its clusters in order, those
/// with a glyph `font` and its fallbacks lack left out (and named in `warnings`).
fn shape(
    doc: &Doc,
    font: FontId,
    skew: f32,
    engine: &mut TextEngine,
    paths: &mut SlimMap<(FontId, u32, bool), Option<Arc<Path>>>,
    warnings: &mut Vec<String>,
) -> Vec<Cluster> {
    let params = ParagraphParams {
        width: None,
        wrap: false,
        break_words: crate::text::BreakWords::Overflowing,
        align: TextAlign::Left,
        metrics: (None).into(),
        base_rtl: Some(false),
        max_lines: None,
        fit: None,
        wrap_style: Default::default(),
    };
    // Capitals stand in for lowercase letters byte for byte, so clusters keep their places in the text.
    let text = if doc.caps {
        doc.text.to_ascii_uppercase()
    } else {
        doc.text.clone()
    };
    let mut clusters = Vec::new();
    let mut start = 0;
    for line in text.split(breaks) {
        let at = start;
        start += line.len() + text[at + line.len()..].chars().next().map_or(0, char::len_utf8);
        if line.is_empty() {
            continue;
        }
        let run = TextRun {
            features: Default::default(),
            line_height: None,
            range: 0..line.len(),
            font,
            size: 100.0,
            style: 0,
            language: Default::default(),
            letter_spacing: 0.0,
            inline_box: None,
            vertical_align: crate::text::VerticalAlign::default(),
            edges: [0.0; 2],
            spaces: Default::default(),
            spacing: Default::default(),
        };
        let p = engine.layout(line, &[run], &params);
        let baseline = p.lines.first().map_or(0.0, |l| l.baseline);
        let mut glyphs = p.glyphs.as_slice();
        if glyphs.windows(2).any(|g| g[1].cluster < g[0].cluster) {
            warnings.push("right-to-left text is set left to right".to_string());
        }
        while let Some(first) = glyphs.first() {
            let n = glyphs.iter().take_while(|g| g.cluster == first.cluster).count();
            let (cluster, rest) = glyphs.split_at(n);
            glyphs = rest;
            let begin = first.cluster as usize;
            let end = rest
                .iter()
                .map(|g| g.cluster as usize)
                .filter(|&c| c > begin)
                .min()
                .unwrap_or(line.len());
            if cluster.iter().any(|g| g.glyph == 0) {
                if !line[begin..end].chars().all(char::is_whitespace) {
                    warnings.push(NO_GLYPH.to_string());
                }
                continue;
            }
            let path = match cluster {
                [g] if g.x - first.x == 0.0 && g.y == baseline => paths
                    .entry((g.font, g.glyph, skew != 0.0))
                    .or_insert_with(|| outline_of(engine, cluster, first.x, baseline, skew))
                    .clone(),
                _ => outline_of(engine, cluster, first.x, baseline, skew),
            };
            clusters.push(Cluster {
                start: (at + begin) as u32,
                len: (end - begin) as u32,
                advance: cluster.iter().map(|g| g.advance).sum(),
                path,
            });
        }
    }
    clusters.order_by_key(|c| c.start);
    clusters
}

/// The outlines of `glyphs` as one path, from `x` on the `baseline`, at size 100, y down.
fn outline_of(
    engine: &mut TextEngine,
    glyphs: &[crate::text::Glyph],
    x: f32,
    baseline: f32,
    skew: f32,
) -> Option<Arc<Path>> {
    let mut b = PathBuilder::new();
    for g in glyphs {
        let outline = engine.outline(g.font, g.glyph);
        // Em units, y up, to the glyph's at size 100, y down.
        let at = |q: [f32; 2]| [g.x - x + (q[0] + skew * q[1]) * g.size, g.y - baseline - q[1] * g.size];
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
    (!path.is_empty()).then(|| Arc::new(path))
}
