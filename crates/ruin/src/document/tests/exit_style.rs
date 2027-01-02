//! `@-ruin-exit-style`: what's taken out of the page animates out as a picture, the page itself without it at once.

use super::*;
use crate::style::computed::Display;

fn page(rules: &str, body: &str) -> Document {
    Document::from_html(
        "exit-style",
        &format!(
            "<style>body{{margin:0}}.t{{width:100px;height:20px;background:#28c;color:#fff}}\
             .t i{{display:block;width:8px;height:8px;background:#fc0}}{rules}</style>{body}"
        ),
    )
}

const FADE: &str = ".t{transition:opacity 1s linear;@-ruin-exit-style{opacity:0}}";

fn remove(doc: &mut Document, id: &str) -> Damage {
    let n = doc.element_by_id(id).unwrap();
    step(doc, |d| d.remove(n).unwrap())
}

/// The boxes of what's leaving: where each is, and how much of it shows.
fn leaving(doc: &Document) -> Vec<(Rect, f32)> {
    let layout = &doc.current().unwrap().layout;
    doc.leaving
        .iter()
        .map(|l| {
            let t = (doc.transitions().iter()).find(|t| t.node == l.node && t.property == Animatable::Opacity);
            let opacity = match t.map(|t| t.at(doc.time())) {
                Some(AnimatedValue::Opacity(v)) => v,
                _ => 1.0,
            };
            (layout.box_of(l.node).unwrap().rect, opacity)
        })
        .collect()
}

/// Draws the page as it is.
fn image(doc: &mut Document) -> Image {
    let list = doc.current().unwrap().display_list.clone();
    crate::paint::cpu::Renderer::new()
        .render(&list, doc.engine_mut(), None)
        .clone()
}

#[test]
fn what_is_taken_out_fades_where_it_was() {
    let mut doc = page(
        FADE,
        "<div id='list'><div class='t' id='a'>one<i></i></div><div class='t' id='b'>two</div></div>",
    );
    step(&mut doc, |_| {});
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let list = doc.element_by_id("list").unwrap();
    remove(&mut doc, "a");
    // The page has let go of it.
    assert!(doc.element_by_id("a").is_none());
    assert_eq!(doc.tree().children(list).count(), 1);
    let layout = &doc.current().unwrap().layout;
    let b = doc.element_by_id("b").unwrap();
    assert_eq!(layout.box_of(b).unwrap().rect.y, 0.0);
    assert_eq!(layout.box_of(list).unwrap().rect.h, 20.0);
    assert_eq!(leaving(&doc), [(Rect::new(0.0, 0.0, 100.0, 20.0), 1.0)]);
    assert!(doc.is_animating());
    step(&mut doc, |d| d.set_time(0.5));
    assert_eq!(leaving(&doc)[0].1, 0.5);
    step(&mut doc, |d| d.set_time(1.0));
    assert!(leaving(&doc).is_empty() && doc.media.leaving.is_empty());
    assert!(!doc.is_animating() && !doc.tree().has_generated());
}

#[test]
fn its_first_frame_is_as_it_was_and_its_last_is_without_it() {
    let rules = "body{background:#fff}.t{position:absolute;left:30px;top:10px;transform:translateX(5px) rotate(3deg);\
                 opacity:0.75;border-radius:6px;overflow:hidden;\
                 transition:opacity 1s linear,transform 1s linear;@-ruin-exit-style{opacity:0;transform:translateX(60px)}}";
    let mut doc = page(rules, "<div class='t' id='a'>one <b>two</b><i></i></div><p>under</p>");
    let mut without = page(rules, "<p>under</p>");
    step(&mut doc, |_| {});
    step(&mut without, |_| {});
    let before = image(&mut doc);
    remove(&mut doc, "a");
    assert!(image(&mut doc) == before);
    step(&mut doc, |d| d.set_time(0.5));
    assert!(image(&mut doc) != before);
    step(&mut doc, |d| d.set_time(1.0));
    assert!(image(&mut doc) == image(&mut without));
}

#[test]
fn one_on_its_way_in_leaves_from_where_it_is() {
    let rules = ".t{transition:opacity 1s linear;@starting-style{opacity:0}@-ruin-exit-style{opacity:0}}";
    let mut doc = page(rules, "<div class='t' id='a'></div>");
    step(&mut doc, |_| {});
    step(&mut doc, |d| d.set_time(0.25));
    remove(&mut doc, "a");
    assert_eq!(leaving(&doc)[0].1, 0.25);
    // As quickly as it came.
    step(&mut doc, |d| d.set_time(0.375));
    assert_eq!(leaving(&doc)[0].1, 0.125);
    step(&mut doc, |d| d.set_time(0.5));
    assert!(leaving(&doc).is_empty());
}

#[test]
fn what_has_nothing_to_go_by_goes_at_once() {
    for (rules, body) in [
        ("", "<div class='t' id='a'></div>"),
        ("@-ruin-exit-style{.t{opacity:0}}", "<div class='t' id='a'></div>"),
        (
            "@-ruin-exit-style{.u{opacity:0}}.t{transition:opacity 1s}",
            "<div class='t' id='a'></div>",
        ),
        (FADE, "<div style='display:none'><div class='t' id='a'></div></div>"),
    ] {
        let mut doc = page(rules, body);
        step(&mut doc, |_| {});
        remove(&mut doc, "a");
        assert!(leaving(&doc).is_empty() && !doc.is_animating(), "{rules}");
    }
}

#[test]
fn the_others_glide_up_as_it_fades_and_several_leave_at_once() {
    let rules = ".t{transition:opacity 1s linear,-ruin-move 1s linear;@-ruin-exit-style{opacity:0}}";
    let rows: String = (0..6)
        .map(|i| format!("<div class='t' id='r{i}'>row {i}<i></i></div>"))
        .collect();
    let mut doc = page(rules, &format!("<div id='list'>{rows}</div>"));
    step(&mut doc, |_| {});
    let at = |doc: &Document, id: &str| {
        let n = doc.element_by_id(id).unwrap();
        doc.drawn_rect(n).unwrap().y
    };
    remove(&mut doc, "r1");
    step(&mut doc, |d| d.set_time(0.5));
    assert_eq!((at(&doc, "r0"), at(&doc, "r2")), (0.0, 30.0));
    let two = ["r2", "r4"].map(|id| doc.element_by_id(id).unwrap());
    step(&mut doc, |d| two.into_iter().for_each(|n| d.remove(n).unwrap()));
    // The one that was gliding goes on to where it was to be.
    let ys: Vec<f32> = leaving(&doc).iter().map(|l| l.0.y).collect();
    assert_eq!(ys, [20.0, 20.0, 60.0]);
    for k in 1..20 {
        step(&mut doc, |d| d.set_time(0.5 + f64::from(k) * 0.1));
    }
    assert!(leaving(&doc).is_empty());
    assert_eq!(at(&doc, "r5"), 40.0);
}

#[test]
fn it_leaves_with_what_held_it_scrolled_and_clipped_as_it_was() {
    let rows: String = (0..20)
        .map(|i| format!("<div class='t' id='r{i}'>row {i}</div>"))
        .collect();
    let mut doc = page(
        &format!("#list{{height:60px;overflow:auto;border:2px solid #000;padding:3px;position:static}}{FADE}"),
        &format!("<div style='height:15px'></div><div id='list'>{rows}</div>"),
    );
    step(&mut doc, |_| {});
    let list = doc.element_by_id("list").unwrap();
    step(&mut doc, |d| {
        d.scroll_to(list, (0.0, 50.0));
    });
    let before = image(&mut doc);
    remove(&mut doc, "r4");
    assert_eq!(leaving(&doc)[0].0, Rect::new(5.0, 100.0, 100.0, 20.0));
    // It draws over what took its place, so its rows are as they were.
    let now = image(&mut doc);
    let row = |img: &Image, y: usize| {
        let at = (y * img.width as usize + 20) * 4;
        img.pixels[at..at + 200].to_vec()
    };
    assert_eq!(row(&now, 55), row(&before, 55));
    // The list goes: it goes with it.
    step(&mut doc, |d| d.remove(list).unwrap());
    assert!(doc.leaving.is_empty() && !doc.is_animating());
}

#[test]
fn fixed_and_moved_ones_leave_from_where_they_are_seen() {
    let rules = ".t{position:fixed;right:10px;bottom:10px;transition:transform 1s linear;\
                 @-ruin-exit-style{transform:translateX(100%)}}";
    let mut doc = page(rules, "<div style='padding:9px'><div class='t' id='a'></div></div>");
    step(&mut doc, |_| {});
    let n = doc.element_by_id("a").unwrap();
    let was = doc.current().unwrap().layout.box_of(n).unwrap().rect;
    step(&mut doc, |d| {
        d.set_translate(n, Some((-40.0, 5.0)));
    });
    remove(&mut doc, "a");
    assert_eq!(leaving(&doc)[0].0, Rect::new(was.x - 40.0, was.y + 5.0, 100.0, 20.0));
    step(&mut doc, |d| d.set_time(0.5));
    let shows = doc.leaving[0].node;
    assert_eq!(doc.drawn_rect(shows).unwrap().x, was.x - 40.0 + 50.0);
}

#[test]
fn keyframes_take_it_out_too_and_one_that_never_ends_does_not_keep_it() {
    let rules =
        "@keyframes off{to{transform:translateY(-40px);opacity:0}}.t{@-ruin-exit-style{animation:off 1s linear}}";
    let mut doc = page(rules, "<div class='t' id='a'></div>");
    step(&mut doc, |_| {});
    remove(&mut doc, "a");
    assert_eq!(leaving(&doc).len(), 1);
    step(&mut doc, |d| d.set_time(0.5));
    let shows = doc.leaving[0].node;
    assert_eq!(doc.drawn_rect(shows).unwrap().y, -20.0);
    step(&mut doc, |d| d.set_time(1.0));
    assert!(leaving(&doc).is_empty());
    let mut doc = page(
        &rules.replace("1s linear", "1s linear infinite"),
        "<div class='t' id='a'></div>",
    );
    step(&mut doc, |_| {});
    remove(&mut doc, "a");
    step(&mut doc, |d| d.set_time(0.1));
    assert!(leaving(&doc).is_empty());
}

#[test]
fn one_that_spins_leaves_as_it_is_turned() {
    let rules = "@keyframes spin{to{transform:rotate(360deg)}}.t{animation:spin 4s linear infinite;\
                 transition:opacity 1s linear;@-ruin-exit-style{opacity:0}}body{padding:50px;background:#fff}";
    let mut doc = page(
        rules,
        "<div style='height:90px'><div class='t' id='a'>turning</div></div>",
    );
    step(&mut doc, |_| {});
    step(&mut doc, |d| d.set_time(0.5));
    let before = image(&mut doc);
    remove(&mut doc, "a");
    assert!(image(&mut doc) == before);
    step(&mut doc, |d| d.set_time(1.0));
    assert_eq!(leaving(&doc)[0].1, 0.5);
}

#[test]
fn what_goes_to_display_none_goes_to_it_too() {
    let rules =
        ".t{transition:opacity 1s linear,display 1s allow-discrete;@-ruin-exit-style{opacity:0}}.off{display:none}";
    let mut doc = page(rules, "<div class='t' id='a'>one</div>");
    step(&mut doc, |_| {});
    let a = doc.element_by_id("a").unwrap();
    step(&mut doc, |d| {
        d.set_class(a, "off", true);
    });
    let now = |doc: &Document| {
        let t = (doc.transitions().iter()).find(|t| t.node == a && t.property == Animatable::Opacity);
        t.map(|t| t.at(doc.time()))
    };
    step(&mut doc, |d| d.set_time(0.5));
    assert_eq!(now(&doc), Some(AnimatedValue::Opacity(0.5)));
    // Back, and out for good.
    step(&mut doc, |d| {
        d.set_class(a, "off", false);
    });
    step(&mut doc, |d| d.set_time(0.75));
    assert_eq!(now(&doc), Some(AnimatedValue::Opacity(0.75)));
    step(&mut doc, |d| d.set_time(2.0));
    step(&mut doc, |d| {
        d.set_class(a, "off", true);
    });
    step(&mut doc, |d| d.set_time(3.0));
    assert_eq!(doc.current().unwrap().styles.get(a).unwrap().display, Display::None);
}

#[test]
fn selectors_and_events_know_nothing_of_it() {
    let rules = format!("{FADE}#list:empty{{height:7px}}.t:last-child{{border-top:3px solid #000}}");
    let mut doc = page(
        &rules,
        "<div id='list'><div class='t' id='a'></div><div class='t' id='b'></div></div>",
    );
    doc.set_event_log(true);
    step(&mut doc, |_| {});
    remove(&mut doc, "b");
    let list = doc.element_by_id("list").unwrap();
    let border = |doc: &Document, id: &str| {
        let n = doc.element_by_id(id).unwrap();
        doc.current().unwrap().layout.box_of(n).unwrap().border[0]
    };
    assert_eq!(border(&doc, "a"), 3.0);
    assert!(doc.transition_events().is_empty(), "{:?}", doc.transition_events());
    let over = doc.hit_test(10.0, 30.0);
    assert_ne!(over, Some(doc.leaving[0].node));
    remove(&mut doc, "a");
    assert_eq!(doc.current().unwrap().layout.box_of(list).unwrap().rect.h, 7.0);
    step(&mut doc, |d| d.set_time(1.0));
    assert!(doc.transition_events().is_empty(), "{:?}", doc.transition_events());
}

#[test]
fn keyframes_it_leaves_with_send_no_events() {
    let rules = "@keyframes off{to{opacity:0}}.t{@-ruin-exit-style{animation:off 1s linear}}";
    let mut doc = page(rules, "<div class='t' id='a'></div>");
    doc.set_event_log(true);
    step(&mut doc, |_| {});
    remove(&mut doc, "a");
    assert_eq!(doc.leaving.len(), 1);
    for time in [0.5, 1.0, 1.5] {
        assert!(doc.animation_events().is_empty(), "{:?}", doc.animation_events());
        step(&mut doc, |d| d.set_time(time));
    }
    assert!(doc.leaving.is_empty());
    assert!(doc.animation_events().is_empty(), "{:?}", doc.animation_events());
}

#[test]
fn an_empty_list_item_keeps_its_line_while_what_was_in_it_leaves() {
    let mut doc = page(
        FADE,
        "<ul style='margin:0'><li id='li'><div class='t' id='a'></div></li></ul>",
    );
    step(&mut doc, |_| {});
    remove(&mut doc, "a");
    let li = doc.element_by_id("li").unwrap();
    let height = |doc: &Document| doc.current().unwrap().layout.box_of(li).unwrap().rect.h;
    let now = height(&doc);
    step(&mut doc, |d| d.set_time(1.0));
    assert!(now > 10.0 && now == height(&doc), "{now} {}", height(&doc));
}

#[test]
fn any_change_meanwhile_is_drawn_as_afresh() {
    let mut seed = std::env::var("SEED").map_or(11u32, |s| s.parse().unwrap());
    let mut random = move |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize % n
    };
    let rules = ".list{width:180px;max-height:120px;float:left;padding:4px;border:1px solid #000}\
        #one{overflow:auto}#two{display:flex;flex-wrap:wrap;gap:3px}#three{position:relative}\
        .t{width:auto;height:auto;transition:opacity .2s,transform .3s,filter .2s,display .25s allow-discrete,visibility .2s;\
        @-ruin-exit-style{opacity:0}@starting-style{opacity:0}}\
        .fly{@-ruin-exit-style{transform:translate(30px,-10px) scale(.5)}}.melt{@-ruin-exit-style{filter:blur(4px)}}\
        .pop{@keyframes pop{to{opacity:0;transform:scale(2)}}@-ruin-exit-style{animation:pop .2s}}.stay{transition:none}\
        .red{background:#c22;color:#fff}.dim{opacity:.4}.iso{opacity:.7;isolation:isolate}.turn{transform:rotate(5deg)}\
        .off{display:none}.big{padding:9px}.row{display:flex}.shy{visibility:hidden}.up{position:absolute;right:5px;top:9px}\
        .z{position:relative;z-index:2}.g{transition:-ruin-move .3s,opacity .2s}.cut{clip-path:inset(2px);overflow:hidden}\
        @keyframes pop{to{opacity:0;transform:scale(2)}}";
    let rules = rules.replace(".pop{@keyframes pop{to{opacity:0;transform:scale(2)}}", ".pop{");
    let mut doc = page(
        &rules,
        "<div class='list' id='one'></div><div class='list' id='two'></div><div class='list' id='three'></div>",
    );
    let lists = ["one", "two", "three"].map(|n| doc.element_by_id(n).unwrap());
    let classes = [
        "red", "dim", "iso", "turn", "off", "big", "row", "shy", "up", "z", "g", "cut", "fly", "melt", "pop", "stay",
    ];
    let mut items: Vec<NodeId> = Vec::new();
    let (mut time, mut most) = (0.0, 0);
    let mut kinds = [0; 4];
    for k in 0..240 {
        let damage = step(&mut doc, |d| {
            for _ in 0..random(3) {
                let to = lists[random(3)];
                match random(10) {
                    0..=1 if items.len() < 14 => {
                        let html = format!("<div class='t'><b>{k}</b> item</div>");
                        let some = d.insert_html(to, None, &html).unwrap();
                        for &n in &some {
                            d.set_class(n, classes[random(classes.len())], true);
                        }
                        items.extend(some);
                    }
                    2..=3 if !items.is_empty() => {
                        let n = items.swap_remove(random(items.len()));
                        d.remove(n).unwrap();
                    }
                    4 if items.len() > 1 => {
                        // Into another, which may be taken out with it.
                        let (a, b) = (items[random(items.len())], items[random(items.len())]);
                        if !d.tree.is_inside(b, a) {
                            d.move_node(a, b, None).unwrap();
                        }
                    }
                    5 => _ = d.scroll_to(to, (0.0, random(60) as f32)),
                    6 if !items.is_empty() => {
                        let n = items[random(items.len())];
                        d.set_translate(n, Some((random(20) as f32, 0.0)));
                    }
                    _ if !items.is_empty() => {
                        let n = items[random(items.len())];
                        d.set_class(n, classes[random(classes.len())], random(3) > 0);
                    }
                    _ => {}
                }
                items.retain(|&n| d.tree.get(n).is_some());
            }
        });
        most = most.max(doc.leaving.len());
        kinds[match damage {
            Damage::None => 0,
            Damage::Paint(_) => 1,
            Damage::Splice(_) => 2,
            Damage::Full => 3,
        }] += 1;
        time += random(3) as f64 * 0.04;
        step(&mut doc, |d| d.set_time(time));
    }
    step(&mut doc, |d| d.set_time(time + 1.0));
    assert!(doc.leaving.is_empty() && doc.media.leaving.is_empty());
    assert!(std::env::var_os("SEED").is_some() || most > 1, "{most}");
}

/// A component's own element says nothing, and the one that it draws does, however many components that's in.
#[test]
fn a_component_leaves_as_the_one_element_in_it_does() {
    let t = "<div class='t' id='a'>one</div>";
    for (body, goes) in [
        (format!("<item-card id='x'>\n{t} </item-card>"), 1),
        (format!("<item-card id='x'><a-card>{t}</a-card></item-card>"), 1),
        (format!("<item-card id='x'>{t}<b>more</b></item-card>"), 0),
        (format!("<item-card id='x'>more {t}</item-card>"), 0),
        (format!("<div id='x'>{t}</div>"), 0),
    ] {
        let mut doc = page(FADE, &format!("<div style='height:200px'><p>above</p>{body}</div>"));
        step(&mut doc, |_| {});
        let was = doc.drawn_rect(doc.element_by_id("a").unwrap()).unwrap();
        let before = image(&mut doc);
        remove(&mut doc, "x");
        let all = leaving(&doc);
        assert_eq!(all.len(), goes, "{body}");
        if let [(at, shown)] = all[..] {
            assert_eq!((at, shown), (was, 1.0), "{body}");
            assert!(image(&mut doc) == before, "{body}");
            step(&mut doc, |d| d.set_time(0.5));
            assert_eq!(leaving(&doc)[0].1, 0.5, "{body}");
            step(&mut doc, |d| d.set_time(1.0));
            assert!(leaving(&doc).is_empty() && !doc.is_animating(), "{body}");
        }
    }
}
