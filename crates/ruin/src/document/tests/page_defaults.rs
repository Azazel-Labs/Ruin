//! What a page starts from, as browsers have it: the background that fills the page, and a button's text color.

use super::*;
use crate::style::values::Color;

/// `doc`'s canvas color as three bytes, checked against a fresh frame's; `None` when it's transparent.
fn canvas(doc: &mut Document) -> Option<[u8; 3]> {
    doc.update(viewport());
    let live = doc.current().unwrap().display_list.canvas;
    let fresh = doc.frame(viewport());
    assert_eq!(live, fresh.display_list.canvas);
    assert_eq!(doc.current().unwrap().display_list, fresh.display_list);
    let byte = |v: f32| (v * 255.0).round() as u8;
    (!live.is_transparent()).then(|| [byte(live.r), byte(live.g), byte(live.b)])
}

#[test]
fn a_body_with_no_html_tag_fills_the_page_with_its_background() {
    let body = "<body style=\"margin: 20px; background: #102030\"><p>Text</p></body>";
    for (page, want) in [
        (body.to_string(), Some([16, 32, 48])),
        (
            format!("<!doctype html><style>p {{ margin: 0 }}</style>{body}"),
            Some([16, 32, 48]),
        ),
        (format!("<html>{body}</html>"), Some([16, 32, 48])),
        (
            format!("<html style=\"background: #405060\">{body}</html>"),
            Some([64, 80, 96]),
        ),
        // Only a body's: a fragment's boxes keep theirs.
        ("<div style=\"background: #102030\">Text</div>".into(), None),
    ] {
        let mut doc = Document::from_html("page.html", &page);
        assert_eq!(canvas(&mut doc), want, "{page}");
    }
}

#[test]
fn a_body_with_no_html_tag_gains_and_loses_its_background_live() {
    let mut doc = Document::from_html("page.html", "<body id=\"b\"><p>Text</p></body>");
    let b = doc.element_by_id("b").unwrap();
    assert_eq!(canvas(&mut doc), None);
    for (style, want) in [
        ("background: #102030", Some([16, 32, 48])),
        ("background: #405060", Some([64, 80, 96])),
        ("", None),
    ] {
        doc.set_attr(b, "style", Some(style));
        assert_eq!(canvas(&mut doc), want, "{style}");
    }
}

/// A root or a body that isn't displayed has no background to give the page, live as in a fresh frame.
#[test]
fn a_hidden_page_has_no_background() {
    let page = "<html id=\"h\"><body id=\"b\" style=\"background: #102030\"><p>Text</p></body></html>";
    let mut doc = Document::from_html("page.html", page);
    let (h, b) = (doc.element_by_id("h").unwrap(), doc.element_by_id("b").unwrap());
    let (shown, hidden) = ("background: #405060", "background: #405060; display: none");
    for (node, style, want) in [
        (h, "display: none", None),
        (h, "", Some([16, 32, 48])),
        (h, shown, Some([64, 80, 96])),
        (h, hidden, None),
        (h, "", Some([16, 32, 48])),
        (b, hidden, None),
        (b, shown, Some([64, 80, 96])),
    ] {
        doc.set_attr(node, "style", Some(style));
        assert_eq!(canvas(&mut doc), want, "{style}");
    }
}

#[test]
fn a_button_has_black_text_unless_the_page_says_otherwise() {
    let mut doc = Document::from_html(
        "buttons.html",
        "<html><head><style>body { color: #fff } .mine { color: #f00 } .page { color: inherit }</style></head><body>
         <button id=\"plain\">A</button><button id=\"mine\" class=\"mine\">B</button>
         <button id=\"page\" class=\"page\">C</button></body></html>",
    );
    doc.update(viewport());
    for (id, want) in [("plain", 0x000000), ("mine", 0xff0000), ("page", 0xffffff)] {
        let node = doc.element_by_id(id).unwrap();
        let color = doc.current().unwrap().styles.get(node).unwrap().color;
        assert_eq!(color, Color::from_hex(want), "{id}");
    }
}
