//! Children added to or taken out of boxes that aren't scroll containers (a feed's lines in a flex column, a
//! list in a card, a text that shows up in an empty element) are spliced into the list, the box drawn again
//! whole, rather than the list built again; the paint index's places are a fresh build's, and a renderer is
//! handed the splice.

use super::*;

/// [`step`], and the places the live paint index has for every drawn box and text are a fresh build's. Returns
/// what kind of damage it was, and whether the list was built whole.
fn changed<T>(doc: &mut Document, change: impl FnOnce(&mut Document) -> T) -> (&'static str, bool) {
    let builds = doc.current.as_ref().map_or(0, |(_, index)| index.builds());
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
    let built = live.builds() != builds;
    doc.give_back_damage(damage);
    (kind, built)
}

fn page(style: &str, body: &str) -> String {
    format!(
        "<html><head><style>body {{ margin: 0; font-size: 14px }} .card {{ margin: 6px; padding: 4px; background: #eee }} \
         .line {{ padding: 2px 6px; border: 1px solid #888; background: #fff }} {style}</style></head><body>\
         <p>Above</p>{body}<p>Below</p></body></html>"
    )
}

/// The `k`th element child of `node`.
fn child(doc: &Document, node: NodeId, k: usize) -> NodeId {
    doc.tree()
        .children(node)
        .filter(|&c| doc.tree().element(c).is_some())
        .nth(k)
        .unwrap()
}

fn count(doc: &Document, node: NodeId) -> usize {
    doc.tree()
        .children(node)
        .filter(|&c| doc.tree().element(c).is_some())
        .count()
}

/// In container `id`, children added first, last and in the middle, then taken out from the middle, the end and
/// the start, then a feed's turns (one in at the top, the oldest out at the bottom): none builds the list again.
/// Returns the kinds of damage.
fn add_and_remove(html: &str, id: &str, line: &str) -> Vec<&'static str> {
    let mut doc = Document::from_html("children.html", html);
    changed(&mut doc, |_| {});
    let p = doc.element_by_id(id).unwrap();
    let mut kinds = Vec::new();
    let mut check = |doc: &mut Document, what: &str, change: &dyn Fn(&mut Document)| {
        let (kind, built) = changed(doc, change);
        let why = doc.frame_history().last().map(|r| r.fallback);
        assert!(!built, "{what} in #{id} built the list again: {why:?}");
        kinds.push(kind);
    };
    check(&mut doc, "first", &|d| {
        let first = d.tree().children(p).next();
        d.insert_html(p, first, &line.replace('#', "first")).unwrap();
    });
    check(&mut doc, "last", &|d| {
        _ = d.insert_html(p, None, &line.replace('#', "last")).unwrap()
    });
    check(&mut doc, "middle", &|d| {
        let at = child(d, p, count(d, p) / 2);
        d.insert_html(p, Some(at), &line.replace('#', "middle")).unwrap();
    });
    check(&mut doc, "two at once", &|d| {
        let at = child(d, p, 1);
        d.insert_html(p, Some(at), &line.replace('#', "a")).unwrap();
        d.insert_html(p, None, &line.replace('#', "b")).unwrap();
    });
    check(&mut doc, "middle out", &|d| _ = d.remove(child(d, p, count(d, p) / 2)));
    check(&mut doc, "last out", &|d| _ = d.remove(child(d, p, count(d, p) - 1)));
    check(&mut doc, "first out", &|d| _ = d.remove(child(d, p, 0)));
    for k in 0..6 {
        check(&mut doc, "a feed's turn", &|d| {
            let first = d.tree().children(p).next();
            d.insert_html(p, first, &line.replace('#', &format!("new {k}")))
                .unwrap();
            if count(d, p) > 4 {
                d.remove(child(d, p, count(d, p) - 1)).unwrap();
            }
        });
    }
    kinds
}

const LINE: &str = "<div class='line'><b>Kaela</b> defeats <i>#</i></div>";

#[test]
fn lines_in_a_block_splice_as_fresh_frames_do() {
    let html = page(
        "",
        "<div class='card' id='c'><div class='line'>One</div><div class='line'>Two</div></div>",
    );
    let kinds = add_and_remove(&html, "c", LINE);
    assert!(kinds.iter().all(|k| *k == "splice"), "{kinds:?}");
}

#[test]
fn a_feed_in_a_flex_column_splices_as_fresh_frames_do() {
    // Newest on top, at the end of the row, fading in and sliding over as they come: a game's kill feed.
    let html = page(
        ".feed { display: flex; flex-direction: column; align-items: flex-end; gap: 4px; min-height: 60px } \
         .line { display: flex; gap: 6px; border-radius: 5px; animation: in 2s ease-out forwards } \
         @keyframes in { from { opacity: 0; transform: translateX(20px) } to { opacity: 1; transform: none } }",
        "<div class='card'><div class='feed' id='f'><div class='line'>Old</div></div></div>",
    );
    let kinds = add_and_remove(&html, "f", LINE);
    assert!(kinds.iter().all(|k| *k == "splice"), "{kinds:?}");
}

#[test]
fn children_of_nested_boxes_splice_as_fresh_frames_do() {
    // In a box inside another, beside a sibling, in a grid; and the box itself in and out of its parent.
    let html = page(
        ".grid { display: grid; grid-template-columns: 1fr 1fr; gap: 3px } .in { padding: 3px; background: #ddd }",
        "<div class='card' id='outer'><p>Head</p><div class='grid'><div class='in' id='in'><div class='line'>X</div></div>\
         <div class='in'>Beside</div></div><p>Foot</p></div>",
    );
    let kinds = add_and_remove(&html, "in", LINE);
    assert!(kinds.iter().all(|k| *k == "splice"), "{kinds:?}");
    add_and_remove(
        &html,
        "outer",
        "<div class='in'><div class='line'>#</div><div class='line'>more</div></div>",
    );
}

#[test]
fn children_beside_positioned_and_lifted_boxes_splice_as_fresh_frames_do() {
    // Out of flow children, one lifted by a `z-index` in the container, and a badge lifted out of it to the page.
    let html = page(
        ".field { position: relative; padding: 4px; background: #ddd; min-height: 50px } \
         .tag { position: absolute; right: 2px; top: 2px; background: #c44 } .top { z-index: 3 } \
         .ctx { position: relative; z-index: 0 } .badge { position: absolute; left: 0; top: 0; z-index: 5 }",
        "<div class='card'><div class='field ctx' id='f'><div class='line'>A</div><div class='tag'>new</div>\
         <div class='tag top'>!</div><div class='line'>B</div></div></div>\
         <div class='card'><div class='field' id='g'><div class='line'>C<span class='badge'>2</span></div>\
         <div class='line'>D</div></div></div>",
    );
    let kinds = add_and_remove(&html, "f", LINE);
    assert!(kinds.iter().all(|k| *k == "splice"), "{kinds:?}");
    let kinds = add_and_remove(&html, "f", "<div class='tag top' style='top: 20px'>#</div>");
    assert!(kinds.iter().all(|k| *k == "splice"), "{kinds:?}");
    // A badge lifted out of the box it's in is drawn where it's lifted to: built again, but as a build has it.
    let mut doc = Document::from_html("children.html", &html);
    changed(&mut doc, |_| {});
    let g = doc.element_by_id("g").unwrap();
    for k in 0..3 {
        changed(&mut doc, |d| {
            d.insert_html(
                g,
                None,
                &format!("<div class='line'>E{k}<span class='badge'>{k}</span></div>"),
            )
            .unwrap();
        });
        changed(&mut doc, |d| _ = d.remove(child(d, g, 0)));
    }
}

#[test]
fn children_of_faded_isolated_and_clipped_boxes_splice_as_fresh_frames_do() {
    let html = page(
        ".fade { opacity: 0.6 } .iso { isolation: isolate; opacity: 0.8 } .clip { overflow: hidden; height: 40px; border-radius: 6px } \
         .moved { transform: rotate(3deg) } .half { opacity: 0.5 }",
        "<div class='card fade' id='a'><div class='line'>A</div></div>\
         <div class='card iso' id='b'><div class='line'>B</div></div>\
         <div class='card clip' id='c'><div class='line'>C</div></div>\
         <div class='card moved' id='d'><div class='line'>D</div></div>\
         <div class='card' id='e'><div class='line half'>E</div></div>",
    );
    for id in ["a", "b", "c", "d"] {
        let kinds = add_and_remove(&html, id, LINE);
        assert!(kinds.iter().all(|k| *k == "splice" || *k == "full"), "{id}: {kinds:?}");
    }
    add_and_remove(&html, "e", "<div class='line half'>#</div>");
}

#[test]
fn text_that_shows_up_in_an_empty_box_splices_as_fresh_frames_do() {
    // A label written into an empty element and taken out again, and a text beside an element.
    let html = page(
        ".label { padding: 2px; border: 1px solid #888; min-height: 10px }",
        "<div class='card'><div class='label' id='l'></div><div class='label' id='m'><b>bold</b></div></div>",
    );
    let mut doc = Document::from_html("children.html", &html);
    changed(&mut doc, |_| {});
    let [l, m] = ["l", "m"].map(|id| doc.element_by_id(id).unwrap());
    for k in 0..3 {
        let (kind, built) = changed(&mut doc, |d| _ = d.create_text(l, None, &format!("Label {k}")).unwrap());
        assert!(!built, "{kind}");
        let (kind, built) = changed(&mut doc, |d| {
            let text = d.tree().children(l).next().unwrap();
            d.remove(text).unwrap();
        });
        assert!(!built, "{kind}");
        let (kind, built) = changed(&mut doc, |d| _ = d.insert_html(m, None, " and after"));
        assert!(!built, "{kind}");
        let (kind, built) = changed(&mut doc, |d| {
            let last = d.tree().children(m).last().unwrap();
            d.remove(last).unwrap();
        });
        assert!(!built, "{kind}");
    }
}

#[test]
fn rows_whose_children_change_in_a_scroll_container_splice_as_fresh_frames_do() {
    // A row in a long list gets lines and loses them, in view and out of it, and the list scrolls past it.
    let rows: String = (0..60)
        .map(|i| format!("<div class='row' id='r{i}'><span>Row {i}</span></div>"))
        .collect();
    let html = page(
        ".list { height: 200px; overflow-y: scroll } .row { padding: 2px 6px; border-bottom: 1px solid #ccc }",
        &format!("<div class='list' id='list'>{rows}</div>"),
    );
    let mut doc = Document::from_html("children.html", &html);
    changed(&mut doc, |_| {});
    let list = doc.element_by_id("list").unwrap();
    for (id, y) in [("r2", 0.0), ("r40", 0.0), ("r40", 700.0), ("r3", 700.0)] {
        let row = doc.element_by_id(id).unwrap();
        changed(&mut doc, |d| _ = d.scroll_to(list, (0.0, y)));
        for k in 0..2 {
            let (kind, built) = changed(&mut doc, |d| {
                d.insert_html(row, None, &format!("<div class='line'>{k}</div>"))
                    .unwrap();
            });
            assert!(!built, "{id} at {y}: {kind}");
        }
        let (kind, built) = changed(&mut doc, |d| _ = d.remove(child(d, row, 1)));
        assert!(!built, "{id} at {y}: {kind}");
    }
}

/// A small 3D scene: a cube's faces, or two planes passing through each other (one cut in pieces, its commands
/// copied for each).
const SCENES: &str = ".stage { width: 60px; height: 60px; margin: 4px; perspective: 300px } \
     .scene { position: relative; width: 60px; height: 60px; transform-style: preserve-3d; \
     transform: rotateX(-20deg) rotateY(30deg) } \
     .face { position: absolute; inset: 0; background: #c33c; border: 1px solid #234 } \
     .spin { animation: spin 2s linear infinite } \
     @keyframes spin { from { transform: rotateY(0deg) } to { transform: rotateY(360deg) } }";

fn cube() -> String {
    let faces: String = [
        "translateZ(30px)",
        "rotateY(90deg) translateZ(30px)",
        "rotateY(180deg) translateZ(30px)",
    ]
    .iter()
    .map(|t| format!("<div class='face' style='transform: {t}'></div>"))
    .collect();
    format!("<div class='stage'><div class='scene'>{faces}</div></div>")
}

fn crossing(class: &str) -> String {
    "<div class='stage'><div class='scene CLASS'><div class='face' style='transform: rotateY(40deg)'>a</div>\
     <div class='face' style='transform: rotateY(-40deg); background: #36cc'>b</div></div></div>"
        .replace("CLASS", class)
}

#[test]
fn lines_beside_and_holding_3d_scenes_splice_as_fresh_frames_do() {
    // Scenes before and after the box whose lines change, their runs and planes moved along.
    let html = page(
        SCENES,
        &format!(
            "{}<div class='card' id='c'><div class='line'>One</div></div>{}",
            cube(),
            crossing("")
        ),
    );
    let kinds = add_and_remove(&html, "c", LINE);
    assert!(kinds.iter().all(|k| *k == "splice"), "{kinds:?}");
    // Lines that each hold a scene: the box is drawn again whole with them, its projections and cuts spliced in
    // for a renderer too.
    let line = format!("<div class='line'>#{}</div>", crossing(""));
    let kinds = add_and_remove(&html, "c", &line);
    assert!(kinds.iter().all(|k| *k == "splice"), "{kinds:?}");
}

#[test]
fn rows_holding_3d_scenes_in_a_scroll_container_splice_slide_and_turn_as_fresh_frames_do() {
    // Every fifth row holds a scene, one of them turning; the rest are text, and slide in and out of view.
    let rows: String = (0..60)
        .map(|i| match i % 5 {
            0 => format!(
                "<div class='row' id='r{i}'>{}</div>",
                crossing(if i == 10 { "spin" } else { "" })
            ),
            _ => format!("<div class='row' id='r{i}'><span>Row {i}</span></div>"),
        })
        .collect();
    let html = page(
        &format!(
            ".list {{ height: 200px; overflow-y: scroll }} .row {{ padding: 2px 6px; border-bottom: 1px solid #ccc }} {SCENES}"
        ),
        &format!("{}<div class='list' id='list'>{rows}</div>", cube()),
    );
    let kinds = add_and_remove(&html, "list", &format!("<div class='row'>#{}</div>", crossing("")));
    assert!(kinds.iter().all(|k| *k == "splice"), "{kinds:?}");
    // Plain rows: spliced for a renderer too, a row holding a scene taken out among them.
    let kinds = add_and_remove(&html, "list", "<div class='row'>#</div>");
    assert!(kinds.iter().all(|k| *k == "splice"), "{kinds:?}");
    let mut doc = Document::from_html("children.html", &html);
    changed(&mut doc, |_| {});
    let list = doc.element_by_id("list").unwrap();
    let mut slid = 0;
    for y in [150.0, 400.0, 900.0, 300.0, 0.0] {
        let (kind, built) = changed(&mut doc, |d| _ = d.scroll_to(list, (0.0, y)));
        assert!(!built, "scrolled to {y}: {kind}");
        slid += usize::from(kind == "splice");
    }
    assert!(slid >= 3, "{slid} of 5 scrolls slid");
    // The turning scene in a row is drawn again in its run, in the row, each step.
    for k in 1..8 {
        let (kind, built) = changed(&mut doc, |d| d.set_time(f64::from(k) * 0.19));
        assert!(!built, "step {k}: {kind}");
        let record = *doc.frame_history().last().unwrap();
        assert_eq!(record.fallback, None, "step {k}");
    }
}

#[test]
fn blended_boxes_change_and_splice_as_fresh_frames_do() {
    // A box's blend mode comes, changes and goes, with and without opacity, and its children change under it.
    let html = page(
        ".mul { mix-blend-mode: multiply } .scr { mix-blend-mode: screen } .half { opacity: 0.5 }",
        "<div class='card' id='a'><div class='line'>A</div></div>\
         <div class='card mul' id='b'><div class='line'>B</div></div>",
    );
    let mut doc = Document::from_html("children.html", &html);
    changed(&mut doc, |_| {});
    let [a, b] = ["a", "b"].map(|id| doc.element_by_id(id).unwrap());
    for (class, on) in [
        ("mul", true),
        ("half", true),
        ("scr", true),
        ("mul", false),
        ("half", false),
        ("scr", false),
    ] {
        changed(&mut doc, |d| _ = d.set_class(a, class, on));
    }
    add_and_remove(&html, "b", LINE);
    changed(&mut doc, |d| _ = d.set_class(b, "half", true));
    changed(&mut doc, |d| _ = d.set_class(b, "mul", false));
}
