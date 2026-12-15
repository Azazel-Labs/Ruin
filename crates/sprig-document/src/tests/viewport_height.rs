//! A page that grows to fit still has the viewport's height for its root's percentages and its positioned boxes,
//! as a browser's window does: a full-screen game UI fills the pane, and a page taller than it grows past.

use super::*;

fn page_size(doc: &Document) -> (f32, f32) {
    doc.current().unwrap().layout.size
}

fn rect(doc: &Document, id: &str) -> Rect {
    let n = doc.element_by_id(id).unwrap();
    doc.current().unwrap().layout.box_of(n).unwrap().padding_box()
}

#[test]
fn root_percentages_and_positioned_boxes_fill_the_viewport() {
    let mut doc = Document::from_html(
        "viewport",
        "<style>html,body{margin:0;height:100%}#app{position:absolute;inset:0;background:navy}\
         #corner{position:absolute;right:0;bottom:0;width:10px;height:10px;background:red}\
         #half{height:50%;background:teal}</style><div id='app'><div id='corner'></div></div><div id='half'></div>",
    );
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    step(&mut doc, |_| {});
    assert_eq!(page_size(&doc), (800.0, 600.0));
    assert_eq!(rect(&doc, "app"), Rect::new(0.0, 0.0, 800.0, 600.0));
    assert_eq!(rect(&doc, "corner"), Rect::new(790.0, 590.0, 10.0, 10.0));
    assert_eq!(rect(&doc, "half").h, 300.0);
}

#[test]
fn a_page_taller_than_the_viewport_grows_and_shrinks_back() {
    let mut doc = Document::from_html(
        "viewport",
        "<style>body{margin:0}#app{position:absolute;inset:0;background:navy}#tall{height:100px}</style>\
         <div id='app'></div><div id='tall'></div>",
    );
    step(&mut doc, |_| {});
    // The positioned box fills the viewport, and the page is as tall as that.
    assert_eq!(page_size(&doc), (800.0, 600.0));
    let tall = doc.element_by_id("tall").unwrap();
    step(&mut doc, |d| _ = d.set_attr(tall, "style", Some("height:900px")));
    assert_eq!(page_size(&doc), (800.0, 900.0));
    assert_eq!(rect(&doc, "app").h, 600.0);
    step(&mut doc, |d| _ = d.set_attr(tall, "style", Some("height:20px")));
    assert_eq!(page_size(&doc), (800.0, 600.0));
}

#[test]
fn a_short_page_is_still_as_tall_as_its_content() {
    for (html, height) in [
        ("<p style='margin:0;height:52px'>text</p>", 52.0),
        (
            "<style>body{margin:8px} p{margin:30px 0;height:20px}</style><p>hi</p>",
            80.0,
        ),
    ] {
        let mut doc = Document::from_html("viewport", html);
        step(&mut doc, |_| {});
        assert_eq!(page_size(&doc), (800.0, height), "{html}");
    }
}

#[test]
fn a_shorter_or_taller_pane_resizes_what_fills_it() {
    let mut doc = Document::from_html(
        "viewport",
        "<style>body{margin:0}#app{position:absolute;inset:0;background:navy}</style><div id='app'></div><p>text</p>",
    );
    for height in [600.0, 400.0, 900.0] {
        let viewport = Viewport {
            width: 800.0,
            height,
            auto_height: true,
        };
        doc.update(viewport);
        let fresh = doc.frame(viewport);
        let live = doc.current().unwrap();
        assert_eq!(live.layout.size, (800.0, height));
        assert_eq!(live.layout.size, fresh.layout.size);
        assert_eq!(live.display_list, fresh.display_list, "at {height}");
        assert_eq!(rect(&doc, "app").h, height);
    }
}
