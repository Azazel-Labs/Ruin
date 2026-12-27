//! `-ruin-curve`: the page says how its panel bends, and transitions and animates it; nothing of the page moves.

use super::*;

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
    let now = doc.curve().expect("a curve");
    assert!((now - degrees).abs() < 0.01, "{now} != {degrees}");
}

#[test]
fn the_root_element_says_how_the_page_is_bent() {
    assert_eq!(page("").curve(), None);
    assert_eq!(page(":root{-ruin-curve:auto}").curve(), None);
    near(&page(":root{-ruin-curve:44deg}"), 44.0);
    near(&page(":root{-ruin-curve:-.1turn}"), -36.0);
    near(&page(":root{--how:20deg;-ruin-curve:calc(var(--how) * 2)}"), 40.0);
}

#[test]
fn it_transitions_and_turns_back() {
    let mut doc = page(":root{-ruin-curve:0deg;transition:-ruin-curve 1s linear}:root:has(#a.on){-ruin-curve:40deg}");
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

#[test]
fn it_animates_with_keyframes() {
    let mut doc = page(
        "@keyframes unroll{from{-ruin-curve:0deg}50%{-ruin-curve:60deg}}:root{-ruin-curve:44deg;animation:unroll 2s linear}",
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
        "<html><style>#a{-ruin-curve:20deg}</style><div id='a'>Text</div></html>",
    );
    doc.update(viewport());
    let found = &doc.current().unwrap().diagnostics;
    assert!(found.iter().any(|d| d.message.contains("-ruin-curve")), "{found:?}");
    assert_eq!(doc.curve(), None);
    // All the way around meets itself.
    let doc = Document::from_html("curve", "<style>:root{-ruin-curve:360deg}</style>");
    assert!(!doc.diagnostics().is_empty());
}
