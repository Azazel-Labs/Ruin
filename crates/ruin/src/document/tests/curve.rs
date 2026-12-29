//! `-ruin-host-bend`: the page says how its panel bends, and transitions and animates it; nothing of the page moves.

use super::*;
use crate::style::Bend;

fn page(rules: &str) -> Document {
    let mut doc = Document::from_html(
        "curve",
        &format!("<html><style>{rules}</style><div id='a'>Text</div></html>"),
    );
    step(&mut doc, |_| {});
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc
}

fn near(doc: &Document, degrees: f32) {
    bent(doc, Bend::Y(degrees));
}

fn bent(doc: &Document, as_: Bend) {
    let now = doc.host_bend().expect("a bend");
    assert!(
        (now.degrees() - as_.degrees()).abs() < 0.01 && now.by(0.0) == as_.by(0.0),
        "{now:?} != {as_:?}"
    );
}

#[test]
fn the_root_element_says_how_the_page_is_bent() {
    assert_eq!(page("").host_bend(), None);
    assert_eq!(page(":root{-ruin-host-bend:auto}").host_bend(), None);
    near(&page(":root{-ruin-host-bend:y 44deg}"), 44.0);
    near(&page(":root{-ruin-host-bend:y -.1turn}"), -36.0);
    near(&page(":root{--how:20deg;-ruin-host-bend:y calc(var(--how) * 2)}"), 40.0);
    near(&page(":root{-ruin-host-bend:20deg y}"), 20.0);
    bent(&page(":root{-ruin-host-bend:x 30deg}"), Bend::X(30.0));
    bent(&page(":root{-ruin-host-bend:-30deg x}"), Bend::X(-30.0));
    bent(&page(":root{-ruin-host-bend:dome .25turn}"), Bend::Dome(90.0));
    // Its name in 0.220.
    near(&page(":root{-ruin-bend:y 20deg}"), 20.0);
}

#[test]
fn it_transitions_and_turns_back() {
    let mut doc = page(
        ":root{-ruin-host-bend:y 0deg;transition:-ruin-host-bend 1s linear}:root:has(#a.on){-ruin-host-bend:y 40deg}",
    );
    let a = doc.element_by_id("a").unwrap();
    near(&doc, 0.0);
    step(&mut doc, |d| _ = d.set_class(a, "on", true));
    near(&doc, 0.0);
    step(&mut doc, |d| d.set_time(0.5));
    near(&doc, 20.0);
    assert!(doc.is_animating());
    // Half the way back takes half the time.
    step(&mut doc, |d| _ = d.set_class(a, "on", false));
    near(&doc, 20.0);
    step(&mut doc, |d| d.set_time(0.75));
    near(&doc, 10.0);
    step(&mut doc, |d| d.set_time(1.1));
    near(&doc, 0.0);
    assert!(!doc.is_animating());
}

/// Bending another way goes through flat, or there's nothing between the two; and a flat page goes any way.
#[test]
fn another_way_is_no_transition_but_from_flat() {
    let to = |from: &str, to: &str| {
        let mut doc = page(&format!(
            ":root{{-ruin-host-bend:{from};transition:-ruin-host-bend 1s linear}}:root:has(#a.on){{-ruin-host-bend:{to}}}",
        ));
        let a = doc.element_by_id("a").unwrap();
        step(&mut doc, |d| _ = d.set_class(a, "on", true));
        step(&mut doc, |d| d.set_time(0.25));
        doc
    };
    bent(&to("x 0deg", "x 40deg"), Bend::X(10.0));
    bent(&to("y 0deg", "x 40deg"), Bend::X(10.0));
    bent(&to("dome 40deg", "y 0deg"), Bend::Dome(30.0));
    let there = to("y 40deg", "x 40deg");
    bent(&there, Bend::X(40.0));
    assert!(!there.is_animating());
}

#[test]
fn it_animates_with_keyframes() {
    let mut doc = page(
        "@keyframes unroll{from{-ruin-host-bend:y 0deg}50%{-ruin-host-bend:y 60deg}}:root{-ruin-host-bend:y 44deg;animation:unroll 2s linear}",
    );
    near(&doc, 0.0);
    step(&mut doc, |d| d.set_time(0.5));
    near(&doc, 30.0);
    step(&mut doc, |d| d.set_time(1.5));
    near(&doc, 52.0);
    step(&mut doc, |d| d.set_time(2.5));
    near(&doc, 44.0);
}

#[test]
fn elsewhere_than_on_the_root_it_is_reported() {
    let mut doc = Document::from_html(
        "curve",
        "<html><style>#a{-ruin-host-bend:y 20deg}</style><div id='a'>Text</div></html>",
    );
    doc.update(viewport());
    let found = &doc.current().unwrap().diagnostics;
    assert!(found.iter().any(|d| d.message.contains("-ruin-host-bend")), "{found:?}");
    assert_eq!(doc.host_bend(), None);
    // All the way around meets itself, a dome is half a ball at most, and which way is always said.
    for value in [
        "y 360deg",
        "x -360deg",
        "dome 181deg",
        "20deg",
        "z 20deg",
        "y",
        "y 20deg y",
        "y 20deg x",
        "x y 20deg",
    ] {
        let doc = Document::from_html("curve", &format!("<style>:root{{-ruin-host-bend:{value}}}</style>"));
        assert!(!doc.diagnostics().is_empty(), "{value}");
    }
}
