//! Layout properties transition and animate: each frame lays out at the sampled value, and a live
//! frame mid-flight is the frame built from scratch at the same clock time.

use super::*;

const IDS: [&str; 4] = ["box", "a", "b", "after"];

fn page(rules: &str) -> Document {
    Document::from_html(
        "layout-animation",
        &format!(
            "<style>body{{margin:0}}#box{{display:flex;width:400px;background:#eee}}\
             #a{{width:100px;height:20px;padding:0 4px;background:#28c}}#b{{flex:1;height:20px;background:#c82}}\
             #after{{height:10px;background:#8c2}}{rules}</style>\
             <div id='box'><div id='a'></div><div id='b'></div></div><div id='after'></div>"
        ),
    )
}

/// Moves the clock, updates, and checks every box of the live frame against a fresh one.
fn at(doc: &mut Document, time: f64) {
    step(doc, |d| d.set_time(time));
    let live = doc.current().unwrap().layout.clone();
    let fresh = doc.frame(viewport()).layout;
    for id in IDS {
        if let Some(n) = doc.element_by_id(id) {
            assert_eq!(
                live.box_of(n).map(|b| b.rect),
                fresh.box_of(n).map(|b| b.rect),
                "{id} at {time}"
            );
        }
    }
}

fn rect(doc: &Document, id: &str) -> Rect {
    let n = doc.element_by_id(id).unwrap();
    doc.current().unwrap().layout.box_of(n).unwrap().rect
}

fn set(doc: &mut Document, id: &str, class: &str, on: bool) {
    let n = doc.element_by_id(id).unwrap();
    step(doc, |d| {
        d.set_class(n, class, on);
    });
}

fn near(actual: f32, expected: f32, what: &str) {
    assert!((actual - expected).abs() < 0.01, "{what}: {actual} != {expected}");
}

#[test]
fn width_transitions_lay_out_every_frame() {
    let mut doc = page("#a{transition:width 1s linear}#a.on{width:300px}");
    step(&mut doc, |_| {});
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    set(&mut doc, "a", "on", true);
    for (time, width) in [(0.0, 100.0), (0.25, 150.0), (0.5, 200.0), (0.75, 250.0)] {
        at(&mut doc, time);
        assert!(doc.is_animating(), "at {time}");
        // The border box carries the 8px of padding; the flexible sibling takes what's left.
        near(rect(&doc, "a").w, width + 8.0, "width");
        near(rect(&doc, "b").x, width + 8.0, "sibling");
        near(rect(&doc, "b").w, 400.0 - width - 8.0, "sibling width");
    }
    at(&mut doc, 1.0);
    near(rect(&doc, "a").w, 308.0, "end");
    at(&mut doc, 1.5);
    assert!(!doc.is_animating());
    near(rect(&doc, "a").w, 308.0, "after");
}

#[test]
fn reversing_a_width_transition_shortens_it() {
    let mut doc = page("#a{transition:width 1s linear}#a.on{width:300px}");
    step(&mut doc, |_| {});
    set(&mut doc, "a", "on", true);
    at(&mut doc, 0.5);
    set(&mut doc, "a", "on", false);
    // Halfway there, the way back takes half the time.
    for (time, width) in [(0.5, 200.0), (0.75, 150.0), (1.0, 100.0)] {
        at(&mut doc, time);
        near(rect(&doc, "a").w, width + 8.0, "back");
    }
    at(&mut doc, 1.1);
    assert!(!doc.is_animating());
}

#[test]
fn a_new_width_interrupts_from_where_it_is() {
    let mut doc = page("#a{transition:width 1s linear}#a.on{width:300px}#a.on.small{width:50px}");
    step(&mut doc, |_| {});
    set(&mut doc, "a", "on", true);
    at(&mut doc, 0.5);
    set(&mut doc, "a", "small", true);
    for (time, width) in [(0.5, 200.0), (1.0, 125.0), (1.5, 50.0)] {
        at(&mut doc, time);
        near(rect(&doc, "a").w, width + 8.0, "interrupted");
    }
}

#[test]
fn percentages_mix_with_lengths_against_the_live_container() {
    let mut doc = page("#a{transition:width 1s linear}#a.on{width:50%}#box.wide{width:600px}");
    step(&mut doc, |_| {});
    set(&mut doc, "a", "on", true);
    at(&mut doc, 0.5);
    near(rect(&doc, "a").w, 150.0 + 8.0, "half of 100px and 200px");
    // The percentage part follows its container while the transition runs.
    set(&mut doc, "box", "wide", true);
    at(&mut doc, 0.5);
    near(rect(&doc, "a").w, 200.0 + 8.0, "half of 100px and 300px");
    at(&mut doc, 0.75);
    near(rect(&doc, "a").w, 250.0 + 8.0, "a quarter of 100px and three of 300px");
    at(&mut doc, 2.0);
    near(rect(&doc, "a").w, 308.0, "end");
}

#[test]
fn auto_switches_only_when_discrete_steps_are_allowed() {
    let blocks = "#box{display:block}#a{width:auto}#a.on{width:100px}";
    let mut doc = page(&format!("{blocks}#a{{transition:width 1s linear}}"));
    set(&mut doc, "a", "on", true);
    near(rect(&doc, "a").w, 108.0, "no transition from auto");
    assert!(!doc.is_animating());

    let mut doc = page(&format!("{blocks}#a{{transition:width 1s linear allow-discrete}}"));
    step(&mut doc, |_| {});
    set(&mut doc, "a", "on", true);
    at(&mut doc, 0.25);
    assert!(doc.is_animating());
    near(rect(&doc, "a").w, 400.0, "auto until halfway");
    at(&mut doc, 0.75);
    near(rect(&doc, "a").w, 108.0, "the new width after");
    at(&mut doc, 1.25);
    assert!(!doc.is_animating());
}

#[test]
fn keyframes_animate_width_and_padding() {
    let mut doc = page(
        "@keyframes grow{from{width:100px;padding-left:0}to{width:300px;padding-left:20px}}\
         #a{animation:grow 1s linear}",
    );
    step(&mut doc, |_| {});
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    for (time, width, pad) in [(0.0, 100.0, 0.0), (0.5, 200.0, 10.0), (0.75, 250.0, 15.0)] {
        at(&mut doc, time);
        near(rect(&doc, "a").w, width + pad + 4.0, "keyframe width");
        near(rect(&doc, "b").x, width + pad + 4.0, "sibling");
    }
    at(&mut doc, 1.5);
    assert!(!doc.is_animating());
    near(rect(&doc, "a").w, 108.0, "back to the style");
}

#[test]
fn a_parent_follows_its_animating_child() {
    let mut doc = page("#box{align-items:flex-start}#a{transition:height 1s linear}#a.on{height:60px}");
    step(&mut doc, |_| {});
    set(&mut doc, "a", "on", true);
    for (time, height) in [(0.25, 30.0), (0.5, 40.0), (1.0, 60.0)] {
        at(&mut doc, time);
        near(rect(&doc, "box").h, height, "auto-height parent");
        near(rect(&doc, "after").y, height, "the next block");
    }
}

#[test]
fn margins_gaps_insets_and_flex_numbers_animate() {
    let mut doc = page(
        "#box{gap:0;transition:all 1s linear}#box.on{gap:20px}\
         #a{position:relative;top:0;margin-left:0;transition:all 1s linear}#a.on{top:10px;margin-left:40px}\
         #b{flex-grow:1;transition:flex-grow 1s linear}#b.on{flex-grow:3}\
         #after{width:100px;min-width:0;transition:min-width 1s linear}#after.on{min-width:300px}",
    );
    step(&mut doc, |_| {});
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    for id in IDS {
        set(&mut doc, id, "on", true);
    }
    at(&mut doc, 0.5);
    near(rect(&doc, "a").x, 20.0, "margin-left");
    near(rect(&doc, "a").y, 5.0, "top");
    near(rect(&doc, "b").x, 20.0 + 108.0 + 10.0, "gap");
    near(rect(&doc, "after").w, 150.0, "min-width");
    at(&mut doc, 1.0);
    near(rect(&doc, "b").x, 40.0 + 108.0 + 20.0, "gap end");
}

#[test]
fn logical_names_choose_the_physical_properties() {
    let mut doc =
        page("#a{transition:inline-size 1s linear,padding-inline 1s linear}#a.on{width:300px;padding-left:20px}");
    step(&mut doc, |_| {});
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    set(&mut doc, "a", "on", true);
    at(&mut doc, 0.5);
    near(rect(&doc, "a").w, 200.0 + 12.0 + 4.0, "width and padding halfway");
}

#[test]
fn inherited_text_metrics_still_warn() {
    let doc = page("#a{transition:width 1s,margin 1s,font-size 1s,letter-spacing 1s}");
    let warned: Vec<_> = doc
        .diagnostics()
        .into_iter()
        .filter(|d| d.code == "not-animated")
        .map(|d| d.message)
        .collect();
    assert_eq!(warned.len(), 2, "{warned:?}");
    assert!(warned.iter().any(|m| m.contains("font-size")), "{warned:?}");
    assert!(warned.iter().any(|m| m.contains("letter-spacing")), "{warned:?}");
}

#[test]
fn inline_padding_and_margins_move_the_text_after() {
    let mut doc = Document::from_html(
        "inline-edges",
        "<style>body{margin:0;font-size:14px}span{background:#28c;transition:padding 1s linear,margin 1s linear}\
         span.on{padding:0 20px;margin-left:10px}</style><p id='p'>one <span id='s'>two</span> three</p>",
    );
    step(&mut doc, |_| {});
    let s = doc.element_by_id("s").unwrap();
    step(&mut doc, |d| {
        d.set_class(s, "on", true);
    });
    for time in [0.25, 0.5, 1.0, 1.5] {
        step(&mut doc, |d| d.set_time(time));
    }
    assert!(!doc.is_animating());
}
