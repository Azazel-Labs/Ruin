use super::*;
use crate::document::Viewport;
const U: User = User::FIRST;
fn page() -> Document {
    let mut doc = Document::from_html(
        "menu.html",
        r#"<div class=ru-popup navkeys=app>
<button id=z class=ru-mitem><span class=ru-mark>A</span><span class=ru-label>Zero</span><span class=ru-keys>Apple</span></button>
<button id=a class=ru-mitem><span class=ru-label>Apple</span></button>
<button id=ap class=ru-mitem><span class=ru-label>Apricot</span></button>
<button id=b class=ru-mitem><span class=ru-label>Banana</span></button>
<button id=bl class=ru-mitem><span class=ru-label>Blueberry</span></button>
<button id=ba class=ru-mitem><span class=ru-label>Blackberry</span></button>
<button class=ru-mitem disabled><span class=ru-label>Cherry</span></button>
<button class=ru-mitem style="display:none"><span class=ru-label>Chocolate</span></button>
<div class=ru-separator>Cheese</div>
<button id=e class=ru-mitem><span class=ru-label> É<b>clair</b></span></button>
<button id=t class=ru-mitem><span class=ru-label>東京</span></button>
<div class=ru-menu><button id=r class=ru-menu-head><span class=ru-label>Recent</span></button><div class=ru-popup><button class=ru-mitem><span class=ru-label>Child</span></button></div></div>
</div>"#,
    );
    doc.update(Viewport {
        width: 500.0,
        height: 500.0,
        auto_height: false,
    });
    doc
}
fn id(doc: &Document, name: &str) -> NodeId {
    doc.element_by_id(name).unwrap()
}
fn search(nav: &mut Navigation, doc: &Document, user: User, from: NodeId, text: &str, time: f64) -> Option<NodeId> {
    nav.text(doc, user, from, text, time).map(|c| match c.focus {
        Focus::Node(n) => n,
        _ => panic!("direct focus"),
    })
}
#[test]
fn prefixes_cycle_timeout_users_and_live_labels() {
    let mut doc = page();
    let mut nav = Navigation::default();
    let z = id(&doc, "z");
    let b = id(&doc, "b");
    let bl = id(&doc, "bl");
    let ba = id(&doc, "ba");
    assert_eq!(search(&mut nav, &doc, U, z, "b", 0.0), Some(b));
    assert_eq!(search(&mut nav, &doc, U, b, "l", 0.1), Some(bl));
    assert_eq!(search(&mut nav, &doc, U, bl, "a", 0.2), Some(ba));
    assert_eq!(search(&mut nav, &doc, U, ba, "B", 1.2), Some(b));
    assert_eq!(search(&mut nav, &doc, U, b, "b", 1.3), Some(bl));
    let two = User::new(2).unwrap();
    assert_eq!(search(&mut nav, &doc, two, z, "a", 1.3), Some(id(&doc, "a")));
    assert_eq!(search(&mut nav, &doc, U, bl, "b", 1.4), Some(ba));
    nav.cancel(U);
    assert_eq!(search(&mut nav, &doc, U, ba, "ÉC", 1.4), Some(id(&doc, "e")));
    nav.reset_search(U);
    assert_eq!(search(&mut nav, &doc, U, z, "東京", 1.4), Some(id(&doc, "t")));
    nav.reset_search(U);
    assert_eq!(search(&mut nav, &doc, U, z, "c", 1.4), None);
    nav.reset_search(U);
    assert_eq!(search(&mut nav, &doc, U, z, "recent", 1.4), Some(id(&doc, "r")));
    let label = doc
        .tree()
        .descendants(id(&doc, "a"))
        .find(|&n| doc.tree().get(n).and_then(|n| n.text()).is_some())
        .unwrap();
    doc.set_text(label, "Citrus");
    nav.reset_search(U);
    assert_eq!(search(&mut nav, &doc, U, z, "c", 1.4), Some(id(&doc, "a")));
    nav.reset_search(U);
    assert_eq!(search(&mut nav, &doc, U, z, &"x".repeat(100_000), 1.4), None);
    assert_eq!(search(&mut nav, &doc, U, z, "a", 1.4), None);
    assert_eq!(search(&mut nav, &doc, U, z, "a", 2.5), Some(id(&doc, "ap")));
}

#[test]
fn search_resets_after_external_focus_and_rechecks_disabled_labels() {
    let mut doc = page();
    let mut nav = Navigation::default();
    let z = id(&doc, "z");
    let a = id(&doc, "a");
    let ap = id(&doc, "ap");
    assert_eq!(search(&mut nav, &doc, U, z, "a", 0.0), Some(a));
    // Another focus in the same popup starts a fresh prefix.
    assert_eq!(search(&mut nav, &doc, U, z, "b", 0.1), Some(id(&doc, "b")));
    nav.reset_search(U);
    doc.set_attr(a, "disabled", Some(""));
    assert_eq!(search(&mut nav, &doc, U, z, "a", 0.2), Some(ap));
    // The "Apple" shortcut on Zero must not be a match.
    assert_eq!(search(&mut nav, &doc, U, ap, "a", 0.3), Some(ap));
}
