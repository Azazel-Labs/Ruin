use super::*;

/// A page of `n` sections of a heading and two paragraphs, each left out while it's away from the view if `auto`.
fn long_page(n: usize, auto: &str) -> String {
    let mut html = format!(
        "<style>body {{ margin: 0; font-size: 14px }} p, h2 {{ margin: 0 }}
        section {{ {auto} }} #list {{ height: 300px; overflow-y: auto }}</style><div id=list>"
    );
    for i in 0..n {
        html += &format!(
            "<section id=s{i}><h2>Section {i}</h2><p id=p{i}>Some <b>words</b> of it</p><p><a href=x id=a{i}>More</a></p></section>"
        );
    }
    html + "</div>"
}

const AUTO: &str = "content-visibility: auto; contain-intrinsic-size: auto 60px";

fn id(doc: &Document, s: &str) -> NodeId {
    doc.element_by_id(s).unwrap_or_else(|| panic!("no {s}"))
}

/// How many boxes and texts the live frame laid out, and how many commands it draws with, but for the clips,
/// transforms and layers around them (a box whose content is left out still has its clip, with nothing in it).
fn work(doc: &Document) -> (usize, usize, usize) {
    let f = doc.current().unwrap();
    let draws = f.display_list.cmds.iter().filter(|c| c.draws_only()).count();
    (f.layout.boxes.len(), f.layout.texts.len(), draws)
}

/// Whether what's in section `i` is laid out.
fn shown(doc: &Document, i: usize) -> bool {
    doc.element_rect(id(doc, &format!("p{i}"))).is_some()
}

#[test]
fn a_long_list_lays_out_only_what_is_near_its_view() {
    let mut whole = Document::from_html("whole.html", &long_page(1000, ""));
    whole.update(viewport());
    let mut doc = Document::from_html("long.html", &long_page(1000, AUTO));
    step(&mut doc, |_| {});
    let list = id(&doc, "list");
    let (all, some) = (work(&whole), work(&doc));
    println!("whole {all:?} skipping {some:?}");
    assert!(all.0 > 4000 && all.1 >= 3000, "{all:?}");
    assert!(some.0 < 1100 && some.1 < 50, "{some:?}");
    assert!(shown(&doc, 0) && !shown(&doc, 500));
    // Scrolled bit by bit, sections come as they get near and go as they get far.
    for y in (0..3000).step_by(130) {
        let damage = step(&mut doc, |d| {
            d.scroll_to(list, (0.0, y as f32));
        });
        assert_ne!(
            damage,
            Damage::Full,
            "scrolled to {y}: {:?}",
            doc.frame_history().last()
        );
        let (_, texts, _) = work(&doc);
        assert!(texts < 60, "{texts} texts at {y}");
    }
    assert!(!shown(&doc, 0) && shown(&doc, 45));
    // And all at once, to the end and back.
    for y in [1e6, 20000.0, 0.0] {
        step(&mut doc, |d| {
            d.scroll_to(list, (0.0, y));
        });
        assert!(work(&doc).1 < 60);
    }
    assert!(shown(&doc, 0) && !shown(&doc, 999));
}

/// Most frames of a scroll bring nothing near the view, and don't look at every section to know.
#[test]
fn a_scroll_looks_for_what_came_near_only_when_something_may_have() {
    let mut doc = Document::from_html("long.html", &long_page(1000, AUTO.replace("60px", "50px").as_str()));
    step(&mut doc, |_| {});
    let list = id(&doc, "list");
    let looks = |doc: &Document| doc.skip.looks;
    let before = looks(&doc);
    for y in 1..=600 {
        step(&mut doc, |d| _ = d.scroll_to(list, (0.0, y as f32)));
    }
    let made = looks(&doc) - before;
    // About a dozen sections came and as many went.
    assert!((10..150).contains(&made), "{made} looks");
    // What's painted otherwise where it is moves nothing.
    let before = looks(&doc);
    step(&mut doc, |d| {
        _ = d.set_attr(list, "style", Some("background-color: red"))
    });
    assert_eq!(looks(&doc), before);
    step(&mut doc, |d| {
        _ = d.set_attr(list, "style", Some("transform: translateY(9px)"))
    });
    assert!(looks(&doc) > before);
}

#[test]
fn a_long_page_skips_what_the_host_has_not_scrolled_to() {
    let page = |auto: &str| long_page(500, auto).replace("height: 300px; overflow-y: auto", "");
    let mut whole = Document::from_html("whole.html", &page(""));
    whole.update(viewport());
    let mut doc = Document::from_html("paged.html", &page(AUTO));
    // A host that doesn't say it scrolls the page draws all of it.
    step(&mut doc, |_| {});
    assert_eq!(work(&doc).1, 1500);
    let mut doc = Document::from_html("paged.html", &page(AUTO));
    step(&mut doc, |d| d.set_page_scroll(0.0, 0.0));
    let (all, some) = (work(&whole), work(&doc));
    println!("whole {all:?} skipping {some:?}");
    assert!(some.1 < 60 && some.2 * 10 < all.2, "{some:?} of {all:?}");
    for y in [200.0, 700.0, 15000.0, 29000.0, 100.0] {
        let damage = step(&mut doc, |d| d.set_page_scroll(0.0, y));
        assert_ne!(
            damage,
            Damage::Full,
            "scrolled to {y}: {:?}",
            doc.frame_history().last()
        );
        assert!((20..110).contains(&work(&doc).1), "{:?} at {y}", work(&doc));
        let at = doc.hit_test(10.0, y + 300.0).expect("something drawn there");
        assert_ne!(doc.tag_name(at), Some("section"), "the content is there at {y}");
    }
    // A page exactly as tall as its viewport is seen from its top.
    let small = Viewport {
        width: 800.0,
        height: 600.0,
        auto_height: false,
    };
    let mut doc = Document::from_html("fixed.html", &page(AUTO));
    doc.update(small);
    assert!((20..60).contains(&work(&doc).1), "{:?}", work(&doc));
    let live = doc.current().unwrap().display_list.clone();
    assert_eq!(live, doc.frame(small).display_list);
}

/// In vertical lines the sections go across, and the guess is at how wide they are.
#[test]
fn a_long_vertical_list_is_left_out_across() {
    let page = long_page(300, AUTO).replace(
        "overflow-y: auto",
        "width: 400px; overflow: auto; writing-mode: vertical-lr",
    );
    let mut doc = Document::from_html("vertical.html", &page);
    step(&mut doc, |_| {});
    assert!(shown(&doc, 0) && !shown(&doc, 40));
    let list = id(&doc, "list");
    for x in [500.0, 6000.0, 300.0, 0.0] {
        step(&mut doc, |d| {
            d.scroll_to(list, (x, 0.0));
        });
        assert_eq!(doc.scroll_offset(list), (x, 0.0));
        assert!((9..90).contains(&work(&doc).1), "at {x}: {:?}", work(&doc));
        assert!(x == 300.0 || shown(&doc, 0) == (x == 0.0), "at {x}");
    }
}

/// Changing what's left out does no work until it's seen, and then it's as it should be.
#[test]
fn changes_in_content_left_out_wait_until_it_is_seen() {
    let mut doc = Document::from_html("changes.html", &long_page(100, AUTO));
    step(&mut doc, |_| {});
    let list = id(&doc, "list");
    let before = work(&doc);
    let p = id(&doc, "p80");
    let text = doc.tree().children(p).next().unwrap();
    let damage = step(&mut doc, |d| {
        d.set_text(text, "Other");
        d.set_attr(p, "style", Some("padding: 20px"));
    });
    assert_eq!((damage, work(&doc)), (Damage::None, before));
    let section = id(&doc, "s81");
    step(&mut doc, |d| {
        d.insert_html(section, None, "<p id=new>One <i>more</i></p>").unwrap();
        d.remove(id(d, "p82")).unwrap();
    });
    assert_eq!(work(&doc), before);
    let y = doc.element_rect(section).unwrap().y;
    step(&mut doc, |d| {
        d.scroll_to(list, (0.0, y - 100.0));
    });
    let h = doc.element_rect(p).unwrap().h;
    assert!(h > 40.0, "{h}");
    assert!(doc.element_rect(id(&doc, "new")).is_some());
    // The same at once with it coming into view.
    step(&mut doc, |d| {
        d.scroll_to(list, (0.0, 0.0));
        d.remove(id(d, "s0")).unwrap();
        d.insert_html(id(d, "s1"), None, "<p id=other>One</p>").unwrap();
        d.set_attr(id(d, "s2"), "style", Some("padding: 4px"));
    });
    assert!(doc.element_rect(id(&doc, "other")).is_some());
}

#[test]
fn hidden_content_is_left_out_wherever_it_is() {
    let mut doc = Document::from_html(
        "hidden.html",
        "<style>body { margin: 0; font-size: 14px } p { margin: 0 }
        .off { content-visibility: hidden } #keep { contain-intrinsic-height: auto 5px }</style>
        <div id=a><p>Some</p><button id=in>Press</button></div><div id=keep><p>One</p><p>Two</p></div><p id=after>After</p>",
    );
    step(&mut doc, |_| {});
    let [a, keep, after, button] = ["a", "keep", "after", "in"].map(|s| id(&doc, s));
    let (tall, y) = (doc.element_rect(keep).unwrap().h, doc.element_rect(after).unwrap().y);
    assert!(doc.is_focusable(button));
    step(&mut doc, |d| {
        d.set_class(a, "off", true);
        d.set_class(keep, "off", true);
    });
    assert_eq!(doc.element_rect(a).unwrap().h, 0.0);
    assert_eq!(doc.element_rect(keep).unwrap().h, tall, "as tall as it was");
    assert!(doc.element_rect(button).is_none() && !doc.is_focusable(button));
    assert!(!doc.focus(User::FIRST, Some(button), FocusFrom::Script).changed());
    step(&mut doc, |d| {
        d.set_class(a, "off", false);
        d.set_class(keep, "off", false);
    });
    assert_eq!(doc.element_rect(after).unwrap().y, y);
    assert!(doc.is_focusable(button));
}

/// An inline element has no content of its own to leave out, and an inline box is made again with its line.
#[test]
fn what_is_in_a_line_of_text_is_left_out_with_its_box_alone() {
    let mut doc = Document::from_html(
        "inline.html",
        "<style>body { margin: 0; font-size: 14px } .off { content-visibility: hidden } .auto { content-visibility: auto }
        #box { display: inline-block; contain-intrinsic-size: 30px 10px } #row { display: flex }</style>
        <p>Some <span id=span class=off>words <b id=b>here</b></span> and <span id=box>a box</span> in a line</p>
        <p id=auto>And <i id=i class=auto>more</i></p><div id=row><span id=item class=off>An item</span></div>",
    );
    step(&mut doc, |_| {});
    let text = |doc: &Document, s: &str| doc.tree().children(id(doc, s)).next().unwrap();
    for s in ["span", "b", "i", "item"] {
        let before = doc.element_rect(id(&doc, s)).unwrap_or_else(|| panic!("{s} is drawn"));
        let t = text(&doc, s);
        step(&mut doc, |d| {
            d.set_text(t, "quite a few other words ");
        });
        assert!(doc.element_rect(id(&doc, s)).unwrap().w > before.w, "{s}");
    }
    let inner = id(&doc, "box");
    for on in [true, false, true, false] {
        step(&mut doc, |d| {
            d.set_class(inner, "off", on);
        });
        let r = doc.element_rect(inner).unwrap();
        assert_eq!((r.w, r.h) == (30.0, 10.0), on, "{r:?}");
    }
}

/// A box that's been laid out keeps the size it had while its content is left out, and what's scrolled in it stays so.
#[test]
fn a_box_left_out_again_is_as_it_was() {
    let mut html = String::from(
        "<style>body { margin: 0; font-size: 14px } #list { height: 200px; overflow-y: auto }
        .s { content-visibility: auto; contain-intrinsic-height: 50px } .in { height: 80px; overflow-y: auto }</style><div id=list>",
    );
    for i in 0..40 {
        html += &format!("<div class=s id=s{i}><div class=in id=in{i}><div style='height: 300px'></div></div></div>");
    }
    let mut doc = Document::from_html("kept.html", &html);
    step(&mut doc, |_| {});
    let [list, s0, in0, s20] = ["list", "s0", "in0", "s20"].map(|s| id(&doc, s));
    step(&mut doc, |d| {
        d.scroll_to(in0, (0.0, 70.0));
    });
    step(&mut doc, |d| {
        d.scroll_to(list, (0.0, 1500.0));
    });
    step(&mut doc, |_| {});
    assert!(doc.element_rect(in0).is_none());
    assert_eq!(doc.element_rect(s0).unwrap().h, 80.0);
    assert_eq!(doc.scroll_offset(in0), (0.0, 70.0));
    assert_eq!(
        doc.element_rect(id(&doc, "s39")).unwrap().h,
        50.0,
        "a guess until it's seen"
    );
    step(&mut doc, |d| {
        d.set_class(s0, "s", false);
        d.set_attr(
            s20,
            "style",
            Some("content-visibility: hidden; contain-intrinsic-height: auto 7px"),
        );
    });
    assert!(doc.element_rect(in0).is_some());
    assert_eq!(doc.scroll_offset(in0), (0.0, 70.0));
}

#[test]
fn what_has_the_focus_is_laid_out_and_tab_reaches_what_is_left_out() {
    let mut doc = Document::from_html("focus.html", &long_page(100, AUTO));
    step(&mut doc, |_| {});
    let list = id(&doc, "list");
    let a = id(&doc, "a70");
    assert!(!shown(&doc, 70));
    step(&mut doc, |d| {
        assert!(d.focus(User::FIRST, Some(a), FocusFrom::Keyboard).changed());
        d.scroll_into_view(a);
    });
    let (r, view) = (doc.element_rect(a).unwrap(), doc.element_rect(list).unwrap());
    assert!(r.y >= view.y && r.bottom() <= view.bottom(), "{r:?} in {view:?}");
    // Tab goes on from there in order.
    step(&mut doc, |d| {
        assert_eq!(d.focus_next(User::FIRST, Toward::Next), d.element_by_id("a71"));
    });
    // Scrolled away from, it stays, alone.
    step(&mut doc, |d| {
        d.scroll_to(list, (0.0, 0.0));
    });
    step(&mut doc, |_| {});
    assert!(shown(&doc, 71) && !shown(&doc, 70) && !shown(&doc, 72));
    step(&mut doc, |d| {
        d.focus(User::FIRST, None, FocusFrom::Keyboard);
    });
    // Without the focus it goes when another section comes.
    step(&mut doc, |d| {
        d.scroll_to(list, (0.0, 200.0));
    });
    assert!(!shown(&doc, 71));
}

#[test]
fn boxes_moved_or_nested_are_shown_where_they_are_seen() {
    let mut doc = Document::from_html(
        "moved.html",
        "<style>body { margin: 0; font-size: 14px } p { margin: 0 } #port { position: relative; width: 400px; height: 200px; overflow: hidden }
        .auto { content-visibility: auto; contain-intrinsic-size: 100px 50px }
        .at { position: absolute; width: 100px; height: 50px } #world { position: relative } #far { left: 3000px; top: 0 } #near { left: 10px; top: 10px }
        #turned { left: -3000px; top: 0; transform: translate(3000px, 20px) } #deep { left: 10px; top: 5000px }
        #fixed { position: fixed; top: 10px; left: 10px }</style>
        <div id=port><div id=world>
        <div id=far class='at auto'><p id=pfar>Far</p></div><div id=near class='at auto'><p id=pnear>Near</p></div>
        <div id=turned class='at auto'><p id=pturned>Turned</p></div>
        <div id=deep class='at auto'><div class=auto><div class=auto><p id=pdeep>Deep</p></div></div></div>
        </div><div id=fixed class=auto><p id=pfixed>Fixed</p></div></div>",
    );
    step(&mut doc, |_| {});
    let seen = |doc: &Document| {
        ["pfar", "pnear", "pturned", "pdeep", "pfixed"].map(|s| doc.element_rect(id(doc, s)).is_some())
    };
    assert_eq!(seen(&doc), [false, true, true, false, true]);
    let world = id(&doc, "world");
    // A host pans the world: what comes into the port is laid out as it does, however deep.
    step(&mut doc, |d| {
        d.set_translate(world, Some((0.0, -4900.0)));
    });
    assert_eq!(seen(&doc), [false, false, false, true, true]);
    step(&mut doc, |d| {
        d.set_translate(world, Some((-2900.0, 0.0)));
    });
    assert_eq!(seen(&doc), [true, false, false, false, true]);
    step(&mut doc, |d| {
        d.set_translate(world, None);
    });
    assert_eq!(seen(&doc), [false, true, true, false, true]);
}

/// What the last look saw is where it was until it's laid out in its new place, and that's no reason to stop.
#[test]
fn what_is_moved_out_of_a_scrolling_list_is_looked_at_where_it_goes() {
    let posts: String = (1..=6)
        .map(|i| format!("<div id=p{i} class=post>Post {i}<br>more</div>"))
        .collect();
    let page = format!(
        "<style>.post {{ content-visibility: auto; contain-intrinsic-size: 40px }}
        .list {{ overflow: auto; height: 60px }}</style>
        <div id=done></div><p>Before <span id=line></span></p><div class=list>{posts}</div>"
    );
    for to in ["done", "line"] {
        let mut doc = Document::from_html("moved.html", &page);
        step(&mut doc, |_| {});
        let (post, to) = (id(&doc, "p6"), id(&doc, to));
        step(&mut doc, |d| d.move_node(post, to, None).unwrap());
        step(&mut doc, |_| {});
        // And back, to the start of the list, where it's seen.
        let first = id(&doc, "p1");
        let list = doc.tree().node(first).parent().unwrap();
        step(&mut doc, |d| d.move_node(post, list, Some(first)).unwrap());
    }
}

/// Whatever is done to a page, its live frame is what one made afresh would be.
#[test]
fn any_edits_and_scrolling_leave_a_frame_as_a_fresh_one() {
    // In a list, a grid, a flex column, columns of text, and a page the host scrolls, in and out of a list of its own.
    // Then in vertical lines, boxes in lines, and with what looks across sections or sticks, snaps, turns and casts.
    const KINDS: [&str; 14] = [
        "",
        "#list { display: grid; grid-template-columns: 1fr 1fr 1fr; gap: 4px }",
        "#list { display: flex; flex-direction: column } section { flex: none }",
        "#list { columns: 2 }",
        "#list { height: auto; overflow: visible }",
        "section { overflow: auto; max-height: 90px; margin: 5px 0; float: left; width: 45% }",
        "#list { writing-mode: vertical-rl; width: 300px; overflow: auto }",
        "#list { writing-mode: vertical-lr; direction: rtl; width: 300px; overflow: auto }",
        "section { display: inline-block; width: 30%; vertical-align: top }",
        "#list { scroll-snap-type: y mandatory } section { scroll-snap-align: start } h2 { position: sticky; top: 0 }",
        "section { transform: rotate(4deg) scale(0.9); box-shadow: 0 0 9px red; border: 2px solid; border-radius: 8px }",
        "#list { counter-reset: s } section { counter-increment: s } h2::before { content: counter(s) ' ' }",
        "section { container-type: inline-size; width: 50% } @container (min-width: 300px) { p { padding: 9px } }",
        "section:has(.tall) + section { padding: 12px } section:nth-child(3n) { position: relative; z-index: 1; left: 9px }",
    ];
    for seed in 0..28u64 {
        let kind = KINDS[seed as usize % KINDS.len()];
        let mut s = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
        let mut roll = move |n: usize| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s >> 20) as usize % n
        };
        let page = long_page(60, AUTO).replace("<div id=list>", "<div id=above></div><div id=other></div><style>#other { height: 60px; overflow: auto } .off { content-visibility: hidden } .tall { padding: 30px } .none { display: none } .plain { content-visibility: visible } KIND</style><div id=list>").replace("KIND", kind);
        let mut doc = Document::from_html("random.html", &page);
        step(&mut doc, |_| {});
        let list = id(&doc, "list");
        let mut made = 0;
        for _ in 0..60 {
            let edits = 1 + roll(3);
            step(&mut doc, |d| {
                for _ in 0..edits {
                    let sections: Vec<NodeId> = d.tree().children(list).collect();
                    let n = sections[roll(sections.len())];
                    let inside: Vec<NodeId> = d.tree().descendants(n).skip(1).collect();
                    match roll(11) {
                        0..=2 => {
                            let y = roll(4000) as f32;
                            let x = if kind.contains("vertical-rl") { -y } else { y };
                            d.scroll_to(list, if kind.contains("vertical") { (x, 0.0) } else { (0.0, y) });
                            d.set_page_scroll(0.0, if kind.contains("auto; overflow") { y } else { 0.0 });
                            d.take_page_shift();
                        }
                        3 => {
                            let class = ["off", "tall", "none", "plain"][roll(4)];
                            let on = roll(2) == 0;
                            d.set_class(n, class, on);
                        }
                        4 if !inside.is_empty() => {
                            let n = inside[roll(inside.len())];
                            if d.tree().element(n).is_none() {
                                d.set_text(n, "Another text of some length");
                            } else {
                                d.set_class(n, "tall", roll(2) == 0);
                            }
                        }
                        5 if sections.len() > 20 => d.remove(n).unwrap(),
                        6 => {
                            made += 1;
                            let html = format!("<section id=n{made}><p>New <button>one</button></p></section>");
                            d.insert_html(list, Some(n), &html).unwrap();
                        }
                        7 => {
                            d.insert_html(n, None, "<p>More</p>").unwrap();
                        }
                        // Out of the list, into another that scrolls or one that doesn't, or back from there.
                        8 if sections.len() > 20 => {
                            let to = id(d, ["above", "other"][roll(2)]);
                            d.move_node(n, to, None).unwrap();
                        }
                        9 => {
                            let from = id(d, ["above", "other"][roll(2)]);
                            let away: Vec<NodeId> = d.tree().children(from).collect();
                            if !away.is_empty() {
                                d.move_node(away[roll(away.len())], list, Some(n)).unwrap();
                            }
                        }
                        _ => {
                            let toward = if roll(2) == 0 { Toward::Previous } else { Toward::Next };
                            d.focus_next(User::FIRST, toward);
                        }
                    }
                }
            });
            // And little by little, where most updates needn't look for what came near: each that doesn't is checked.
            step(&mut doc, |d| {
                let by = roll(120) as f32 - 60.0;
                let sections: Vec<NodeId> = d.tree().children(list).collect();
                for n in [list, sections[roll(sections.len())]] {
                    let (x, y) = d.scroll_offset(n);
                    d.scroll_to(
                        n,
                        if kind.contains("vertical") {
                            (x + by, y)
                        } else {
                            (x, y + by)
                        },
                    );
                }
                let y = d.page_scroll().1;
                d.set_page_scroll(
                    0.0,
                    if kind.contains("auto; overflow") {
                        (y + by).max(0.0)
                    } else {
                        0.0
                    },
                );
            });
        }
    }
}

#[test]
fn a_screen_reader_hears_what_is_left_out_until_it_is_seen_but_not_what_is_hidden() {
    let mut doc = Document::from_html("access.html", &long_page(50, AUTO));
    step(&mut doc, |_| {});
    let link = id(&doc, "a40");
    let tree = doc.access_tree(User::FIRST);
    assert_eq!(
        tree.snapshot().matches("link \"More\"").count(),
        50,
        "{}",
        tree.snapshot()
    );
    // It can ask for one to be shown.
    step(&mut doc, |d| {
        d.access_action(User::FIRST, link, AccessAction::ScrollIntoView);
    });
    let (r, view) = (
        doc.element_rect(link).unwrap(),
        doc.element_rect(id(&doc, "list")).unwrap(),
    );
    assert!(r.y >= view.y && r.bottom() <= view.bottom(), "{r:?} in {view:?}");
    step(&mut doc, |d| {
        d.set_attr(id(d, "s40"), "style", Some("content-visibility: hidden"));
    });
    let tree = doc.access_tree(User::FIRST);
    assert_eq!(tree.snapshot().matches("link \"More\"").count(), 49);
}

/// What's selected is laid out from end to end, so that it's copied whole.
#[test]
fn a_selection_keeps_what_it_covers() {
    let css = "<style>p { user-select: text }</style>";
    let mut doc = Document::from_html("select.html", &(css.to_owned() + &long_page(60, AUTO)));
    step(&mut doc, |_| {});
    let list = id(&doc, "list");
    let at = |doc: &Document, i: usize| {
        let r = doc.element_rect(id(doc, &format!("p{i}"))).unwrap();
        Pointer::mouse(r.x + 1.0, r.y + 4.0)
    };
    let p = at(&doc, 1);
    step(&mut doc, |d| {
        d.input(
            User::FIRST,
            Input::PointerDown {
                pointer: p,
                button: Button::Primary,
            },
        );
        d.input(User::FIRST, Input::PointerMove(Pointer::mouse(p.x + 40.0, p.y)));
        d.scroll_to(list, (0.0, 60.0 * 30.0));
    });
    let p = at(&doc, 31);
    step(&mut doc, |d| {
        d.input(User::FIRST, Input::PointerMove(p));
        d.input(
            User::FIRST,
            Input::PointerUp {
                pointer: p,
                button: Button::Primary,
            },
        );
    });
    step(&mut doc, |_| {});
    let text = doc.page_selection(User::FIRST).expect("a selection");
    assert_eq!(text.matches("words").count(), 30, "{text}");
    step(&mut doc, |d| {
        d.scroll_to(list, (0.0, 0.0));
    });
    assert_eq!(doc.page_selection(User::FIRST), Some(text));
}

/// Ctrl+A selects what's left out too, which a copy then has, until something else is selected.
#[test]
fn selecting_the_whole_page_selects_what_is_left_out() {
    let css = "<style>p { user-select: text }</style>";
    let mut doc = Document::from_html("all.html", &(css.to_owned() + &long_page(60, AUTO)));
    step(&mut doc, |_| {});
    step(&mut doc, |d| {
        d.key_down(User::FIRST, Key::SelectAll, Modifiers::NONE);
    });
    let words = |doc: &Document| {
        doc.page_selection(User::FIRST)
            .map_or(0, |t| t.matches("words").count())
    };
    assert_eq!(words(&doc), 60);
    let list = id(&doc, "list");
    step(&mut doc, |d| {
        d.scroll_to(list, (0.0, 1500.0));
    });
    assert_eq!(words(&doc), 60);
    // A click selects nothing: the page is left out again.
    let r = doc.element_rect(list).unwrap();
    let pointer = Pointer::mouse(r.x + 200.0, r.y + 5.0);
    let button = Button::Primary;
    step(&mut doc, |d| {
        d.input(User::FIRST, Input::PointerDown { pointer, button });
        d.input(User::FIRST, Input::PointerUp { pointer, button });
    });
    step(&mut doc, |_| {});
    assert_eq!(words(&doc), 0);
    assert!(work(&doc).1 < 60, "{:?}", work(&doc));
}

/// Sections with no guess at their height all start in view: the page says so once, where a guess would help.
#[test]
fn sections_whose_height_nothing_guesses_are_told_of() {
    let codes = |css: &str, wrap: &str| {
        let html = format!(
            "<style>.s {{ content-visibility: auto; {css} }}</style><div style='margin: 0; {wrap}'><p>One</p>
            <p class='s' id='a'>Two</p> <p class='s'>Three</p><p class='s'>Four</p></div>"
        );
        let mut doc = Document::from_html("guess.html", &html);
        doc.update(viewport());
        let found = doc.current().unwrap().diagnostics.clone();
        assert!(
            found
                .iter()
                .all(|d| d.code == "no-size-guess" && d.message.contains("#a")),
            "{found:?}"
        );
        found.len()
    };
    assert_eq!(codes("", ""), 1);
    assert_eq!(codes("contain-intrinsic-size: auto none", ""), 1);
    for css in [
        "contain-intrinsic-size: 40px",
        "contain-intrinsic-height: auto 40px",
        "height: 40px",
        "min-height: 40px",
    ] {
        assert_eq!(codes(css, ""), 0, "{css}");
    }
    assert_eq!(codes("", "display: grid; grid-auto-rows: 40px"), 0);
}

/// Sections of what Ruin lays out in ways of its own (tables, columns, floats with shapes, scroll buttons, vertical
/// text) go out and come back as a page made afresh has them, and as others beside them change.
#[test]
fn sections_of_every_kind_of_layout_come_back_as_they_were() {
    let kinds = [
        "<table><caption>Of <i>it</i></caption><tr><td>One<td rowspan=2>Two</tr><tr><td><b>Three</b></table>",
        "<div class=cols><p>Some words that go on for more than one column of it do.</p><p>And more</p></div>",
        "<div class=float></div><p>Words that go around what floats, on as many lines as they need to.</p>",
        "<div class=carousel><p>1</p><p>2</p></div>",
        "<div class=tall>Down the page</div>",
        "<ul><li>One</li><li><div class=pinned></div></li></ul>",
        "<div class=ruled><p>a</p><p>b</p><p>c</p></div>",
    ];
    let sections: String = (0..70)
        .map(|i| {
            format!(
                "<section id=s{i}><p id=p{i}>{i}</p>{}</section>",
                kinds[i % kinds.len()]
            )
        })
        .collect();
    let html = format!(
        "<style>body {{ margin: 0; font-size: 14px }} p {{ margin: 0 }} section {{ {AUTO}; position: relative }}
        #list {{ height: 200px; overflow-y: auto }} table {{ border-collapse: collapse }} td {{ border: 1px solid }}
        .cols {{ columns: 2; column-rule: 1px solid }} .tall {{ writing-mode: vertical-rl }}
        .float {{ float: left; width: 40px; height: 40px; shape-outside: circle() }}
        .carousel {{ display: flex; overflow-x: auto; width: 120px; height: 40px; scroll-snap-type: x mandatory }}
        .carousel p {{ flex: none; width: 120px; scroll-snap-align: start }}
        .carousel::scroll-button(right) {{ content: '>' }}
        .pinned {{ position: absolute; right: 0; top: 0; width: 9px; height: 9px }}
        .ruled {{ display: grid; grid-template-columns: 1fr 1fr; gap: 6px; column-rule: 2px solid; row-rule: 1px solid }}
        </style><div id=list>{sections}</div>"
    );
    let mut doc = Document::from_html("kinds.html", &html);
    step(&mut doc, |_| {});
    let list = id(&doc, "list");
    assert!(shown(&doc, 0) && !shown(&doc, 60));
    for (i, y) in [0, 300, 900, 1500, 1200, 600, 0, 4000, 2500, 0].into_iter().enumerate() {
        step(&mut doc, |d| {
            d.scroll_to(list, (0.0, y as f32));
        });
        let (gone, new) = (id(&doc, &format!("s{}", 10 + i)), id(&doc, &format!("s{i}")));
        step(&mut doc, |d| {
            d.remove(gone).unwrap();
            d.insert_html(new, None, "<table><tr><td>New</table>").unwrap();
        });
    }
}

/// Size containment does nothing to a table or its rows and cells, so what's in them is laid out whatever their
/// `content-visibility`. A caption's may be left out.
#[test]
fn parts_of_a_table_are_always_laid_out() {
    let html = "<style>.h { content-visibility: hidden }</style>
        <table class=h><caption id=caption class=h><p id=named></p></caption>
        <tbody class=h><tr class=h><td id=cell class=h><p id=held></p></table>";
    let mut doc = Document::from_html("table.html", html);
    step(&mut doc, |_| {});
    for (name, laid_out) in [("caption", true), ("cell", true), ("held", true), ("named", false)] {
        assert_eq!(doc.element_rect(id(&doc, name)).is_some(), laid_out, "{name}");
    }
}

/// A card that's left out goes elsewhere, and what comes near the view as it goes is laid out in the same update: what
/// that says changed is all that did, in a list of any height.
#[test]
fn a_card_moves_as_what_is_after_it_comes_near() {
    const PAGE: &str = "<style>#list { height: 210px; overflow: auto } .post { content-visibility: auto }</style>
        <div id='list'><p>Today</p><div><div>Two posts, and a longer line of words that wraps when it is narrow</div> more </div>\
        <div class='post'><button id='to'>Pinned</button><section id='card' class='post'><p>A card</p></section><p>End</p></div><button>
        <section class='post'></section></button></div>";
    let view = Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    };
    for height in 150..340 {
        let mut doc = Document::from_html("card.html", &PAGE.replace("210px", &format!("{height}px")));
        let (mut mirror, mut delta) = (Mirror::new(), FrameDelta::default());
        let mut follow = |doc: &mut Document| {
            let damage = doc.update(view);
            doc.record_delta(&damage, 1.0, &mut delta);
            mirror.apply(&delta);
            let live = &doc.current().unwrap().display_list;
            assert_eq!(&mirror.list, live, "{height}px: {damage:?}");
        };
        follow(&mut doc);
        let (card, to) = (id(&doc, "card"), id(&doc, "to"));
        doc.move_node(card, to, None).unwrap();
        follow(&mut doc);
    }
}

/// A box that starts leaving its content out as it becomes another kind of box goes where that kind does: into the line
/// of text around it.
#[test]
fn a_box_in_a_line_starts_and_stops_leaving_its_content_out() {
    let page = "<style>.x { content-visibility: auto; display: inline-block }</style>
        <div id='list'><li>some words <section id='x'>more words in it</section> text</li></div>";
    let mut doc = Document::from_html("toggled.html", page);
    doc.update(viewport());
    let x = id(&doc, "x");
    for on in [true, false, true] {
        step(&mut doc, |d| _ = d.set_class(x, "x", on));
    }
}

/// Boxes that leave their content out in others that do, moved into each other and made other kinds of boxes at random:
/// the live frame is what one made afresh would be, and a renderer that follows what each update says changed has it.
#[test]
fn nested_boxes_left_out_go_anywhere() {
    const CSS: &str = "body { margin: 0 } #list { overflow: auto } .auto { content-visibility: auto }
        .off { content-visibility: hidden } .in { display: inline-block } .left { float: left } .row { display: flex }
        .none { display: none } .tall { padding: 30px } .out { position: absolute } .edge { border: 1px solid red }";
    const CLASSES: [&str; 9] = ["auto", "auto", "off", "in", "left", "row", "none", "tall", "edge"];
    let mut following = 0;
    for seed in 0..40u64 {
        let mut s = (seed + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
        let mut roll = move |n: usize| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s >> 20) as usize % n
        };
        let boxes: String = (0..12)
            .map(|k| {
                let class = if k % 3 == 0 { "" } else { "auto edge" };
                let inside = format!("<div class='{class}' id=b{k}b>in <b>it</b><p>{k}</p></div>");
                format!("<div class='auto' id=b{k}a>some words {k} {inside} after</div>")
            })
            .collect();
        let height = 150 + roll(190);
        let html = format!("<style>{CSS}</style><div id=list style='height: {height}px'>{boxes}</div>");
        let mut doc = Document::from_html("nested.html", &html);
        let (mut mirror, mut delta) = (Mirror::new(), FrameDelta::default());
        let ids: Vec<NodeId> = (0..12)
            .flat_map(|k| ["a", "b"].map(|part| id(&doc, &format!("b{k}{part}"))))
            .collect();
        for round in 0..30 {
            let damage = step(&mut doc, |d| {
                for _ in 0..usize::from(round > 0) * (1 + roll(2)) {
                    let n = ids[roll(ids.len())];
                    match roll(4) {
                        0 => {
                            d.set_class(n, CLASSES[roll(CLASSES.len())], roll(3) > 0);
                        }
                        1 | 2 => {
                            let to = ids[roll(ids.len())];
                            // Not into itself.
                            _ = d.move_node(n, to, None);
                        }
                        _ => {
                            d.scroll_to(id(d, "list"), (0.0, roll(900) as f32));
                        }
                    }
                }
            });
            following += usize::from(matches!(damage, Damage::Splice(_)));
            doc.record_delta(&damage, 1.0, &mut delta);
            mirror.apply(&delta);
            let live = &doc.current().unwrap().display_list;
            assert_eq!(&mirror.list, live, "seed {seed}, round {round}: {damage:?}");
        }
    }
    assert!(following > 100, "{following} updates were followed command by command");
}
