use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};

#[test]
fn geometry_changes_patch_in_place() {
    let mut rows = String::new();
    for i in 0..20 {
        rows.push_str(&format!(
            r#"<div class="row"><span>row {i}</span><span class="value" id="v{i}">{i}.0</span></div>"#
        ));
    }
    let html = format!(
        r#"<html><head><style>
        body {{ margin: 0; font-size: 14px }}
        .row {{ display: flex; justify-content: space-between; padding: 2px; border-bottom: 1px solid #ddd }}
        .value {{ background: #eef; padding: 0 4px }}
        .pad {{ padding: 10px }}
    </style></head><body>{rows}</body></html>"#
    );
    let mut doc = Document::from_html("rows.html", &html);
    assert_eq!(doc.update(viewport()), Damage::Full);
    let value = |d: &Document, i: usize| d.tree().children(d.element_by_id(&format!("v{i}")).unwrap()).next();
    // A live number that gets wider moves its own box and text, and nothing else.
    for (i, t) in [(15, "1234.5"), (15, "7"), (3, "99.99"), (3, "-0.25")] {
        let n = value(&doc, i).unwrap();
        let d = step(&mut doc, |d| _ = d.set_text(n, t));
        assert!(matches!(d, Damage::Paint(_)), "{t}: {d:?}");
    }
    // A row near the bottom that grows pushes down the few after it (the page, shorter than the viewport,
    // keeps its size: a page that changes size is built again).
    let row = doc.tree().node(doc.element_by_id("v17").unwrap()).parent().unwrap();
    let d = step(&mut doc, |d| _ = d.set_class(row, "pad", true));
    assert!(matches!(d, Damage::Paint(_)), "{d:?}");
    // One near the top moves most of the page, but each row is a group: the rows after it only change the
    // transform they're drawn through, one command each (the first joins the grown row's range across the
    // end of its group).
    let row = doc.tree().node(doc.element_by_id("v1").unwrap()).parent().unwrap();
    let d = step(&mut doc, |d| _ = d.set_class(row, "pad", true));
    let Damage::Paint(ranges) = &d else { panic!("{d:?}") };
    assert_eq!(ranges.len(), 18, "{d:?}");
    assert!(ranges[1..].iter().all(|r| r.len() == 1), "{d:?}");
    let cmds = &doc.current().unwrap().display_list.cmds;
    assert!(
        ranges[1..]
            .iter()
            .all(|r| matches!(cmds[r.start], Cmd::PushTransform(_))),
        "{d:?}"
    );
}

/// A paragraph that draws nothing isn't drawn again when it moves or resizes; one restyled in the same update
/// to draw something is, and one restyled to draw nothing again is left alone after.
#[test]
fn inert_boxes_skip_moves_but_not_restyles() {
    let html = r#"<html><head><style>
        body { margin: 0; font-size: 12px }
        .card { padding: 4px; border: 1px solid #ccc }
        .on { background: #fdd; border: 1px solid red }
        .hidden { visibility: hidden }
    </style></head><body><div class="card"><p id="p">One</p><p>Two</p></div></body></html>"#;
    let mut doc = Document::from_html("inert.html", html);
    let v = |w| Viewport {
        width: w,
        height: 300.0,
        auto_height: false,
    };
    doc.update(v(400.0));
    let p = doc.element_by_id("p").unwrap();
    let steps = [
        (380.0, None),
        (360.0, Some(("on", true))),
        (340.0, None),
        (330.0, Some(("hidden", true))),
        (320.0, None),
        (310.0, Some(("hidden", false))),
        (300.0, Some(("on", false))),
        (290.0, None),
    ];
    for (w, class) in steps {
        if let Some((class, on)) = class {
            doc.set_class(p, class, on);
        }
        let d = doc.update(v(w));
        let live = doc.current().unwrap().display_list.clone();
        let fresh = doc.frame(v(w)).display_list;
        assert_eq!(live, fresh, "{w}: {d:?}");
        if class.is_none() {
            assert!(matches!(d, Damage::Paint(_)), "{w}: {d:?}");
        }
    }
}

/// Cards that reflow as the window resizes are groups: each one that moves has its transform rewritten, and
/// what's in it (its text, its button) is left as it was.
#[test]
fn resized_cards_move_their_groups() {
    let mut cards = String::new();
    for i in 0..12 {
        cards.push_str(&format!(
            r#"<div class="card"><p>Card {i}</p><p class="n">{i}.5 ms</p><button>Open</button></div>"#
        ));
    }
    let html = format!(
        r#"<html><head><style>
        body {{ margin: 0; font-size: 14px }}
        .grid {{ display: flex; flex-wrap: wrap; justify-content: center; gap: 8px }}
        .card {{ width: 150px; padding: 6px; background: #eee; border: 1px solid #ccc; border-radius: 4px }}
        .card p {{ margin: 0 }}
    </style></head><body><div class="grid">{cards}</div></body></html>"#
    );
    let mut doc = Document::from_html("cards.html", &html);
    assert_eq!(doc.update(viewport()), Damage::Full);
    // Centered, the cards move by whole pixels as the width changes by even ones, so only their transforms
    // change; the rows they wrap into change at 700.
    for width in [780.0, 760.0, 700.0, 800.0] {
        let v = Viewport { width, ..viewport() };
        let d = doc.update(v);
        let live = doc.current().unwrap().display_list.clone();
        assert_eq!(live, doc.frame(v).display_list, "at {width}: {d:?}");
        let Damage::Paint(ranges) = &d else {
            panic!("at {width}: {d:?}")
        };
        let changed: Vec<&Cmd> = ranges.iter().flat_map(|r| &live.cmds[r.clone()]).collect();
        assert!(!changed.is_empty(), "at {width}");
        assert!(
            changed.iter().all(|c| matches!(c, Cmd::PushTransform(_))),
            "at {width}: {changed:?}"
        );
    }
}

/// A patch that redraws a run with more glyphs than its room puts them after the list's others, with room to
/// grow, leaving the old ones in no run: when enough are, the list is built again, without them. A run that
/// changes in number inside its room stays where it is.
#[test]
fn patches_leave_few_glyphs_in_no_run() {
    let html = r#"<html><head><style>
        body { margin: 0; font-size: 10px } p { white-space: nowrap; margin: 0 }
    </style></head><body><p id="t">x</p><p>Still</p></body></html>"#;
    let mut doc = Document::from_html("dead.html", html);
    doc.update(viewport());
    let t = doc.tree().children(doc.element_by_id("t").unwrap()).next().unwrap();
    let (mut patched, mut built) = (0, 0);
    let mut most = 0;
    for i in 0..80 {
        let text = "y".repeat(300 + i % 2);
        match step(&mut doc, |d| _ = d.set_text(t, &text)) {
            Damage::Paint(_) => patched += 1,
            Damage::Full | Damage::Splice(_) => built += 1,
            Damage::None => panic!("{i}: unchanged"),
        }
        most = most.max(doc.current().unwrap().display_list.glyphs.len());
    }
    assert!(patched == 80 && built == 0, "{patched} patched, {built} built");
    assert!(most < 1_000, "{most} glyphs at most");
    // Growing past its room again and again, it leaves enough behind to be built again.
    (patched, built, most) = (0, 0, 0);
    for i in 0..60 {
        let text = "y".repeat(400 + 200 * i);
        match step(&mut doc, |d| _ = d.set_text(t, &text)) {
            Damage::Paint(_) => patched += 1,
            Damage::Full | Damage::Splice(_) => built += 1,
            Damage::None => panic!("{i}: unchanged"),
        }
        most = most.max(doc.current().unwrap().display_list.glyphs.len());
    }
    assert!(patched > 40 && built >= 1, "{patched} patched, {built} built");
    assert!(most < 40_000, "{most} glyphs at most");
}

#[test]
fn live_numbers_match_a_fresh_frame() {
    let mut html = String::from(
        r#"<html><head><style>
        .grid { display: grid; grid-template-columns: repeat(5, 1fr); gap: 2px 8px; padding: 8px }
        .n { text-align: right }
        </style></head><body><div class="grid">"#,
    );
    for i in 0..20 {
        html += &format!(r#"<span class="n">{i}.00</span>"#);
    }
    html += "</div></body></html>";
    let mut doc = Document::from_html("numbers.html", &html);
    doc.update(viewport());
    let span = doc.atoms.get("span").unwrap();
    let texts: Vec<NodeId> = doc
        .tree()
        .descendants(doc.tree().root())
        .filter(|&n| doc.tree().element(n).is_some_and(|e| e.tag == span))
        .map(|n| doc.tree().children(n).next().unwrap())
        .collect();
    // Every number changes every frame; they move nothing, but for the wide one, which widens its column.
    for frame in 1..6 {
        let d = step(&mut doc, |d| {
            for (k, &t) in texts.iter().enumerate() {
                let v = ((k * 7919 + frame * 104_729) % 100_000) as f64 / 100.0;
                let text = if frame == 3 && k == 7 {
                    "a wide 123456789012345678901234567890".to_string()
                } else {
                    format!("{v:.2}")
                };
                d.set_text(t, &text);
            }
        });
        assert!(
            matches!(d, Damage::Paint(_)) || frame == 3 || frame == 4,
            "frame {frame}: {d:?}"
        );
    }
}

#[test]
fn layout_updates_match_a_fresh_frame() {
    // On a page of automatic height, and of a set one, where what only texts move is read out in place.
    for auto_height in [true, false] {
        let mut doc = Document::from_html("layout.html", LAYOUT);
        let mut vp = Viewport {
            auto_height,
            ..viewport()
        };
        doc.update(vp);
        // Each change, updated and checked against a frame from scratch, in order: the kept tree carries
        // every earlier change into the next.
        type Change = Box<dyn Fn(&mut Document)>;
        let class = |el: &'static str, c: &'static str, on: bool| -> Change {
            Box::new(move |d: &mut Document| {
                let n = d.element_by_id(el).unwrap();
                d.set_class(n, c, on);
            })
        };
        let text = |el: &'static str, t: &'static str| -> Change {
            Box::new(move |d: &mut Document| {
                let n = d.tree().children(d.element_by_id(el).unwrap()).next().unwrap();
                d.set_text(n, t);
            })
        };
        let changes: Vec<(&str, Change)> = vec![
            ("bigger inline", class("s", "big", true)),
            ("bigger owner", class("p", "big", true)),
            ("padding", class("row", "pad", true)),
            ("longer text", text("r1", "one, and then some more words")),
            ("shorter text", text("r1", "1")),
            ("text in a span", text("s", "a much longer inline span of text")),
            ("bold flex item", class("r3", "bold", true)),
            ("centered", class("p", "center", true)),
            ("line height", class("p", "tall", true)),
            ("pre", class("p", "pre", true)),
            ("not pre", class("p", "pre", false)),
            ("hidden", class("g2", "gone", true)),
            ("shown", class("g2", "gone", false)),
            (
                "grid item text",
                text("g1", "a cell with text that wraps in its column"),
            ),
            ("display flex", class("p", "flex", true)),
            ("display block", class("p", "flex", false)),
            ("whitespace only", text("r1", "  ")),
            ("text again", text("r1", "back")),
            ("text from nothing", text("d", "now it has text")),
            ("smaller inline", class("s", "big", false)),
            // A button's label, laid out as the button: moved by its alignment, and laid out as a flex item
            // again when its alignment can't be.
            (
                "button label",
                text("btn", "a much longer label for the button, long enough to wrap"),
            ),
            ("button right", class("btn", "right", true)),
            ("button top", class("btn", "top", true)),
            ("button spread", class("btn", "spread", true)),
            ("button unspread", class("btn", "spread", false)),
            ("button column", class("btn", "col", true)),
            ("button row", class("btn", "col", false)),
            ("button short", text("btn", "OK")),
        ];
        let mut patched = 0;
        for (what, change) in changes {
            change(&mut doc);
            patched += matches!(doc.update(vp), Damage::Paint(_)) as u32;
            let live = doc.current().unwrap().display_list.clone();
            // The layout too, read out into the buffers of the one before.
            let live_boxes = doc.dump_json(doc.current().unwrap());
            let fresh = doc.frame(vp);
            assert_eq!(live_boxes, doc.dump_json(&fresh), "after {what} ({auto_height})");
            let fresh = fresh.display_list;
            assert_eq!(live, fresh, "after {what} ({auto_height})");
            // And at another width, without a change.
            vp.width = if vp.width == 800.0 { 333.0 } else { 800.0 };
            doc.update(vp);
            let live = doc.current().unwrap().display_list.clone();
            assert_eq!(
                live,
                doc.frame(vp).display_list,
                "after {what}, resized ({auto_height})"
            );
        }
        // On a page this small most changes move most of it, but text that keeps its line and a flex item that
        // grows are patched.
        assert!(patched >= 4, "{patched} patched");
    }
}

#[test]
fn hovering_every_element_of_the_examples_matches_a_fresh_frame() {
    for_each_example(hover_every_element);
}

/// Runs `check` on the examples, several at once: a fresh frame for every element or size of every page is the longest
/// of these tests.
pub(super) fn for_each_example(check: impl Fn(&Path) + Sync) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let pages: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        // The stress page's thousands of tiles are all alike, and a fresh frame for each would take minutes; so
        // would the text showcase's, whose hundreds of elements are mostly letters, with nothing to hover.
        .filter(|path| {
            path.extension().is_some_and(|e| e == "html")
                && !path.ends_with("stress.html")
                && !path.ends_with("text-showcase.html")
        })
        .collect();
    let next = AtomicUsize::new(0);
    let check_pages = || {
        while let Some(path) = pages.get(next.fetch_add(1, Ordering::Relaxed)) {
            check(path);
        }
    };
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(1, usize::from) {
            scope.spawn(check_pages);
        }
    });
}

fn hover_every_element(path: &Path) {
    let mut doc = Document::open(path).unwrap();
    if !doc.has_native_style() {
        let patched = patched_hovers(doc);
        assert!(patched > 0, "{}: no hover was a paint-only update", path.display());
        return;
    }
    // One with the native style, in every look. Some have nothing that changes under the mouse.
    for platform in Platform::ALL {
        doc.set_platform(Some(platform));
        let patched = patched_hovers(doc);
        let still = matches!(platform, Platform::Ios | Platform::Android | Platform::MacOs);
        assert!(patched > 0 || still, "{} on {}", path.display(), platform.name());
        doc = Document::open(path).unwrap();
    }
}

/// How many of the page's elements only repaint when they're hovered. Every frame is compared with a fresh one.
fn patched_hovers(mut doc: Document) -> usize {
    doc.update(viewport());
    let elements: Vec<NodeId> = doc
        .tree()
        .descendants(doc.tree().root())
        .filter(|&n| doc.tree().element(n).is_some())
        // A carousel's buttons and markers light up too, and stand beside the tree.
        .chain(doc.tree().scroll_parts())
        .collect();
    let mut patched = 0;
    for &n in &elements {
        let d = step(&mut doc, |d| d.set_hovered(User::FIRST, Some(n)));
        patched += usize::from(matches!(d, Damage::Paint(_)));
        // And pressing it.
        step(&mut doc, |d| _ = d.set_state(n, ElementState::ACTIVE, true));
        step(&mut doc, |d| _ = d.set_state(n, ElementState::ACTIVE, false));
    }
    patched
}

/// Every example resized as a window's edge is dragged, a little at a time and then a lot, is what a fresh frame has.
#[test]
fn resizing_the_examples_matches_a_fresh_frame() {
    for_each_example(|path| {
        let mut doc = Document::open(path).unwrap();
        resized_as_fresh(
            &mut doc,
            &path.display().to_string(),
            &[800.0, 798.0, 796.0, 520.0, 519.0],
        );
    });
}

fn resized_as_fresh(doc: &mut Document, name: &str, widths: &[f32]) {
    for &width in widths {
        let v = Viewport { width, ..viewport() };
        let d = doc.update(v);
        let live = doc.current().unwrap();
        let boxes = |l: &LayoutResult| -> Vec<_> {
            let of = |b: &BoxLayout| (b.node, b.rect, b.border, b.padding, b.children.clone());
            l.boxes.iter().map(of).collect()
        };
        let (list, placed, size) = (live.display_list.clone(), boxes(&live.layout), live.layout.size);
        let fresh = doc.frame(v);
        assert!(list == fresh.display_list, "{name} at {width}: {d:?}");
        assert_eq!(placed, boxes(&fresh.layout), "{name} at {width}: {d:?}");
        assert_eq!(size, fresh.layout.size, "{name} at {width}: {d:?}");
    }
}

/// What changes between a window's resizes is in the ones after it: text, a box that comes or goes, one that turns to
/// a list or a table, whose marks and cells are placed after everything else, and back.
#[test]
fn changes_between_resizes_match_a_fresh_frame() {
    let html = r#"<html><head><style>
        .row { display: flex; gap: 8px } .row > div { flex: 1; border: 1px solid; padding: 4px }
        .list { display: list-item; list-style: square; margin-left: 20px } .cells { display: table }
        .gone { display: none } .over { position: absolute; right: 2px; top: 3px } .round { overflow: hidden; height: 30px }
        .floats { float: right }
    </style></head><body>
        <div class="row"><div id="a">One and some words</div><div><p id="b">Two</p><p>more of it</p></div></div>
        <ul id="l" class="gone"><li>first</li><li>second, which wraps when the page is narrow</li></ul>
        <p>The end, with <b>bold</b> words in it</p>
    </body></html>"#;
    let mut doc = Document::from_html("between.html", html);
    let ids = ["a", "b", "l"].map(|id| doc.element_by_id(id).unwrap());
    let text = doc.tree().children(ids[1]).next().unwrap();
    let widths = |i: usize| [400.0, 380.0, 360.0, 200.0].map(|w: f32| w + i as f32);
    resized_as_fresh(&mut doc, "at first", &widths(0));
    for (i, class) in ["list", "cells", "gone", "over", "round", "floats"]
        .into_iter()
        .enumerate()
    {
        for on in [true, false] {
            for id in ids {
                doc.set_class(id, class, on != (class == "gone" && id == ids[2]));
                resized_as_fresh(&mut doc, &format!("{class} {on}"), &widths(i));
            }
            _ = doc.set_text(
                text,
                if on {
                    "Some more, and then a lot more words"
                } else {
                    "Two"
                },
            );
            resized_as_fresh(&mut doc, &format!("{class} {on}, text"), &widths(i + 10));
        }
    }
}

#[test]
fn hit_testing_finds_the_innermost_box() {
    let mut doc = Document::from_html("live.html", LIVE);
    assert_eq!(doc.hit_test(10.0, 10.0), None);
    doc.update(viewport());
    let p = doc.element_by_id("t").unwrap();
    let r = doc.current().unwrap().layout.box_of(p).unwrap().rect;
    assert_eq!(doc.hit_test(r.x + 1.0, r.y + 1.0), Some(p));
    let a = doc.element_by_id("a").unwrap();
    let ra = doc.current().unwrap().layout.box_of(a).unwrap().rect;
    assert_eq!(doc.hit_test(ra.x + 1.0, ra.y + 1.0), Some(a));
}

#[test]
fn hit_testing_follows_transforms() {
    let mut doc = Document::from_html(
        "t.html",
        r#"<body style="margin: 0"><div id="bar" style="margin: 100px; width: 100px; height: 10px;
            transform: rotate(90deg)"><div id="in" style="width: 10px; height: 10px"></div></div></body>"#,
    );
    doc.update(viewport());
    let bar = doc.element_by_id("bar").unwrap();
    // Laid out across 100..200 at y 100..110, drawn turned about its center (150, 105): down 55..155 at x
    // 145..155.
    assert_ne!(doc.hit_test(190.0, 105.0), Some(bar));
    assert_eq!(doc.hit_test(150.0, 80.0), Some(bar));
    assert_eq!(doc.hit_test(150.0, 150.0), Some(bar));
    // Its child is at its left end, which turned to the top.
    let child = doc.element_by_id("in").unwrap();
    assert_eq!(doc.hit_test(150.0, 60.0), Some(child));
}

#[test]
fn text_is_hit_at_its_glyphs_past_its_box_and_not_beside_its_lines() {
    let mut doc = Document::from_html(
        "o.html",
        r#"<body style="margin: 0"><div id="box" style="width: 20px; height: 10px; white-space: nowrap;
            font-size: 16px; line-height: 30px"><span id="s">words that run on past the box</span></div></body>"#,
    );
    doc.update(viewport());
    let (b, s) = (doc.element_by_id("box").unwrap(), doc.element_by_id("s").unwrap());
    let r = doc.current().unwrap().layout.box_of(b).unwrap().rect;
    // Its one line is 30 pixels tall in a box 10 tall, and runs on far past its 20 pixels' width.
    assert_eq!(doc.hit_test(r.x + 100.0, r.y + 20.0), Some(s));
    assert_eq!(doc.hit_test(r.x + 5.0, r.y + 5.0), Some(s));
    // Past the line's end, and below it, there's no glyph.
    assert_ne!(doc.hit_test(r.x + 600.0, r.y + 20.0), Some(s));
    assert_ne!(doc.hit_test(r.x + 100.0, r.y + 40.0), Some(s));
}

#[test]
fn dump_lists_boxes_and_text() {
    let mut doc = Document::from_html("p.html", r#"<body style="margin: 0"><p class="x">Hi</p></body>"#);
    let frame = doc.frame(viewport());
    let text = doc.dump(&frame);
    assert!(text.contains("p.x 0,16 800x"), "{text}");
    assert!(text.contains("\"Hi\""), "{text}");
    assert!(
        doc.dump_json(&frame)
            .contains("\"tag\":\"p\",\"id\":null,\"classes\":[\"x\"]")
    );
}

#[test]
fn svg_roots_are_each_nodes_svg_root() {
    let doc = Document::from_html(
        "svg.html",
        r#"<body><div><p>a</p><svg id="o"><g><svg id="i"><rect/></svg><circle/></g></svg><span>b</span></div>
        <svg id="s"><rect/></svg><p>c</p></body>"#,
    );
    let (tree, atoms) = (&doc.tree, &doc.atoms);
    let svg = atoms.get("svg").unwrap();
    let all: Vec<NodeId> = tree.descendants(tree.root()).collect();
    // In document order, in reverse, every other node, and each alone.
    let mut orders = vec![
        all.clone(),
        all.iter().rev().copied().collect(),
        all.iter().step_by(2).copied().collect(),
    ];
    orders.extend(all.iter().map(|&n| vec![n]));
    let mut path = Vec::new();
    for nodes in orders {
        let mut got = Vec::new();
        svg_roots(tree, svg, &nodes, &mut path, &mut got);
        let want: Vec<NodeId> = nodes.iter().filter_map(|&n| svg_root(tree, atoms, n)).collect();
        assert_eq!(got, want);
    }
}

/// A [`ScaledList`] kept across frames is what scaling each fresh frame gives: patched for a hover, made again
/// for a new scale, and left alone (the clock only) when nothing changed.
#[test]
fn a_scaled_list_follows_the_frames() {
    let html = r#"<html><head><style>
        body { margin: 0 } .b { width: 80px; height: 30px; background: #ccc; border-radius: 6px }
        .b:hover { background: #48f }
    </style></head><body><div class="b" id="b">Hover</div><p>Text under it</p></body></html>"#;
    let mut doc = Document::from_html("scaled.html", html);
    let mut scaled = ScaledList::new();
    let mut step = |doc: &mut Document, scale: f32| -> &'static str {
        let damage = doc.update(viewport());
        let frame = &doc.current().unwrap().display_list;
        let kind = match scaled.update(frame, &damage, scale) {
            ListChange::Time(_) => "time",
            ListChange::Patch(..) => "patch",
            ListChange::Splice(..) => "splice",
            ListChange::Full(_) => "full",
        };
        let (list, s) = scaled.get().unwrap();
        assert_eq!(s, scale);
        assert_eq!(*list, frame.scaled(scale), "after a {kind}");
        doc.give_back_damage(damage);
        kind
    };
    assert_eq!(step(&mut doc, 1.5), "full");
    doc.set_time(0.75);
    assert_eq!(step(&mut doc, 1.5), "time");
    let b = doc.element_by_id("b").unwrap();
    doc.set_hovered(User::FIRST, Some(b));
    assert_eq!(step(&mut doc, 1.5), "patch");
    assert_eq!(step(&mut doc, 2.0), "full");
    doc.set_hovered(User::FIRST, None);
    assert_eq!(step(&mut doc, 2.0), "patch");
}

#[test]
fn svg_structure_edits_repaint_old_and_new_roots_and_reference_readers() {
    let mut doc = Document::from_html(
        "svg-edits.html",
        r##"<body style="margin:0">
        <svg id="a" width="40" height="40"><g id="source"><rect width="20" height="20" fill="red"/></g></svg>
        <svg id="b" width="40" height="40"></svg>
        <svg width="40" height="40"><use href="#source"/></svg></body>"##,
    );
    let a = doc.element_by_id("a").unwrap();
    let b = doc.element_by_id("b").unwrap();
    let source = doc.element_by_id("source").unwrap();
    step(&mut doc, |_| {});
    let mut circle = None;
    step(&mut doc, |d| {
        circle = Some(
            d.insert_html(source, None, "<circle cx='25' cy='25' r='10' fill='blue'/>")
                .unwrap()[0],
        );
    });
    let circle = circle.unwrap();
    step(&mut doc, |d| {
        d.move_node(circle, b, None).unwrap();
    });
    step(&mut doc, |d| {
        d.remove(circle).unwrap();
    });
    step(&mut doc, |d| {
        d.move_node(source, b, None).unwrap();
    });
    step(&mut doc, |d| {
        d.move_node(source, a, None).unwrap();
    });
    step(&mut doc, |d| {
        d.remove(source).unwrap();
    });
}

/// What moves inside a box that isn't drawn (a fully transparent enemy's health bar, its bobbing body) patches
/// the list in place, drawing nothing, rather than building it again; drawn again, it's where it moved to.
#[test]
fn moves_inside_an_undrawn_box_patch_in_place() {
    let html = r#"<html><head><style>
        body { margin: 0 }
        .foe { width: 60px; height: 60px; background: #444 }
        .dead { opacity: 0 }
        .bar { width: 50px; height: 6px; background: #222 }
        .fill { width: 50px; height: 6px; background: #e33 }
        .body { width: 20px; height: 20px; background: #8c4; animation: bob 1s linear infinite alternate }
        @keyframes bob { from { transform: translateY(0) } to { transform: translateY(4px) } }
    </style></head><body>
        <div class="foe dead" id="foe"><div class="bar"><div class="fill" id="fill"></div></div><div class="body"></div></div>
        <div class="foe" id="live"><div class="bar"><div class="fill" id="live-fill"></div></div></div>
    </body></html>"#;
    let mut doc = Document::from_html("undrawn.html", html);
    assert_eq!(step(&mut doc, |_| {}), Damage::Full);
    let foe = doc.element_by_id("foe").unwrap();
    let fill = doc.element_by_id("fill").unwrap();
    let live_fill = doc.element_by_id("live-fill").unwrap();
    let patched = |d: &Damage| matches!(d, Damage::None | Damage::Paint(_));
    // Translated from the first, so each box's transform is in the list from it.
    step(&mut doc, |d| {
        d.set_translate(fill, Some((0.0, 0.0)));
        d.set_translate(live_fill, Some((0.0, 0.0)));
    });
    for k in 1..6 {
        let damage = step(&mut doc, |d| {
            d.set_time(k as f64 * 0.1);
            d.set_translate(fill, Some((-(k as f32) * 4.0, 0.0)));
            d.set_translate(live_fill, Some((-(k as f32) * 2.0, 0.0)));
        });
        assert!(patched(&damage), "frame {k}: {damage:?}");
    }
    // Drawn again: its bar is where it was moved to while it wasn't.
    step(&mut doc, |d| {
        d.set_class(foe, "dead", false);
    });
    let damage = step(&mut doc, |d| {
        d.set_time(0.7);
        d.set_translate(fill, Some((-30.0, 0.0)));
    });
    assert!(patched(&damage), "{damage:?}");
    step(&mut doc, |d| {
        d.set_class(foe, "dead", true);
    });
    let damage = step(&mut doc, |d| {
        d.set_time(0.8);
        d.set_translate(fill, Some((-40.0, 0.0)));
    });
    assert!(patched(&damage), "{damage:?}");
}

/// A box only translated has its transform rewritten and nothing else: the text, fills and borders inside it stay
/// as they were. Translated and changed in the same frame, it's repainted whole.
#[test]
fn a_translate_alone_rewrites_the_transform_alone() {
    let html = r#"<html><head><style>
        body { margin: 0; font-size: 14px }
        .tag { width: 120px; padding: 4px; background: #234; border: 2px solid #8af; box-shadow: 0 2px 6px #0008 }
        .hot { background: #a42 }
    </style></head><body><div class="tag" id="tag">Damage <b>128</b></div><p>Below</p></body></html>"#;
    let mut doc = Document::from_html("translate.html", html);
    assert_eq!(step(&mut doc, |_| {}), Damage::Full);
    let tag = doc.element_by_id("tag").unwrap();
    step(&mut doc, |d| {
        d.set_translate(tag, Some((0.0, 0.0)));
    });
    for k in 1..4 {
        let damage = step(&mut doc, |d| {
            d.set_translate(tag, Some((k as f32 * 3.5, -(k as f32))));
        });
        let Damage::Paint(ranges) = &damage else {
            panic!("frame {k}: {damage:?}")
        };
        assert_eq!(
            ranges.iter().map(|r| r.len()).sum::<usize>(),
            1,
            "frame {k}: {ranges:?}"
        );
    }
    // Moved and restyled, or moved with new text: drawn again, where it moved to.
    step(&mut doc, |d| {
        d.set_translate(tag, Some((20.0, 4.0)));
        d.set_class(tag, "hot", true);
    });
    let b = doc.tree().children(tag).nth(1).unwrap();
    step(&mut doc, |d| {
        d.set_translate(tag, Some((24.0, 6.0)));
        d.set_text(b, "64");
    });
}

/// A box that grows from its right end as a number in it changes moves its left corner, which is where what's in it is
/// drawn from: what comes after the number stays where it is on the page, so it's drawn at another place in the box.
#[test]
fn what_stays_in_a_box_that_moved_is_drawn_where_it_was() {
    let html = r#"<html><head><style>
        body { margin: 0; font: 16px/20px Inter }
        .row { display: flex; justify-content: space-between; height: 32px }
        #value { display: flex; gap: 8px }
        .dot { width: 9px; height: 9px; background: #333 }
    </style></head><body><div class="row"><div>Difficulty</div><div id="value"><div>&lt;</div><div id="level">Normal</div>
        <div>&gt;</div><div class="dot"></div><div><i class="dot">a</i> b</div></div></div></body></html>"#;
    let mut doc = Document::from_html("stays.html", html);
    step(&mut doc, |_| {});
    let level = doc.element_by_id("level").unwrap();
    for text in ["Hard", "Easy", "Normal", "Impossible", "1"] {
        let damage = step(&mut doc, |d| {
            d.set_text(level, text);
        });
        assert!(matches!(damage, Damage::Paint(_)), "{text}: {damage:?}");
    }
}
