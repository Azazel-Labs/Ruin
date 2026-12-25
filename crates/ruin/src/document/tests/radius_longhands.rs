use super::*;

const VIEW: Viewport = Viewport {
    width: 64.0,
    height: 54.0,
    auto_height: false,
};
fn page(timing: &str) -> Document {
    Document::from_html(
        "corner-radii",
        &format!(
            "<style>body{{margin:0;background:white}}div{{width:40px;height:30px;border:6px solid black;border-radius:0;background:orange;transition:{timing}}}div.on{{border-radius:60px}}</style><div id='a'></div>"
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
fn corner_radii_and_longhand_events_match_chrome() {
    let oracle = include_str!("../../../../../docs/fixtures/corner-radii-oracle.txt");
    let cases = [
        (
            "mixed",
            "border-radius 2s linear, border-top-right-radius 1s linear .5s, border-bottom-left-radius 0s",
        ),
        ("one", "border-top-left-radius 2s linear"),
        ("override", "border-top-right-radius 1s linear, border-radius 2s linear"),
        ("corner", "border-radius 2s linear, border-top-left-radius 1s linear"),
        (
            "cycle",
            "all 2s linear, border-radius 3s linear, border-bottom-right-radius 1s linear",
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
            still.set_attr(node, "style", Some(&format!("border-radius:{}", fields[3..].join(" "))));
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
    // Ruin exposes frame notifications, not DOM composite event ordering.
    expected.sort();
    actual_events.sort();
    assert_eq!(actual_events, expected);
}

#[test]
fn reversing_one_corner_and_editing_a_static_corner_preserves_other_clocks() {
    use crate::style::transition::Animatable;
    let mut doc = page("border-top-left-radius 2s linear,border-top-right-radius 4s linear");
    doc.update(VIEW);
    let node = doc.element_by_id("a").unwrap();
    doc.set_class(node, "on", true);
    doc.update(VIEW);
    doc.set_time(0.5);
    doc.update(VIEW);
    let before = doc
        .transitions()
        .iter()
        .find(|t| t.property == Animatable::BorderTopRightRadius)
        .unwrap()
        .clone();
    doc.set_event_log(true);
    doc.set_attr(
        node,
        "style",
        Some("border-top-left-radius:0;border-bottom-right-radius:5px"),
    );
    doc.update(VIEW);
    assert_eq!(
        doc.transitions()
            .iter()
            .find(|t| t.property == Animatable::BorderTopRightRadius)
            .unwrap(),
        &before
    );
    let top = doc
        .transitions()
        .iter()
        .find(|t| t.property == Animatable::BorderTopLeftRadius)
        .unwrap();
    assert_eq!((top.start, top.duration), (0.5, 0.5));
    assert!(
        doc.transition_events()
            .iter()
            .all(|e| &*e.property == "border-top-left-radius")
    );
    doc.set_time(1.0);
    doc.update(VIEW);
    let frame = doc.current().unwrap().clone();
    let actual = doc.render(&frame, 1.0);
    let mut still = page("none");
    let node = still.element_by_id("a").unwrap();
    still.set_attr(node, "style", Some("border-radius:0 15px 5px 60px"));
    let frame = still.frame(VIEW);
    assert_eq!(actual, still.render(&frame, 1.0));
    let fresh = doc.frame(VIEW);
    assert_eq!(actual, doc.render(&fresh, 1.0));
}

#[test]
fn separate_inline_corner_keyframes_resolve_percentages_after_resize() {
    let html = "<style>body{width:100px;margin:8px;background:white}span{background:orange;border:2px solid blue;border-radius:0 2px 0 4px;animation:tl 2s linear both,br 4s linear both}@keyframes tl{to{border-top-left-radius:min(40%,20px)}}@keyframes br{to{border-bottom-right-radius:min(60%,30px)}}</style><body id='body'><span id='a'>Words wrapping onto several lines with separate corner clocks</span></body>";
    let vp = Viewport {
        width: 180.0,
        height: 230.0,
        auto_height: false,
    };
    let mut doc = Document::from_html("inline-corners", html);
    doc.update(vp);
    doc.set_time(1.0);
    assert_eq!(doc.update(vp), Damage::None);
    for width in [100, 65, 130] {
        let body = doc.element_by_id("body").unwrap();
        doc.set_attr(body, "style", Some(&format!("width:{width}px")));
        doc.update(vp);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        let frame = doc.current().unwrap().clone();
        let actual = doc.render(&frame, 1.0);
        let mut still = Document::from_html("still", html);
        let body = still.element_by_id("body").unwrap();
        still.set_attr(body, "style", Some(&format!("width:{width}px")));
        let node = still.element_by_id("a").unwrap();
        still.set_attr(
            node,
            "style",
            Some("animation:none;border-radius:min(20%,10px) 2px min(15%,7.5px) 4px"),
        );
        let expected = still.frame(vp);
        assert_eq!(actual, still.render(&expected, 1.0), "width {width}");
        let fresh = doc.frame(vp);
        assert_eq!(actual, doc.render(&fresh, 1.0));
    }
}
