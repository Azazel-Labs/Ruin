use super::*;

const TEXT: &str = "One two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen";

fn page(css: &str, body: &str) -> Document {
    let html = format!(
        "<html><head><style>body {{ margin: 0; font-size: 20px }} {css}</style></head><body>{body}</body></html>"
    );
    let doc = Document::from_html("line.html", &html);
    assert_eq!(doc.diagnostics().len(), 0, "{:?}", doc.diagnostics());
    doc
}

/// The first text's lines: their characters, and the size of each one's first glyph.
fn lines(doc: &Document) -> Vec<(String, f32)> {
    let t = &doc.current().unwrap().layout.texts[0];
    let p = &t.paragraph;
    p.lines
        .iter()
        .map(|l| {
            assert!(
                p.glyphs[l.glyphs.clone()]
                    .iter()
                    .all(|g| l.range.contains(&(g.cluster as usize)))
            );
            (
                t.content.text[l.range.clone()].trim().to_owned(),
                p.glyphs[l.glyphs.start].size,
            )
        })
        .collect()
}

/// The first line is what fits in its own styles, and the rest goes on in the text's own.
#[test]
fn the_first_line_breaks_in_its_own_styles() {
    let css = "#p { width: 300px } #p::first-line { font-size: 40px; text-transform: uppercase; color: #ff0000 }";
    let mut doc = page(css, &format!("<p id='p'>{TEXT}</p>"));
    doc.update(viewport());
    let l = lines(&doc);
    assert_eq!(l[0], ("ONE TWO".to_owned(), 40.0));
    assert!(l.len() > 2 && l[1..].iter().all(|l| l.1 == 20.0), "{l:?}");
    let all: Vec<&str> = l.iter().map(|l| l.0.as_str()).collect();
    assert_eq!(all.join(" ").to_lowercase(), TEXT.to_lowercase());
    // Wider, the line takes more, and none is left out.
    let p = doc.element_by_id("p").unwrap();
    step(&mut doc, |d| _ = d.set_attr(p, "style", Some("width: 500px")));
    let wide = lines(&doc);
    assert!(wide[0].0.len() > l[0].0.len() && wide[0].1 == 40.0, "{wide:?}");
    // The box is as tall as its lines.
    let layout = &doc.current().unwrap().layout;
    let lines: f32 = layout.texts[0].paragraph.lines.iter().map(|l| l.height).sum();
    assert_eq!(layout.box_of(p).unwrap().rect.h, lines);
}

/// Changes to the text, the rule and what's in the line keep up with a page laid out afresh.
#[test]
fn a_first_line_keeps_up_with_changes() {
    let css = "#p { width: 300px; color: #111111 } .on::first-line { font-size: 30px; background: #ffff00 }\
               .red::first-line { color: #ff0000 } .big { font-size: 26px } b { color: #0000ff } .wide { letter-spacing: 3px }";
    let body =
        format!("<div id='o'><p id='p'>A <b id='b'>bold <i id='i'>start</i></b> {TEXT}</p></div><p id='q'>After</p>");
    let mut doc = page(css, &body);
    doc.update(viewport());
    let [o, p, b, i] = ["o", "p", "b", "i"].map(|id| doc.element_by_id(id).unwrap());
    assert_eq!(lines(&doc)[0].1, 20.0);
    step(&mut doc, |d| assert!(d.set_class(p, "on", true)));
    assert_eq!(lines(&doc)[0].1, 30.0);
    step(&mut doc, |d| assert!(d.set_class(p, "red", true)));
    step(&mut doc, |d| assert!(d.set_class(p, "wide", true)));
    step(&mut doc, |d| assert!(d.set_class(b, "wide", true)));
    step(&mut doc, |d| assert!(d.set_class(i, "big", true)));
    assert_eq!(lines(&doc)[0].1, 30.0);
    let first = doc.tree().children(p).next().unwrap();
    step(&mut doc, |d| _ = d.set_text(first, "Quite another "));
    let last = doc.tree().children(p).last().unwrap();
    step(&mut doc, |d| _ = d.set_text(last, "short"));
    assert_eq!(lines(&doc)[0].0, "Quite another");
    step(&mut doc, |d| assert!(d.set_class(p, "red", false)));
    // An outer block's line is the inner one's, when that has none of its own.
    step(&mut doc, |d| assert!(d.set_class(p, "on", false)));
    assert_eq!(lines(&doc)[0].1, 20.0);
    step(&mut doc, |d| assert!(d.set_class(o, "on", true)));
    assert_eq!(lines(&doc)[0].1, 30.0);
    step(&mut doc, |d| _ = d.set_text(first, ""));
    step(&mut doc, |d| assert!(d.set_class(o, "on", false)));
    assert_eq!(lines(&doc)[0].1, 20.0);
}

/// What an element in the line sets itself stays, and what it inherits is the line's.
#[test]
fn elements_in_the_first_line_inherit_from_it() {
    let css = "#p { color: #111111 } #p::first-line { color: #ff0000; font-size: 30px } b { color: #0000ff } i { font-size: 10px }";
    let mut doc = page(css, "<p id='p'>a<b>b</b><i>c</i><br>d<b>e</b></p>");
    doc.update(viewport());
    let frame = doc.current().unwrap();
    let t = &frame.layout.texts[0];
    let color = crate::style::values::Color::from_hex;
    let drawn: Vec<_> = t
        .paragraph
        .glyphs
        .iter()
        .filter(|g| t.content.text.as_bytes()[g.cluster as usize] != b'\n')
        .map(|g| {
            let s = frame.styles.get(t.content.run_styles[g.style as usize].node).unwrap();
            (&t.content.text[g.cluster as usize..][..1], s.color, g.size)
        })
        .collect();
    let (red, blue, own) = (color(0xff_00_00), color(0x00_00_ff), color(0x11_11_11));
    assert_eq!(
        drawn,
        [
            ("a", red, 30.0),
            ("b", blue, 30.0),
            ("c", red, 10.0),
            ("d", own, 20.0),
            ("e", blue, 20.0)
        ]
    );
}

/// The point in the first line is in the elements it's in, not in what styles the line.
#[test]
fn the_first_line_is_hit_as_its_elements() {
    let mut doc = page(
        "#p::first-line { background: #ffff00 }",
        "<p id='p'>Some <b id='b'>bold</b> text</p>",
    );
    doc.update(viewport());
    let [p, b] = ["p", "b"].map(|id| doc.element_by_id(id).unwrap());
    let r = doc.current().unwrap().layout.box_of(p).unwrap().rect;
    assert_eq!(doc.hit_test(r.x + 5.0, r.y + 10.0), Some(p));
    let t = &doc.current().unwrap().layout.texts[0];
    let x = t.paragraph.glyphs.iter().find(|g| g.cluster == 6).unwrap().x;
    assert_eq!(doc.hit_test(r.x + x + 2.0, r.y + 10.0), Some(b));
}

/// It's laid out beside a float, with a drop cap, in inline boxes and in columns as a fresh page is.
#[test]
fn first_lines_go_with_floats_letters_and_boxes() {
    let css = "p { width: 260px } p::first-line { font-size: 26px; color: #ff0000 } .cap::first-letter { float: left; font-size: 60px }\
               .f { float: left; width: 80px; height: 60px } .box { display: inline-block; width: 40px; height: 30px } .wide { width: 120px }\
               .cols { column-count: 2 }";
    let body = format!(
        "<p class='cap' id='a'>{TEXT}</p><p id='b'><span class='f'></span>{TEXT}</p>\
         <p id='c'>In <span class='box' id='x'></span> line {TEXT}</p><p class='cols' id='d'>{TEXT}</p>\
         <p id='e' style='text-align: justify; line-clamp: 2'>{TEXT}</p>"
    );
    let mut doc = page(css, &body);
    doc.update(viewport());
    let x = doc.element_by_id("x").unwrap();
    step(&mut doc, |d| assert!(d.set_class(x, "wide", true)));
    for id in ["a", "b", "c", "d", "e"] {
        let n = doc.element_by_id(id).unwrap();
        for width in ["width: 180px", "width: 420px", "width: 261px; line-clamp: 2"] {
            step(&mut doc, |d| _ = d.set_attr(n, "style", Some(width)));
        }
    }
    // The clamp counts the first line.
    let e = doc.element_by_id("e").unwrap();
    let layout = &doc.current().unwrap().layout;
    let t = layout.texts.iter().find(|t| t.owner == e).unwrap();
    assert_eq!((t.paragraph.lines.len(), t.paragraph.clamped), (2, true));
}

/// Text in made small capitals is found, and copied, as it's written.
#[test]
fn small_capitals_leave_the_text_as_it_is() {
    let mut doc = page("p { font-variant-caps: small-caps }", "<p id='p'>Some Text</p>");
    doc.update(viewport());
    let found = doc.find_text("text");
    assert_eq!(found.len(), 1);
    let (r, all) = (
        doc.text_rects(&found[0]),
        doc.element_rect(doc.element_by_id("p").unwrap()).unwrap(),
    );
    assert!(r[0].x > all.x + 20.0 && r[0].w > 20.0, "{r:?}");
    let t = &doc.current().unwrap().layout.texts[0];
    assert_eq!(&*t.content.text, "Some Text");
    let sizes: Vec<bool> = t.paragraph.glyphs.iter().map(|g| g.size == 20.0).collect();
    assert_eq!(sizes, [true, false, false, false, true, true, false, false, false]);
}
