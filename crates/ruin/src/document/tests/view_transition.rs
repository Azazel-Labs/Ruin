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
    // It starts as the page was, and the page is what it is already.
    assert!(apart(&pixels(&mut doc), &before) <= 1);
    assert_eq!(doc.hit_test(350.0, 20.0), Some(id(&doc, "a")));
    step(&mut doc, |d| d.set_time(0.5));
    let half = pixels(&mut doc);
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

#[test]
fn a_page_that_changes_its_looks_meanwhile_is_patched() {
    let mut doc = page(
        ".name{view-transition-name:hero}.t:hover{background:#0f0}.lit{color:#c22}#s{height:40px;overflow:auto}",
        "<div class='t name' id='a'>A</div><div class='t' id='b'>B</div><div id='s'><p>many</p><p>lines</p></div>",
    );
    step(&mut doc, |d| {
        assert!(d.start_view_transition(&[]));
        let a = id(d, "a");
        d.set_attr(a, "style", Some("margin-left: 200px"));
    });
    step(&mut doc, |d| d.set_time(0.3));
    let (a, b, s) = (id(&doc, "a"), id(&doc, "b"), id(&doc, "s"));
    for (name, change) in [
        (
            "hover",
            Box::new(move |d: &mut Document| _ = d.set_hovered(User::FIRST, Some(b))) as Box<dyn Fn(&mut Document)>,
        ),
        ("text color", Box::new(move |d| _ = d.set_class(b, "lit", true))),
        ("what travels", Box::new(move |d| _ = d.set_class(a, "lit", true))),
        (
            "text",
            Box::new(move |d| {
                let text = d.tree.children(b).next().unwrap();
                d.set_text(text, "C");
            }),
        ),
        ("scroll", Box::new(move |d| _ = d.scroll_to(s, (0.0, 12.0)))),
    ] {
        let damage = step(&mut doc, |d| change(d));
        assert!(matches!(damage, Damage::Paint(_)), "{name}: {damage:?}");
    }
}

/// Whatever happens to a page while it's in transitions, each frame is the one it'd be drawn afresh. `SEED=8` tries
/// other changes.
#[test]
fn any_change_meanwhile_is_drawn_as_afresh() {
    let mut seed = std::env::var("SEED").map_or(7u32, |s| s.parse().unwrap());
    let mut random = move |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize % n
    };
    let rules = ".list{width:180px;height:120px;float:left}#one{overflow:auto}.t{width:auto;height:auto;transition:opacity .2s,transform .3s}\
        .n0{view-transition-name:zero}.n1{view-transition-name:one}.me{view-transition-name:match-element}\
        .red{background:#c22;color:#fff}.dim{opacity:.4}.iso{opacity:.7;isolation:isolate}.turn{transform:rotate(5deg)}\
        .off{display:none}.big{padding:9px}.blur{filter:blur(2px)}.shy{visibility:hidden}.gone{opacity:0}\
        .in{@starting-style{opacity:0}}.g{transition:-ruin-layout .3s}";
    let mut doc = page(
        rules,
        "<div class='list' id='one'></div><div class='list' id='two'></div>",
    );
    let lists = [id(&doc, "one"), id(&doc, "two")];
    let classes = [
        "red", "dim", "iso", "turn", "blur", "shy", "gone", "n0", "n1", "me", "off", "big", "in", "g",
    ];
    let mut items: Vec<NodeId> = Vec::new();
    let mut time = 0.0;
    let mut kinds = [0; 4];
    for k in 0..240 {
        let damage = step(&mut doc, |d| {
            if random(14) == 0 {
                d.start_view_transition(&[]);
            }
            for _ in 0..=random(3) {
                let to = lists[random(2)];
                match random(if k % 4 == 0 { 9 } else { 40 }) {
                    0 if items.len() < 14 => {
                        let html = format!("<div class='t'><b>{k}</b> item</div>");
                        items.extend(d.insert_html(to, None, &html).unwrap());
                    }
                    1 if !items.is_empty() => {
                        let n = items.swap_remove(random(items.len()));
                        d.remove(n).unwrap();
                    }
                    2 if !items.is_empty() => d.move_node(items[random(items.len())], to, None).unwrap(),
                    3 => _ = d.scroll_to(to, (0.0, random(60) as f32)),
                    4..=6 if !items.is_empty() => {
                        let n = items[random(items.len())];
                        let text = d.tree.children(n).last().unwrap();
                        d.set_text(text, [" item", " itme", " an item of more words"][random(3)]);
                    }
                    7 if random(20) == 0 => _ = d.skip_view_transition(),
                    _ if !items.is_empty() => {
                        let n = items[random(items.len())];
                        // Mostly what's drawn otherwise where it is.
                        let some = if k % 4 == 0 { classes.len() } else { 7 };
                        let class = classes[random(some)];
                        d.set_class(n, class, random(3) > 0);
                    }
                    _ => {}
                }
            }
        });
        if k > 60 {
            eprintln!(
                "{k} {} {} {:?}",
                doc.in_view_transition(),
                match &damage {
                    Damage::Full => "full",
                    Damage::None => "none",
                    Damage::Paint(_) => "paint",
                    _ => "splice",
                },
                doc.frame_history()
                    .last()
                    .map(|f| format!("{:?} {:?}", f.path, f.fallback))
            );
        }
        kinds[match damage {
            Damage::None => 0,
            Damage::Paint(_) => 1,
            Damage::Splice(_) => 2,
            Damage::Full => 3,
        }] += 1;
        time += random(3) as f64 * 0.04;
        step(&mut doc, |d| d.set_time(time));
    }
    assert!(
        std::env::var_os("SEED").is_some() || kinds.iter().all(|&k| k > 2),
        "{kinds:?}"
    );
}

/// Two pictures in one place add up, by themselves; a picture alone is drawn as it is.
#[test]
fn pictures_add_up_where_there_are_two() {
    use crate::style::computed::{BlendMode, Isolation};
    let mut doc = page(
        ".c{view-transition-name:match-element}",
        "<div class='t c' id='a'></div><div class='t c' id='b'></div>",
    );
    step(&mut doc, |d| {
        d.start_view_transition(&[]);
        let (a, b) = (id(d, "a"), id(d, "b"));
        d.set_attr(a, "style", Some("margin-left: 100px"));
        d.remove(b).unwrap();
        let body = d.tree.node(a).parent().unwrap();
        d.insert_html(body, None, "<div class='t c' id='n'></div>").unwrap();
    });
    let mut seen = [0; 3];
    for pair in doc.tree.descendants(doc.tree.root()) {
        if doc.tag_name(pair) != Some("ruin-view-pair") {
            continue;
        }
        let style = |n: NodeId| doc.current().unwrap().styles.get(n).unwrap();
        let pictures: Vec<NodeId> = doc.tree.children(pair).collect();
        let both = pictures.len() == 2;
        assert_eq!(style(pair).isolation == Isolation::Isolate, both);
        for &p in &pictures {
            assert_eq!(style(p).mix_blend_mode == BlendMode::PlusLighter, both);
            assert!(both || style(p).mix_blend_mode == BlendMode::Normal);
        }
        seen[pictures.len()] += 1;
    }
    // The page's own and `a`'s have two, `b`'s and the new one's have one.
    assert_eq!(seen, [0, 2, 2]);
}

/// Once a transition is over, ended by the clock or skipped, a page with boxes that draw over others is as it's drawn
/// afresh, and none of the transition's pictures is left in it.
#[test]
fn a_page_is_itself_again_after_a_transition() {
    let still = "#a{position:relative}";
    let fixed = "@keyframes grow{from{transform:scale(.5)}to{opacity:1}}#a{animation:grow .3s both}\
        #a p{position:fixed;left:200px;top:9px}";
    for rules in [
        still,
        "body{position:relative}",
        "p{position:relative;z-index:2}",
        fixed,
    ] {
        for skip in [false, true] {
            let mut doc = page(rules, "<div class='t' id='a'><p>One</p> two</div>");
            step(&mut doc, |d| d.set_time(0.5));
            let commands = doc.current().unwrap().display_list.cmds.len();
            step(&mut doc, |d| assert!(d.start_view_transition(&[])));
            step(&mut doc, |d| d.set_time(0.6));
            assert!(doc.current().unwrap().display_list.cmds.len() > commands);
            step(&mut doc, |d| {
                if skip {
                    assert!(d.skip_view_transition())
                } else {
                    _ = d.set_time(2.0)
                }
            });
            assert!(!doc.in_view_transition());
            assert_eq!(
                doc.current().unwrap().display_list.cmds.len(),
                commands,
                "{rules} {skip}"
            );
        }
    }
}

/// The same for every sample.
#[test]
fn the_samples_are_themselves_after_a_transition() {
    patching::for_each_example(|path| {
        for skip in [false, true] {
            let mut doc = Document::open(path).unwrap();
            step(&mut doc, |d| d.set_time(0.0));
            step(&mut doc, |d| d.set_time(0.5));
            assert!(doc.start_view_transition(&[]), "{}", path.display());
            step(&mut doc, |_| {});
            step(&mut doc, |d| d.set_time(0.6));
            step(&mut doc, |d| {
                if skip {
                    _ = d.skip_view_transition()
                } else {
                    _ = d.set_time(1.6)
                }
            });
            assert!(!doc.in_view_transition(), "{}", path.display());
        }
    });
}

/// A page that starts a transition before the last is over, again and again, draws no more for it after a while: what's
/// older than a transition is long, or many pictures down, is let go of.
#[test]
fn transitions_started_again_and_again_stay_small() {
    let slow = "::view-transition-group(*){animation-duration:99s}";
    for (rules, fps) in [("", 60.0), ("", 7.0), (slow, 60.0)] {
        let rules = format!(".c{{view-transition-name:match-element}}{rules}");
        let mut doc = page(&rules, "<i>a page</i><div id='list'></div>");
        let list = id(&doc, "list");
        let mut cards: Vec<NodeId> = Vec::new();
        let (mut most, mut later) = (0, 0);
        for i in 0..120 {
            step(&mut doc, |d| {
                assert!(d.start_view_transition(&[]));
                match i % 4 {
                    0 if cards.len() > 4 => d.remove(cards.remove(i % 5)).unwrap(),
                    1 if !cards.is_empty() => {
                        let style = format!("margin-left:{}px", i % 40);
                        d.set_attr(cards[i % cards.len()], "style", Some(&style));
                    }
                    2 if !cards.is_empty() => d.move_node(cards[0], list, None).unwrap(),
                    _ => cards.extend(d.insert_html(list, None, "<p class='t c'>words</p>").unwrap()),
                }
            });
            step(&mut doc, |d| d.set_time((i + 1) as f64 / fps));
            let now = doc.current().unwrap().display_list.cmds.len();
            match i {
                0..60 => most = most.max(now),
                _ => later = later.max(now),
            }
        }
        assert!(
            later <= most + most / 10,
            "{rules} at {fps}: {most} commands, and {later} later"
        );
        step(&mut doc, |d| d.set_time(500.0));
        assert!(!doc.in_view_transition());
    }
}

/// What is let go of leaves no hole: a page that stays as it is looks it all along.
#[test]
fn a_page_that_stays_as_it_is_looks_it_through_many_transitions() {
    let mut doc = page(".c{view-transition-name:card}", "<p>A page</p><p class='t c'>words</p>");
    let still = pixels(&mut doc);
    for i in 0..40 {
        step(&mut doc, |d| assert!(d.start_view_transition(&[])));
        step(&mut doc, |d| d.set_time(f64::from(i) * 0.05));
        let off = apart(&still, &pixels(&mut doc));
        assert!(off < 12, "{off} apart after {i}");
    }
}
