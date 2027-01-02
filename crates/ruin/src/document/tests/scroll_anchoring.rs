use super::*;

/// Scrolled to the end of rows guessed to be shorter than they are, a view shows the last one at once: in a list, and
/// on a page its host scrolls. Rows added after don't move it.
#[test]
fn the_end_of_rows_not_laid_out_yet_is_the_last_row() {
    for paged in [false, true] {
        let rows: String = (0..80)
            .map(|i| format!("<div class=r id=r{i}><p>{i}</p></div>"))
            .collect();
        let list = if paged {
            ""
        } else {
            "#list { height: 300px; overflow-y: auto }"
        };
        let mut doc = Document::from_html(
            "end.html",
            &format!(
                "<style>body, p {{ margin: 0 }} p {{ height: 150px }} {list}
                .r {{ content-visibility: auto; contain-intrinsic-size: 40px }}</style><div id=list>{rows}</div>"
            ),
        );
        let view = Viewport {
            width: 400.0,
            height: 300.0,
            auto_height: paged,
        };
        doc.set_page_scroll(0.0, 0.0);
        doc.take_page_shift();
        doc.update(view);
        let list = doc.element_by_id("list").unwrap();
        let mut scroll = 0.0;
        // Where row `s` ends in the view.
        let bottom = |doc: &Document, s: &str, scroll: f32| {
            let r = doc.element_rect(doc.element_by_id(s).unwrap()).unwrap();
            r.bottom() - if paged { scroll } else { 0.0 }
        };
        if paged {
            scroll = doc.current().unwrap().layout.size.1 - 300.0;
            doc.set_page_scroll(0.0, scroll);
        } else {
            doc.scroll_to(list, (0.0, 1e6));
        }
        doc.update(view);
        scroll += doc.take_page_shift();
        assert_eq!(doc.page_scroll().1, scroll);
        assert!(
            (bottom(&doc, "r79", scroll) - 300.0).abs() < 1.0,
            "paged {paged}: {}",
            bottom(&doc, "r79", scroll)
        );
        doc.set_page_scroll(0.0, scroll);
        doc.update(view);
        assert_eq!(doc.take_page_shift(), 0.0);
        doc.insert_html(list, None, "<p>Another</p>").unwrap();
        doc.update(view);
        assert!((bottom(&doc, "r79", scroll) - 300.0).abs() < 1.0, "paged {paged}");
    }
}

const LIST: &str = "<style>body { margin: 0; font-size: 14px } #list { height: 200px; overflow-y: auto; margin-top: 10px }
    .row { height: 30px } .tall { height: 50px } .none { overflow-anchor: none }</style>
    <div id=list><div id=top></div><div class=row id=r0>0</div><div class=row id=r1>1</div><div class=row id=r2>2</div>
    <div id=group><div class=row id=r3>3</div><div class=row id=r4>4</div><div class=row id=r5>5</div><div class=row id=r6>6</div>
    <div class=row id=r7>7</div><div class=row id=r8>8</div><div class=row id=r9>9</div><div class=row id=r10>10</div></div>
    <div class=row id=r11>11</div><div class=row id=r12>12</div><div class=row id=r13>13</div></div>";

fn id(doc: &Document, s: &str) -> NodeId {
    doc.element_by_id(s).unwrap_or_else(|| panic!("no {s}"))
}

fn y(doc: &Document, s: &str) -> f32 {
    doc.element_rect(id(doc, s))
        .unwrap_or_else(|| panic!("{s} isn't laid out"))
        .y
}

#[test]
fn what_is_in_view_stays_as_what_is_above_it_changes_size() {
    let mut doc = Document::from_html("anchor.html", LIST);
    step(&mut doc, |_| {});
    let [list, top, r1, r4, r5] = ["list", "top", "r1", "r4", "r5"].map(|s| id(&doc, s));
    // At its start, what's added there shows.
    step(&mut doc, |d| {
        d.insert_html(top, None, "<div class=row id=n0>new</div>").unwrap();
    });
    assert_eq!((doc.scroll_offset(list), y(&doc, "n0")), ((0.0, 0.0), 10.0));
    step(&mut doc, |d| {
        d.scroll_to(list, (0.0, 140.0));
    });
    // Its view starts in the middle of r3: r4, whole in it, stays.
    let at = y(&doc, "r4");
    let changes: [&dyn Fn(&mut Document); 5] = [
        &|d| {
            d.insert_html(top, None, "<div class=row>new</div><p>more</p>").unwrap();
        },
        &|d| {
            d.set_class(r1, "tall", true);
        },
        &|d| {
            d.remove(d.element_by_id("n0").unwrap()).unwrap();
        },
        // What's under it, or in view under what stays, moves as it does.
        &|d| {
            d.set_class(r5, "tall", true);
        },
        &|d| {
            d.set_class(r1, "tall", false);
            d.remove(d.element_by_id("r0").unwrap()).unwrap();
        },
    ];
    for (i, change) in changes.iter().enumerate() {
        step(&mut doc, change);
        assert_eq!(y(&doc, "r4"), at, "after change {i}");
    }
    // The anchor taken away, what's before it, partly in view, stays, and what's after moves up.
    let (before, after) = (y(&doc, "r3"), y(&doc, "r6"));
    assert!(before < 10.0);
    step(&mut doc, |d| {
        d.remove(r4).unwrap();
        d.set_class(r1, "tall", true);
    });
    assert_eq!((y(&doc, "r3"), y(&doc, "r6")), (before, after - 30.0));
}

/// A scroll after a change to the page is to a place in the page as the change has it, as a browser lays it out first:
/// it isn't moved from there. One before the change is moved with what it showed.
#[test]
fn a_scroll_told_after_a_change_is_where_it_was_told() {
    let mut doc = Document::from_html("told.html", LIST);
    step(&mut doc, |_| {});
    let (list, top) = (id(&doc, "list"), id(&doc, "top"));
    let grow = |d: &mut Document| {
        let first = d.tree().children(top).next();
        d.insert_html(top, first, "<div class=row>New</div>").unwrap();
    };
    step(&mut doc, |d| {
        grow(d);
        d.scroll_to(list, (0.0, 65.0));
    });
    assert_eq!(doc.scroll_offset(list).1, 65.0);
    for k in 1..4 {
        step(&mut doc, |d| {
            d.scroll_to(list, (0.0, 65.0 + k as f32));
            grow(d);
        });
        assert_eq!(doc.scroll_offset(list).1, 95.0 + k as f32);
    }
}

#[test]
fn a_page_keeps_scroll_anchoring_from_what_it_says_to() {
    let mut doc = Document::from_html("none.html", LIST);
    step(&mut doc, |_| {});
    let [list, top, group, r4, r11] = ["list", "top", "group", "r4", "r11"].map(|s| id(&doc, s));
    step(&mut doc, |d| {
        d.set_class(list, "none", true);
        d.scroll_to(list, (0.0, 110.0));
    });
    let grow = |doc: &mut Document| {
        step(doc, |d| {
            d.insert_html(top, None, "<div class=row>new</div>").unwrap();
        });
    };
    let at = y(&doc, "r4");
    grow(&mut doc);
    assert_eq!((y(&doc, "r4"), doc.scroll_offset(list).1), (at + 30.0, 110.0));
    // One kept out of it, and all it holds, leaves it to what's after.
    step(&mut doc, |d| {
        d.set_class(list, "none", false);
        d.set_class(group, "none", true);
        d.scroll_to(list, (0.0, 240.0));
    });
    let below = y(&doc, "r11");
    step(&mut doc, |d| {
        d.set_attr(r4, "style", Some("height: 47px"));
    });
    assert_eq!(y(&doc, "r11"), below);
    // What the page itself moved moves.
    step(&mut doc, |d| {
        d.set_class(group, "none", false);
        d.scroll_to(list, (0.0, 130.0));
    });
    let offset = doc.scroll_offset(list);
    step(&mut doc, |d| {
        d.set_attr(group, "style", Some("padding-top: 9px"));
        d.set_attr(r11, "style", Some("margin-top: 9px"));
    });
    assert_eq!(doc.scroll_offset(list), offset);
}

/// A list whose rows are guessed at 40 pixels and are anything from 20 to 200 is scrolled up a wheel's notch at a time:
/// each moves by as much and no more, though what's above comes out another size than it was guessed.
#[test]
fn scrolling_up_to_content_of_unknown_size_does_not_jump() {
    let mut worst = Vec::new();
    for anchor in ["auto", "none"] {
        let mut html = format!(
            "<style>body {{ margin: 0; font-size: 14px }} #list {{ height: 300px; overflow-y: auto; overflow-anchor: {anchor} }}
            .r {{ content-visibility: auto; contain-intrinsic-size: 40px }}</style><div id=list>"
        );
        for i in 0..300 {
            html += &format!(
                "<div class=r id=r{i}><div style='height: {}px'>{i}</div></div>",
                20 + i * 37 % 180
            );
        }
        let mut doc = Document::from_html("rows.html", &html);
        step(&mut doc, |_| {});
        let list = id(&doc, "list");
        step(&mut doc, |d| {
            d.scroll_to(list, (0.0, 6000.0));
        });
        let mut jumped = 0.0f32;
        for _ in 0..60 {
            let seen = doc.hit_test(5.0, 150.0).unwrap();
            let before = doc.element_rect(seen).unwrap().y;
            step(&mut doc, |d| {
                d.scroll_by(list, (0.0, -53.0));
            });
            let now = doc.element_rect(seen).unwrap().y;
            jumped = jumped.max((now - before - 53.0).abs());
        }
        worst.push(jumped);
    }
    println!("the most a notch jumped: {} anchored, {} not", worst[0], worst[1]);
    assert!(worst[0] < 0.01, "{worst:?}");
    assert!(worst[1] > 50.0, "{worst:?}: the page is one it would jump on");
}

#[test]
fn a_host_that_scrolls_the_page_is_told_how_much_further() {
    let html = LIST.replace("height: 200px; overflow-y: auto; ", "");
    let mut doc = Document::from_html("page.html", &(html + "<div style='height: 2000px'></div>"));
    let top = |doc: &Document| y(doc, "r5") - doc.page_scroll().1;
    step(&mut doc, |d| d.set_page_scroll(0.0, 125.0));
    let was = top(&doc);
    let grow = |doc: &mut Document| {
        step(doc, |d| {
            d.insert_html(id(d, "top"), None, "<div class=row>new</div>").unwrap();
        });
    };
    // One that never asked scrolls as it did.
    grow(&mut doc);
    assert_eq!((top(&doc), doc.page_scroll().1), (was + 30.0, 125.0));
    assert_eq!(doc.take_page_shift(), 0.0);
    let was = top(&doc);
    grow(&mut doc);
    assert_eq!((top(&doc), doc.page_scroll().1), (was, 155.0));
    assert_eq!(doc.take_page_shift(), 30.0);
    assert_eq!(doc.take_page_shift(), 0.0);
    step(&mut doc, |d| d.set_page_scroll(0.0, 155.0));
    assert_eq!(top(&doc), was);
}

#[test]
fn a_glide_ends_where_it_was_going_over_what_moved() {
    let html = LIST.replace("overflow-y: auto", "overflow-y: auto; scroll-behavior: smooth");
    let mut doc = Document::from_html("glide.html", &html);
    step(&mut doc, |_| {});
    let list = id(&doc, "list");
    step(&mut doc, |d| {
        d.scroll_to(list, (0.0, 150.0));
    });
    step(&mut doc, |d| d.set_time(0.2));
    assert!(doc.scroll_offset(list).1 > 10.0);
    step(&mut doc, |d| {
        d.insert_html(id(d, "top"), None, "<div class=row>new</div>").unwrap();
    });
    for t in 1..20 {
        step(&mut doc, |d| d.set_time(0.2 + f64::from(t) * 0.1));
    }
    assert_eq!(doc.scroll_offset(list).1, 180.0);
}

/// Content 400 tall under `#before`, which grows 50 as `class` goes on `#holder`, in a list and as `of` is given it. How
/// much further the list is scrolled.
fn shifts(of: &str, style: &str) -> f32 {
    let mut doc = Document::from_html(
        "shifts.html",
        &format!(
            "<style>body {{ margin: 0 }} #list {{ height: 300px; overflow: auto; display: grid; row-gap: 0 }}
            #holder {{ position: relative }} #before {{ height: 100px }} .taller {{ height: 150px !important }}
            .r {{ height: 100px }} #last {{ height: 1000px }} .x {{ {style} }}</style>
            <div id='list'><div id='holder'><div id='header'></div><div id='before'></div>
            <div class='r'></div><div class='r' id='anchor'></div><div class='r'></div></div><div id='last'></div></div>"
        ),
    );
    step(&mut doc, |_| {});
    let list = id(&doc, "list");
    step(&mut doc, |d| _ = d.scroll_to(list, (0.0, 150.0)));
    let (of, before) = (id(&doc, of), id(&doc, "before"));
    step(&mut doc, |d| {
        _ = d.set_class(of, "x", true);
        _ = d.set_class(before, "taller", true);
    });
    doc.scroll_offset(list).1 - 150.0
}

/// web-platform-tests' `css-scroll-anchoring/ancestor-change-heuristic.html` and `position-change-heuristic.html`.
#[test]
fn only_what_moves_the_anchor_itself_lets_it_go() {
    for style in [
        "padding-top: 20px",
        "margin-right: 20px",
        "max-width: 100px",
        "min-height: 800px",
        "position: static !important",
        "left: 20px",
        "transform: matrix(1, 0, 0, 1, 50, 50)",
    ] {
        assert_eq!(shifts("holder", style), 0.0, "{style}");
    }
    for style in [
        "color: red",
        "font-size: 200%",
        "box-shadow: 10px 10px 10px gray",
        "opacity: 0.5",
        "z-index: -1",
    ] {
        assert_eq!(shifts("holder", style), 50.0, "{style}");
        assert_eq!(shifts("list", style), 50.0, "{style}");
    }
    assert_eq!(shifts("list", "row-gap: 20px"), 50.0);
    // Something else that leaves the flow moves what's in view, as the page means it to, but one that's only moved doesn't.
    assert_eq!(shifts("header", "position: absolute"), 0.0);
    assert_eq!(shifts("header", "position: relative"), 50.0);
}
