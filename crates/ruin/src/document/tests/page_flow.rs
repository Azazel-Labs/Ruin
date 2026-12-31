//! The principal writing mode: the page flows as its `body` does, whatever its root element says, and goes on doing so as
//! either changes.

use super::*;

const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const CLEAR: [u8; 4] = [0; 4];

const VIEW: Viewport = Viewport {
    width: 100.0,
    height: 80.0,
    auto_height: false,
};

/// A red box in the `body` and a blue one after the `body`, in the root element: which of the corners each is in.
const PAGE: &str = "<body id=\"body\"><i id=\"red\"></i></body><i id=\"blue\"></i>";
const BOXES: &str = "body { margin: 0 } i { display: block; inline-size: 20px; block-size: 10px } \
                     #red { background: red } #blue { background: blue }";

fn page(css: &str) -> Document {
    let doc = Document::from_html(
        "flow.html",
        &format!("<html id=\"html\"><head><style>{BOXES} {css}</style></head>{PAGE}</html>"),
    );
    assert!(doc.diagnostics().is_empty(), "{css}: {:?}", doc.diagnostics());
    doc
}

fn pixels<const N: usize>(css: &str, at: [(u32, u32); N]) -> [[u8; 4]; N] {
    let mut doc = page(css);
    let frame = doc.frame(VIEW);
    let image = doc.render(&frame, 1.0);
    at.map(|(x, y)| image.pixel(x, y))
}

#[test]
fn a_page_flows_as_its_body_does() {
    // Down the page: red, then blue under it.
    let down = [(5, 5), (5, 15)];
    assert_eq!(pixels("", down), [RED, BLUE]);
    // From the right, red 10px wide and 20px tall. The blue box is beside it, and as wide as it was: it inherits the
    // writing mode that the root element computed to, not the one it's laid out in.
    let left = [(95, 15), (85, 5), (75, 5), (85, 15)];
    let css = "body { writing-mode: vertical-rl }";
    assert_eq!(pixels(css, left), [RED, BLUE, BLUE, CLEAR]);
    // Whatever the root element says.
    let css = "html { writing-mode: vertical-lr } body { writing-mode: vertical-rl }";
    assert_eq!(pixels(css, [(95, 15), (85, 15)]), [RED, BLUE]);
    let css = "html { writing-mode: vertical-rl } body { writing-mode: horizontal-tb }";
    assert_eq!(pixels(css, down), [RED, BLUE]);
    // Right to left too.
    let css = "body { direction: rtl; width: 40px }";
    assert_eq!(pixels(css, [(95, 5), (45, 5)]), [RED, CLEAR]);
}

#[test]
fn containment_keeps_a_flow_to_the_body() {
    for who in ["html", "body"] {
        let css = format!("body {{ direction: rtl; width: 40px }} {who} {{ contain: layout }}");
        assert_eq!(pixels(&css, [(95, 5), (35, 5)]), [CLEAR, RED], "{who}");
    }
}

/// The root element's and the `body`'s writing modes, directions and containment change, with what else a restyle does,
/// and each frame is as a fresh one has it.
#[test]
fn a_page_whose_flow_changes_is_laid_out_as_a_fresh_one() {
    let mut doc = page(
        ".rl { writing-mode: vertical-rl } .lr { writing-mode: vertical-lr } .rtl { direction: rtl } \
         .contained { contain: layout } .none { display: none } .padded { padding-inline-start: 7px; color: teal }",
    );
    assert_eq!(doc.update(viewport()), Damage::Full);
    let [html, body, red] = ["html", "body", "red"].map(|id| doc.element_by_id(id).unwrap());
    let set = |doc: &mut Document, n: NodeId, name: &str, on: bool| {
        step(doc, |doc| assert!(doc.set_class(n, name, on).changed(), "{name}"));
    };
    let classes = ["rl", "lr", "rtl", "contained", "none", "padded"];
    for first in classes {
        for n in [html, body] {
            set(&mut doc, n, first, true);
            for m in [html, body] {
                for then in classes {
                    if (m, then) == (n, first) {
                        continue;
                    }
                    set(&mut doc, m, then, true);
                    // Something else is restyled.
                    set(&mut doc, red, "padded", true);
                    set(&mut doc, red, "padded", false);
                    set(&mut doc, m, then, false);
                }
            }
            set(&mut doc, n, first, false);
        }
    }
    // The `body` goes, and with it the way it flows.
    set(&mut doc, body, "rl", true);
    step(&mut doc, |doc| doc.remove(body).unwrap());
    step(&mut doc, |doc| {
        doc.insert_html(html, None, "<body class=\"lr\"><p>text</p></body>")
            .unwrap();
    });
}
