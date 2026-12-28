//! Text spacing: indents, tabs, word spacing, justification, balanced lines and soft hyphens draw after a change
//! to their class, their text or their width as a fresh frame does.

use super::*;

const PAGE: &str = r#"<html><head><style>
    body { margin: 0; font-size: 16px; line-height: 20px; color: #000 }
    p { width: 160px; margin: 0 }
    #a.on { text-indent: 2em each-line; word-spacing: 4px }
    #b { white-space: pre }
    #b.on { tab-size: 30px }
    #c.on { text-align: justify; text-align-last: center; text-justify: inter-character }
    #d.on { text-wrap: balance }
    #e.on { hyphens: none }
    #f { white-space-collapse: discard }
    .narrow { width: 60px }
</style></head><body>
    <p id="a">An indented paragraph of words</p>
    <p id="b">a	b	c</p>
    <p id="c">Justified lines run from side to side</p>
    <p id="d">Balanced lines are close to the same width</p>
    <p id="e">extra&shy;ordinary&shy;ly</p>
    <p id="f">no  spaces left</p>
</body></html>"#;

#[test]
fn spacing_changes_draw_as_a_fresh_frame_does() {
    let mut doc = Document::from_html("spacing.html", PAGE);
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let ids = ["a", "b", "c", "d", "e", "f"].map(|id| doc.element_by_id(id).unwrap());
    let class = |doc: &mut Document, n, name: &str, on| step(doc, |d| assert!(d.set_class(n, name, on).changed()));
    for n in ids {
        class(&mut doc, n, "on", true);
        class(&mut doc, n, "narrow", true);
        let text = doc.tree().children(n).next().unwrap();
        step(&mut doc, |d| {
            _ = d.set_text(text, "New words to wrap\tand\u{ad}hyphen\u{ad}ate here")
        });
        class(&mut doc, n, "on", false);
        class(&mut doc, n, "narrow", false);
    }
}
