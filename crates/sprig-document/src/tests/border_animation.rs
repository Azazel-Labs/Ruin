use super::*;
use sprig_style::transition::{Animatable, AnimatedValue};

const VIEW: Viewport = Viewport {
    width: 64.0,
    height: 54.0,
    auto_height: false,
};
fn page(timing: &str) -> Document {
    Document::from_html(
        "border-colors",
        &format!(
            "<style>body{{margin:0;background:white}}div{{width:40px;height:30px;border:6px solid black;transition:{timing}}}div.on{{border-color:white}}</style><div id='a'></div>"
        ),
    )
}
fn records(doc: &Document, name: &str, stage: &str, out: &mut Vec<String>) {
    for event in doc.transition_events() {
        let kind = match event.kind {
            TransitionEventKind::Run => "transitionrun",
            TransitionEventKind::Start => "transitionstart",
            TransitionEventKind::End => "transitionend",
            TransitionEventKind::Cancel => "transitioncancel",
        };
        out.push(format!(
            "{name}|event|{stage}|{kind}|{}|{:.6}",
            event.property, event.elapsed
        ));
    }
}

#[test]
fn border_colors_and_longhand_events_match_chrome() {
    let oracle = include_str!("../../../../docs/fixtures/border-colors-oracle.txt");
    let cases = [
        (
            "mixed",
            "border-color 2s linear, border-right-color 1s linear .5s, border-left-color 0s",
        ),
        ("one", "border-top-color 2s linear"),
        ("override", "border-right-color 1s linear, border-color 2s linear"),
        ("border", "border 2s linear, border-top 1s linear"),
        (
            "cycle",
            "all 2s linear, border-color 3s linear, border-bottom-color 1s linear",
        ),
    ];
    let mut actual_events = Vec::new();
    let mut samples = 0;
    for (name, timing) in cases {
        let mut doc = page(timing);
        doc.set_event_log(true);
        doc.update(VIEW);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        let node = doc.element_by_id("a").unwrap();
        doc.set_class(node, "on", true);
        doc.update(VIEW);
        records(&doc, name, "initial", &mut actual_events);
        for line in oracle.lines().filter(|l| l.starts_with(&format!("{name}|value|"))) {
            let fields: Vec<_> = line.split('|').collect();
            let time = fields[2].parse().unwrap();
            doc.set_time(time);
            doc.update(VIEW);
            records(&doc, name, fields[2], &mut actual_events);
            let frame = doc.current().unwrap().clone();
            let actual = doc.render(&frame, 1.0);
            let mut still = page("none");
            let node = still.element_by_id("a").unwrap();
            still.set_attr(node, "style", Some(&format!("border-color:{}", fields[3..].join(" "))));
            let fresh = still.frame(VIEW);
            let expected = still.render(&fresh, 1.0);
            assert!(
                actual
                    .pixels
                    .iter()
                    .zip(&expected.pixels)
                    .all(|(&a, &b)| a.abs_diff(b) <= 1),
                "{line}"
            );
            let fresh = doc.frame(VIEW);
            assert_eq!(actual, doc.render(&fresh, 1.0), "retained/fresh {name} at {time}");
            samples += 1;
        }
        assert!(doc.transitions().is_empty());
    }
    assert_eq!(samples, 40);
    let mut expected: Vec<_> = oracle
        .lines()
        .filter(|l| l.contains("|event|"))
        .map(str::to_owned)
        .collect();
    // Sprig exposes frame notifications, not DOM composite event ordering.
    expected.sort();
    actual_events.sort();
    assert_eq!(actual_events, expected);
}

#[test]
fn reversing_one_border_side_keeps_the_other_clock_and_value() {
    let mut doc = page("border-top-color 2s linear, border-right-color 4s linear");
    doc.update(VIEW);
    let node = doc.element_by_id("a").unwrap();
    doc.set_class(node, "on", true);
    doc.update(VIEW);
    doc.set_time(0.5);
    doc.update(VIEW);
    let before = doc
        .transitions()
        .iter()
        .find(|t| t.property == Animatable::BorderRightColor)
        .unwrap()
        .clone();
    doc.set_event_log(true);
    doc.set_attr(node, "style", Some("border-top-color:black"));
    doc.update(VIEW);
    let right = doc
        .transitions()
        .iter()
        .find(|t| t.property == Animatable::BorderRightColor)
        .unwrap();
    assert_eq!(right, &before);
    let top = doc
        .transitions()
        .iter()
        .find(|t| t.property == Animatable::BorderTopColor)
        .unwrap();
    assert_eq!((top.start, top.duration), (0.5, 0.5));
    assert!(
        doc.transition_events()
            .iter()
            .all(|e| &*e.property == "border-top-color")
    );
    doc.set_time(1.0);
    doc.update(VIEW);
    assert_eq!(doc.transitions().len(), 1);
    let AnimatedValue::Colors(colors) = doc.transitions()[0].at(1.0) else {
        panic!("color")
    };
    assert!((colors[0].r - 0.25).abs() < 1e-6);
}

#[test]
fn distinct_keyframe_animations_and_important_sides_do_not_override_each_other() {
    let mut doc = Document::from_html(
        "border-keyframes",
        "<style>body{margin:0;background:white}div{width:40px;height:30px;border:6px solid black;border-left-color:green!important;--edge:red;animation:top 2s linear both,right 4s linear both,edges 2s linear both}@keyframes top{to{border-top-color:white}}@keyframes right{to{border-right-color:white}}@keyframes edges{to{border-bottom-color:var(--edge);border-left-color:white}}</style><div id='a'></div>",
    );
    doc.update(VIEW);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(doc.transitions().len(), 3);
    assert!(
        !doc.transitions()
            .iter()
            .any(|t| t.property == Animatable::BorderLeftColor)
    );
    doc.set_time(1.0);
    assert_eq!(doc.update(VIEW), Damage::None);
    let mut still = page("none");
    let node = still.element_by_id("a").unwrap();
    still.set_attr(
        node,
        "style",
        Some("border-color:rgb(128 128 128) rgb(64 64 64) rgb(128 0 0) green"),
    );
    let frame = still.frame(VIEW);
    let expected = still.render(&frame, 1.0);
    let frame = doc.current().unwrap().clone();
    assert_eq!(doc.render(&frame, 1.0), expected);
}
