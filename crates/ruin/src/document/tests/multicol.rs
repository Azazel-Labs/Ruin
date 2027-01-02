//! Multi-column layout: changes to columns, and to what's in them, draw as a fresh frame does, and what's in a
//! column is found where it's drawn.

use super::*;

const PAGE: &str = r#"<html><head><style>
    body { margin: 0; font-size: 16px; line-height: 20px; color: #000 }
    #m { column-count: 2; column-gap: 20px; width: 220px; column-rule: 2px solid #00f }
    .three #m { column-count: 3 }
    .wide #m { column-width: 150px }
    .red #m { column-rule-color: #f00 }
    .dotted #m { column-rule-style: dotted }
    .auto #m { column-fill: auto; height: 40px }
    .span h2 { column-span: all }
    .keep p { break-inside: avoid }
    .orphans #m { orphans: 3 }
    .off #m { columns: auto }
    h2 { margin: 0; font-size: 16px }
</style></head><body>
    <div id="m">a<br>b<br>c<br><span id="s">d</span><h2 id="h">Head</h2><p id="p">e<br>f<br>g</p></div>
</body></html>"#;

#[test]
fn column_changes_draw_as_a_fresh_frame_does() {
    let mut doc = Document::from_html("multicol.html", PAGE);
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let body = doc
        .element_by_id("m")
        .and_then(|m| doc.tree().node(m).parent())
        .unwrap();
    for name in [
        "three", "wide", "red", "dotted", "auto", "span", "keep", "orphans", "off",
    ] {
        step(&mut doc, |d| assert!(d.set_class(body, name, true).changed()));
        step(&mut doc, |d| assert!(d.set_class(body, name, false).changed()));
    }
    let s = doc.element_by_id("s").unwrap();
    let text = doc.tree().children(s).next().unwrap();
    step(&mut doc, |d| {
        _ = d.set_text(text, "d and more words that wrap onto lines of their own")
    });
    step(&mut doc, |d| _ = d.set_text(text, "d"));
}

#[test]
fn a_broken_box_paints_and_takes_clicks_only_in_its_fragments() {
    let page = "<style>body { margin: 0 } #m { width: 220px; columns: 2; column-gap: 20px; height: 60px }
        #g { display: grid } #a { height: 95px; background: green; border-bottom: 5px solid blue }
        </style><div id='m'><div id='g'><div id='a'></div></div></div>";
    let mut doc = Document::from_html("multicol.html", page);
    let a = doc.element_by_id("a").unwrap();
    let m = doc.element_by_id("m").unwrap();
    doc.update(viewport());
    assert_eq!(doc.hit_test(10.0, 10.0), Some(a));
    assert_eq!(doc.hit_test(130.0, 30.0), Some(a));
    for (x, y) in [(110.0, 10.0), (130.0, 50.0), (10.0, 75.0)] {
        assert_ne!(doc.hit_test(x, y), Some(a));
    }
    step(&mut doc, |d| {
        _ = d.set_style(a, "background-color", Some("yellow")).unwrap()
    });
    for height in ["120px", "50px", "60px"] {
        step(&mut doc, |d| _ = d.set_style(m, "height", Some(height)).unwrap());
        assert_eq!(doc.hit_test(130.0, 30.0) == Some(a), height != "120px");
    }
}

#[test]
fn a_broken_box_is_drawn_again_as_it_gains_and_loses_pieces() {
    for css in [
        "background: #fc8",
        "border: 2px solid",
        "background: #fc8; box-shadow: 0 0 4px red",
    ] {
        let page = format!(
            "<style>#m {{ width: 400px; font-size: 16px; line-height: 34px; columns: 3; column-gap: 5px; \
             height: 40px; column-fill: auto }} #b {{ {css} }}</style><div id='m'><div id='b'>ab c<div id='x'>d ef</div></div></div>"
        );
        let mut doc = Document::from_html("multicol.html", &page);
        let (b, x) = (doc.element_by_id("b").unwrap(), doc.element_by_id("x").unwrap());
        doc.update(viewport());
        let pieces = |doc: &Document| {
            let layout = &doc.current().unwrap().layout;
            layout.continuations(layout.box_index(b).unwrap()).count()
        };
        let before = pieces(&doc);
        for height in ["200px", "90px", "auto"] {
            step(&mut doc, |d| _ = d.set_style(x, "height", Some(height)).unwrap());
            assert!(height == "auto" || pieces(&doc) != before, "{css} {height}");
        }
    }
}

/// The shadow goes round the pieces together, and isn't where the box is cut; and what's under each piece is filtered.
#[test]
fn a_broken_box_has_its_shadow_and_its_backdrop() {
    let draw = |css: &str| {
        let page = format!(
            "<style>#p {{ height: 90px; background: #0f0 }} #m {{ position: absolute; left: 20px; top: 10px; width: 220px; \
             height: 50px; columns: 2; column-gap: 20px; column-fill: auto }} #b {{ height: 80px; {css} }}</style>\
             <div id='p'><div id='m'><div id='b'></div></div></div>"
        );
        let mut doc = Document::from_html("multicol.html", &page);
        doc.update(viewport());
        let frame = doc.current().unwrap().clone();
        doc.render(&frame, 1.0)
    };
    let (red, green, white) = ([255, 0, 0, 255], [0, 255, 0, 255], [255; 4]);
    let image = draw("background: #fff; box-shadow: 0 0 0 4px #f00");
    for (x, y, want) in [
        // Over the first piece, beside both, under the last, and at neither cut.
        (60, 7, red),
        (17, 40, red),
        (122, 40, red),
        (138, 30, red),
        (242, 30, red),
        (180, 42, red),
        (60, 62, green),
        (180, 7, green),
        (60, 40, white),
        (180, 30, white),
    ] {
        assert_eq!(image.pixel(x, y), want, "{x}, {y}");
    }
    let image = draw("backdrop-filter: invert(1)");
    for (x, y, want) in [
        (60, 40, [255, 0, 255, 255]),
        (180, 30, [255, 0, 255, 255]),
        (130, 30, green),
        (180, 60, green),
    ] {
        assert_eq!(image.pixel(x, y), want, "backdrop at {x}, {y}");
    }
}

#[test]
fn text_in_the_second_column_is_hit_where_it_is_drawn() {
    let page = PAGE.replace(
        r#"a<br>b<br>c<br><span id="s">d</span><h2 id="h">Head</h2><p id="p">e<br>f<br>g</p>"#,
        r#"a<br>b<br><span id="s">c</span><br>d"#,
    );
    let mut doc = Document::from_html("multicol.html", &page);
    doc.update(viewport());
    let s = doc.element_by_id("s").unwrap();
    // Four lines balanced, two in each column: "c" is the second column's first line.
    let frame = doc.current().unwrap();
    let t = frame
        .layout
        .texts
        .iter()
        .find(|t| t.content.text.starts_with('a'))
        .unwrap();
    let line = &t.paragraph.lines[2];
    let g = &t.paragraph.glyphs[line.glyphs.start];
    let (x, y) = (t.rect.x + t.shift(line) + g.x, t.rect.y + line.top);
    assert!((120.0..125.0).contains(&x) && y.abs() < 0.01, "{x} {y}");
    assert_eq!(doc.hit_test(x + 0.5 * g.advance, y + 10.0), Some(s));
    // Under it, the second column's second line, not the first's.
    assert_ne!(doc.hit_test(x + 0.5 * g.advance, y + 30.0), Some(s));
}
