//! Inline elements with blocks in them, changed in a live page: each time the frame is a fresh one's, whether what
//! changes is the element, the text in it or around it, or a block that comes or goes.

use super::*;

const PAGE: &str = r#"<html><head><style>
    body { margin: 0; font-size: 14px }
    b, .on { display: block }
    span { border: 1px solid red; padding: 0 3px; background: #eee }
    .far { padding: 0 20px } .up { position: relative; top: -4px } .half { opacity: 0.5 } .ring { outline: 2px solid }
    .gone { display: none } q { display: inline-block; width: 40px; background: red }
    .tall { height: 200px } .taller { height: 300px } .share { height: 50% }
</style></head><body><div id="d">one <span id="s">two <i id="i">in <b id="b">block</b> out</i> three <u id="u">under <q id="q">boxed</q></u></span>
    four</div><p id="p">after</p></body></html>"#;

fn text_in(doc: &Document, node: NodeId) -> NodeId {
    doc.tree().children(node).next().unwrap()
}

#[test]
fn a_change_to_any_part_draws_as_a_fresh_frame() {
    let mut doc = Document::from_html("block_in_inline.html", PAGE);
    step(&mut doc, |_| {});
    let [d, s, i, b, u] = ["d", "s", "i", "b", "u"].map(|id| doc.element_by_id(id).unwrap());
    for node in [d, s, i, b, u] {
        let text = text_in(&doc, node);
        step(&mut doc, |d| _ = d.set_text(text, "some longer text "));
        step(&mut doc, |d| _ = d.set_text(text, " "));
        step(&mut doc, |d| _ = d.set_text(text, "back "));
    }
    for node in [s, i, b, u] {
        for class in ["far", "up", "half", "ring", "on", "gone"] {
            step(&mut doc, |d| _ = d.set_class(node, class, true));
            step(&mut doc, |d| _ = d.set_class(node, class, false));
        }
    }
    for parent in [d, s, i, u] {
        for html in ["<b>new</b>", "<em>text</em>", "words"] {
            let first = doc.tree().children(parent).next();
            for before in [first, None] {
                let mut made = Vec::new();
                step(&mut doc, |d| made = d.insert_html(parent, before, html).unwrap());
                step(&mut doc, |d| made.iter().for_each(|&n| d.remove(n).unwrap()));
            }
        }
    }
    step(&mut doc, |d| d.remove(b).unwrap());
    step(&mut doc, |d| _ = d.insert_html(i, None, "<b>again</b>").unwrap());
}

/// A share of the height of the block container the element is in follows it.
#[test]
fn a_block_that_takes_a_share_of_the_height_follows_it() {
    let mut doc = Document::from_html("block_in_inline.html", PAGE);
    step(&mut doc, |_| {});
    let [d, b] = ["d", "b"].map(|id| doc.element_by_id(id).unwrap());
    let height = |doc: &Document| doc.element_rect(b).unwrap().h;
    let own = height(&doc);
    step(&mut doc, |d| _ = d.set_class(b, "share", true));
    assert_eq!(height(&doc), own);
    step(&mut doc, |doc| _ = doc.set_class(d, "tall", true));
    assert_eq!(height(&doc), 100.0);
    step(&mut doc, |doc| _ = doc.set_class(d, "taller", true));
    assert_eq!(height(&doc), 150.0);
    step(&mut doc, |doc| {
        _ = doc.set_class(d, "tall", false);
        _ = doc.set_class(d, "taller", false);
    });
    assert_eq!(height(&doc), own);
}

/// A box in the element's text fades with it, though it isn't in the box of the element's blocks.
#[test]
fn a_box_in_its_text_fades_with_it() {
    let mut doc = Document::from_html("block_in_inline.html", PAGE);
    doc.update(viewport());
    let [s, q] = ["s", "q"].map(|id| doc.element_by_id(id).unwrap());
    let faded = |doc: &Document| doc.current().unwrap().layout.faded_with(q).collect::<Vec<_>>();
    assert_eq!(faded(&doc), []);
    step(&mut doc, |d| _ = d.set_class(s, "half", true));
    assert_eq!(faded(&doc), [s]);
    step(&mut doc, |d| _ = d.set_class(s, "half", false));
    assert_eq!(faded(&doc), []);
}

/// Where the element is drawn is where its text and its blocks are.
#[test]
fn its_rect_covers_its_text_and_its_blocks() {
    let mut doc = Document::from_html("block_in_inline.html", PAGE);
    doc.update(viewport());
    let rect = |id: &str| doc.element_rect(doc.element_by_id(id).unwrap()).unwrap();
    let (s, i, b) = (rect("s"), rect("i"), rect("b"));
    assert!(i.y < b.y && i.y + i.h > b.y + b.h, "{i:?} around {b:?}");
    assert!(
        s.x <= i.x && s.y <= i.y && s.x + s.w >= i.x + i.w && s.y + s.h >= i.y + i.h,
        "{s:?} around {i:?}"
    );
    assert_eq!((b.x, b.w), (0.0, viewport().width));
}

/// One two inline elements deep, with nothing beside it, whose lines before and after it have nothing on them.
#[test]
fn a_block_alone_in_two_elements_follows_the_width_of_the_page() {
    let mut doc = Document::from_html(
        "card.html",
        "<style>.card { background: #ddeeff }</style><a href='#'><strong><div class='card'>A card in a link</div></strong></a>",
    );
    for width in [300.0, 280.0, 60.0, 61.0, 200.0, 300.0] {
        let size = Viewport {
            width,
            height: 200.0,
            auto_height: false,
        };
        assert_eq!(random_changes::unlike_fresh(&mut doc, size), 0, "{width}");
    }
}

/// The space a line breaks at isn't part of an inline element's box, unless it's preserved.
#[test]
fn an_inline_box_ends_where_its_text_does() {
    let w = |css: &str, span: &str| {
        let css = format!("body {{ margin: 0; font-family: monospace }} div {{ {css} }}");
        let html = format!("<body><style>{css}</style><div><span id='a'>{span}</span></div></body>");
        let mut doc = Document::from_html("inline_end.html", &html);
        step(&mut doc, |_| {});
        doc.element_rect(doc.element_by_id("a").unwrap()).unwrap()
    };
    let five = w("", "xxxxx").w;
    for css in [
        "width: 6.5ch",
        "width: 6.5ch; text-align: right",
        "width: 6.5ch; direction: rtl",
    ] {
        let r = w(css, "xxxxx xx");
        assert!((r.w - five).abs() < 0.1, "{css}: {r:?}, not {five}");
    }
    // One of only that space has a place, with no width.
    let alone = w("width: 6.5ch", "xxxxx</span><span id='b'> </span><span>xx");
    assert!((alone.w - five).abs() < 0.1, "{alone:?}");
}
