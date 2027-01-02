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

/// An indent in percent follows its block's width, whatever changes that or the indent.
#[test]
fn a_percentage_indent_follows_the_width() {
    let html = r#"<html><head><style>
        body { margin: 0; font-size: 16px; line-height: 20px } p { margin: 0 }
        #box { width: 200px } #box.wide { width: 320px }
        #a { text-indent: 25% } #a.on { text-indent: calc(10% + 5px) each-line } #a.off { text-indent: 12px }
        #b { text-indent: 50% } #b::first-line { color: #f00 } #b.off { text-indent: 0 }
        </style></head><body><div id="box"><p id="a">Some words that wrap in a narrow box</p>
        <p id="b">Some words with a first line of their own</p><p id="c">No indent</p></div></body></html>"#;
    let mut doc = Document::from_html("percent.html", html);
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let [page, a, b, c] = ["box", "a", "b", "c"].map(|id| doc.element_by_id(id).unwrap());
    let at = |doc: &Document, owner| {
        let texts = &doc.current().unwrap().layout.texts;
        let t = texts.iter().find(|t| t.owner == owner).unwrap();
        t.paragraph.glyphs[0].x + t.shift(&t.paragraph.lines[0])
    };
    let near = |x: f32, y: f32| assert!((x - y).abs() < 0.05, "{x} for {y}");
    near(at(&doc, a), 50.0);
    near(at(&doc, b), 100.0);
    for on in [true, false] {
        step(&mut doc, |d| assert!(d.set_class(page, "wide", on).changed()));
        near(at(&doc, a), if on { 80.0 } else { 50.0 });
        near(at(&doc, b), if on { 160.0 } else { 100.0 });
        for (n, name) in [(a, "on"), (a, "off"), (b, "off")] {
            step(&mut doc, |d| assert!(d.set_class(n, name, true).changed()));
            let text = doc.tree().children(n).next().unwrap();
            step(&mut doc, |d| {
                _ = d.set_text(text, "Other words that wrap in the box they are in")
            });
            step(&mut doc, |d| assert!(d.set_class(n, name, false).changed()));
        }
    }
    step(&mut doc, |d| {
        assert!(d.set_style(c, "text-indent", Some("10%")).changed())
    });
    near(at(&doc, c), 20.0);
}

/// A first line after a float, a drop cap or an absolute box is indented, and one after a block or a line isn't.
#[test]
fn a_first_line_after_a_float_is_indented() {
    let html = "<html><head><style>body { margin: 0; font-size: 16px } p { margin: 0; text-indent: 40px }\
                .f { float: left; width: 30px; height: 10px } .a { position: absolute } .off { display: none }\
                .cap::first-letter { float: left; text-indent: 0 }</style></head><body>\
                <p id='a'><span id='f' class='f'></span>Text</p><p id='b'> <span class='a'>x</span> Text</p>\
                <p id='c' class='cap'>Text</p><p id='d'><span style='display: block'>One</span>Text</p></body></html>";
    let mut doc = Document::from_html("indent.html", html);
    doc.update(viewport());
    let at = |doc: &Document, id: &str| {
        let owner = doc.element_by_id(id).unwrap();
        let texts = &doc.current().unwrap().layout.texts;
        let t = texts.iter().rfind(|t| t.owner == owner).unwrap();
        t.rect.x + t.paragraph.glyphs[0].x + t.shift(&t.paragraph.lines[0])
    };
    assert_eq!((at(&doc, "a"), at(&doc, "b"), at(&doc, "d")), (70.0, 40.0, 0.0));
    assert!(at(&doc, "c") > 45.0);
    let f = doc.element_by_id("f").unwrap();
    step(&mut doc, |d| assert!(d.set_class(f, "off", true).changed()));
    assert_eq!(at(&doc, "a"), 40.0);
    step(&mut doc, |d| assert!(d.set_class(f, "off", false).changed()));
    assert_eq!(at(&doc, "a"), 70.0);
}
