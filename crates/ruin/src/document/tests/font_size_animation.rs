//! `font-size` transitions and animates: each update restyles the element with its size of the time, so what's
//! measured in `em`, its text and its children's sizes follow, and a live frame mid-flight is the frame built from
//! scratch at the same time.

use super::*;

fn page(rules: &str, body: &str) -> Document {
    let doc = Document::from_html("font-size", &format!("<style>body{{margin:0}}{rules}</style>{body}"));
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc
}

fn at(doc: &mut Document, time: f64) -> Damage {
    step(doc, |d| d.set_time(time))
}

fn set(doc: &mut Document, id: &str, class: &str, on: bool) {
    let n = doc.element_by_id(id).unwrap();
    step(doc, |d| {
        d.set_class(n, class, on);
    });
}

fn size(doc: &Document, id: &str) -> f32 {
    let n = doc.element_by_id(id).unwrap();
    doc.current().unwrap().styles.get(n).unwrap().font_size
}

fn width(doc: &Document, id: &str) -> f32 {
    let n = doc.element_by_id(id).unwrap();
    doc.current().unwrap().layout.box_of(n).unwrap().rect.w
}

fn near(actual: f32, expected: f32, what: &str) {
    assert!((actual - expected).abs() < 0.01, "{what}: {actual} != {expected}");
}

#[test]
fn a_font_size_transition_carries_em_lengths_and_children_along() {
    let mut doc = page(
        "#a{font-size:10px;width:10em;height:2em;transition:font-size 1s linear}#a.big{font-size:30px}\
         #c{width:5em;height:1em;font-size:0.5em}",
        "<div id='a'>Text<div id='c'></div></div>",
    );
    step(&mut doc, |_| {});
    near(width(&doc, "a"), 100.0, "initial");
    set(&mut doc, "a", "big", true);
    // The change's own update draws where the transition starts.
    near(size(&doc, "a"), 10.0, "start");
    for (time, px) in [(0.25, 15.0), (0.5, 20.0), (0.75, 25.0)] {
        at(&mut doc, time);
        assert!(doc.is_animating(), "at {time}");
        near(size(&doc, "a"), px, "size");
        near(width(&doc, "a"), px * 10.0, "em width");
        near(size(&doc, "c"), px / 2.0, "child's size");
        near(width(&doc, "c"), px / 2.0 * 5.0, "child's em width");
    }
    at(&mut doc, 1.0);
    near(size(&doc, "a"), 30.0, "end");
    assert!(!doc.is_animating());
    assert!(matches!(at(&mut doc, 1.5), Damage::None));
}

#[test]
fn reversing_a_font_size_transition_shortens_it() {
    let mut doc = page(
        "#a{font-size:10px;transition:font-size 1s linear}#a.big{font-size:30px}",
        "<div id='a'>Text</div>",
    );
    step(&mut doc, |_| {});
    set(&mut doc, "a", "big", true);
    at(&mut doc, 0.5);
    near(size(&doc, "a"), 20.0, "halfway");
    set(&mut doc, "a", "big", false);
    // Halfway there, the way back takes half the time.
    at(&mut doc, 0.75);
    near(size(&doc, "a"), 15.0, "on the way back");
    at(&mut doc, 1.0);
    near(size(&doc, "a"), 10.0, "back");
    assert!(!doc.is_animating());
}

#[test]
fn other_changes_mid_flight_keep_the_font_size_transition_going() {
    let mut doc = page(
        "#a{font-size:10px;transition:font-size 1s linear}#a.big{font-size:30px}#a.red{color:red}",
        "<div id='a'>Text</div>",
    );
    step(&mut doc, |_| {});
    set(&mut doc, "a", "big", true);
    at(&mut doc, 0.5);
    set(&mut doc, "a", "red", true);
    near(size(&doc, "a"), 20.0, "after an unrelated change");
    at(&mut doc, 0.75);
    near(size(&doc, "a"), 25.0, "still going");
    at(&mut doc, 1.0);
    near(size(&doc, "a"), 30.0, "end");
}

#[test]
fn a_transition_list_without_font_size_stops_its_transition() {
    let mut doc = page(
        "#a{font-size:10px;transition:font-size 1s linear}#a.big{font-size:30px}#a.off{transition:color 1s}",
        "<div id='a'>Text</div>",
    );
    step(&mut doc, |_| {});
    set(&mut doc, "a", "big", true);
    at(&mut doc, 0.5);
    set(&mut doc, "a", "off", true);
    near(size(&doc, "a"), 30.0, "stopped");
    assert!(!doc.is_animating());
}

#[test]
fn keyframes_animate_the_font_size_in_em_of_the_parent() {
    let mut doc = page(
        "@keyframes grow { from { font-size: 1em } to { font-size: 3em } }\
         #p{font-size:10px}#a{width:10em;height:1em;animation:grow 1s linear forwards}",
        "<div id='p'><div id='a'>Text</div></div>",
    );
    step(&mut doc, |_| {});
    near(size(&doc, "a"), 10.0, "start");
    at(&mut doc, 0.5);
    assert!(doc.is_animating());
    near(size(&doc, "a"), 20.0, "halfway");
    near(width(&doc, "a"), 200.0, "em width");
    at(&mut doc, 1.0);
    near(size(&doc, "a"), 30.0, "held by fill");
    assert!(!doc.is_animating());
}

#[test]
fn a_font_size_keyframe_leaves_its_ends_to_the_element_and_important_wins() {
    let mut doc = page(
        "@keyframes pulse { 50% { font-size: 20px } }\
         #a{font-size:12px;animation:pulse 1s linear}\
         #b{font-size:12px !important;animation:pulse 1s linear}",
        "<div id='a'>A</div><div id='b'>B</div>",
    );
    step(&mut doc, |_| {});
    at(&mut doc, 0.25);
    near(size(&doc, "a"), 16.0, "a quarter");
    near(size(&doc, "b"), 12.0, "important");
    at(&mut doc, 0.75);
    near(size(&doc, "a"), 16.0, "three quarters");
    at(&mut doc, 1.0);
    near(size(&doc, "a"), 12.0, "its own");
}
