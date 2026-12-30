//! Registered custom properties (`@property`) transition and animate: each update restyles what reads them at the
//! clock's time, and a live frame mid-flight is the frame built from scratch at the same time.

use super::*;

fn page(rules: &str, body: &str) -> Document {
    let doc = Document::from_html(
        "registered",
        &format!("<style>body{{margin:0}}#a{{height:20px;background:#28c}}{rules}</style>{body}"),
    );
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc
}

const W: &str = "@property --w { syntax: '<length>'; inherits: false; initial-value: 100px }";

/// Moves the clock and updates, checking the live frame against a fresh one.
fn at(doc: &mut Document, time: f64) -> Damage {
    step(doc, |d| d.set_time(time))
}

fn set(doc: &mut Document, id: &str, class: &str, on: bool) {
    let n = doc.element_by_id(id).unwrap();
    step(doc, |d| {
        d.set_class(n, class, on);
    });
}

fn width(doc: &Document, id: &str) -> f32 {
    let n = doc.element_by_id(id).unwrap();
    doc.current().unwrap().layout.box_of(n).unwrap().rect.w
}

fn custom(doc: &Document, id: &str, name: &str) -> Option<String> {
    let n = doc.element_by_id(id).unwrap();
    let style = doc.current().unwrap().styles.get(n)?;
    style.custom_property(name).map(str::to_string)
}

fn near(actual: f32, expected: f32, what: &str) {
    assert!((actual - expected).abs() < 0.01, "{what}: {actual} != {expected}");
}

#[test]
fn transitions_restyle_what_reads_them_every_frame() {
    let mut doc = page(
        &format!("{W}#a{{width:var(--w);transition:--w 1s linear}}#a.on{{--w:300px}}"),
        "<div id='a'></div>",
    );
    step(&mut doc, |_| {});
    near(width(&doc, "a"), 100.0, "initial value");
    assert!(!doc.is_animating());
    set(&mut doc, "a", "on", true);
    // The change's own update draws where the transition starts.
    near(width(&doc, "a"), 100.0, "start");
    for (time, w) in [(0.25, 150.0), (0.5, 200.0), (0.75, 250.0)] {
        at(&mut doc, time);
        assert!(doc.is_animating(), "at {time}");
        near(width(&doc, "a"), w, "width");
        assert_eq!(custom(&doc, "a", "--w").as_deref(), Some(format!("{w}px").as_str()));
    }
    at(&mut doc, 1.0);
    near(width(&doc, "a"), 300.0, "end");
    assert!(!doc.is_animating());
    // Nothing animates: nothing is restyled, laid out or painted.
    assert!(matches!(at(&mut doc, 1.5), Damage::None));
    near(width(&doc, "a"), 300.0, "after");
}

#[test]
fn reversing_a_transition_shortens_it() {
    let mut doc = page(
        &format!("{W}#a{{width:var(--w);transition:--w 1s linear}}#a.on{{--w:300px}}"),
        "<div id='a'></div>",
    );
    step(&mut doc, |_| {});
    set(&mut doc, "a", "on", true);
    at(&mut doc, 0.5);
    near(width(&doc, "a"), 200.0, "halfway");
    set(&mut doc, "a", "on", false);
    // Halfway there, the way back takes half the time.
    at(&mut doc, 0.75);
    near(width(&doc, "a"), 150.0, "on the way back");
    at(&mut doc, 1.0);
    near(width(&doc, "a"), 100.0, "back");
    assert!(!doc.is_animating());
}

#[test]
fn inheriting_properties_reach_descendants_and_others_dont() {
    let mut doc = page(
        "@property --glow { syntax: '<color>'; inherits: true; initial-value: red }\
         @property --size { syntax: '<length>'; inherits: false; initial-value: 4px }\
         #a{transition:--glow 1s linear,--size 1s linear}#a.on{--glow:blue;--size:24px}\
         #c{height:var(--size);background:var(--glow)}",
        "<div id='a'><div id='c'></div></div>",
    );
    step(&mut doc, |_| {});
    set(&mut doc, "a", "on", true);
    at(&mut doc, 0.5);
    let glow = custom(&doc, "c", "--glow").unwrap();
    assert!(glow != "rgb(255 0 0)" && glow != "rgb(0 0 255)", "{glow}");
    assert_eq!(custom(&doc, "a", "--glow"), Some(glow));
    // `--size` doesn't inherit: the child has the initial value, whatever its parent's does.
    assert_eq!(custom(&doc, "a", "--size").as_deref(), Some("14px"));
    assert_eq!(custom(&doc, "c", "--size").as_deref(), Some("4px"));
    at(&mut doc, 1.0);
    assert_eq!(custom(&doc, "c", "--glow").as_deref(), Some("rgb(0 0 255)"));
}

#[test]
fn keyframes_animate_registered_and_unregistered_properties() {
    let mut doc = page(
        "@property --turn { syntax: '<angle>'; inherits: false; initial-value: 0deg }\
         @keyframes spin { to { --turn: 360deg; --mode: b } }\
         #a{width:40px;--mode:a;animation:spin 2s linear infinite;transform:rotate(var(--turn))}",
        "<div id='a'></div>",
    );
    step(&mut doc, |_| {});
    assert_eq!(custom(&doc, "a", "--turn").as_deref(), Some("0deg"));
    for (time, turn, mode) in [
        (0.5, "90deg", "a"),
        (0.9, "162deg", "a"),
        (1.1, "198deg", "b"),
        (2.5, "90deg", "a"),
    ] {
        at(&mut doc, time);
        assert!(doc.is_animating(), "at {time}");
        assert_eq!(custom(&doc, "a", "--turn").as_deref(), Some(turn), "at {time}");
        // An unregistered property flips halfway.
        assert_eq!(custom(&doc, "a", "--mode").as_deref(), Some(mode), "at {time}");
    }
}

#[test]
fn values_that_dont_interpolate_flip_only_when_allowed() {
    let rules = "@property --w { syntax: '<length> | auto'; inherits: false; initial-value: 100px }\
                 #a{width:var(--w);transition:--w 1s linear TIMING}#a.on{--w:auto}";
    let mut doc = page(&rules.replace("TIMING", ""), "<div id='a'></div>");
    step(&mut doc, |_| {});
    set(&mut doc, "a", "on", true);
    assert_eq!(custom(&doc, "a", "--w").as_deref(), Some("auto"));
    assert!(!doc.is_animating());

    let mut doc = page(&rules.replace("TIMING", "allow-discrete"), "<div id='a'></div>");
    step(&mut doc, |_| {});
    set(&mut doc, "a", "on", true);
    at(&mut doc, 0.4);
    assert_eq!(custom(&doc, "a", "--w").as_deref(), Some("100px"));
    at(&mut doc, 0.6);
    assert_eq!(custom(&doc, "a", "--w").as_deref(), Some("auto"));
}

#[test]
fn generated_boxes_transition_their_own() {
    let mut doc = page(
        &format!(
            "{W}#a::before{{content:'';display:block;width:var(--w);height:4px;transition:--w 1s linear}}\
             #a.on::before{{--w:300px}}"
        ),
        "<div id='a'></div>",
    );
    step(&mut doc, |_| {});
    set(&mut doc, "a", "on", true);
    at(&mut doc, 0.5);
    let a = doc.element_by_id("a").unwrap();
    let before = doc.tree().generated(a)[0].unwrap();
    let frame = doc.current().unwrap();
    assert_eq!(frame.styles.get(before).unwrap().custom_property("--w"), Some("200px"));
    near(frame.layout.box_of(before).unwrap().rect.w, 200.0, "::before");
}

#[test]
fn transitions_report_events() {
    let mut doc = page(
        &format!("{W}#a{{width:var(--w);transition:--w 1s linear}}#a.on{{--w:300px}}"),
        "<div id='a'></div>",
    );
    doc.set_event_log(true);
    step(&mut doc, |_| {});
    let kinds = |doc: &Document| -> Vec<(String, TransitionEventKind)> {
        doc.transition_events()
            .iter()
            .map(|e| (e.property.to_string(), e.kind))
            .collect()
    };
    set(&mut doc, "a", "on", true);
    assert_eq!(
        kinds(&doc),
        [
            ("--w".to_string(), TransitionEventKind::Run),
            ("--w".to_string(), TransitionEventKind::Start)
        ]
    );
    at(&mut doc, 0.5);
    assert!(kinds(&doc).is_empty());
    at(&mut doc, 1.2);
    assert_eq!(kinds(&doc), [("--w".to_string(), TransitionEventKind::End)]);
}

#[test]
fn hosts_register_properties() {
    let mut doc = page(
        "#a{width:var(--w);transition:--w 1s linear}#a.on{--w:300px}",
        "<div id='a'></div>",
    );
    assert!(
        doc.register_property("--w", "<length>", Inherits::No, Some("1em"))
            .is_err()
    );
    assert!(
        doc.register_property("--w", "<image>", Inherits::No, Some("none"))
            .is_err()
    );
    doc.register_property("--w", "<length>", Inherits::No, Some("100px"))
        .unwrap();
    step(&mut doc, |_| {});
    near(width(&doc, "a"), 100.0, "initial value");
    set(&mut doc, "a", "on", true);
    at(&mut doc, 0.5);
    near(width(&doc, "a"), 200.0, "halfway");
}

#[test]
fn animations_dont_override_important_declarations() {
    let mut doc = page(
        &format!(
            "{W}@keyframes grow {{ to {{ --w: 300px }} }}\
             #a{{width:var(--w);--w:50px !important;animation:grow 1s linear}}"
        ),
        "<div id='a'></div>",
    );
    step(&mut doc, |_| {});
    at(&mut doc, 0.5);
    near(width(&doc, "a"), 50.0, "important");
}

#[test]
fn samples_dont_start_transitions_of_what_reads_them() {
    // `width` transitions too, but a sampled `--w` is no change of style: the width follows it frame by frame.
    let mut doc = page(
        &format!("{W}#a{{width:var(--w);transition:--w 1s linear,width 1s linear}}#a.on{{--w:300px}}"),
        "<div id='a'></div>",
    );
    step(&mut doc, |_| {});
    set(&mut doc, "a", "on", true);
    at(&mut doc, 0.5);
    near(width(&doc, "a"), 200.0, "halfway");
    at(&mut doc, 0.75);
    near(width(&doc, "a"), 250.0, "three quarters");
}

#[test]
fn other_changes_mid_flight_keep_it_going() {
    let mut doc = page(
        &format!(
            "{W}#a{{width:var(--w);transition:--w 1s linear 0.2s}}#a.on{{--w:300px}}#a.red{{background:red}}\
             #a.gone{{display:none}}"
        ),
        "<div id='a'></div><div id='b'></div>",
    );
    step(&mut doc, |_| {});
    set(&mut doc, "a", "on", true);
    // In its delay, it's where it starts.
    at(&mut doc, 0.1);
    near(width(&doc, "a"), 100.0, "delay");
    at(&mut doc, 0.7);
    near(width(&doc, "a"), 200.0, "halfway");
    set(&mut doc, "a", "red", true);
    near(width(&doc, "a"), 200.0, "restyled");
    at(&mut doc, 0.95);
    near(width(&doc, "a"), 250.0, "going on");
    // Not drawn, it stops; drawn again, it's at its end.
    set(&mut doc, "a", "gone", true);
    assert!(!doc.is_animating());
    set(&mut doc, "a", "gone", false);
    near(width(&doc, "a"), 300.0, "shown again");
    // Taken away mid-flight, its transition goes with it.
    set(&mut doc, "a", "on", false);
    assert!(doc.is_animating());
    let a = doc.element_by_id("a").unwrap();
    doc.remove(a).unwrap();
    doc.update(viewport());
    assert!(!doc.is_animating());
}
