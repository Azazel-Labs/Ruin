//! Transitions of `-ruin-layout`: boxes a change moved or resized, drawn from where they were.

use super::*;

const BASE: &str = "body{margin:0}.t{width:100px;height:20px;background:#28c}.g{transition:-ruin-layout 1s linear}";

fn page(rules: &str, body: &str) -> Document {
    let mut doc = Document::from_html("glide", &format!("<style>{BASE}{rules}</style>{body}"));
    step(&mut doc, |_| {});
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc
}

fn id(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).unwrap()
}

/// Where `id` is drawn.
fn at(doc: &Document, name: &str) -> [f32; 4] {
    let r = doc.drawn_rect(id(doc, name)).unwrap();
    [r.x, r.y, r.w, r.h].map(|v| (v * 100.0).round() / 100.0)
}

/// How many transitions of `-ruin-layout` run.
fn running(doc: &Document) -> usize {
    let tracks = doc.transitions().iter();
    tracks.filter(|t| t.property == Animatable::Place).count()
}

fn class(doc: &mut Document, name: &str, value: &str) {
    let n = id(doc, name);
    doc.set_attr(n, "class", Some(value));
}

#[test]
fn a_list_put_in_another_order_moves_to_it() {
    let mut doc = page(
        "",
        "<div id='list'><div class='t g' id='a'></div><div class='t g' id='b'></div><div class='t g' id='c'></div></div>",
    );
    assert!(!doc.is_animating());
    step(&mut doc, |d| {
        let (list, a, c) = (id(d, "list"), id(d, "a"), id(d, "c"));
        d.move_node(c, list, Some(a)).unwrap();
    });
    // Everything is drawn where it was, though laid out in its new place.
    assert_eq!(
        [at(&doc, "a")[1], at(&doc, "b")[1], at(&doc, "c")[1]],
        [0.0, 20.0, 40.0]
    );
    assert_eq!(doc.current().unwrap().layout.box_of(id(&doc, "c")).unwrap().rect.y, 0.0);
    assert_eq!(running(&doc), 3);
    step(&mut doc, |d| d.set_time(0.25));
    assert_eq!(
        [at(&doc, "a")[1], at(&doc, "b")[1], at(&doc, "c")[1]],
        [5.0, 25.0, 30.0]
    );
    step(&mut doc, |d| d.set_time(1.0));
    assert_eq!(
        [at(&doc, "a")[1], at(&doc, "b")[1], at(&doc, "c")[1]],
        [20.0, 40.0, 0.0]
    );
    assert_eq!(running(&doc), 0);
    assert!(!doc.is_animating());
}

#[test]
fn a_box_that_grows_is_drawn_growing_and_pushes_those_after_it() {
    let mut doc = page(
        ".big{width:300px;height:60px}.row{display:flex}",
        "<div class='row'><div class='t g' id='a'>Hi</div><div class='t g' id='b'></div></div>",
    );
    step(&mut doc, |d| class(d, "a", "t g big"));
    assert_eq!(at(&doc, "a"), [0.0, 0.0, 100.0, 20.0]);
    assert_eq!(at(&doc, "b"), [100.0, 0.0, 100.0, 20.0]);
    step(&mut doc, |d| d.set_time(0.5));
    assert_eq!(at(&doc, "a"), [0.0, 0.0, 200.0, 40.0]);
    assert_eq!(at(&doc, "b"), [200.0, 0.0, 100.0, 20.0]);
    // It's hit as big as it's drawn.
    assert_eq!(doc.hit_test(150.0, 35.0), Some(id(&doc, "a")));
    assert_ne!(doc.hit_test(150.0, 55.0), Some(id(&doc, "a")));
    step(&mut doc, |d| d.set_time(1.0));
    assert_eq!(at(&doc, "a"), [0.0, 0.0, 300.0, 60.0]);
}

#[test]
fn only_a_transition_that_names_it_and_a_change_start_it() {
    let mut doc = page(
        ".all{transition:all 1s}.none{transition:none}.wide{width:200px}.grow{transition:width 1s linear}",
        "<div style='display:flex'><div class='t' id='a'></div><div class='t all' id='b'></div>\
         <div class='t g' id='c'></div></div>",
    );
    step(&mut doc, |d| class(d, "a", "t wide"));
    assert_eq!((at(&doc, "b")[0], at(&doc, "c")[0]), (200.0, 200.0));
    assert_eq!(running(&doc), 1, "{:?}", doc.transitions());
    // Its transition goes away, and it's in its place.
    step(&mut doc, |d| class(d, "c", "t none"));
    assert_eq!((running(&doc), at(&doc, "c")[0]), (0, 300.0));
    step(&mut doc, |d| class(d, "c", "t g"));
    // A box the clock lays out each frame moves those after it as it goes.
    step(&mut doc, |d| class(d, "a", "t wide grow"));
    step(&mut doc, |d| class(d, "a", "t grow"));
    step(&mut doc, |d| d.set_time(0.5));
    assert_eq!((running(&doc), at(&doc, "c")[0]), (0, 250.0));
    // Another viewport puts it elsewhere at once.
    let mut wide = Document::from_html(
        "glide",
        &format!(
            "<style>{BASE}</style><div style='display:flex;justify-content:flex-end'><div class='t g' id='a'></div></div>"
        ),
    );
    wide.update(Viewport {
        width: 400.0,
        ..viewport()
    });
    wide.update(Viewport {
        width: 500.0,
        ..viewport()
    });
    assert_eq!((running(&wide), at(&wide, "a")[0]), (0, 400.0));
}

#[test]
fn what_a_box_holds_goes_along_with_it() {
    let mut doc = page(
        ".down{margin-top:100px}.pad{padding-left:40px}",
        "<div class='g' id='card'><div class='t g' id='in'><div class='g' id='deep'>x</div></div></div>",
    );
    step(&mut doc, |d| class(d, "card", "g down"));
    assert_eq!(running(&doc), 1, "only what moved in what holds it");
    step(&mut doc, |d| d.set_time(0.5));
    assert_eq!(
        (at(&doc, "card")[1], at(&doc, "in")[1], at(&doc, "deep")[1]),
        (50.0, 50.0, 50.0)
    );
    // One that moves in it too, on the way: each where it was, then each its own way.
    step(&mut doc, |d| class(d, "card", "g down pad"));
    assert_eq!((at(&doc, "in")[0], at(&doc, "in")[1]), (0.0, 50.0));
    step(&mut doc, |d| d.set_time(0.75));
    assert_eq!((at(&doc, "in")[0], at(&doc, "in")[1]), (10.0, 75.0));
}

#[test]
fn one_turned_on_its_way_goes_on_from_there_and_back_as_long_as_it_took() {
    let mut doc = page(
        ".right{margin-left:200px}.far{margin-left:400px}",
        "<div class='t g' id='a'></div>",
    );
    step(&mut doc, |d| class(d, "a", "t g right"));
    step(&mut doc, |d| d.set_time(0.25));
    assert_eq!(at(&doc, "a")[0], 50.0);
    step(&mut doc, |d| class(d, "a", "t g far"));
    assert_eq!(at(&doc, "a")[0], 50.0);
    step(&mut doc, |d| d.set_time(0.75));
    assert_eq!(at(&doc, "a")[0], 225.0);
    step(&mut doc, |d| d.set_time(2.0));
    // Turned back a quarter of the way: a quarter of the time.
    step(&mut doc, |d| class(d, "a", "t g"));
    step(&mut doc, |d| d.set_time(2.25));
    assert_eq!(at(&doc, "a")[0], 300.0);
    step(&mut doc, |d| class(d, "a", "t g far"));
    assert_eq!(at(&doc, "a")[0], 300.0);
    step(&mut doc, |d| d.set_time(2.375));
    assert_eq!(at(&doc, "a")[0], 350.0);
    step(&mut doc, |d| d.set_time(2.5));
    assert_eq!((running(&doc), at(&doc, "a")[0]), (0, 400.0));
}

#[test]
fn a_box_moved_to_another_list_goes_across_to_it() {
    let mut doc = page(
        ".row{display:flex;gap:100px}.col{width:100px;height:60px;overflow:auto}.tall{height:200px}",
        "<div class='row'><div class='col' id='left'><div class='tall'></div><div class='t g' id='a'></div></div>\
         <div class='col' id='right'></div></div>",
    );
    // Scrolled, it's seen where it's scrolled to.
    step(&mut doc, |d| {
        let left = id(d, "left");
        d.scroll_to(left, (0.0, 160.0));
    });
    let seen = at(&doc, "a");
    assert_eq!(running(&doc), 0);
    step(&mut doc, |d| {
        let (a, right) = (id(d, "a"), id(d, "right"));
        d.move_node(a, right, None).unwrap();
    });
    let now = at(&doc, "a");
    assert_eq!((now[0], now[1]), (seen[0], seen[1]));
    step(&mut doc, |d| d.set_time(0.5));
    assert_eq!(at(&doc, "a")[0], 100.0);
}

#[test]
fn text_that_changes_moves_what_is_after_it() {
    let mut doc = page("", "<p id='p' style='margin:0'>one</p><div class='t g' id='a'></div>");
    let y = at(&doc, "a")[1];
    step(&mut doc, |d| {
        let p = id(d, "p");
        d.set_text(p, &"many words ".repeat(60));
    });
    assert_eq!(at(&doc, "a")[1], y);
    step(&mut doc, |d| d.set_time(1.0));
    assert!(at(&doc, "a")[1] > y);
}

#[test]
fn a_page_styled_again_whole_moves_its_boxes_too() {
    let mut doc = page("", "<div class='t g' id='a'></div>");
    step(&mut doc, |d| {
        d.set_stylesheet("more", ".t{margin-left:80px}");
    });
    assert_eq!((running(&doc), at(&doc, "a")[0]), (1, 0.0));
    step(&mut doc, |d| d.set_time(0.5));
    assert_eq!(at(&doc, "a")[0], 40.0);
}

#[test]
fn many_changes_draw_as_a_fresh_frame_does() {
    let mut doc = page(
        ".row{display:flex;flex-wrap:wrap;width:300px;gap:4px}.big{width:150px;height:44px}.pad{padding:9px}.off{display:none}\
         .r{border:3px solid red;border-radius:9px;box-shadow:0 2px 6px #000;overflow:hidden}.turn{transform:rotate(9deg)}",
        "<div class='row g' id='one'></div><div class='row g' id='two'></div>",
    );
    let lists = ["one", "two"].map(|n| id(&doc, n));
    let mut items = Vec::new();
    let mut seed = 7u32;
    let mut random = move |n: usize| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 16) as usize % n
    };
    let mut time = 0.0;
    for k in 0..160 {
        step(&mut doc, |d| {
            for _ in 0..=random(2) {
                let to = lists[random(2)];
                let children: Vec<_> = d.tree.children(to).collect();
                let before = children.get(random(children.len() + 1)).copied();
                match random(6) {
                    0 | 1 if items.len() < 14 => {
                        let html = format!("<div class='t g'><b class='g'>{k}</b> item</div>");
                        items.extend(d.insert_html(to, before, &html).unwrap());
                    }
                    2 if !items.is_empty() => {
                        let n = items.swap_remove(random(items.len()));
                        d.remove(n).unwrap();
                    }
                    3 if !items.is_empty() => {
                        let n = items[random(items.len())];
                        if before != Some(n) {
                            d.move_node(n, to, before).unwrap();
                        }
                    }
                    _ if !items.is_empty() => {
                        let n = items[random(items.len())];
                        let class = ["t g", "t g big", "t g pad r", "t g off", "t r", "t g turn", "g"][random(7)];
                        d.set_attr(n, "class", Some(class));
                    }
                    _ => {}
                }
            }
        });
        for _ in 0..random(3) {
            time += 0.11;
            step(&mut doc, |d| d.set_time(time));
        }
    }
    step(&mut doc, |d| d.set_time(time + 1.0));
    assert_eq!(running(&doc), 0);
}

/// A theme that restyles hundreds of boxes has its few styles asked about what's animated, not every box: what the theme
/// starts, or stops, is found the same.
#[test]
fn a_theme_starts_and_stops_what_hundreds_of_boxes_do() {
    let boxes: String = (0..300).map(|i| format!("<div class='t' id='b{i}'></div>")).collect();
    let mut doc = page(
        "@keyframes away{from{opacity:.5}} .plain .t{background:#c82}\
         .on .t{transition:-ruin-layout 1s linear} .on #b299{animation:away 1s linear}",
        &format!("<div id='all'>{boxes}</div>"),
    );
    let fading = |doc: &Document| {
        let tracks = doc.transitions().iter();
        tracks.filter(|t| t.property == Animatable::Opacity).count()
    };
    // The first box goes last, and all but it move up.
    let turn = |doc: &mut Document| {
        step(doc, |d| {
            let all = id(d, "all");
            let first = d.tree.children(all).next().unwrap();
            d.move_node(first, all, None).unwrap();
        });
    };
    class(&mut doc, "all", "plain");
    step(&mut doc, |_| {});
    turn(&mut doc);
    assert_eq!((running(&doc), fading(&doc)), (0, 0));
    step(&mut doc, |d| class(d, "all", "on"));
    assert_eq!((running(&doc), fading(&doc)), (0, 1));
    turn(&mut doc);
    assert_eq!((running(&doc), fading(&doc)), (300, 1));
    step(&mut doc, |d| d.set_time(0.5));
    step(&mut doc, |d| class(d, "all", "plain"));
    assert_eq!((running(&doc), fading(&doc)), (0, 0));
    turn(&mut doc);
    assert_eq!(running(&doc), 0);
}
