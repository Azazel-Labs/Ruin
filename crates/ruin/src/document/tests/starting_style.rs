//! `@starting-style`: what an element that wasn't drawn before transitions from, as CSS Transitions 2 has it.

use super::*;

fn page(rules: &str, body: &str) -> Document {
    Document::from_html(
        "starting-style",
        &format!("<style>body{{margin:0}}.t{{width:100px;height:20px;background:#28c}}{rules}</style>{body}"),
    )
}

fn value(doc: &Document, id: &str, p: Animatable) -> Option<AnimatedValue> {
    let n = doc.element_by_id(id).unwrap();
    let t = doc.transitions().iter().find(|t| t.node == n && t.property == p)?;
    Some(t.at(doc.time()))
}

fn opacity(doc: &Document, id: &str) -> f32 {
    match value(doc, id, Animatable::Opacity) {
        Some(AnimatedValue::Opacity(v)) => v,
        _ => 1.0,
    }
}

/// Where the transition of `id`'s transform has moved it.
fn moved(doc: &Document, id: &str) -> (f32, f32) {
    match value(doc, id, Animatable::Transform) {
        Some(AnimatedValue::Transform(v)) => {
            let m = v.matrix();
            (m[4], m[5])
        }
        _ => (0.0, 0.0),
    }
}

const FADE: &str = ".t{transition:opacity 1s linear}@starting-style{.t{opacity:0}}";

#[test]
fn the_first_frame_starts_from_it() {
    let mut doc = page(FADE, "<div class='t' id='a'></div>");
    step(&mut doc, |_| {});
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(opacity(&doc, "a"), 0.0);
    assert!(doc.is_animating());
    step(&mut doc, |d| d.set_time(0.25));
    assert_eq!(opacity(&doc, "a"), 0.25);
    step(&mut doc, |d| d.set_time(1.0));
    assert!(!doc.is_animating());
    // Its style never had the rule's.
    let n = doc.element_by_id("a").unwrap();
    assert_eq!(doc.current().unwrap().styles.get(n).unwrap().opacity, 1.0);
}

#[test]
fn what_is_added_or_shown_starts_from_it_and_what_was_there_does_not() {
    let mut doc = page(
        &format!("{FADE}.off{{display:none}}"),
        "<div class='t' id='a'></div><div id='box' class='off'><div class='t' id='b'></div></div>",
    );
    step(&mut doc, |_| {});
    step(&mut doc, |d| d.set_time(2.0));
    assert!(doc.transitions().is_empty());
    // Shown with what it's in.
    let holder = doc.element_by_id("box").unwrap();
    step(&mut doc, |d| {
        d.set_class(holder, "off", false);
    });
    assert_eq!((opacity(&doc, "a"), opacity(&doc, "b")), (1.0, 0.0));
    // Added.
    step(&mut doc, |d| d.set_time(2.5));
    step(&mut doc, |d| {
        d.insert_html(holder, None, "<div class='t' id='c'></div>").unwrap();
    });
    assert_eq!((opacity(&doc, "b"), opacity(&doc, "c")), (0.5, 0.0));
    // A change of what's there transitions from what it is.
    step(&mut doc, |d| d.set_time(5.0));
    let a = doc.element_by_id("a").unwrap();
    step(&mut doc, |d| {
        d.set_attr(a, "style", Some("opacity:0.5"));
    });
    assert_eq!(opacity(&doc, "a"), 1.0);
}

#[test]
fn percentages_are_of_the_box_it_gets() {
    let rules = ".t{transition:transform 1s linear}@starting-style{.t{transform:translate(50%,100%)}}";
    let mut doc = page(rules, "<div id='box'><div class='t' id='a'></div></div>");
    step(&mut doc, |_| {});
    assert_eq!(moved(&doc, "a"), (50.0, 20.0));
    let holder = doc.element_by_id("box").unwrap();
    step(&mut doc, |d| {
        d.insert_html(holder, None, "<div class='t' id='b' style='width:300px'></div>")
            .unwrap();
    });
    assert_eq!(moved(&doc, "b"), (150.0, 20.0));
    step(&mut doc, |d| d.set_time(0.5));
    assert_eq!(moved(&doc, "a"), (25.0, 10.0));
    assert_eq!(moved(&doc, "b"), (75.0, 10.0));
}

#[test]
fn layout_properties_start_from_it() {
    let rules = ".t{transition:height 1s linear}@starting-style{.t{height:0}}";
    let mut doc = page(rules, "<div id='box'><p>one</p></div>");
    step(&mut doc, |_| {});
    let holder = doc.element_by_id("box").unwrap();
    step(&mut doc, |d| {
        d.insert_html(holder, None, "<div class='t' id='a'></div>").unwrap();
    });
    let height = |doc: &Document| {
        let n = doc.element_by_id("a").unwrap();
        doc.current().unwrap().layout.box_of(n).unwrap().rect.h
    };
    assert_eq!(height(&doc), 0.0);
    step(&mut doc, |d| d.set_time(0.5));
    assert_eq!(height(&doc), 10.0);
}

#[test]
fn it_cascades_with_the_other_rules() {
    // By specificity, then order: a rule after it wins, and a more specific one.
    let rules = ".t{transition:opacity 1s}@starting-style{.t{opacity:0}}.t{opacity:0.5}\
                 @starting-style{#b{opacity:0.25}}";
    let mut doc = page(rules, "<div class='t' id='a'></div><div class='t' id='b'></div>");
    step(&mut doc, |_| {});
    assert_eq!(value(&doc, "a", Animatable::Opacity), None);
    assert_eq!(opacity(&doc, "b"), 0.25);
}

#[test]
fn it_nests_in_rules_and_groups() {
    let rules = ".t{opacity:1;transition:opacity 1s;@starting-style{opacity:0.5}\
                 @media (min-width:100px){@starting-style{&#b{opacity:0.25}}}\
                 @media (min-width:9000px){@starting-style{&{opacity:0}}}}";
    let mut doc = page(rules, "<div class='t' id='a'></div><div class='t' id='b'></div>");
    step(&mut doc, |_| {});
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!((opacity(&doc, "a"), opacity(&doc, "b")), (0.5, 0.25));
}

#[test]
fn generated_boxes_start_from_it() {
    let rules = ".t.on::before{content:'x';transition:opacity 1s linear}@starting-style{.t.on::before{opacity:0}}";
    let mut doc = page(rules, "<div class='t' id='a'></div>");
    step(&mut doc, |_| {});
    let a = doc.element_by_id("a").unwrap();
    step(&mut doc, |d| {
        d.set_class(a, "on", true);
    });
    assert_eq!(doc.transitions().len(), 1);
    assert_eq!(doc.transitions()[0].at(0.0), AnimatedValue::Opacity(0.0));
    step(&mut doc, |d| d.set_time(0.5));
    assert_eq!(doc.transitions()[0].at(0.5), AnimatedValue::Opacity(0.5));
}

#[test]
fn registered_properties_and_font_size_start_from_it() {
    let rules = "@property --w{syntax:'<length>';inherits:false;initial-value:0px}\
                 .t{--w:80px;width:var(--w);font-size:20px;transition:--w 1s linear,font-size 1s linear}\
                 @starting-style{.t{--w:20px;font-size:10px}}";
    let mut doc = page(rules, "<div id='box'><div class='t' id='a'></div></div>");
    let width = |doc: &Document, id: &str| {
        let n = doc.element_by_id(id).unwrap();
        let f = doc.current().unwrap();
        (f.layout.box_of(n).unwrap().rect.w, f.styles.get(n).unwrap().font_size)
    };
    step(&mut doc, |_| {});
    assert_eq!(width(&doc, "a"), (20.0, 10.0));
    step(&mut doc, |d| d.set_time(0.5));
    assert_eq!(width(&doc, "a"), (50.0, 15.0));
    let holder = doc.element_by_id("box").unwrap();
    step(&mut doc, |d| {
        d.insert_html(holder, None, "<div class='t' id='b'></div>").unwrap();
    });
    assert_eq!(width(&doc, "b"), (20.0, 10.0));
    step(&mut doc, |d| d.set_time(1.0));
    assert_eq!(width(&doc, "b"), (50.0, 15.0));
}

#[test]
fn a_prelude_is_an_error() {
    let doc = page("@starting-style .t{opacity:0}", "<div class='t'></div>");
    assert_eq!(doc.diagnostics()[0].code, "invalid-starting-style");
}

/// Rows added to a list that was there: each starts for itself, and the events say so.
#[test]
fn events_report_what_enters() {
    let mut doc = page(FADE, "<div id='box'></div>");
    doc.set_event_log(true);
    step(&mut doc, |_| {});
    let holder = doc.element_by_id("box").unwrap();
    doc.insert_html(holder, None, "<div class='t'></div><div class='t'></div>")
        .unwrap();
    doc.update(viewport());
    let started = doc.transition_events().iter();
    assert_eq!(started.filter(|e| e.kind == TransitionEventKind::Start).count(), 2);
}
