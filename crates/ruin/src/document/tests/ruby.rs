//! Ruby: changes to how a ruby places its annotations, and to their text, draw as a fresh frame does.

use super::*;

const PAGE: &str = r#"<html><head><style>
    body { margin: 0; font-size: 16px; line-height: 20px; color: #000 }
    .under ruby { ruby-position: under }
    .start ruby { ruby-align: start }
    .between ruby { ruby-align: space-between }
    .merge ruby { ruby-merge: merge }
    .auto ruby { ruby-merge: auto }
    .block ruby { display: block }
    .small rt { font-size: 4px }
</style></head><body>
    <p id="p">Before <ruby id="r">a b<rt id="t">a wide annotation</rt>cd<rt>x</rt></ruby> after</p>
</body></html>"#;

#[test]
fn ruby_changes_draw_as_a_fresh_frame_does() {
    let mut doc = Document::from_html("ruby.html", PAGE);
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let (p, r, t) = (
        doc.element_by_id("p").unwrap(),
        doc.element_by_id("r").unwrap(),
        doc.element_by_id("t").unwrap(),
    );
    let rect = |doc: &Document, n| doc.current().unwrap().layout.box_of(n).unwrap().rect;
    let over = rect(&doc, t);
    assert!(close(over.y, rect(&doc, r).y));
    for name in ["under", "start", "between", "merge", "auto", "block", "small"] {
        step(&mut doc, |d| assert!(d.set_class(p, name, true).changed()));
        if name == "under" {
            assert!(rect(&doc, t).y > over.y, "under");
        }
        step(&mut doc, |d| assert!(d.set_class(p, name, false).changed()));
        assert_eq!(rect(&doc, t), over, "{name} off");
    }
    let text = doc.tree().children(t).next().unwrap();
    step(&mut doc, |d| _ = d.set_text(text, "y"));
    assert!(rect(&doc, t).w < over.w);
    step(&mut doc, |d| {
        _ = d.set_text(text, "an even wider annotation than before")
    });
    assert!(rect(&doc, t).w > over.w);
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}
