use super::*;
use crate::document::User;
use crate::document::input::{Input, KeyEvent, Modifiers};

#[test]
fn direction_changes_relayout_inherited_text_and_match_fresh_pixels() {
    let html = "<style>body{margin:0;background:white} #host{width:180px} p{margin:0} .rtl{direction:rtl} .left{text-align:left}</style><div id='host'><p>123!</p><p>אבג 123! abc</p><button>123!</button></div>";
    let mut doc = Document::from_html("bidi.html", html);
    let host = doc.element_by_id("host").unwrap();
    let mut previous = None;
    let mut renderer = crate::paint::cpu::Renderer::new();
    for rtl in [false, true, false, true] {
        let damage = step(&mut doc, |d| {
            d.set_class(host, "rtl", rtl);
        });
        let frame = doc.current().unwrap().clone();
        let image = doc.render(&frame, 1.0);
        let changed = match &damage {
            Damage::Paint(ranges) => Some(ranges.as_slice()),
            Damage::None => Some(&[][..]),
            _ => None,
        };
        assert_eq!(renderer.render(&frame.display_list, doc.engine_mut(), changed), &image);
        if let Some(previous) = previous {
            assert_ne!(image, previous, "base direction changes visible punctuation placement");
        }
        previous = Some(image);
        assert!(doc.diagnostics().is_empty());
    }
    for value in ["rtl", "ltr", "rtl"] {
        step(&mut doc, |d| {
            d.set_class(host, "rtl", false);
            d.set_attr(host, "dir", Some(value));
            d.set_class(host, "left", true);
        });
    }
}

#[test]
fn unicode_bidi_changes_in_place_and_match_fresh_pixels() {
    let html = "<style>body{margin:0;background:white} p{margin:0} b{background:#fc0;padding:0 3px} .e{unicode-bidi:embed;direction:rtl} .o{unicode-bidi:bidi-override;direction:rtl} .i{unicode-bidi:isolate}</style><p>ab <b id='b'>12 אב cd!</b> 3 ef</p>";
    let mut doc = Document::from_html("bidi.html", html);
    let b = doc.element_by_id("b").unwrap();
    let text = doc.tree().node(b).first_child().unwrap();
    let mut before = None;
    for class in ["", "e", "o", "i", "o", ""] {
        step(&mut doc, |d| {
            d.set_attr(b, "class", Some(class));
        });
        let frame = doc.current().unwrap().clone();
        let image = doc.render(&frame, 1.0);
        assert_ne!(before.replace(image.clone()), Some(image), "{class}");
        for t in ["7", "12 אב cd!"] {
            step(&mut doc, |d| {
                d.set_text(text, t);
            });
        }
    }
    assert!(doc.diagnostics().is_empty());
}

/// The controls that order an element's text are the layout's: they're in nothing that's read from the page.
#[test]
fn text_put_in_order_by_unicode_bidi_reads_as_written() {
    let html = "<style>.o{unicode-bidi:bidi-override;direction:rtl} *{user-select:text}</style>\
        <p>one <b class=o>two</b> three</p><p class=o>four</p><p>\u{202e}five</p>";
    let mut doc = Document::from_html("bidi.html", html);
    step(&mut doc, |_| {});
    let found = doc.find_text("one two three");
    assert_eq!(found.len(), 1);
    assert_eq!(doc.range_text(&found[0]), "one two three");
    let key = KeyEvent::down("a", "KeyA").with_mods(Modifiers::CTRL);
    doc.input(User::FIRST, Input::Key(key));
    // One the page wrote is the page's.
    let copied = doc.page_selection(User::FIRST).unwrap();
    assert_eq!(copied, "one two three\nfour\n\u{202e}five");
}

/// An inline element whose letters others' go between is drawn as a box around each part, its left border on the
/// leftmost and its right one on the rightmost.
#[test]
fn an_inline_element_in_parts_is_drawn_as_its_parts() {
    let html = "<style>p{margin:0;font-size:20px;color:transparent}
        b{background:#00ff00;border:solid #ff0000;border-width:0 0 0 4px;border-right:6px solid #0000ff}</style>
        <p>x<b>abc \u{5d0}\u{5d1}</b> \u{5d2}\u{5d3}\u{5d4} <i>z</i></p>";
    let mut doc = Document::from_html("bidi.html", html);
    step(&mut doc, |_| {});
    let frame = doc.current().unwrap().clone();
    let image = doc.render_on_white(&frame, 1.0);
    // The colors across the line, but for a pixel two of them share.
    let mut seen: Vec<[u8; 4]> = (0..200).map(|x| image.pixel(x, 14)).collect();
    seen.retain(|c| c[..3].iter().all(|&v| v == 0 || v == 255));
    seen.dedup();
    let [white, red, green, blue] = [[255; 4], [255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255]];
    assert_eq!(seen, [white, red, green, white, green, blue, white]);
}
