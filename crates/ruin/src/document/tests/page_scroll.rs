//! A host that lays a page out taller than its window and scrolls its view of it: `position: fixed` boxes stay where
//! they are in the window, and what's placed in view goes where it's seen.

use super::*;

const PAGE: &str = r#"<html><head><style>
    body { margin: 0; font-size: 14px; height: 3000px }
    #bar { position: fixed; left: 0; right: 0; bottom: 0; height: 40px; background: #ddd }
    #tab { position: absolute; left: 20px; top: 10px; width: 50px; height: 20px; background: red; anchor-name: --tab }
    #inner { position: fixed; left: 300px; top: 0; width: 10px; height: 10px; background: lime }
    #turned { position: absolute; top: 100px; transform: translate(5px, 0); width: 100px; height: 100px }
    #held { position: fixed; left: 0; top: 0; width: 10px; height: 10px; background: green }
    #menu { position: fixed; left: 0; top: 0; width: 60px; height: 30px; background: blue }
    #para { position: absolute; top: 700px; left: 0; width: 60px; height: 20px; anchor-name: --para }
    #note { position: fixed; position-anchor: --para; top: anchor(bottom); left: 0; width: 9px; height: 9px }
    #tip { position: fixed; position-anchor: --tab; bottom: anchor(top); left: anchor(left); width: 9px; height: 9px }
    #select { position: absolute; top: 1000px; left: 0 }
</style></head><body>
    <div id="bar"><div id="tab"></div><div id="inner"></div></div>
    <div id="turned"><div id="held"></div></div><div id="menu"></div><div id="para"></div><div id="note"></div>
    <div id="tip"></div><select id="select"><option>One</option><option>Two</option></select>
</body></html>"#;

#[test]
fn fixed_boxes_stay_in_the_window_as_the_host_scrolls_the_page() {
    let mut doc = Document::from_html("scrolled.html", PAGE);
    step(&mut doc, |_| {});
    let names = ["bar", "tab", "inner", "tip", "held", "menu", "note"];
    let ids = names.map(|n| doc.element_by_id(n).unwrap());
    let tops = |doc: &Document| ids.map(|n| doc.drawn_rect(n).unwrap().y);
    let [_, tab, .., menu, _] = ids;
    let start = tops(&doc);
    let h = doc.current().unwrap().viewport.height;
    assert_eq!(start, [h - 40.0, h - 30.0, 0.0, h - 39.0, 100.0, 0.0, 720.0]);
    // What the host places itself is on the page.
    step(&mut doc, |d| {
        assert!(d.set_translate(menu, Some((0.0, 50.0))).changed())
    });

    // The bar, what's in it and what's anchored to that move with the view; a box held by a transform, one the host
    // places and one anchored to the page don't.
    let moved = |by: f32| {
        let mut to = start;
        to[..4].iter_mut().for_each(|y| *y += by);
        to[5] = 50.0;
        to
    };
    for y in [300.0, 1200.0, 0.0, 250.0] {
        step(&mut doc, |d| d.set_page_scroll(0.0, y));
        assert_eq!(tops(&doc), moved(y), "scrolled by {y}");
        assert_eq!(doc.element_rect(tab).unwrap().y, start[1] + y);
        assert_eq!(doc.hit_test(25.0, start[1] + y + 5.0), Some(tab));
        assert_eq!(doc.point_in(tab, 25.0, start[1] + y + 5.0), Some((5.0, 5.0)));
    }
    // Laid out again while scrolled.
    step(&mut doc, |d| {
        assert!(d.set_attr(ids[0], "style", Some("height: 60px")).changed())
    });
    assert_eq!(doc.drawn_rect(ids[0]).unwrap().y, h - 60.0 + 250.0);
    step(&mut doc, |d| {
        assert!(
            d.set_attr(ids[0], "style", Some("position: absolute; bottom: auto; top: 0"))
                .changed()
        )
    });
    assert_eq!(doc.drawn_rect(ids[0]).unwrap().y, 0.0, "not fixed any more");
    step(&mut doc, |d| assert!(d.set_attr(ids[0], "style", None).changed()));
    assert_eq!(tops(&doc), moved(250.0));
    // The host lets go of the menu.
    step(&mut doc, |d| assert!(d.set_translate(menu, None).changed()));
    assert_eq!(doc.drawn_rect(menu).unwrap().y, 250.0);
    step(&mut doc, |d| _ = d.remove(ids[0]));
    step(&mut doc, |d| d.set_page_scroll(0.0, 10.0));
}

#[test]
fn a_selects_list_opens_where_its_seen() {
    let mut doc = Document::from_html("scrolled.html", PAGE);
    let select = doc.element_by_id("select").unwrap();
    step(&mut doc, |d| d.set_page_scroll(0.0, 900.0));
    let at = doc.drawn_rect(select).unwrap();
    doc.focus(User::FIRST, Some(select), FocusFrom::Keyboard);
    step(&mut doc, |d| {
        _ = d.input(User::FIRST, Input::Key(KeyEvent::down(" ", "Space")));
    });
    assert_eq!(doc.is_open(select), Some(true));
    let mut kids = doc.tree().children(select);
    let picker = kids.find(|&n| doc.tag_name(n) == Some("ruin-picker")).unwrap();
    assert!((doc.drawn_rect(picker).unwrap().y - at.bottom()).abs() < 1.0);
}

#[cfg(feature = "components")]
#[test]
fn a_popup_opens_where_its_seen() {
    use crate::components::{PopupSide, place_popup};
    let mut doc = Document::from_html("scrolled.html", PAGE);
    let [select, menu] = ["select", "menu"].map(|n| doc.element_by_id(n).unwrap());
    step(&mut doc, |d| d.set_page_scroll(0.0, 900.0));
    let at = doc.drawn_rect(select).unwrap();
    for _ in 0..2 {
        place_popup(&mut doc, menu, at, PopupSide::Below, 2.0, &[]);
        step(&mut doc, |_| {});
        assert!((doc.drawn_rect(menu).unwrap().y - at.bottom() - 2.0).abs() < 1.0);
    }
    // No room under it: over it.
    let end = Rect::new(0.0, 900.0 + doc.current().unwrap().viewport.height - 20.0, 50.0, 20.0);
    place_popup(&mut doc, menu, end, PopupSide::Below, 2.0, &[]);
    assert_eq!(doc.drawn_rect(menu).unwrap().bottom(), end.y - 2.0);
}
