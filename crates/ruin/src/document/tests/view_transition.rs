//! View transitions: what was drawn, on its way to what is.

use super::*;
use crate::paint::cpu;

const BASE: &str = "body{margin:0;background:#fff}.t{width:100px;height:40px;background:#28c}\
    ::view-transition-group(*){animation-timing-function:linear;animation-duration:1s}";

fn page(rules: &str, body: &str) -> Document {
    let mut doc = Document::from_html(
        "view-transition",
        &format!("<html><head><style>{BASE}{rules}</style></head><body>{body}</body></html>"),
    );
    step(&mut doc, |_| {});
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc
}

fn id(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).unwrap()
}

/// The live frame's pixels.
fn pixels(doc: &mut Document) -> Image {
    let list = doc.current().unwrap().display_list.clone();
    cpu::render(&list, doc.engine_mut())
}

fn at(image: &Image, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * image.width + x) * 4) as usize;
    image.pixels[i..i + 4].try_into().unwrap()
}

fn dump(i: &Image, n: &str) {
    if std::env::var_os("DUMP").is_some() {
        std::fs::write(
            format!("/tmp/{n}.raw"),
            [&i.width.to_le_bytes()[..], &i.height.to_le_bytes()[..], &i.pixels].concat(),
        )
        .unwrap();
    }
}

/// How far apart two pictures are at most, in 255ths.
fn apart(a: &Image, b: &Image) -> u8 {
    // As much of them as both have: a page may be longer than it was.
    assert_eq!(a.width, b.width);
    let each = a.pixels.iter().zip(&b.pixels);
    each.map(|(a, b)| a.abs_diff(*b)).max().unwrap()
}

/// Where the group for `name` is drawn.
fn group(doc: &Document, name: &str) -> Option<[f32; 4]> {
    let tag = |n: &NodeId| doc.tag_name(*n) == Some("ruin-view-group") && doc.attr(*n, "data-name") == Some(name);
    let node = doc.tree.descendants(doc.tree.root()).find(tag)?;
    let r = doc.drawn_rect(node)?;
    Some([r.x, r.y, r.w, r.h].map(|v| (v * 100.0).round() / 100.0))
}

#[test]
fn a_page_fades_into_what_it_becomes() {
    let mut doc = page("", "<div class='t' id='a'></div><p id='p'>Before</p>");
    let before = pixels(&mut doc);
    assert!(!doc.in_view_transition());
    step(&mut doc, |d| {
        assert!(d.start_view_transition(&[]));
        let (a, p) = (id(d, "a"), id(d, "p"));
        d.set_attr(a, "style", Some("background: #c22; margin-left: 300px"));
        d.set_text(p, "After");
    });
    assert!(
        doc.is_animating() && doc.diagnostics().is_empty(),
        "{:?}",
        doc.diagnostics()
    );
    dump(&before, "before");
    dump(&pixels(&mut doc), "start");
    // It starts as the page was, and the page is what it is already.
    assert!(apart(&pixels(&mut doc), &before) <= 1);
    assert_eq!(doc.hit_test(350.0, 20.0), Some(id(&doc, "a")));
    step(&mut doc, |d| d.set_time(0.5));
    let half = pixels(&mut doc);
    dump(&half, "half");
    // Half the blue there was over half the white there is, with no dip between them.
    assert_eq!(
        at(&half, 50, 20),
        [0x91, 0xc4, 0xe6, 255].map(|v: u8| v),
        "{:?}",
        at(&half, 50, 20)
    );
    step(&mut doc, |d| d.set_time(1.0));
    assert!(!doc.in_view_transition() && !doc.is_animating());
    assert_eq!(
        doc.tree
            .descendants(doc.tree.root())
            .filter(|&n| doc.tag_name(n) == Some("ruin-view"))
            .count(),
        0
    );
    dump(&pixels(&mut doc), "live");
    let mut fresh = page(
        "",
        "<div class='t' style='background: #c22; margin-left: 300px'></div><p>After</p>",
    );
    assert_eq!(apart(&pixels(&mut doc), &pixels(&mut fresh)), 0);
}

#[test]
fn a_named_element_goes_from_where_it_was_to_the_one_with_its_name() {
    let mut doc = page(
        ".hero{view-transition-name:hero}.big{width:300px;height:120px;margin:100px 0 0 200px}",
        "<div id='list'><div class='t hero' id='a'></div></div>",
    );
    let before = pixels(&mut doc);
    step(&mut doc, |d| {
        assert!(d.start_view_transition(&[]));
        let (a, list) = (id(d, "a"), id(d, "list"));
        d.remove(a).unwrap();
        d.insert_html(list, None, "<div class='t hero big' id='b'></div>")
            .unwrap();
    });
    assert_eq!(group(&doc, "hero"), Some([0.0, 0.0, 100.0, 40.0]));
    assert!(apart(&pixels(&mut doc), &before) <= 1);
    step(&mut doc, |d| d.set_time(0.5));
    assert_eq!(group(&doc, "hero"), Some([100.0, 50.0, 200.0, 80.0]));
    // Both pictures fill it, blue on blue.
    let half = pixels(&mut doc);
    for (x, y) in [(105, 55), (295, 125), (200, 90)] {
        assert!(at(&half, x, y)[0].abs_diff(0x22) <= 2, "{:?}", at(&half, x, y));
    }
    assert_eq!(at(&half, 95, 45), [255; 4]);
    assert_eq!(at(&half, 310, 135), [255; 4]);
    step(&mut doc, |d| d.set_time(1.0));
    assert!(!doc.in_view_transition());
}

#[test]
fn the_clock_alone_moves_it() {
    let mut doc = page(
        ".hero{view-transition-name:hero}",
        "<div class='t hero' id='a'></div><p>Text</p>",
    );
    step(&mut doc, |d| {
        d.start_view_transition(&[]);
        let a = id(d, "a");
        d.set_attr(a, "style", Some("margin-left: 100px"));
    });
    let builds = doc.current.as_ref().unwrap().1.builds();
    for k in 1..8 {
        let damage = step(&mut doc, |d| d.set_time(f64::from(k) / 10.0));
        assert!(matches!(damage, Damage::None | Damage::Paint(_)), "{damage:?}");
    }
    assert_eq!(
        doc.current.as_ref().unwrap().1.builds(),
        builds,
        "nothing is built again"
    );
    assert_eq!(group(&doc, "hero").unwrap()[0], 70.0);
}

#[test]
fn rules_style_its_parts() {
    let mut doc = page(
        "::view-transition-old(root),::view-transition-new(root){animation:none;mix-blend-mode:normal}\
         ::view-transition-old(root){display:none}\
         ::view-transition-group(*.card){animation-duration:2s}\
         html:active-view-transition-type(back) #a{color:red}\
         :root:active-view-transition{--on:1}\
         @keyframes in{from{transform:translateX(50px)}}\
         html:active-view-transition-type(back)::view-transition-new(card){animation-name:in}\
         .card{view-transition-name:card;view-transition-class:card}*{letter-spacing:1px}",
        "<div class='t' id='a'>x</div>",
    );
    step(&mut doc, |d| {
        d.start_view_transition(&["back", "other"]);
        let body = d.tree.node(id(d, "a")).parent().unwrap();
        d.insert_html(body, None, "<div class='t card' id='c'></div>").unwrap();
    });
    let doc_ = &doc;
    let part = |tag: &str, name: &str| {
        let mut all = doc_.tree.descendants(doc_.tree.root());
        all.find(|&n| doc_.tag_name(n) == Some(tag) && doc_.attr(n, "data-name") == Some(name))
    };
    let style = |n: NodeId| doc_.current().unwrap().styles.get(n).unwrap();
    assert_eq!(
        style(id(&doc, "a")).color,
        crate::style::values::Color::rgba(1.0, 0.0, 0.0, 1.0)
    );
    assert!(part("ruin-view-old", "card").is_none());
    let new = style(part("ruin-view-new", "card").unwrap());
    let a = new.animations.as_ref().unwrap();
    assert_eq!((a.name[0].as_deref(), a.duration[0]), (Some("in"), 2.0));
    // `*` is no pseudo-element, and one with no other is no sum.
    // `*` is no pseudo-element.
    assert_eq!(new.min_width, ComputedStyle::initial().min_width);
    assert_eq!(new.mix_blend_mode, crate::style::computed::BlendMode::Normal);
    step(&mut doc, |d| d.set_time(1.5));
    assert!(doc.in_view_transition());
    step(&mut doc, |d| d.set_time(2.0));
    assert!(!doc.in_view_transition());
    assert_ne!(
        doc.current().unwrap().styles.get(id(&doc, "a")).unwrap().color,
        crate::style::values::Color::rgba(1.0, 0.0, 0.0, 1.0)
    );
}

#[test]
fn one_started_on_the_way_goes_on_from_what_is_drawn() {
    let mut doc = page(
        ".hero{view-transition-name:hero}",
        "<div class='t hero' id='a'>Hi</div><p id='p'>One</p>",
    );
    let place = |d: &mut Document, x: f32, text: &str| {
        d.start_view_transition(&[]);
        let (a, p) = (id(d, "a"), id(d, "p"));
        d.set_attr(a, "style", Some(&format!("margin-left: {x}px")));
        d.set_text(p, text);
    };
    step(&mut doc, |d| place(d, 200.0, "Two"));
    step(&mut doc, |d| d.set_time(0.5));
    let half = pixels(&mut doc);
    step(&mut doc, |d| place(d, 0.0, "Three"));
    assert!(
        apart(&pixels(&mut doc), &half) <= 2,
        "{}",
        apart(&pixels(&mut doc), &half)
    );
    assert_eq!(group(&doc, "hero").unwrap()[0], 100.0);
    step(&mut doc, |d| d.set_time(1.0));
    assert_eq!(group(&doc, "hero").unwrap()[0], 50.0);
    // And it can be left out.
    step(&mut doc, |d| {
        assert!(d.skip_view_transition());
    });
    assert!(!doc.in_view_transition());
    assert_eq!(doc.drawn_rect(id(&doc, "a")).unwrap().x, 0.0);
}

#[test]
fn the_page_lives_on_in_it() {
    let mut doc = page(
        ".hero{view-transition-name:hero}.t:hover{background:#0f0}.s{height:60px;overflow:auto}",
        "<div class='t hero' id='a'></div><div class='s' id='s'><div class='t' id='b'></div><div class='t' id='c'></div>\
         <div class='t' id='d'></div></div>",
    );
    step(&mut doc, |d| {
        d.start_view_transition(&[]);
        let a = id(d, "a");
        d.set_attr(a, "style", Some("margin-left: 100px"));
    });
    step(&mut doc, |d| d.set_time(0.75));
    // A hover, a scroll, a text and a move, while it runs.
    step(&mut doc, |d| {
        let a = id(d, "a");
        d.set_state(a, ElementState::HOVER, true);
    });
    step(&mut doc, |d| {
        let s = id(d, "s");
        d.scroll_to(s, (0.0, 30.0));
    });
    step(&mut doc, |d| {
        let b = id(d, "b");
        d.remove(b).unwrap();
        let a = id(d, "a");
        d.set_attr(a, "style", Some("margin-left: 140px"));
    });
    // On its way to where it's going now.
    assert_eq!(group(&doc, "hero").unwrap()[0], 115.0);
    step(&mut doc, |d| {
        let a = id(d, "a");
        d.remove(a).unwrap();
    });
    step(&mut doc, |d| d.set_time(0.9));
    step(&mut doc, |d| d.set_time(1.0));
    assert!(!doc.in_view_transition());
}

#[test]
fn only_what_is_named_goes_when_the_page_is_not() {
    let mut doc = page(
        "html{view-transition-name:none}.item{view-transition-name:match-element}",
        "<div id='list'><div class='t item' id='a'></div><div class='t item' id='b'></div></div><p id='p'>One</p>",
    );
    step(&mut doc, |d| {
        d.start_view_transition(&[]);
        let (a, b, list, p) = (id(d, "a"), id(d, "b"), id(d, "list"), id(d, "p"));
        d.move_node(b, list, Some(a)).unwrap();
        d.set_text(p, "Two");
    });
    let moving = doc
        .transitions()
        .iter()
        .filter(|t| t.property == Animatable::Place)
        .count();
    assert_eq!(moving, 2);
    // The page is what it is at once.
    dump(&pixels(&mut doc), "live");
    let mut fresh = page("", "<div class='t'></div><div class='t'></div><p>Two</p>");
    assert_eq!(apart(&pixels(&mut doc), &pixels(&mut fresh)), 0);
}

#[test]
fn the_page_the_host_scrolls_is_seen_where_it_was() {
    let mut doc = page(
        ".hero{view-transition-name:hero}#tall{height:2000px}",
        "<div class='t hero' id='a'></div><div id='tall'></div>",
    );
    step(&mut doc, |d| d.set_page_scroll(0.0, 30.0));
    step(&mut doc, |d| {
        d.start_view_transition(&[]);
        let a = id(d, "a");
        d.set_attr(a, "style", Some("margin-top: 200px"));
        d.set_page_scroll(0.0, 100.0);
    });
    // Seen 30 above the window's top, which is 100 down the page now.
    assert_eq!(group(&doc, "hero").unwrap()[1], 70.0);
    step(&mut doc, |d| d.set_time(0.5));
    assert_eq!(group(&doc, "hero").unwrap()[1], 135.0);
}

#[test]
fn wrong_selectors_are_errors() {
    for (rule, says) in [
        ("::view-transition-group{color:red}", "takes a `view-transition-name`"),
        ("::view-transition(a){color:red}", "takes nothing"),
        ("::view-transition-old(){color:red}", "takes a name or `*`"),
        ("html:active-view-transition-type(){color:red}", "takes the types"),
        (".a{view-transition-name:auto}", "view-transition-name"),
    ] {
        let doc = Document::from_html("wrong", &format!("<style>{rule}</style>"));
        let all = doc.diagnostics();
        assert!(all.iter().any(|d| d.message.contains(says)), "{rule}: {all:?}");
    }
}
