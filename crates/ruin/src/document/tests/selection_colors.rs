//! `::selection` and `::placeholder`: selected text and a field's placeholder in the page's colors, the live frame
//! as one from scratch after each change.

use super::*;
use crate::document::{FocusFrom, User};
use crate::paint::Paint;
use crate::style::values::Color;

const P1: User = User::FIRST;

fn page(css: &str, body: &str) -> Document {
    let html = format!(
        "<html><head><style>body {{ margin: 0; font: 20px sans-serif; color: #000000 }} {css}</style></head>\
         <body>{body}</body></html>"
    );
    let mut doc = Document::from_html("selection.html", &html);
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc
}

/// How many glyphs are drawn in `color`.
fn glyphs(doc: &Document, color: u32) -> usize {
    let list = doc.current().unwrap().display_list.flattened();
    list.cmds
        .iter()
        .map(|cmd| match cmd {
            Cmd::Glyphs { color: c, glyphs, .. } if *c == Color::from_hex(color) => list.run(*glyphs).len(),
            _ => 0,
        })
        .sum()
}

/// The rects filled in `color`.
fn fills(doc: &Document, color: u32) -> Vec<Rect> {
    let list = doc.current().unwrap().display_list.flattened();
    list.cmds
        .iter()
        .filter_map(|cmd| match cmd {
            Cmd::Fill {
                shape,
                paint: Paint::Solid(c),
                ..
            } if *c == Color::from_hex(color) => Some(shape.rect),
            _ => None,
        })
        .collect()
}

fn id(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).unwrap()
}

const BLUE: u32 = 0x0000ff;

#[test]
fn selected_text_has_the_pages_colors() {
    let mut doc = page(
        "p::selection { color: #ff0000; background: #0000ff } b::selection { color: #00ff00 }",
        "<p id='p'>one <b>two</b></p><p id='q'>six</p>",
    );
    step(&mut doc, |d| _ = d.select_page(P1));
    assert_eq!((glyphs(&doc, 0xff0000), glyphs(&doc, 0x00ff00)), (4 + 3, 3));
    assert_eq!(glyphs(&doc, 0), 0);
    // `one ` and `two` differ in ink, so they're two boxes, side by side.
    let boxes = fills(&doc, BLUE);
    assert_eq!(boxes.len(), 3, "{boxes:?}");
    assert!((boxes[0].x + boxes[0].w - boxes[1].x).abs() < 0.01, "{boxes:?}");
    step(&mut doc, |d| _ = d.clear_page_selection(P1));
    assert_eq!(glyphs(&doc, 0), 10);
    assert!(fills(&doc, BLUE).is_empty());
}

/// Text in a `::first-line` is selected in the colors of the element it's in.
#[test]
fn selected_text_in_a_first_line_has_its_elements_colors() {
    let mut doc = page(
        "p::first-line { color: #00ff00 } p::selection { color: #ff0000 } b::selection { color: #0000ff }",
        "<p>one<b>two</b><br>three</p>",
    );
    assert_eq!((glyphs(&doc, 0x00ff00), glyphs(&doc, 0)), (6, 5));
    step(&mut doc, |d| _ = d.select_page(P1));
    assert_eq!((glyphs(&doc, 0xff0000), glyphs(&doc, 0x0000ff)), (3 + 5, 3));
}

/// Setting one color leaves the other as if nothing were selected, not as Ruin's own highlight has it.
#[test]
fn a_selection_color_alone_is_all_that_shows() {
    let mut doc = page("::selection { color: #ff0000 }", "<p>one</p>");
    let before = doc.current().unwrap().display_list.flattened().cmds.len();
    step(&mut doc, |d| _ = d.select_page(P1));
    assert_eq!(glyphs(&doc, 0xff0000), 3);
    assert_eq!(doc.current().unwrap().display_list.flattened().cmds.len(), before);
    let mut doc = page("::selection { background: #0000ff }", "<p>one</p>");
    step(&mut doc, |d| _ = d.select_page(P1));
    assert_eq!((glyphs(&doc, 0), fills(&doc, BLUE).len()), (3, 1));
}

/// The rules are matched again when what they test changes, though no element's own style does.
#[test]
fn selection_rules_follow_changes() {
    let mut doc = page(
        "::selection { color: #ff0000 } .on ::selection { color: #00ff00 } p { --c: #0000ff }
         p.own::selection { color: var(--c) }",
        "<div id='d'><p id='p'>one</p></div>",
    );
    step(&mut doc, |d| _ = d.select_page(P1));
    assert_eq!(glyphs(&doc, 0xff0000), 3);
    let (d1, p) = (id(&doc, "d"), id(&doc, "p"));
    step(&mut doc, |d| _ = d.set_class(d1, "on", true));
    assert_eq!(glyphs(&doc, 0x00ff00), 3);
    step(&mut doc, |d| _ = d.set_class(d1, "on", false));
    assert_eq!(glyphs(&doc, 0xff0000), 3);
    step(&mut doc, |d| _ = d.set_class(p, "own", true));
    assert_eq!(glyphs(&doc, 0x0000ff), 3);
}

#[test]
fn selected_text_in_fields_has_the_pages_colors() {
    for (field, chosen) in [
        ("<input id='f' value='hello'>", 3),
        ("<textarea id='f'>hello</textarea>", 3),
        ("<input id='f' type='password' value='hello'>", 3),
    ] {
        let mut doc = page(
            "input::selection, textarea::selection { color: #ff0000; background: #0000ff }
             #f.off::selection { color: unset; background: unset }",
            &format!("{field}<input id='g' value='x'>"),
        );
        let f = id(&doc, "f");
        step(&mut doc, |d| _ = d.focus(P1, Some(f), FocusFrom::Keyboard));
        step(&mut doc, |d| _ = d.select(P1, 1, 1 + chosen));
        assert_eq!(glyphs(&doc, 0xff0000), chosen, "{field}");
        assert_eq!(fills(&doc, BLUE).len(), 1, "{field}");
        step(&mut doc, |d| _ = d.select(P1, 2, 2 + chosen - 1));
        assert_eq!(glyphs(&doc, 0xff0000), chosen - 1, "{field}");
        step(&mut doc, |d| _ = d.insert_text(P1, "y"));
        assert_eq!((glyphs(&doc, 0xff0000), fills(&doc, BLUE).len()), (0, 0), "{field}");
        // Leaving the field takes the highlight along.
        step(&mut doc, |d| _ = d.select(P1, 0, 2));
        assert_eq!(glyphs(&doc, 0xff0000), 2, "{field}");
        let g = id(&doc, "g");
        step(&mut doc, |d| _ = d.focus(P1, Some(g), FocusFrom::Keyboard));
        assert_eq!((glyphs(&doc, 0xff0000), fills(&doc, BLUE).len()), (0, 0), "{field}");
    }
}

/// A field none of the rules reach keeps Ruin's own selection, a box behind its text.
#[test]
fn a_field_without_selection_rules_keeps_its_box() {
    let mut doc = page(
        "p::selection { color: #ff0000 } #f.on::selection { color: #ff0000 }",
        "<input id='f' value='hello'>",
    );
    let f = id(&doc, "f");
    step(&mut doc, |d| _ = d.focus(P1, Some(f), FocusFrom::Keyboard));
    let plain = doc.current().unwrap().display_list.flattened().cmds.len();
    step(&mut doc, |d| _ = d.select(P1, 0, 5));
    assert!(doc.current().unwrap().display_list.flattened().cmds.len() > plain);
    assert_eq!(glyphs(&doc, 0xff0000), 0);
    step(&mut doc, |d| _ = d.set_class(f, "on", true));
    assert_eq!(glyphs(&doc, 0xff0000), 5);
    step(&mut doc, |d| _ = d.set_class(f, "on", false));
    assert_eq!(glyphs(&doc, 0xff0000), 0);
}

#[test]
fn placeholders_have_a_style_of_their_own() {
    let mut doc = page(
        "input { color: #ff0000 } input::placeholder { color: #0000ff; font-style: italic }
         input:focus::placeholder { color: #00ff00 } textarea::placeholder { color: #0000ff }",
        "<input id='f' placeholder='name'><textarea placeholder='more'></textarea>",
    );
    assert_eq!(glyphs(&doc, 0x0000ff), 8);
    let f = id(&doc, "f");
    step(&mut doc, |d| _ = d.focus(P1, Some(f), FocusFrom::Keyboard));
    assert_eq!((glyphs(&doc, 0x0000ff), glyphs(&doc, 0x00ff00)), (4, 4));
    step(&mut doc, |d| _ = d.insert_text(P1, "abc"));
    assert_eq!((glyphs(&doc, 0xff0000), glyphs(&doc, 0x00ff00)), (3, 0));
    step(&mut doc, |d| _ = d.set_value(f, ""));
    assert_eq!(glyphs(&doc, 0x00ff00), 4);
}
