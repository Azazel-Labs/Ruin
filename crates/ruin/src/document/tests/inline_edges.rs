//! Paddings and margins of inline elements: percentages, which are of their block's width, and which line they end on.

use super::*;
use crate::paint::Cmd;

const CSS: &str = "body { margin: 0; font: 16px/20px sans-serif } p, div { margin: 0; width: 200px } .wide { width: 320px } .first::first-line { font-size: 24px }
    span, b { background: #ccddff } b { border-right: 2px solid #ff0000 }";

fn open(css: &str, body: &str) -> Document {
    let html = format!("<html><head><style>{CSS} {css}</style></head><body>{body}</body></html>");
    let mut doc = Document::from_html("percent.html", &html);
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc
}

#[test]
fn they_are_as_the_pixels_they_come_to() {
    let pages = [
        "<p>one <span>two</span> three</p>",
        "<p><span>two <b>four</b></span> three four five six seven eight</p>",
        "<p>a <span></span> b <b></b></p>",
        "<p dir='rtl'>one <span>two</span> three</p>",
        "<p>\u{5d0}\u{5d1} <span>two \u{5d2}\u{5d3}</span> three</p>",
        "<p style='text-indent: 10%'>\u{5d0}\u{5d1} <span>two \u{5d2}\u{5d3}</span> three</p>",
        "<div>one <span>two <p>block</p> three</span> four</div>",
        "<p>x<br><span>two<br></span></p>",
        "<p>x <span style='position: relative'>two<i style='position: absolute; left: 0; top: 0; width: 5px; height: 5px; background: #00ff00'></i></span></p>",
        "<p class='first'>one <span>two three four five six</span> seven <b>eight</b></p>",
    ];
    for page in pages {
        let of = open(
            "span { padding: 1% 5% 2% 10% } b { margin-left: calc(2px + 5%); padding-right: 2.5% }",
            page,
        );
        let px = open(
            "span { padding: 2px 10px 4px 20px } b { margin-left: 12px; padding-right: 5px }",
            page,
        );
        let list = |d: &Document| d.current().unwrap().display_list.clone();
        assert_eq!(list(&of), list(&px), "{page}");
    }
}

#[test]
fn they_follow_the_width_of_their_block() {
    let mut doc = open(
        "span { padding-left: 25% } .less span { padding-left: 5% } .none span { padding-left: 0 }",
        "<p id='p'>one two <span id='s'>three four</span> five six</p>",
    );
    let [p, s] = ["p", "s"].map(|id| doc.element_by_id(id).unwrap());
    let text = doc.tree().children(s).next().unwrap();
    step(&mut doc, |d| _ = d.set_class(p, "wide", true));
    step(&mut doc, |d| _ = d.set_text(text, "seven"));
    step(&mut doc, |d| _ = d.set_class(p, "less", true));
    step(&mut doc, |d| _ = d.set_class(p, "none", true));
    step(&mut doc, |d| _ = d.set_class(p, "none", false));
    step(&mut doc, |d| _ = d.set_class(p, "wide", false));
}

/// What isn't as wide as anything yet is as wide as its text, which its percentages are then of.
#[test]
fn they_dont_widen_a_box_as_wide_as_its_text() {
    let wide = |css: &str| {
        let doc = open(css, "<div id='d' style='width: max-content'>one <span>two</span></div>");
        doc.element_rect(doc.element_by_id("d").unwrap()).unwrap().w
    };
    assert_eq!(wide("span { padding-left: 50% }"), wide(""));
}

/// Where an element ends that a line break is the last of: on the line before it.
#[test]
fn one_that_ends_with_a_line_break_ends_on_the_line_it_breaks() {
    let list = |body: &str| {
        let doc = open(
            "span, i { padding-right: 10px; background: #ccddff } .pre { white-space: pre }",
            body,
        );
        (
            doc.current().unwrap().layout.size,
            doc.current().unwrap().display_list.clone(),
        )
    };
    assert_eq!(list("<p>x <span>two<br></span></p>"), list("<p>x <span>two</span></p>"));
    assert_eq!(
        list("<p>x <span>two<br></span>y</p>"),
        list("<p>x <span>two</span><br>y</p>")
    );
    assert_eq!(
        list("<p>x <i><span>two<br></span></i>y</p>"),
        list("<p>x <i><span>two</span></i><br>y</p>")
    );
    // Preserved spaces at its end are in it, whatever the element around them says.
    let wide = |body: &str| {
        let (_, list) = list(body);
        let fills = list
            .flattened()
            .cmds
            .iter()
            .filter_map(|c| match c {
                Cmd::Fill { shape, .. } => Some(shape.rect.w),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(fills.len(), 1, "{body}");
        fills[0]
    };
    let spaced = wide("<p><span>two<em style='font-style: normal' class='pre'>  \n</em></span></p>");
    assert_eq!(spaced, wide("<p><span>two\u{a0}\u{a0}</span></p>"));
}

/// The left and right of each box that's drawn, and the page's size.
fn boxes(d: &Document) -> (Vec<[f32; 2]>, (f32, f32)) {
    let frame = d.current().unwrap();
    let fills = frame.display_list.cmds.iter().filter_map(|c| match c {
        Cmd::Fill { shape, .. } => Some([shape.rect.x, shape.rect.x + shape.rect.w]),
        _ => None,
    });
    (fills.collect(), frame.layout.size)
}

/// The box of an element that's read from the right goes around those in it, though their text is read from the left.
#[test]
fn one_read_from_the_right_goes_around_those_in_it() {
    let doc = open(
        "span { padding: 0 4px } b { padding: 0 6px 0 5px; border: 0 }",
        "<p><span dir='rtl'><b>one two</b></span></p>",
    );
    let (fills, _) = boxes(&doc);
    let (outer, inner) = (fills[0], fills[1]);
    assert_eq!((outer[0], inner[0]), (0.0, 4.0), "{fills:?}");
    assert!((outer[1] - inner[1] - 4.0).abs() < 0.01, "{fills:?}");
}

/// An element with nothing in it but a line break is on the line that it breaks, with its edges, whatever the direction of
/// the elements around it: as if the break was after it. Taking a space away before it moves where it is in the text.
#[test]
fn one_with_a_line_break_alone_is_on_the_line_it_breaks() {
    let css = "span, bdi, bdo, a { background: #ffff00 } .pad { padding: 0 4px } .edge { border: 1px solid } .end { padding-right: 9px }";
    let page = |body: &str| {
        let mut doc = open(css, body);
        step(&mut doc, |_| {});
        doc
    };
    let picture = |d: &mut Document| {
        let frame = d.current().unwrap().clone();
        d.render(&frame, 1.0).pixels
    };
    let around = [
        ("<span dir='rtl' class='pad'>", "</span>"),
        ("<bdi class='pad'>", "</bdi>"),
        ("<bdi>", "</bdi>"),
        ("<bdo dir='rtl' class='pad'>", "</bdo>"),
        ("<span>", "</span>"),
        ("<span class='end'><bdi dir='rtl'>", "</bdi></span>"),
        ("", ""),
    ];
    for (start, end) in around {
        for class in ["pad", "edge", "end"] {
            for before in ["Name: ", "Name:", "", "one<br>", "\u{5d0} "] {
                for (inside, after) in [("", ""), ("two", ""), ("", "y"), ("two ", " y")] {
                    let broken = format!("<p>{before}{start}<a class='{class}'>{inside}<br></a>{end}{after}</p>");
                    let apart = format!("<p>{before}{start}<a class='{class}'>{inside}</a>{end}<br>{after}</p>");
                    let (mut a, mut b) = (page(&broken), page(&apart));
                    assert_eq!(boxes(&a), boxes(&b), "{broken}");
                    assert!(picture(&mut a) == picture(&mut b), "{broken}");
                }
            }
        }
    }
}

/// The same in a live page, whose text and boxes around it change.
#[test]
fn one_with_a_line_break_alone_follows_what_is_around_it() {
    for (start, end) in [
        ("<span id='o' dir='rtl' class='pad'>", "</span>"),
        ("<bdi id='o' class='pad'>", "</bdi>"),
        ("<bdo id='o' dir='rtl' class='pad'>", "</bdo>"),
    ] {
        let mut doc = open(
            ".pad { padding: 0 4px } .none { padding: 0 }",
            &format!("<p id='p'>Name: {start}<b id='b' class='pad'><br></b>{end}</p>"),
        );
        let [p, o, b] = ["p", "o", "b"].map(|id| doc.element_by_id(id).unwrap());
        let text = doc.tree().children(p).next().unwrap();
        for name in ["Name:", "Name:  ", " ", "\u{5d0} ", "Name: "] {
            step(&mut doc, |d| _ = d.set_text(text, name));
        }
        for node in [o, b] {
            for class in ["none", "wide"] {
                step(&mut doc, |d| _ = d.set_class(node, class, true));
                step(&mut doc, |d| _ = d.set_class(node, class, false));
            }
            for dir in [Some("ltr"), Some("rtl"), None] {
                step(&mut doc, |d| _ = d.set_attr(node, "dir", dir));
            }
        }
        let mut made = Vec::new();
        step(&mut doc, |d| made = d.insert_html(b, None, "two").unwrap());
        step(&mut doc, |d| made.iter().for_each(|&n| d.remove(n).unwrap()));
        let br = doc.tree().children(b).next().unwrap();
        step(&mut doc, |d| d.remove(br).unwrap());
    }
}
