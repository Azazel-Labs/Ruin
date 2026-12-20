use super::*;

const HTML: &str = r#"<style>
body {margin:0; background:white}
#pattern {position:absolute; width:120px; height:90px;
background:repeating-linear-gradient(90deg,#e64 0px,#e64 9px,#39e 9px,#39e 18px)}
#glass {position:absolute;left:18px;top:16px;width:75px;height:52px;border-radius:9px;
background:#fff2; transition:backdrop-filter 1s linear}
#glass.on {backdrop-filter:blur(2px) hue-rotate(180deg) brightness(0.6) drop-shadow(6px -4px 3px #0088)}
</style><body><div id="pattern"></div><div id="glass"></div></body>"#;
const VIEW: Viewport = Viewport {
    width: 120.0,
    height: 90.0,
    auto_height: false,
};

#[test]
fn backdrop_interpolation_matches_captured_browser_values() {
    let rows = include_str!("data/backdrop-animation-browser.tsv");
    assert_eq!(rows.lines().count(), 55);
    for row in rows.lines() {
        let columns: Vec<_> = row.split('\t').collect();
        let [from, to, easing, time, expected]: [&str; 5] = columns.try_into().unwrap();
        let html = HTML
            .replace(
                "transition:backdrop-filter 1s linear",
                &format!("font-size:20px;color:#336699;animation:glass 1s {easing} both"),
            )
            .replace(
                "</style>",
                &format!("@keyframes glass {{from {{backdrop-filter:{from}}} to {{backdrop-filter:{to}}}}}</style>"),
            );
        let mut doc = Document::from_html("browser-backdrop.html", &html);
        doc.update(VIEW);
        doc.set_time(time.parse().unwrap());
        doc.update(VIEW);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        let frame = doc.current().unwrap().clone();
        let actual = doc.render(&frame, 1.0);
        let expected = still(&html, expected);
        let worst = actual
            .pixels
            .iter()
            .zip(&expected.pixels)
            .map(|(a, b)| a.abs_diff(*b))
            .max()
            .unwrap();
        // Chrome serializes computed floats/colors with limited precision.
        assert!(worst <= 1, "{row}: worst channel difference {worst}");
    }
}

fn still(html: &str, value: &str) -> Image {
    let mut doc = Document::from_html("static-backdrop.html", html);
    let node = doc.element_by_id("glass").unwrap();
    doc.set_attr(
        node,
        "style",
        Some(&format!("animation:none;transition:none;backdrop-filter:{value}")),
    );
    let frame = doc.frame(VIEW);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc.render(&frame, 1.0)
}

#[test]
fn backdrop_transitions_match_static_functions_and_fresh_frames_without_repaint() {
    let mut doc = Document::from_html("backdrop.html", HTML);
    doc.update(VIEW);
    doc.set_class(doc.element_by_id("glass").unwrap(), "on", true);
    doc.update(VIEW);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert!(
        doc.current()
            .unwrap()
            .display_list
            .tracks
            .iter()
            .any(|t| t.property == Animatable::BackdropFilter)
    );
    let commands = doc.current().unwrap().display_list.cmds.clone();
    let mut cpu = crate::paint::cpu::Renderer::new();
    for time in [0.0, 0.25, 0.5, 0.75, 1.0] {
        doc.set_time(time);
        let damage = doc.update(VIEW);
        let frame = doc.current().unwrap().clone();
        if time > 0.0 && time < 1.0 {
            assert_eq!(damage, Damage::None);
            assert_eq!(frame.display_list.cmds, commands);
        }
        assert_eq!(frame.display_list, doc.frame(VIEW).display_list);
        let actual = doc.render(&frame, 1.0);
        assert_eq!(
            *cpu.render(
                &frame.display_list,
                doc.engine_mut(),
                (damage == Damage::None).then_some(&[])
            ),
            actual
        );
        let value = format!(
            "blur({}px) hue-rotate({}deg) brightness({}) drop-shadow({}px {}px {}px rgba(0,0,136,{}))",
            2.0 * time,
            180.0 * time,
            1.0 - 0.4 * time,
            6.0 * time,
            -4.0 * time,
            3.0 * time,
            (136.0 / 255.0) * time
        );
        assert_eq!(actual, still(HTML, &value), "static functions at {time}");
    }
}

#[test]
fn backdrop_keyframes_pause_fill_reset_and_important_priority_work() {
    let html = HTML.replace("transition:backdrop-filter 1s linear", "animation:glass 2s 1s linear both")
        .replace("</style>", "@keyframes glass {from {backdrop-filter:blur(0px) brightness(1)} to {backdrop-filter:blur(4px) brightness(0.5)}} </style>");
    let mut doc = Document::from_html("keyframes.html", &html);
    let node = doc.element_by_id("glass").unwrap();
    for (time, p) in [(0.0, 0.0), (1.0, 0.0), (2.0, 0.5), (4.0, 1.0)] {
        doc.set_time(time);
        doc.update(VIEW);
        let frame = doc.current().unwrap().clone();
        assert_eq!(frame.display_list, doc.frame(VIEW).display_list);
        assert_eq!(
            doc.render(&frame, 1.0),
            still(&html, &format!("blur({}px) brightness({})", 4.0 * p, 1.0 - 0.5 * p))
        );
    }
    doc.set_attr(
        node,
        "style",
        Some("animation:glass 2s linear infinite; animation-play-state:paused"),
    );
    doc.update(VIEW);
    let frame = doc.current().unwrap().clone();
    let paused = doc.render(&frame, 1.0);
    doc.set_time(10.0);
    doc.update(VIEW);
    let frame = doc.current().unwrap().clone();
    assert_eq!(doc.render(&frame, 1.0), paused);
    doc.set_attr(node, "style", Some("backdrop-filter:invert(1)!important"));
    doc.update(VIEW);
    let frame = doc.current().unwrap().clone();
    assert!(
        !frame
            .display_list
            .tracks
            .iter()
            .any(|t| t.property == Animatable::BackdropFilter)
    );
    assert_eq!(doc.render(&frame, 1.0), still(&html, "invert(1)"));
    doc.set_attr(
        node,
        "style",
        Some("animation:none;transition:none;backdrop-filter:none"),
    );
    doc.update(VIEW);
    let frame = doc.current().unwrap().clone();
    assert!(
        !frame
            .display_list
            .cmds
            .iter()
            .any(|c| matches!(c, Cmd::Backdrop { .. }))
    );
    assert_eq!(doc.render(&frame, 1.0), still(&html, "none"));
}

#[test]
fn incompatible_backdrop_lists_respect_transition_behavior() {
    for discrete in [false, true] {
        let mut doc = Document::from_html("discrete.html", HTML);
        let node = doc.element_by_id("glass").unwrap();
        doc.set_attr(node, "style", Some("backdrop-filter:blur(3px)"));
        doc.update(VIEW);
        doc.set_attr(
            node,
            "style",
            Some(if discrete {
                "backdrop-filter:invert(1);transition-behavior:allow-discrete"
            } else {
                "backdrop-filter:invert(1)"
            }),
        );
        doc.update(VIEW);
        for time in [0.25, 0.75] {
            doc.set_time(time);
            doc.update(VIEW);
            let frame = doc.current().unwrap().clone();
            assert_eq!(
                frame
                    .display_list
                    .tracks
                    .iter()
                    .any(|t| t.property == Animatable::BackdropFilter),
                discrete
            );
            let value = if discrete && time < 0.5 {
                "blur(3px)"
            } else {
                "invert(1)"
            };
            assert_eq!(doc.render(&frame, 1.0), still(HTML, value));
        }
    }
}
