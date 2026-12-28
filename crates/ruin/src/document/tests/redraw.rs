//! A box whose change alters what it opens, or whether it's drawn at all (a transform that comes or goes, a fade
//! that starts or ends, one faded in from nothing), is drawn again whole in the list rather than the list built
//! again, and the paint index's places move as a build would have them.

use super::*;

/// [`step`], and the places the live paint index has for every drawn box and text are a fresh build's. Returns
/// what kind of damage it was, and whether the list was built whole.
fn redrawn<T>(doc: &mut Document, change: impl FnOnce(&mut Document) -> T) -> (&'static str, bool) {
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
         .box {{ width: 60px; padding: 2px; background: #c44; border: 1px solid #222 }} {style}</style></head><body>{body}</body></html>"
    )
}

/// Turns class `class` on and off on each of `ids` in turn, checking each step: returns the kinds of damage
/// and whether any step built the list whole.
fn toggle_through(html: &str, class: &str, ids: &[&str]) -> (Vec<&'static str>, bool) {
    let mut doc = Document::from_html("redraw.html", html);
    redrawn(&mut doc, |_| {});
    let (mut kinds, mut built) = (Vec::new(), false);
    for id in ids {
        let node = doc.element_by_id(id).unwrap();
        for on in [true, false] {
            let (kind, b) = redrawn(&mut doc, |d| _ = d.set_class(node, class, on));
            kinds.push(kind);
            built |= b;
        }
    }
    (kinds, built)
}

const ROWS: &str = "<div class='card' id='c'><p>Before</p><div class='box' id='a'><span>Label</span> text <b>bold</b></div>\
     <div class='box' id='b'>Two</div><p>After</p></div><div class='card'><div class='box' id='d'>Last</div></div>";

#[test]
fn a_transform_that_comes_and_goes_draws_its_box_again() {
    let html = page(
        ".box.on { transform: rotate(5deg) translate(3px, 2px) } .card.on { transform: translateX(2px) }",
        ROWS,
    );
    let (kinds, built) = toggle_through(&html, "on", &["a", "b", "d", "c"]);
    assert!(!built, "{kinds:?}");
    assert!(kinds.iter().all(|k| *k == "splice"), "{kinds:?}");
}

#[test]
fn a_fade_that_starts_and_ends_draws_its_box_again() {
    // A fade opened or closed around the box: spliced in or out, as a transform is.
    let html = page(".box.on { opacity: 0.5 } .card.on { opacity: 0.8 }", ROWS);
    let (kinds, built) = toggle_through(&html, "on", &["a", "b", "d", "c"]);
    assert!(!built, "{kinds:?}");
    assert!(kinds.iter().all(|k| *k == "splice"), "{kinds:?}");
}

#[test]
fn a_clip_that_comes_and_goes_draws_its_box_again() {
    let html = page(
        ".box.on { overflow: hidden; border-radius: 4px } .card.on { overflow: hidden }",
        ROWS,
    );
    let (kinds, built) = toggle_through(&html, "on", &["a", "b", "d", "c"]);
    assert!(!built, "{kinds:?}");
    assert!(kinds.iter().all(|k| *k == "splice"), "{kinds:?}");
}

#[test]
fn a_box_faded_in_from_nothing_goes_where_a_build_puts_it() {
    // First among its siblings, between two, last, and alone in its parent; with text before and after it.
    let html = page(
        ".h { opacity: 0 } .h.on { opacity: 1 } .row { padding: 3px; background: #ddd }",
        "<div class='row'><div class='box h' id='first'>F</div><div class='box'>A</div>\
         <div class='box h' id='mid'>M</div><div class='box'>B</div><div class='box h' id='last'>L</div></div>\
         <div class='row'><div class='box h' id='alone'><b>Alone</b> here</div></div>\
         <div class='row'>Text before <div class='box h' id='texts'>T</div> text after</div>",
    );
    let (kinds, built) = toggle_through(&html, "on", &["first", "mid", "last", "alone", "texts"]);
    assert!(!built, "{kinds:?}");
    assert!(kinds.iter().all(|k| *k == "splice"), "{kinds:?}");
}

#[test]
fn boxes_redrawn_together_each_go_where_a_build_puts_them() {
    let html = page(
        ".box.on { transform: translate(4px, 1px) } .h { opacity: 0 } .h.on { opacity: 1 }",
        "<div class='card' id='c'><div class='box' id='a'>A <div class='box h' id='in'>in</div></div>\
         <div class='box h' id='h'>H</div><div class='box' id='b'>B</div></div>",
    );
    let mut doc = Document::from_html("redraw.html", &html);
    redrawn(&mut doc, |_| {});
    let [a, inner, h, b, c] = ["a", "in", "h", "b", "c"].map(|id| doc.element_by_id(id).unwrap());
    for on in [true, false, true] {
        // Two apart, one inside another, and one around them all.
        let (_, built) = redrawn(&mut doc, |d| {
            d.set_class(a, "on", on);
            d.set_class(b, "on", on);
        });
        assert!(!built);
        let (_, built) = redrawn(&mut doc, |d| {
            d.set_class(a, "on", !on);
            d.set_class(inner, "on", on);
            d.set_class(h, "on", on);
        });
        assert!(!built);
        let (_, built) = redrawn(&mut doc, |d| {
            d.set_class(c, "on", on);
            d.set_class(inner, "on", !on);
        });
        assert!(!built);
    }
}

#[test]
fn a_flash_that_plays_out_draws_its_box_in_and_out() {
    // A hit marker: drawn while its fade plays, nothing before or after.
    let html = page(
        ".mark { opacity: 0 } .mark.on { animation: flash 0.3s linear } @keyframes flash { from { opacity: 1 } to { opacity: 0 } }",
        "<div class='card'><div class='box'>A</div><div class='box mark' id='m'>hit</div><div class='box'>B</div></div>",
    );
    let mut doc = Document::from_html("redraw.html", &html);
    redrawn(&mut doc, |_| {});
    let m = doc.element_by_id("m").unwrap();
    let mut t = 0.0;
    for _ in 0..2 {
        let (_, built) = redrawn(&mut doc, |d| _ = d.set_class(m, "on", true));
        assert!(!built);
        for _ in 0..5 {
            t += 0.1;
            let (_, built) = redrawn(&mut doc, |d| d.set_time(t));
            assert!(!built);
        }
        let (_, built) = redrawn(&mut doc, |d| _ = d.set_class(m, "on", false));
        assert!(!built);
    }
}

#[test]
fn positioned_boxes_faded_in_go_where_a_build_puts_them() {
    // Damage numbers: out of flow, some lifted above the rest, shown from a pool one or two at a time.
    let html = page(
        ".field { position: relative; height: 80px; background: #ddd } .num { position: absolute; opacity: 0 } \
         .num.on { opacity: 1 } .top { z-index: 2 } .foe { position: absolute; left: 30px; top: 30px }",
        "<div class='field' id='f'><div class='box foe'>Foe</div>\
         <div class='box num' id='n1' style='left: 4px; top: 4px'>12</div>\
         <div class='box num top' id='n2' style='left: 20px; top: 10px'>34</div>\
         <div class='box num' id='n3' style='left: 40px; top: 20px'><b>56</b></div><p>Under</p></div>",
    );
    // One lifted by a `z-index` is drawn among the stacking context's children, not its parent's: it goes there.
    let (kinds, built) = toggle_through(&html, "on", &["n1", "n2", "n3"]);
    assert!(!built, "{kinds:?}");
    let mut doc = Document::from_html("redraw.html", &html);
    redrawn(&mut doc, |_| {});
    let [n1, n2, n3] = ["n1", "n2", "n3"].map(|id| doc.element_by_id(id).unwrap());
    for on in [true, false] {
        let (_, built) = redrawn(&mut doc, |d| {
            d.set_class(n1, "on", on);
            d.set_class(n3, "on", on);
        });
        assert!(!built);
        let (_, built) = redrawn(&mut doc, |d| _ = d.set_class(n2, "on", on));
        assert!(!built);
    }
}

/// Turns class `class` on each of the sets of `steps` in turn and checks each step; each set is turned on, then
/// off, `cycles` times. Returns whether any step built the list whole.
fn cycle_sets(html: &str, class: &str, steps: &[&[&str]], cycles: usize) -> bool {
    let mut doc = Document::from_html("redraw.html", html);
    redrawn(&mut doc, |_| {});
    let mut built = false;
    for _ in 0..cycles {
        for ids in steps {
            let nodes: Vec<_> = ids.iter().map(|id| doc.element_by_id(id).unwrap()).collect();
            for on in [true, false] {
                let (_, b) = redrawn(&mut doc, |d| {
                    for &n in &nodes {
                        d.set_class(n, class, on);
                    }
                });
                built |= b;
            }
        }
    }
    // Every one on, then every other one off, so each goes in and out beside drawn neighbors too.
    let all: Vec<_> = steps
        .iter()
        .flat_map(|ids| ids.iter())
        .map(|id| doc.element_by_id(id).unwrap())
        .collect();
    let (_, b) = redrawn(&mut doc, |d| {
        for &n in &all {
            d.set_class(n, class, true);
        }
    });
    built |= b;
    for parity in [0, 1] {
        for on in [false, true] {
            let (_, b) = redrawn(&mut doc, |d| {
                for &n in all.iter().skip(parity).step_by(2) {
                    d.set_class(n, class, on);
                }
            });
            built |= b;
        }
    }
    built
}

#[test]
fn boxes_faded_in_beside_boxes_that_draw_nothing_go_where_a_build_puts_them() {
    // Each goes in where empty boxes, drawn but drawing nothing, are too: before it, after it, around it, inside
    // the one before it. Only where each is among the items tells them apart.
    let html = page(
        ".h { opacity: 0 } .h.on { opacity: 1 } .row { padding: 3px; background: #ddd } .clip { overflow: hidden }",
        "<div class='row'><div></div><div class='box h' id='first'>F</div><div></div><div></div>\
         <div class='box h' id='mid'>M</div><div><div></div></div><div class='box h' id='last'>L</div><div></div></div>\
         <div class='row clip'><div><div></div></div><div class='box h' id='clipped'>C</div><div></div></div>\
         <div><div></div><div class='box h' id='bare'>B</div></div>\
         <div class='row'><div class='box h' id='outer'><div></div><div class='box h' id='inner'>I</div><div></div></div></div>",
    );
    let steps: &[&[&str]] = &[
        &["first"],
        &["mid"],
        &["last"],
        &["clipped"],
        &["bare"],
        &["first", "mid", "last"],
        &["outer"],
        &["outer", "inner"],
    ];
    assert!(!cycle_sets(&html, "on", steps, 3));
}

#[test]
fn boxes_lifted_or_placed_out_of_flow_faded_in_go_where_a_build_puts_them() {
    // Drawn among the children of a box other than their parent: a positioned ancestor further up, a stacking
    // context, with `z-index` below and above the rest, in a clip, beside empty and positioned boxes.
    let html = page(
        ".field { position: relative; height: 90px; background: #ddd } .n { position: absolute; opacity: 0 } \
         .n.on { opacity: 1 } .up { z-index: 2 } .down { z-index: -1 } .zero { z-index: 0 } \
         .clip { position: relative; overflow: hidden; height: 50px; background: #bbb } \
         .ctx { position: relative; z-index: 1; height: 30px }",
        "<div class='field'><div><div class='box n' id='deep' style='left: 2px; top: 2px'>D</div></div><div></div>\
         <div class='box n up' id='up' style='left: 10px; top: 8px'>U</div>\
         <div class='box n down' id='down' style='left: 12px; top: 6px'>W</div>\
         <div class='box n zero' id='zero' style='left: 14px; top: 4px'>Z</div>\
         <div class='clip'><div></div><div><div class='box n' id='in-clip'>C</div></div>\
         <div class='box n up' id='up-clip'>K</div><div></div></div>\
         <div class='ctx'><div><div class='box n down' id='under'>N</div></div><p>Over</p></div>\
         <div style='position: absolute; left: 0; top: 0'></div></div>",
    );
    let steps: &[&[&str]] = &[
        &["deep"],
        &["up"],
        &["down"],
        &["zero"],
        &["in-clip"],
        &["up-clip"],
        &["under"],
        &["up", "down", "zero"],
        &["deep", "in-clip", "under"],
    ];
    assert!(!cycle_sets(&html, "on", steps, 2));
}

#[test]
fn pooled_numbers_played_out_again_and_again_draw_as_a_build_does() {
    // Damage numbers from a pool: each restarted by switching between two copies of an animation that ends
    // unseen, beside a hit mark that flashes, over and over. The mark is placed against the page, so it's one of
    // the top-level items.
    let html = page(
        ".pool { position: absolute; left: 0; top: 0; width: 0; height: 0 } \
         .num { position: absolute; width: 40px; opacity: 0 } \
         .num.a { animation: pop-a 0.3s ease-out forwards } .num.b { animation: pop-b 0.3s ease-out forwards } \
         @keyframes pop-a { 0% { opacity: 0; transform: scale(0.5) } 30% { opacity: 1 } 100% { opacity: 0; transform: translateY(-20px) } } \
         @keyframes pop-b { 0% { opacity: 0; transform: scale(0.5) } 30% { opacity: 1 } 100% { opacity: 0; transform: translateY(-20px) } } \
         .mark { position: absolute; left: 50px; top: 50px; width: 8px; height: 8px; opacity: 0 } \
         .mark i { position: absolute; width: 2px; height: 8px; background: #fff } \
         .mark.a { animation: hit 0.2s } @keyframes hit { from { opacity: 1 } to { opacity: 0 } }",
        "<div class='card'>Field</div><div class='pool'><div class='num' id='n0'>1</div><div class='num' id='n1'>2</div>\
         <div class='num' id='n2'>3</div></div><div class='mark' id='m'><i></i><i></i></div><div class='card'>Under</div>",
    );
    let mut doc = Document::from_html("redraw.html", &html);
    redrawn(&mut doc, |_| {});
    let nums = ["n0", "n1", "n2"].map(|id| doc.element_by_id(id).unwrap());
    let mark = doc.element_by_id("m").unwrap();
    let (mut t, mut built) = (0.0, false);
    for k in 0..12 {
        let n = nums[k % nums.len()];
        let flip = (k / nums.len()) % 2 == 0;
        let (_, b) = redrawn(&mut doc, |d| {
            d.set_class(n, "a", flip);
            d.set_class(n, "b", !flip);
            d.set_class(mark, "a", k % 2 == 0);
        });
        built |= b;
        for _ in 0..3 {
            t += 0.07;
            let (_, b) = redrawn(&mut doc, |d| d.set_time(t));
            built |= b;
        }
    }
    assert!(!built);
}

#[test]
fn boxes_hidden_emptied_or_scrolled_away_and_back_draw_as_a_build_does() {
    // Hidden by `visibility`, drawing nothing until a background comes, and in a scroll container's window or out
    // of it: each step as a fresh build draws it, however it's done.
    let html = page(
        ".v { visibility: hidden } .v.on { visibility: visible } .e.on { background: #4a4; height: 6px } \
         .h { opacity: 0 } .h.on { opacity: 1 } \
         .scroller { height: 40px; overflow: auto } .scroller .box { height: 16px }",
        "<div class='card'><div class='box v' id='v1'>V</div><div class='e' id='e1'></div>\
         <div class='box'><div class='e' id='e2'></div><div class='box v' id='v2'>W</div></div></div>\
         <div class='scroller'><div class='box'>A</div><div class='box h' id='s1'>S</div><div class='box'>B</div>\
         <div class='box'>C</div><div class='box'>D</div><div class='box h' id='s2'>T</div><div class='box'>E</div></div>",
    );
    let steps: &[&[&str]] = &[&["v1"], &["e1"], &["e2", "v2"], &["s1"], &["s2"], &["v1", "e1", "s1"]];
    cycle_sets(&html, "on", steps, 2);
}

/// A box with a backdrop filter, a filter or a mask that shows and hides by an opacity transition (a hover card)
/// stays drawn at opacity 0 and keeps its fade at 1: its fade starting, playing and ending patches its opacity, each
/// frame as a fresh one draws it, where drawing it again or no more would have a renderer take the whole list.
#[test]
fn a_card_with_a_backdrop_that_fades_in_and_out_patches_its_opacity() {
    for opens in [
        "backdrop-filter: blur(4px)",
        "filter: blur(1px)",
        "mask-image: linear-gradient(black, transparent)",
    ] {
        let html = page(
            &format!(
                "#card {{ width: 80px; height: 40px; background: rgba(0, 0, 0, 0.3); {opens}; opacity: 0; \
                 transition: opacity 100ms linear }} #card.on {{ opacity: 1 }}"
            ),
            "<div class='box'>Under</div><div id='card'><b>Card</b></div><div class='box'>After</div>",
        );
        let mut doc = Document::from_html("card.html", &html);
        redrawn(&mut doc, |_| {});
        let card = doc.element_by_id("card").unwrap();
        let mut t = 0.0;
        for on in [true, false, true, false] {
            let (kind, built) = redrawn(&mut doc, |d| _ = d.set_class(card, "on", on));
            let mut kinds = vec![kind];
            assert!(!built, "{opens}: {kinds:?}");
            for _ in 0..7 {
                t += 0.02;
                let (kind, built) = redrawn(&mut doc, |d| d.set_time(t));
                kinds.push(kind);
                assert!(!built, "{opens}: {kinds:?}");
                let r = doc.frame_history().last().copied().unwrap();
                assert!(r.path <= PaintPath::Patch, "{opens}, at {t}: {r:?}");
            }
            assert!(
                kinds.iter().all(|k| matches!(*k, "none" | "paint")),
                "{opens}: {kinds:?}"
            );
        }
    }
}

/// A box that opens a backdrop but doesn't transition its opacity isn't drawn at 0, as any box isn't.
#[test]
fn a_still_backdrop_at_opacity_0_isnt_drawn() {
    let html = page(
        "#card { width: 80px; height: 40px; backdrop-filter: blur(4px); opacity: 0 }",
        "<div id='card'></div>",
    );
    let mut doc = Document::from_html("card.html", &html);
    redrawn(&mut doc, |_| {});
    let list = &doc.current().unwrap().display_list;
    assert!(
        !list.cmds.iter().any(|c| matches!(c, Cmd::Backdrop { .. })),
        "{:?}",
        list.cmds
    );
}
