//! Variable fonts' axes, `@font-face`'s descriptors and what CSS says of a font beyond its family, size and weight,
//! drawn in a font whose rectangles say where on its axes it is (`fonts/axes`), and against what Chrome draws.

use super::*;

const FONT: &[u8] = include_bytes!("../../../fonts/axes/Axes.ttf");
const CASES: &str = include_str!("../../../fonts/axes/cases.txt");

fn document(descriptors: &str, style: &str, text: &str) -> Document {
    let html = format!(
        "<style>@font-face {{ font-family: F; src: url(axes.ttf); {descriptors} }}
        body {{ margin: 0 }}
        #t {{ position: absolute; left: 100px; top: 150px; font: 100px F; white-space: pre; {style} }}
        </style><div id='t'>{text}</div>"
    );
    let mut doc = Document::from_html("axes.html", &html);
    doc.load_fonts_with(|_| Ok(FONT.to_vec()));
    doc
}

fn viewport() -> Viewport {
    Viewport {
        width: 600.0,
        height: 500.0,
        auto_height: false,
    }
}

/// The size of the text's box, the edges of its ink from the box's top left corner, and how much ink there is.
#[derive(Debug)]
struct Drawn {
    size: [f32; 2],
    edges: Option<[f32; 4]>,
    ink: f32,
}

fn drawn(doc: &mut Document) -> Drawn {
    let frame = doc.frame(viewport());
    let r = frame.layout.box_of(doc.element_by_id("t").unwrap()).unwrap().rect;
    let image = doc.render(&frame, 1.0);
    let mut edges: Option<[f32; 4]> = None;
    let mut ink = 0.0;
    for (i, p) in image.pixels.chunks_exact(4).enumerate() {
        // Black text on nothing.
        let v = f32::from(p[3]) / 255.0;
        ink += v;
        if v < 0.5 {
            continue;
        }
        let (x, y) = ((i as u32 % image.width) as f32, (i as u32 / image.width) as f32);
        let e = edges.get_or_insert([f32::MAX, f32::MAX, 0.0, 0.0]);
        *e = [e[0].min(x), e[1].min(y), e[2].max(x + 1.0), e[3].max(y + 1.0)];
    }
    Drawn {
        size: [r.w, r.h],
        edges: edges.map(|[a, b, c, d]| [a - r.x, b - r.y, c - r.x, d - r.y]),
        ink,
    }
}

/// A box is within a tenth of a pixel wide and one high, as Chrome's lines are whole pixels, ink within a pixel, and as
/// much of it as an edge's worth of rounding allows.
fn agrees(ruin: &Drawn, chrome: &[f32]) -> bool {
    let size = (ruin.size[0] - chrome[0]).abs() < 0.1 && (ruin.size[1] - chrome[1]).abs() < 1.0;
    let Some(edges) = ruin.edges else {
        return size && chrome[2..6].iter().all(|v| v.is_infinite());
    };
    let near = edges.iter().zip(&chrome[2..6]).all(|(a, b)| (a - b).abs() <= 1.01);
    size && near && (ruin.ink - chrome[6]).abs() <= chrome[6].max(200.0) * 0.05
}

#[test]
fn fonts_are_drawn_as_chrome_draws_them() {
    let mut wrong = Vec::new();
    let mut seen = 0;
    for line in CASES.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
        let (asked, expected) = line.split_once("=>").unwrap();
        let differs = asked.starts_with('!');
        let mut parts = asked.trim_start_matches('!').split('|').map(str::trim);
        let (descriptors, style, text) = (parts.next().unwrap(), parts.next().unwrap(), parts.next().unwrap());
        let chrome: Vec<f32> = expected
            .split(|c: char| c == '|' || c.is_whitespace())
            .filter(|t| !t.is_empty())
            .map(|t| t.replace("Infinity", "inf").parse().unwrap())
            .collect();
        let mut doc = document(descriptors, style, text);
        let ruin = drawn(&mut doc);
        if !doc.diagnostics().is_empty() {
            wrong.push(format!("{asked}: {:?}", doc.diagnostics()));
        }
        if agrees(&ruin, &chrome) == differs {
            wrong.push(format!("{line}\n    Ruin: {ruin:?}"));
        }
        seen += 1;
    }
    assert!(seen > 90, "{seen} cases");
    assert!(wrong.is_empty(), "{} of {seen}:\n{}", wrong.len(), wrong.join("\n"));
}
