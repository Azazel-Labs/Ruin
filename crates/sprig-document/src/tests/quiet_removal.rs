//! Taking an element out of the page that moves nothing else (positioned out of flow, or with no size) still takes
//! its drawing out of the live list.

use super::*;

fn removing(html: &str, id: &str) -> Damage {
    let mut doc = Document::from_html("removal", html);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    step(&mut doc, |_| {});
    let n = doc.element_by_id(id).unwrap();
    step(&mut doc, |d| d.remove(n).unwrap())
}

#[test]
fn removing_a_box_that_moves_nothing_takes_its_drawing_away() {
    for (what, html) in [
        (
            "absolute",
            "<style>body{margin:0}#a{position:absolute;left:10px;top:10px;width:20px;height:20px;background:red}</style>\
             <div id='a'></div><p>text</p>",
        ),
        (
            "fixed",
            "<style>body{margin:0}#a{position:fixed;right:0;bottom:0;width:20px;height:20px;background:red}</style>\
             <p>text</p><div id='a'></div>",
        ),
        (
            "in flow",
            "<style>body{margin:0}#a{height:10px;background:red}</style><div id='a'></div><p>text</p>",
        ),
        (
            "outline only",
            "<style>body{margin:0}#a{width:0;height:0;outline:4px solid red}</style><div id='a'></div><p>text</p>",
        ),
        (
            "overflowing child",
            "<style>body{margin:0}#p{height:20px}#a{height:0;box-shadow:0 0 0 6px red}</style>\
             <div id='p'><div id='a'></div></div>",
        ),
    ] {
        // In the document itself, and in a body.
        for html in [html.to_string(), format!("<html><body>{html}</body></html>")] {
            let damage = removing(&html, "a");
            assert!(!matches!(damage, Damage::None), "{what}: {damage:?}");
        }
    }
}

#[test]
fn adding_a_box_that_moves_nothing_draws_it() {
    let css =
        "<style>body{margin:0}.abs{position:absolute;left:10px;top:10px;width:20px;height:20px;background:red}</style>";
    for html in [
        format!("{css}<p id='p'>text</p>"),
        format!("<html><body>{css}<p id='p'>text</p></body></html>"),
    ] {
        let mut doc = Document::from_html("adding", &html);
        step(&mut doc, |_| {});
        let p = doc.element_by_id("p").unwrap();
        let parent = doc.tree().node(p).parent().unwrap();
        let damage = step(&mut doc, |d| {
            d.create_element(parent, None, "div", &[("class", "abs")]).unwrap();
        });
        assert!(!matches!(damage, Damage::None), "{damage:?}");
    }
}
