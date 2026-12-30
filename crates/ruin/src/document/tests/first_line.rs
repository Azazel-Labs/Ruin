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
    step(&mut doc, |d| assert!(d.set_class(p, "on", true).changed()));
    assert_eq!(lines(&doc)[0].1, 30.0);
    step(&mut doc, |d| assert!(d.set_class(p, "red", true).changed()));
    step(&mut doc, |d| assert!(d.set_class(p, "wide", true).changed()));
    step(&mut doc, |d| assert!(d.set_class(b, "wide", true).changed()));
    step(&mut doc, |d| assert!(d.set_class(i, "big", true).changed()));
    assert_eq!(lines(&doc)[0].1, 30.0);
    let first = doc.tree().children(p).next().unwrap();
    step(&mut doc, |d| _ = d.set_text(first, "Quite another "));
    let last = doc.tree().children(p).last().unwrap();
    step(&mut doc, |d| _ = d.set_text(last, "short"));
    assert_eq!(lines(&doc)[0].0, "Quite another");
    step(&mut doc, |d| assert!(d.set_class(p, "red", false).changed()));
    // An outer block's line is the inner one's, when that has none of its own.
    step(&mut doc, |d| assert!(d.set_class(p, "on", false).changed()));
    assert_eq!(lines(&doc)[0].1, 20.0);
    step(&mut doc, |d| assert!(d.set_class(o, "on", true).changed()));
    assert_eq!(lines(&doc)[0].1, 30.0);
    step(&mut doc, |d| _ = d.set_text(first, ""));
    step(&mut doc, |d| assert!(d.set_class(o, "on", false).changed()));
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
            let s = frame.styles.get(t.node_of(g.style).unwrap()).unwrap();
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

/// Lines are fitted to their width as broken in their own styles, the first in the line's.
#[test]
fn first_lines_are_fitted_to_their_width() {
    let css = "p { width: 300px } p::first-line { font-size: 40px; color: #ff0000 } .on { text-align: right }";
    for fit in [
        "grow per-line",
        "grow per-line-all",
        "grow consistent",
        "shrink per-line-all",
    ] {
        let mut doc = page(css, &format!("<p id='p' style='text-fit: {fit}'>{TEXT}</p>"));
        doc.update(viewport());
        let l = lines(&doc);
        assert_eq!(l[0].0, "One two three", "{fit}");
        let widths = |doc: &Document| -> Vec<f32> {
            let p = &doc.current().unwrap().layout.texts[0].paragraph;
            p.lines.iter().map(|l| l.width.round()).collect()
        };
        let w = widths(&doc);
        match fit {
            "grow per-line" => {
                assert!(l[0].1 > 40.0 && l[1].1 > 20.0, "{l:?}");
                assert!(w[..w.len() - 1].iter().all(|&w| w == 300.0), "{w:?}");
                assert_eq!(l.last().unwrap().1, 20.0);
            }
            "grow per-line-all" => assert!(w.iter().all(|&w| w == 300.0), "{w:?}"),
            "grow consistent" => {
                let by = l[0].1 / 40.0;
                assert!(
                    by >= 1.0 && l[1..].iter().all(|l| (l.1 / 20.0 - by).abs() < 1e-3),
                    "{l:?}"
                );
            }
            _ => assert!(l[0].1 == 40.0 && l[1..].iter().all(|l| l.1 == 20.0), "{l:?}"),
        }
        let p = doc.element_by_id("p").unwrap();
        step(&mut doc, |d| assert!(d.set_class(p, "on", true).changed()));
        step(&mut doc, |d| _ = d.set_attr(p, "style", Some("text-fit: grow box")));
    }
}

/// An inline element around a block starts its block's first line, whose background is behind it, and what comes after
/// that block doesn't.
#[test]
fn a_first_line_goes_into_an_inline_element_around_a_block() {
    let css = "div::first-line { background: #ffff00; font-size: 30px } .on::first-line { background: #00ff00; color: #0000ff }";
    let body = "<div id='d'><span id='s'>One<br>two<div>three<br>four</div>five<br>six</span></div>\
                <div>seven <span>eight<div>nine</div>ten</span></div>";
    let mut doc = page(css, body);
    doc.update(viewport());
    let first = |doc: &Document| -> Vec<(String, f32, usize)> {
        let frame = doc.current().unwrap();
        let body = frame.styles.get(doc.body().unwrap()).unwrap().background_color;
        let yellow = |n: NodeId| frame.styles.get(n).is_some_and(|s| s.background_color != body);
        frame
            .layout
            .texts
            .iter()
            .map(|t| {
                let l = &t.paragraph.lines[0];
                let behind = t.content.spans.iter().filter(|s| yellow(s.node)).count();
                (
                    t.content.text[l.range.clone()].trim().to_owned(),
                    t.paragraph.glyphs[l.glyphs.start].size,
                    behind,
                )
            })
            .collect()
    };
    let found = first(&doc);
    let is = |s: &str, size: f32, behind: usize| (s.to_owned(), size, behind);
    let expected = [
        is("One", 30.0, 1),
        is("three", 30.0, 1),
        is("five", 20.0, 0),
        is("seven eight", 30.0, 1),
        is("nine", 30.0, 1),
        is("ten", 20.0, 0),
    ];
    assert_eq!(found, expected);
    let [d, s] = ["d", "s"].map(|id| doc.element_by_id(id).unwrap());
    step(&mut doc, |doc| assert!(doc.set_class(d, "on", true).changed()));
    step(&mut doc, |doc| {
        _ = doc.set_attr(s, "style", Some("letter-spacing: 2px"))
    });
    step(&mut doc, |doc| assert!(doc.set_class(d, "on", false).changed()));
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
    step(&mut doc, |d| assert!(d.set_class(x, "wide", true).changed()));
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

/// The line's text is up by its own `vertical-align`, with what's in it, and so are the backgrounds behind both.
#[test]
fn a_first_line_moves_up_or_down_in_its_block() {
    let css = "p { margin: 0; font: 20px/30px inter } .up::first-line { vertical-align: 8px; background: #ffff00 }\
               .top::first-line { vertical-align: top; background: #ffff00 } b { background: #00ff00 } i { vertical-align: 5px; background: #00ffff }";
    let mut doc = page(
        css,
        "<p id='p'>one <b>two</b> <i>three</i><br>four <b>five</b> <i>six</i></p>",
    );
    doc.update(viewport());
    let p = doc.element_by_id("p").unwrap();
    // How far up each word is from its line's baseline.
    let up = |doc: &Document| -> Vec<f32> {
        let t = &doc.current().unwrap().layout.texts[0];
        let words = ["one", "two", "three", "four", "five", "six"].map(|w| t.content.text.find(w).unwrap());
        let of = |at: usize| {
            let line = t.paragraph.lines.iter().find(|l| l.range.contains(&at)).unwrap();
            let glyph = t.paragraph.glyphs.iter().find(|g| g.cluster as usize == at).unwrap();
            line.baseline - glyph.y
        };
        words.map(of).to_vec()
    };
    let tops = |doc: &Document| -> Vec<f32> {
        let list = &doc.current().unwrap().display_list;
        (list.cmds.iter())
            .filter_map(|i| match i {
                crate::paint::Cmd::Fill { shape, .. } => Some(shape.rect.y),
                _ => None,
            })
            .collect()
    };
    assert_eq!(up(&doc), [0.0, 0.0, 5.0, 0.0, 0.0, 5.0]);
    let before = tops(&doc);
    step(&mut doc, |d| assert!(d.set_class(p, "up", true).changed()));
    assert_eq!(up(&doc), [8.0, 8.0, 13.0, 0.0, 0.0, 5.0]);
    let after = tops(&doc);
    assert_eq!((before.len(), after.len()), (4, 5), "{before:?} {after:?}");
    // The line's own is behind the word at its baseline, and the raised one is 5 pixels over both.
    assert_eq!((after[0], after[2]), (after[1], after[1] - 5.0));
    step(&mut doc, |d| assert!(d.set_class(p, "up", false).changed()));
    assert_eq!(tops(&doc), before);
    step(&mut doc, |d| assert!(d.set_class(p, "top", true).changed()));
    let after = tops(&doc);
    assert_eq!((after[0], after[2]), (after[1], after[1] - 5.0));
}
