//! Compiles a page: `bake page.html page.rs ref`. Ruin parses it and computes its styles here, on the build machine.
use ruin::style::computed::*;
use ruin::style::values::*;
use ruin::text::OutlineSegment;
use ruin::{Document, Frame, Image, NodeId, Viewport};
use std::fmt::Write;

const VIEW: Viewport = Viewport { width: 320.0, height: 240.0, auto_height: false };

fn argb(c: Color) -> u32 {
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
    b(c.a) << 24 | b(c.r) << 16 | b(c.g) << 8 | b(c.b)
}

fn style(s: &ComputedStyle) -> String {
    let ctx = LengthCtx {
        font_size: s.font_size,
        line_height: s.font_size * 1.2,
        root_font_size: 16.0,
        root_line_height: 20.0,
        viewport: (320.0, 240.0),
        container: (320.0, 240.0),
    };
    let len = |l: Length| (l.to_px(&ctx).expect("only lengths in pixels") * 8.0).round() as i16;
    let size = |v: Size| match v {
        Size::Auto => i16::MIN,
        Size::Length(l) => len(l),
        v => panic!("{v:?}"),
    };
    let margin = s.margin.map(|m| match m {
        LengthAuto::Auto => i16::MIN,
        LengthAuto::Length(l) => len(l),
    });
    let kind = match (s.display, s.flex_direction) {
        (Display::Block, _) => 0,
        (Display::Flex, FlexDirection::Row) => 1,
        (Display::Flex, FlexDirection::Column) => 2,
        d => panic!("{d:?}"),
    };
    let items = match s.align_items.map(|a| a.keyword) {
        None => "NORMAL",
        Some(ItemAlign::Center) => "CENTER",
        Some(ItemAlign::Start | ItemAlign::FlexStart) => "FLEX_START",
        Some(ItemAlign::End | ItemAlign::FlexEnd) => "FLEX_END",
        Some(ItemAlign::Baseline) => "BASELINE",
        Some(ItemAlign::Stretch) => "STRETCH",
        a => panic!("{a:?}"),
    };
    let justify = match s.justify_content.map(|a| a.keyword) {
        None => "NORMAL",
        Some(ContentAlign::Center) => "CENTER",
        Some(ContentAlign::End | ContentAlign::FlexEnd) => "FLEX_END",
        Some(ContentAlign::SpaceBetween) => "SPACE_BETWEEN",
        a => panic!("{a:?}"),
    };
    let line = match s.line_height {
        LineHeight::Px(v) => v,
        LineHeight::Number(n) => n * s.font_size,
        LineHeight::Normal => s.font_size * 1.25,
    };
    let border = if s.border_style[0] == BorderStyle::None { 0 } else { len(s.border_width[0]) };
    format!(
        "St {{ kind: {kind}, border_box: {}, items: AlignItems::{items}, justify: AlignContent::{justify}, \
         grow: {:?}, shrink: {:?}, size: {:?}, pad: {:?}, margin: {margin:?}, gap: {:?}, border: {border}, \
         radius: {}, face: {}, align: 0, font: {}, line: {}, bg: {:#x}, border_color: {:#x}, color: {:#x} }}",
        s.box_sizing == BoxSizing::BorderBox,
        s.flex_grow,
        s.flex_shrink,
        [size(s.width), size(s.height)],
        s.padding.map(len),
        [s.column_gap.map_or(0, len), len(s.row_gap)],
        len(s.border_radius[0]),
        u8::from(s.font_weight >= 600),
        (s.font_size * 8.0) as i16,
        (line * 8.0) as i16,
        argb(s.background_color.resolve(s.color)),
        argb(s.border_color[0].resolve(s.color)),
        argb(s.color),
    )
}

#[derive(Default)]
struct Baked {
    nodes: Vec<[u8; 5]>,
    styles: Vec<String>,
    texts: Vec<String>,
    ids: Vec<(String, usize)>,
}

impl Baked {
    fn style(&mut self, frame: &Frame, node: NodeId) -> u8 {
        let s = style(frame.styles.get(node).expect("a style"));
        let i = self.styles.iter().position(|t| *t == s).unwrap_or_else(|| {
            self.styles.push(s);
            self.styles.len() - 1
        });
        i as u8
    }

    /// Parents come before their children.
    fn node(&mut self, doc: &mut Document, frame: &Frame, node: NodeId) -> u8 {
        let me = self.nodes.len();
        self.nodes.push([255; 5]);
        if let Some(t) = doc.tree().node(node).text() {
            self.nodes[me][4] = self.texts.len() as u8;
            self.texts.push(t.to_string());
            return me as u8;
        }
        self.nodes[me][2] = self.style(frame, node);
        let attr = |doc: &Document, name: &str| {
            let name = doc.atoms().get(name)?;
            Some(doc.tree().node(node).element()?.attr(name)?.value.as_str().to_string())
        };
        if let Some(id) = attr(doc, "id") {
            self.ids.push((id.to_uppercase(), me));
        }
        if let Some(alt) = attr(doc, "data-alt") {
            let class = attr(doc, "class").unwrap_or_default();
            doc.set_attr(node, "class", Some(&alt));
            let on = doc.frame(VIEW);
            self.nodes[me][3] = self.style(&on, node);
            doc.set_attr(node, "class", Some(&class));
        }
        let children: Vec<NodeId> = doc.tree().children(node).collect();
        let mut last = None;
        for c in children {
            if doc.tree().node(c).text().is_some_and(|t| t.trim().is_empty()) {
                continue;
            }
            let i = self.node(doc, frame, c);
            match last.replace(i) {
                None => self.nodes[me][0] = i,
                Some(before) => self.nodes[before as usize][1] = i,
            }
        }
        me as u8
    }
}

fn number(out: &mut Vec<u8>, v: i32) {
    let mut v = ((v << 1) ^ (v >> 31)) as u32;
    while v > 127 {
        out.push(v as u8 | 128);
        v >>= 7;
    }
    out.push(v as u8);
}

/// Each letter's advance and outline, at a weight.
fn face(weight: u16, wanted: Option<&str>, glyphs: &mut Vec<u8>) -> String {
    let chars: Vec<char> = (' '..='~').chain(['°']).collect();
    let mut html = String::from("<body>");
    for c in &chars {
        write!(html, "<p style='font: {weight} 100px Inter; white-space: pre'>&#{};</p>", *c as u32).unwrap();
    }
    let mut doc = Document::from_html("font.html", &html);
    let frame = doc.frame(VIEW);
    let (mut advances, mut starts) = (Vec::new(), Vec::new());
    let mut metrics = (0.0, 0.0, 0.0);
    let found: Vec<_> = frame.layout.texts.iter().map(|t| t.paragraph.glyphs[0]).collect();
    assert_eq!(found.len(), chars.len());
    for (g, c) in found.into_iter().zip(&chars) {
        metrics = doc.engine_mut().metrics(g.font);
        advances.push((g.advance * 20.48).round() as u16);
        starts.push(glyphs.len() as u16);
        if wanted.is_some_and(|w| !w.contains(*c)) {
            glyphs.push(0);
            continue;
        }
        let outline = doc.engine_mut().outline(g.font, g.glyph);
        glyphs.push(outline.len() as u8);
        for contour in outline.iter() {
            glyphs.push(u8::try_from(contour.len()).unwrap());
            let at = |p: [f32; 2]| p.map(|v| (v * 1024.0).round() as i32);
            let mut p = at(match &contour[0] {
                OutlineSegment::Line(p) => p[0],
                OutlineSegment::Quad(p) => p[0],
                OutlineSegment::Cubic(p) => p[0],
            });
            number(glyphs, p[0]);
            number(glyphs, p[1]);
            for eight in contour.chunks(8) {
                let kind = |(i, s): (usize, &OutlineSegment)| u8::from(matches!(s, OutlineSegment::Quad(_))) << i;
                glyphs.push(eight.iter().enumerate().map(kind).sum());
                for s in eight {
                    let points = match s {
                        OutlineSegment::Line(p) => &p[1..],
                        OutlineSegment::Quad(p) => &p[1..],
                        OutlineSegment::Cubic(_) => panic!("a cubic"),
                    };
                    for &q in points {
                        let q = at(q);
                        number(glyphs, q[0] - p[0]);
                        number(glyphs, q[1] - p[1]);
                        p = q;
                    }
                }
            }
        }
    }
    let em = |v: f32| (v * 2048.0).round() as i16;
    format!(
        "Face {{ ascent: {}, descent: {}, advances: &{advances:?}, starts: &{starts:?} }}",
        em(metrics.0),
        em(metrics.1)
    )
}

fn save(path: &str, image: &Image) {
    let mut out = format!("P6 {} {} 255\n", image.width, image.height).into_bytes();
    out.extend(image.pixels.chunks(4).flat_map(|p| &p[..3]));
    std::fs::write(path, out).unwrap();
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut doc = Document::from_html("page.html", &std::fs::read_to_string(&args[1]).unwrap());
    let frame = doc.frame(VIEW);
    println!("{}", doc.render_diagnostics(&doc.diagnostics()));
    save(&format!("{}0.ppm", args[3]), &doc.render(&frame, 1.0));
    let plus = doc.element_by_id("plus").unwrap();
    // The card's parent.
    let card = doc.tree().node(plus).parent().unwrap();
    let body = doc.tree().node(card).parent().unwrap();
    let mut b = Baked::default();
    b.node(&mut doc, &frame, body);

    // The page after a tap on +, to compare with.
    let temp = doc.element_by_id("temp").unwrap();
    doc.set_attr(plus, "class", Some("btn on"));
    let text = doc.tree().node(temp).first_child().unwrap();
    doc.set_text(text, "22.0°");
    let frame = doc.frame(VIEW);
    save(&format!("{}1.ppm", args[3]), &doc.render(&frame, 1.0));

    let mut glyphs = Vec::new();
    // With "used", only the letters on the page and those its numbers may show.
    let used = b.texts.concat() + "0123456789.°";
    let wanted = (args.get(4).map(String::as_str) == Some("used")).then_some(used.as_str());
    let faces = [face(400, wanted, &mut glyphs), face(600, wanted, &mut glyphs)];
    let mut out = String::from(
        "use crate::flow::{AlignContent, AlignItems};\nuse crate::paint::Face;\nuse crate::tree::{Node, St};\n\
         pub const W: usize = 320;\npub const H: usize = 240;\n",
    );
    for (id, i) in &b.ids {
        writeln!(out, "pub const {id}: usize = {i};").unwrap();
    }
    writeln!(out, "pub static NODES: [Node; {}] = [", b.nodes.len()).unwrap();
    for [first, next, style, alt, text] in &b.nodes {
        writeln!(out, "Node {{ first: {first}, next: {next}, style: {style}, alt: {alt}, text: {text} }},").unwrap();
    }
    writeln!(out, "];\npub static STYLES: [St; {}] = [", b.styles.len()).unwrap();
    for s in &b.styles {
        writeln!(out, "{s},").unwrap();
    }
    writeln!(out, "];\npub static TEXTS: [&str; {}] = {:?};", b.texts.len(), b.texts).unwrap();
    writeln!(out, "pub static FACES: [Face; 2] = [{}, {}];", faces[0], faces[1]).unwrap();
    writeln!(out, "pub static GLYPHS: [u8; {}] = {glyphs:?};", glyphs.len()).unwrap();
    std::fs::write(&args[2], out).unwrap();
    println!("{} nodes, {} styles, {} bytes of outlines for two weights", b.nodes.len(), b.styles.len(), glyphs.len());
}
