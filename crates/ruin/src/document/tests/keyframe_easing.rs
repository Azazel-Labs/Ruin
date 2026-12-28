//! `animation-timing-function` in a keyframe where it's each element's own: from a `var()` or a CSS-wide keyword.
use super::*;

const VIEW: Viewport = Viewport {
    width: 200.0,
    height: 200.0,
    auto_height: false,
};

/// The opacity `id` is drawn at.
fn opacity(doc: &mut Document, id: &str) -> f32 {
    doc.update(VIEW);
    let node = doc.element_by_id(id).unwrap();
    let list = &doc.current().unwrap().display_list;
    let track = list.tracks.iter().find(|t| t.node == node).expect("an opacity track");
    match track.at(list.time) {
        AnimatedValue::Opacity(o) => o,
        v => panic!("{v:?}"),
    }
}

/// `docs/fixtures/keyframe-easing-oracle.html`, its script left out.
fn page() -> (Document, Vec<&'static str>) {
    let html = include_str!("../../../../../docs/fixtures/keyframe-easing-oracle.html");
    let mut css = String::from(
        "#parent { --outer: steps(4, start); animation: other 1s steps(4, end) }\n@keyframes other { to { color: red } }\n",
    );
    let mut body = String::new();
    let mut names = Vec::new();
    for line in html
        .lines()
        .filter_map(|l| l.trim().strip_prefix("['")?.strip_suffix("'],"))
    {
        let parts: Vec<&str> = line.split("', '").collect();
        let [name, own, frame] = parts[..] else {
            panic!("{line}")
        };
        css += &format!(
            "@keyframes k-{name} {{ from {{ opacity: 0; {frame} }} to {{ opacity: 1 }} }}\n\
             #{name} {{ {own}; opacity: .9; animation: k-{name} 1s steps(3, start) -.25s both paused }}\n"
        );
        body += &format!("<div id=\"{name}\">x</div>");
        names.push(name);
    }
    let html = format!("<html><head><style>{css}</style></head><body><div id=\"parent\">{body}</div></body></html>");
    (Document::from_html("easing.html", &html), names)
}

/// Every way to give a keyframe's easing eases as in Chrome, but for a `var()`: Chrome ignores the declaration, as
/// every browser does, where Ruin follows css-variables, which has `var()` work in any property's value.
#[test]
fn a_keyframes_easing_can_be_a_variable() {
    let oracle = include_str!("../../../../../docs/fixtures/keyframe-easing-oracle.txt");
    let (mut doc, names) = page();
    assert_eq!(names.len(), 19, "every case is read");
    let half = 0.5;
    let quarter = 0.25;
    for name in names {
        let chrome: f32 = oracle
            .lines()
            .find_map(|l| l.strip_prefix(name)?.strip_prefix('|')?.split('|').next())
            .unwrap()
            .parse()
            .unwrap();
        let expected = match name {
            "variable" | "list" => half,
            // steps(4, start) a quarter of the way through is at the start of its second step.
            "fallback" | "inherited" | "set-in-both" => half,
            "curve" => crate::style::transition::Easing::CubicBezier([0.5, 0.0, 1.0, 1.0]).at(quarter),
            _ => chrome,
        };
        let got = opacity(&mut doc, name);
        assert!((got - expected).abs() < 1e-3, "{name}: {got}, not {expected}");
    }
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| (d.code, d.message.clone())).collect();
    assert_eq!(codes.len(), 1, "only the shorthand is reported: {codes:?}");
}

/// A variable that changes eases what's running by its new value, as a fresh page would.
#[test]
fn a_changed_variable_eases_what_runs() {
    let (mut doc, _) = page();
    assert_eq!(opacity(&mut doc, "variable"), 0.5);
    let node = doc.element_by_id("variable").unwrap();
    doc.set_attr(node, "style", Some("--ease: steps(1, end)"));
    assert_eq!(opacity(&mut doc, "variable"), 0.0);
    let frame = doc.current().unwrap().clone();
    assert_eq!(frame.display_list, doc.frame(VIEW).display_list);
}
