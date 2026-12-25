//! `@container scroll-state()`: what can still scroll, which way it was scrolled and what it's snapped to. The answers
//! are Chrome's for the same pages (159), and those a fresh frame gives.

use super::*;

const WAYS: &str = "top right bottom left block-start inline-start block-end inline-end x y block inline";
const SNAPS: &str = "x y block inline both";

/// A page with each keyword of the features set as a custom property on what's in a container that has it.
fn page(html: &str) -> Document {
    let mut css = String::from("body { margin: 0 } .k { container-type: scroll-state }\n");
    for (feature, values) in [("scrollable", WAYS), ("scrolled", WAYS), ("snapped", SNAPS)] {
        for v in values.split(' ').chain(["none"]) {
            css += &format!("@container scroll-state({feature}: {v}) {{ .q {{ --{feature}-{v}: 1 }} }}\n");
        }
        css += &format!("@container scroll-state({feature}) {{ .q {{ --{feature}: 1 }} }}\n");
    }
    let mut doc = Document::from_html("scroll-state.html", &format!("<style>{css}</style>{html}"));
    step(&mut doc, |_| {});
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc
}

fn id(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).unwrap()
}

/// What of `feature` element `q` answers to, in the live frame and a fresh one.
fn met(doc: &mut Document, q: &str, feature: &str) -> String {
    let q = id(doc, q);
    let fresh = doc.frame(viewport());
    let read = |frame: &Frame| {
        let style = frame.styles.get(q).unwrap();
        let on = |name: String| style.custom_property(&name).is_some();
        assert_ne!(on(format!("--{feature}")), on(format!("--{feature}-none")), "{feature}");
        let values = if feature == "snapped" { SNAPS } else { WAYS };
        let met: Vec<&str> = (values.split(' ')).filter(|v| on(format!("--{feature}-{v}"))).collect();
        assert_eq!(met.is_empty(), on(format!("--{feature}-none")), "{feature}");
        met.join(" ")
    };
    let live = read(doc.current().unwrap());
    assert_eq!(live, read(&fresh), "live and fresh");
    live
}

const BOX: &str = r#"<div class="k" id="s" style="overflow: auto; height: 100px; width: 100px"><b class="q" id="q"></b>
<div style="height: 500px; width: 500px"></div></div>"#;

#[test]
fn scrollable_says_which_ways_are_left() {
    let mut doc = page(BOX);
    assert_eq!(
        met(&mut doc, "q", "scrollable"),
        "right bottom block-end inline-end x y block inline"
    );
    let s = id(&doc, "s");
    step(&mut doc, |d| _ = d.scroll_to(s, (0.0, 200.0)));
    assert_eq!(
        met(&mut doc, "q", "scrollable"),
        "top right bottom block-start block-end inline-end x y block inline"
    );
    step(&mut doc, |d| _ = d.scroll_to(s, (999.0, 999.0)));
    assert_eq!(
        met(&mut doc, "q", "scrollable"),
        "top left block-start inline-start x y block inline"
    );
    // What isn't a scroll container, or has nothing to scroll, scrolls no way; one that only its style scrolls does.
    let mut doc = page(
        r#"<div class="k"><b class="q" id="plain"></b></div>
        <div class="k" style="overflow: auto; height: 50px"><b class="q" id="fits"></b></div>
        <div class="k" style="overflow: hidden; height: 50px"><b class="q" id="hidden"></b><div style="height: 500px"></div></div>
        <div class="k" style="overflow: auto; width: 50px; writing-mode: vertical-lr; height: 50px"><b
            class="q" id="vertical"></b><div style="width: 500px; height: 10px"></div></div>"#,
    );
    assert_eq!(met(&mut doc, "plain", "scrollable"), "");
    assert_eq!(met(&mut doc, "fits", "scrollable"), "");
    assert_eq!(met(&mut doc, "hidden", "scrollable"), "bottom block-end y block");
    // The logical ones go by its own writing mode.
    assert_eq!(met(&mut doc, "vertical", "scrollable"), "right block-end x block");
}

#[test]
fn scrollable_follows_what_the_box_holds() {
    let mut doc = page(
        r#"<style>.big { height: 500px }</style>
        <div class="k" style="overflow: auto; height: 50px"><b class="q" id="q"></b><div id="c"></div></div>"#,
    );
    assert_eq!(met(&mut doc, "q", "scrollable"), "");
    let c = id(&doc, "c");
    step(&mut doc, |d| _ = d.set_attr(c, "class", Some("big")));
    assert_eq!(met(&mut doc, "q", "scrollable"), "bottom block-end y block");
    step(&mut doc, |d| _ = d.set_attr(c, "class", None));
    assert_eq!(met(&mut doc, "q", "scrollable"), "");
}

#[test]
fn scrolled_keeps_the_way_it_last_went_on_each_axis() {
    let mut doc = page(BOX);
    let s = id(&doc, "s");
    assert_eq!(met(&mut doc, "q", "scrolled"), "");
    // Sent somewhere, it wasn't scrolled any way.
    step(&mut doc, |d| _ = d.scroll_to(s, (0.0, 50.0)));
    assert_eq!(met(&mut doc, "q", "scrolled"), "");
    step(&mut doc, |d| _ = d.scroll_by(s, (0.0, 30.0)));
    assert_eq!(met(&mut doc, "q", "scrolled"), "bottom block-end y block");
    step(&mut doc, |d| _ = d.scroll_by(s, (20.0, -10.0)));
    let both = "top right block-start inline-end x y block inline";
    assert_eq!(met(&mut doc, "q", "scrolled"), both);
    step(&mut doc, |d| _ = d.scroll_to(s, (0.0, 200.0)));
    assert_eq!(met(&mut doc, "q", "scrolled"), both);
    let at = Pointer::mouse(50.0, 50.0);
    step(&mut doc, |d| _ = d.input(User::FIRST, Input::PointerMove(at)));
    step(&mut doc, |d| {
        _ = d.input(User::FIRST, Input::Wheel { dx: 0.0, dy: 60.0 })
    });
    assert_eq!(
        met(&mut doc, "q", "scrolled"),
        "right bottom block-end inline-end x y block inline"
    );
    // At the end, a wheel that moves nothing says nothing.
    step(&mut doc, |d| _ = d.scroll_by(s, (0.0, -999.0)));
    step(&mut doc, |d| {
        _ = d.input(User::FIRST, Input::Wheel { dx: 0.0, dy: -60.0 })
    });
    assert_eq!(met(&mut doc, "q", "scrolled"), both);
}

fn strip(css: &str, item: &str) -> Document {
    let items: String = (0..5)
        .map(|i| format!(r#"<div class="k i"><b class="q" id="i{i}"></b></div>"#))
        .collect();
    page(&format!(
        "<style>#s {{ overflow: auto; height: 100px; width: 200px; display: flex; scroll-snap-type: x mandatory; {css} }}
         .i {{ flex: 0 0 100px; scroll-snap-align: start; {item} }}</style><div id=\"s\">{items}</div>"
    ))
}

fn snapped(doc: &mut Document) -> Vec<(usize, String)> {
    (0..5)
        .map(|i| (i, met(doc, &format!("i{i}"), "snapped")))
        .filter(|(_, m)| !m.is_empty())
        .collect()
}

#[test]
fn snapped_is_what_the_scroll_container_rests_on() {
    let mut doc = strip("", "");
    let s = id(&doc, "s");
    let on = |i: usize| vec![(i, "x inline".to_string())];
    assert_eq!(snapped(&mut doc), on(0));
    step(&mut doc, |d| _ = d.scroll_to(s, (100.0, 0.0)));
    assert_eq!(snapped(&mut doc), on(1));
    // Of the last two, neither of which gets further, the first.
    step(&mut doc, |d| _ = d.scroll_to(s, (999.0, 0.0)));
    assert_eq!(snapped(&mut doc), on(3));
    // Between two, what it would snap to.
    let at = Pointer::mouse(50.0, 50.0);
    step(&mut doc, |d| _ = d.input(User::FIRST, Input::PointerMove(at)));
    step(&mut doc, |d| {
        _ = d.input(User::FIRST, Input::Wheel { dx: -60.0, dy: 0.0 })
    });
    assert_eq!(snapped(&mut doc), on(2));

    // One that glides is where it's going from the start.
    let mut doc = strip("scroll-behavior: smooth", "");
    let s = id(&doc, "s");
    step(&mut doc, |d| _ = d.scroll_to(s, (200.0, 0.0)));
    assert_eq!(snapped(&mut doc), on(2));
    for i in 1..=90 {
        step(&mut doc, |d| _ = d.set_time(f64::from(i) / 60.0));
        assert_eq!(snapped(&mut doc), on(2));
    }
    assert_eq!(doc.scroll_offset(s), (200.0, 0.0));

    // Off the axis it snaps in, and with nothing near enough, there's none.
    assert_eq!(snapped(&mut strip("", "scroll-snap-align: start none")), []);
    let mut doc = strip("scroll-snap-type: x proximity", "scroll-snap-align: end");
    assert_eq!(snapped(&mut doc), on(0));
    // On both axes.
    let mut doc = strip("scroll-snap-type: both mandatory", "height: 300px");
    assert_eq!(snapped(&mut doc), [(0, SNAPS.to_string())]);
}

/// What's in the item a scroll lands on is laid out again in the same update, as are its own generated boxes.
#[test]
fn answers_restyle_and_lay_out_what_they_change() {
    let mut doc = strip("", "");
    let css = "@container scroll-state(snapped: x) { b { display: block; height: 40px; background: red } }
        .k::after { content: \"\"; display: block; height: 5px }
        @container scroll-state(snapped) { .k::after { height: 9px } }";
    doc.set_stylesheet("more.css", css);
    step(&mut doc, |_| {});
    let height = |d: &Document, q: &str| d.element_rect(id(d, q)).map_or(0.0, |r| r.h);
    let s = id(&doc, "s");
    for i in [0, 2, 1, 3] {
        step(&mut doc, |d| _ = d.scroll_to(s, (i as f32 * 100.0, 0.0)));
        for j in 0..5 {
            assert_eq!(height(&doc, &format!("i{j}")) == 40.0, i == j, "{j} at {i}");
        }
    }
}
