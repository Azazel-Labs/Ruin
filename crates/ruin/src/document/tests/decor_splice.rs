//! A box whose decor takes more commands or fewer after a change (a background that shows on hover, a border
//! that goes) has them spliced into the list rather than the list built again, and the paint index's places
//! move as a build would have them.

use super::*;

/// [`step`], and the places the live paint index has for every drawn box and text are a fresh build's. Returns
/// what kind of damage it was.
fn spliced<T>(doc: &mut Document, change: impl FnOnce(&mut Document) -> T) -> &'static str {
    let damage = step(doc, change);
    let kind = match &damage {
        Damage::None => "none",
        Damage::Paint(_) => "paint",
        Damage::Splice(_) => "splice",
        Damage::Full => "full",
    };
    let vp = viewport();
    let (frame, live) = doc.current.as_ref().unwrap();
    let mut list = DisplayList::default();
    let mut fresh = PaintIndex::default();
    crate::paint::rebuild(
        &mut list,
        &mut fresh,
        &doc.tree,
        &doc.atoms,
        &frame.styles,
        &frame.layout,
        &mut doc.engine,
        (vp.width, vp.height),
        &doc.media,
    );
    let differences = live.place_differences(&fresh);
    assert!(differences.is_empty(), "after a {kind}: {differences:#?}");
    doc.give_back_damage(damage);
    kind
}

/// Hovers each of `ids` in turn and then none, checking each step: returns the kinds of damage.
fn hover_through(html: &str, ids: &[&str]) -> Vec<&'static str> {
    let mut doc = Document::from_html("splice.html", html);
    spliced(&mut doc, |_| {});
    let mut kinds = Vec::new();
    for id in ids.iter().map(Some).chain([None]) {
        let node = id.map(|id| doc.element_by_id(id).unwrap());
        kinds.push(spliced(&mut doc, |d| d.set_hovered(User::FIRST, node)));
        // And the same again: nothing changes.
        kinds.push(spliced(&mut doc, |d| d.set_hovered(User::FIRST, node)));
    }
    kinds
}

fn page(style: &str, body: &str) -> String {
    format!("<html><head><style>body {{ margin: 0; font-size: 14px }} {style}</style></head><body>{body}</body></html>")
}

#[test]
fn a_background_that_shows_on_hover_is_spliced_in() {
    let html = page(
        "li { padding: 4px } li:hover { background: #48f } a { color: #222 }",
        "<ul><li id='a'><a>One</a></li><li id='b'><a>Two</a></li><li id='c'><a>Three</a></li></ul><p>After</p>",
    );
    let kinds = hover_through(&html, &["a", "b", "c", "a"]);
    assert!(kinds.iter().step_by(2).all(|k| *k == "splice"), "{kinds:?}");
    assert!(kinds.iter().skip(1).step_by(2).all(|k| *k == "none"), "{kinds:?}");
}

#[test]
fn a_background_that_goes_on_hover_is_cut() {
    let html = page(
        ".b { width: 80px; height: 20px; background: #ccc; border: 1px solid #888 } .b:hover { background: none; border-color: transparent }",
        "<div class='b' id='a'>A</div><div class='b' id='b'>B</div><div class='b' id='c'></div>",
    );
    let kinds = hover_through(&html, &["a", "b", "c", "b"]);
    assert!(kinds.iter().step_by(2).all(|k| *k == "splice"), "{kinds:?}");
}

#[test]
fn a_box_and_what_it_holds_gain_backgrounds_together() {
    let html = page(
        ".row { padding: 2px } .row:hover, .row:hover .icon, .row:hover .label { background: #eef } .icon { width: 10px; height: 10px }",
        "<div class='row' id='a'><div class='icon'></div><span class='label'>One</span></div>\
         <div class='row' id='b'><div class='icon'></div></div>\
         <div class='row' id='c'><div><div class='icon'></div></div></div>",
    );
    hover_through(&html, &["a", "b", "c", "a"]);
}

#[test]
fn hovered_rows_in_a_scroll_container_are_spliced() {
    let mut rows = String::new();
    for i in 0..40 {
        rows.push_str(&format!(
            "<div class='row' id='r{i}'><span>row {i}</span><div class='tail'></div></div>"
        ));
    }
    let html = page(
        ".list { height: 120px; overflow: auto } .row { height: 20px } .tail { height: 2px }\
         .row:hover, .row:hover .tail { background: #def; box-shadow: 0 1px 2px #0004 }",
        &format!("<div class='list' id='list'>{rows}</div><p>Under</p>"),
    );
    let mut doc = Document::from_html("scroll.html", &html);
    spliced(&mut doc, |_| {});
    let list = doc.element_by_id("list").unwrap();
    let mut kinds = Vec::new();
    for (i, y) in [
        (0, 0.0),
        (3, 0.0),
        (5, 40.0),
        (12, 200.0),
        (13, 200.0),
        (2, 0.0),
        (30, 500.0),
        (8, 90.0),
    ] {
        doc.scroll_to(list, (0.0, y));
        spliced(&mut doc, |_| {});
        let row = doc.element_by_id(&format!("r{i}")).unwrap();
        kinds.push(spliced(&mut doc, |d| d.set_hovered(User::FIRST, Some(row))));
    }
    kinds.push(spliced(&mut doc, |d| d.set_hovered(User::FIRST, None)));
    assert!(kinds.iter().all(|k| *k == "splice"), "{kinds:?}");
}

#[test]
fn lifted_and_grouped_boxes_with_hover_backgrounds_match_a_fresh_frame() {
    let html = page(
        ".pos { position: relative } .pop { position: absolute; left: 100px; top: 0; width: 40px; height: 20px }\
         .z { position: relative; z-index: 2 } .card { padding: 4px } .empty { height: 4px }\
         .pop:hover, .z:hover, .card:hover, .after:hover { background: #fe8 } span:hover { background: #8ef }",
        "<div class='pos'><div class='pop' id='pop'></div><div class='z' id='z'>Z</div></div>\
         <div class='card' id='card'><b>Title</b><p>Body</p></div>\
         <div class='empty'></div><div class='after' id='after'></div><div class='empty'></div>\
         <p>Some <span id='span'>inline</span> text</p>",
    );
    hover_through(&html, &["pop", "z", "card", "after", "span", "pop"]);
}

#[test]
fn hover_backgrounds_with_transitions_follow_the_clock() {
    let html = page(
        "li { padding: 4px; transition: background-color 0.2s } li:hover { background-color: #48f }",
        "<ul><li id='a'>One</li><li id='b'>Two</li></ul>",
    );
    let mut doc = Document::from_html("transitions.html", &html);
    spliced(&mut doc, |_| {});
    let mut t = 0.0;
    for id in ["a", "b", "a"] {
        let node = doc.element_by_id(id).unwrap();
        spliced(&mut doc, |d| d.set_hovered(User::FIRST, Some(node)));
        for _ in 0..3 {
            t += 0.1;
            spliced(&mut doc, |d| d.set_time(t));
        }
    }
}
