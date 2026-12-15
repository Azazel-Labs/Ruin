//! A box whose change alters what it opens, or whether it's drawn at all (a transform that comes or goes, a fade
//! that starts or ends, one faded in from nothing), is drawn again whole in the list rather than the list built
//! again, and the paint index's places move as a build would have them.

use super::*;

/// [`step`], and the places the live paint index has for every drawn box and text are a fresh build's. Returns
/// what kind of damage it was, and whether the list was built whole.
fn redrawn(doc: &mut Document, change: impl FnOnce(&mut Document)) -> (&'static str, bool) {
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
    sprig_paint::rebuild(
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
    // One lifted by a `z-index` is drawn among the stacking context's children, not its parent's: built again,
    // but as a build would have it too.
    let (kinds, built) = toggle_through(&html, "on", &["n1", "n3"]);
    assert!(!built, "{kinds:?}");
    toggle_through(&html, "on", &["n2"]);
    let mut doc = Document::from_html("redraw.html", &html);
    redrawn(&mut doc, |_| {});
    let [n1, n2, n3] = ["n1", "n2", "n3"].map(|id| doc.element_by_id(id).unwrap());
    for on in [true, false] {
        let (_, built) = redrawn(&mut doc, |d| {
            d.set_class(n1, "on", on);
            d.set_class(n3, "on", on);
        });
        assert!(!built);
        redrawn(&mut doc, |d| _ = d.set_class(n2, "on", on));
    }
}
