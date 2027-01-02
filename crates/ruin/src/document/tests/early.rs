//! Layouts between updates, which the next update's damage tells of.

use super::*;
use crate::Change;

/// A page whose display list is taken before changes that are laid out early, one by one, with the next update's
/// damage checked against it.
#[test]
fn the_next_update_tells_what_early_layouts_changed() {
    let mut doc = Document::from_html(
        "early.html",
        "<body><style>.on { background: #c00 } .tall { height: 50px } .off { display: none }</style>
         <ul id=list><li id=a>One</li><li id=b>Two</li></ul><p id=p>After</p></body>",
    );
    assert!(!doc.lay_out_now(), "nothing has said how big the page is");
    step(&mut doc, |_| {});
    let [list, a, b, p] = ["list", "a", "b", "p"].map(|id| doc.element_by_id(id).unwrap());
    let top = |doc: &Document, n| doc.drawn_rect(n).unwrap().y;

    let was = top(&doc, p);
    let damage = step(&mut doc, |d| {
        d.set_class(a, "on", true);
        assert!(d.lay_out_now());
    });
    assert!(!matches!(damage, Damage::None), "a color only an early layout took in");
    step(&mut doc, |d| {
        d.set_class(b, "tall", true);
        d.lay_out_now();
        assert!(top(d, p) > was + 20.0);
        d.set_class(b, "tall", false);
        d.lay_out_now();
        assert_eq!(top(d, p), was);
        d.create_element(list, None, "li", &[]).unwrap();
        d.lay_out_now();
        d.set_class(a, "off", true);
    });
    let damage = step(&mut doc, |d| {
        d.lay_out_now();
        d.lay_out_now();
    });
    assert_eq!(damage, Damage::None);
    // A new style sheet has it start over.
    step(&mut doc, |d| {
        d.set_stylesheet("more.css", "li { height: 90px }");
        assert!(d.lay_out_now());
        assert!(top(d, p) > 90.0);
    });
}

/// What was scrolled to is where the change before it put the end.
#[test]
fn a_list_scrolls_to_what_was_just_added() {
    let mut doc = Document::from_html(
        "early.html",
        "<body><div id=log style='height: 40px; overflow-y: auto'><p style='height: 40px; margin: 0'></p></div></body>",
    );
    step(&mut doc, |_| {});
    let log = doc.element_by_id("log").unwrap();
    step(&mut doc, |d| {
        d.create_element(log, None, "p", &[("style", "height: 30px; margin: 0")])
            .unwrap();
        d.lay_out_now();
        assert_eq!(d.scroll_range(log).unwrap().1, 30.0);
        d.scroll_to(log, (0.0, 1000.0)).result().unwrap();
    });
    assert_eq!(doc.scroll_offset(log).1, 30.0);
}

/// An animation an early layout started is told of once, by the update after.
#[test]
fn events_stay_and_animations_are_told_once() {
    let mut doc = Document::from_html(
        "early.html",
        "<body><style>@keyframes in { from { opacity: 0 } } .in { animation: in 1s }</style>
         <button id=a class=in>A</button><p id=b>B</p></body>",
    );
    doc.update(viewport());
    let [a, b] = ["a", "b"].map(|id| doc.element_by_id(id).unwrap());
    let told = |doc: &Document| doc.animation_events().iter().map(|e| e.node).collect::<Vec<_>>();
    assert_eq!(told(&doc), [a]);
    doc.emit(User::FIRST, a, "a-thing", "");
    doc.set_class(b, "in", true);
    doc.lay_out_now();
    doc.lay_out_now();
    assert_eq!(doc.events().len(), 1);
    doc.remove(a).unwrap();
    doc.update(viewport());
    assert_eq!(told(&doc), [b]);
    doc.update(viewport());
    assert_eq!(told(&doc), []);
}

/// A page that's told its size can be measured before its first update, which then is as any first one.
#[test]
fn a_page_that_knows_its_size_is_laid_out_before_its_first_update() {
    let html = "<body style='margin: 0'><p id=p style='margin: 0; height: 50vh'>One</p></body>";
    let mut doc = Document::from_html("early.html", html);
    let viewport = |height| Viewport {
        width: 300.0,
        height,
        auto_height: false,
    };
    assert_eq!(doc.set_viewport(viewport(200.0)), Change::Changed);
    assert_eq!(doc.set_viewport(viewport(200.0)), Change::Unchanged);
    assert!(doc.lay_out_now());
    let p = doc.element_by_id("p").unwrap();
    assert_eq!(doc.drawn_rect(p).unwrap().h, 100.0);
    // The window is another size by then.
    assert_eq!(doc.update(viewport(300.0)), Damage::Full);
    assert_eq!(doc.drawn_rect(p).unwrap().h, 150.0);
    assert_eq!(doc.update(viewport(300.0)), Damage::None);
    // A page that takes its place has the same size.
    doc.replace_page(Document::from_html("early.html", html));
    assert!(doc.lay_out_now());
}
