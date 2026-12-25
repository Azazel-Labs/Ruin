//! `shape-outside`: lines beside a float with a shape start and end where Chrome's do, and where CSS has them where
//! Chrome doesn't, and an update lays them out as a fresh frame does.

use super::*;

const PAGE: &str = include_str!("../../../../../docs/fixtures/shape-outside-oracle.html");
const ORACLE: &str = include_str!("../../../../../docs/fixtures/shape-outside-oracle.txt");

const WIDE: Viewport = Viewport {
    width: 800.0,
    height: 600.0,
    auto_height: false,
};

/// The page's cases: each a name, the float's side and its style, the block's style and another float's.
fn cases() -> impl Iterator<Item = [&'static str; 5]> {
    PAGE.lines()
        .filter_map(|l| l.strip_prefix("  ['")?.strip_suffix("'],"))
        .map(|l| {
            let mut parts = l.split("', '");
            std::array::from_fn(|_| parts.next().unwrap_or_default())
        })
}

fn page(side: &str, float: &str, block: &str, second: &str) -> Document {
    let float = float.replace('"', "'");
    let second = match second {
        "" => String::new(),
        style => format!("<div style=\"{style}\"></div>"),
    };
    let mut doc = Document::from_html(
        "shape.html",
        &format!(
            "<html><head><style>
             body {{ margin: 0 }}
             .case {{ width: 300px; font: 10px/20px Ahem }}
             .f {{ width: 100px; height: 100px }}
             p {{ margin: 0 }}
             </style></head><body>
             <div class=\"case\" style=\"text-align: {side}; {block}\"><div id=\"f\" class=\"f\"
             style=\"float: {side}; {float}\"></div>{second}<p>{}</p></div></body></html>",
            vec!["x"; 60].join(" ")
        ),
    );
    assert!(doc.diagnostics().is_empty(), "{float}: {:?}", doc.diagnostics());
    doc.add_font(
        "Ahem",
        include_bytes!("../../../../../conform/fonts/Ahem.ttf").to_vec(),
        FaceInfo::default(),
    );
    doc
}

/// Each line's left and right edges and the top of its letters.
fn lines(doc: &mut Document) -> Vec<[f32; 3]> {
    doc.update(WIDE);
    let frame = doc.current().unwrap();
    assert!(frame.diagnostics.is_empty(), "{:?}", frame.diagnostics);
    let layout = &frame.layout;
    let text = layout.texts.last().unwrap();
    text.paragraph
        .lines
        .iter()
        .map(|l| {
            let words = text.content.text[l.range.clone()].split_whitespace().count();
            let left = text.rect.x + text.shift(l) + text.paragraph.glyphs[l.glyphs.start].x;
            [
                left,
                left + 10.0 * (2 * words - 1) as f32,
                text.rect.y + l.top + (l.height - 10.0) / 2.0,
            ]
        })
        .collect()
}

/// Where Chrome 159 isn't what CSS Shapes says: a box's corners are as round as its border box's whichever box it is,
/// and the margin of a shape Chrome draws stops short below it. These are the edge of the shape beside each line, by
/// hand.
fn by_the_standard(name: &str) -> Option<&'static [f32]> {
    Some(match name {
        "path-margin" => &[75.0, 75.0, 75.0, 75.0, 0.0],
        // Its corners' radius is 30.
        "padding-box" => &[121.58, 134.58, 135.0, 135.0, 135.0, 135.0, 130.98, 0.0],
        // And 20.
        "content-box" => &[0.0, 124.36, 125.0, 125.0, 125.0, 125.0],
        // 20 + 40 * (1 - 0.5^3), and 10 + 40 * (1 - 0.75^3).
        "margin-box-half-radius" => &[167.43, 177.92, 180.0, 180.0, 180.0, 180.0, 180.0, 177.92, 167.43, 0.0],
        "margin-box-small-radius" => &[177.29, 180.0, 180.0, 180.0, 180.0, 180.0, 180.0, 180.0, 177.29, 0.0],
        _ => return None,
    })
}

#[test]
fn lines_go_around_shapes_as_in_chrome() {
    let mut wrong = Vec::new();
    let mut seen = 0;
    for [name, side, float, block, second] in cases() {
        seen += 1;
        let got = lines(&mut page(side, float, block, second));
        if let Some(edges) = by_the_standard(name) {
            let same = edges.iter().zip(&got).all(|(e, g)| (e - g[0]).abs() < 0.1);
            if !same || got.len() < edges.len() {
                wrong.push(format!("{name}\n  want {edges:?}\n  got  {got:?}"));
            }
            continue;
        }
        let row = ORACLE.lines().find_map(|l| l.strip_prefix(name)?.strip_prefix('|'));
        let want: Vec<[f32; 3]> = row
            .unwrap()
            .split('|')
            .map(|l| {
                let mut n = l.split(' ').map(|n| n.parse().unwrap());
                std::array::from_fn(|_| n.next().unwrap())
            })
            .collect();
        // Chrome draws paths and images to pixels, whole ones, to find their edges.
        let drawn = ["path", "shape-", "gradient"].iter().any(|k| name.starts_with(k));
        let near = if drawn { 1.0 } else { 0.1 };
        let same = |a: &[f32; 3], b: &[f32; 3]| {
            (a[0] - b[0]).abs() <= near && (a[1] - b[1]).abs() <= near && (a[2] - b[2]).abs() < 1.0
        };
        if want.len() != got.len() || !want.iter().zip(&got).all(|(a, b)| same(a, b)) {
            wrong.push(format!("{name}\n  want {want:?}\n  got  {got:?}"));
        }
    }
    assert!(seen > 70, "{seen}");
    assert!(
        wrong.is_empty(),
        "{} of {seen} differ:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// A float's shape changes with its style, its size, the block's width and the viewport, and the lines beside it with
/// it, as if the page were new.
#[test]
fn an_update_goes_around_the_shape_as_a_fresh_frame_does() {
    let start = "shape-outside: circle(40%)";
    let mut doc = page("left", start, "", "");
    let before = lines(&mut doc);
    let float = doc.element_by_id("f").unwrap();
    let mut last = before.clone();
    for float_style in [
        "shape-outside: circle(20%)",
        "shape-outside: circle(20%); shape-margin: 10px",
        "shape-outside: polygon(0 0, 100% 0, 0 100%)",
        "width: 140px; shape-outside: polygon(0 0, 100% 0, 0 100%)",
        "width: 140px; shape-outside: linear-gradient(90deg, #000, transparent)",
        "width: 140px; shape-outside: linear-gradient(90deg, #000, transparent); shape-image-threshold: 0.5",
        "shape-outside: inset(0 5vw 0 0)",
        "",
        start,
    ] {
        doc.set_attr(float, "style", Some(&format!("float: left; {float_style}")));
        let updated = lines(&mut doc);
        assert_eq!(updated, lines(&mut page("left", float_style, "", "")), "{float_style}");
        assert_ne!(updated, last, "{float_style}");
        last = updated;
    }
    assert_eq!(last, before);
}

/// Other floats, and boxes that hold a formatting context of their own, keep clear of the whole margin box.
#[test]
fn only_lines_go_around_a_shape() {
    let boxes = |shape: &str| {
        let mut doc = Document::from_html(
            "boxes.html",
            &format!(
                "<body style=\"margin: 0\"><div style=\"width: 300px\">
                 <div style=\"float: left; width: 100px; height: 100px; {shape}\"></div>
                 <div id=\"float\" style=\"float: left; width: 50px; height: 20px\"></div>
                 <div id=\"root\" style=\"display: flow-root; height: 20px\"></div>
                 </div></body>"
            ),
        );
        doc.update(WIDE);
        ["float", "root"].map(|id| {
            let node = doc.element_by_id(id).unwrap();
            doc.current()
                .unwrap()
                .layout
                .boxes
                .iter()
                .find(|b| b.node == node)
                .unwrap()
                .rect
        })
    };
    assert_eq!(boxes("shape-outside: circle(10px at 0 0)"), boxes(""));
}
