use super::*;
use crate::style::selector::PseudoElement;

const PAGE: &str = r#"<style>
body{margin:0;padding:40px;background:white;font-size:24px;line-height:32px}
ol{margin:0;padding-left:40px}li::marker{content:'X ';color:red;animation:mark 2s linear infinite}
.inside{list-style-position:inside}.paused::marker{animation-play-state:paused}
.important::marker{color:green!important}.gone::marker{content:none}
@keyframes mark{to{color:blue;opacity:0;transform:translateX(100px);background-color:yellow;box-shadow:1px 1px red;filter:blur(4px)}}
</style><body><ol><li id="a">Outside</li><li id="b" class="inside">Inside</li></ol></body>"#;

#[test]
fn marker_keyframes_keep_identity_priority_pause_and_event_targets() {
    let mut d = Document::from_html("markers.html", PAGE);
    d.set_event_log(true);
    step(&mut d, |_| {});
    let a = id(&d, "a");
    let b = id(&d, "b");
    let marker = d.tree.generated(a)[2].unwrap();
    assert_eq!(d.animation_events().len(), 2);
    for e in d.animation_events() {
        assert!([a, b].contains(&e.node));
        assert_eq!(e.pseudo, PseudoElement::Marker);
    }
    assert_eq!(d.media.tracks.len(), 2);
    assert!(d.media.tracks.iter().all(|t| t.property == Animatable::Color));
    let mut before = None;
    for time in [0., 0.5, 1.] {
        step(&mut d, |d| d.set_time(time));
        let frame = d.current().unwrap().clone();
        let pixels = d.render(&frame, 1.).pixels;
        if let Some(previous) = before {
            assert_ne!(pixels, previous);
        }
        before = Some(pixels);
    }
    step(&mut d, |d| {
        d.set_class(a, "paused", true);
        d.set_attr(a, "value", Some("40"));
    });
    assert_eq!(d.tree.generated(a)[2], Some(marker));
    let held = d.media.tracks.iter().find(|t| t.node == marker).unwrap().at(d.time());
    step(&mut d, |d| d.set_time(1.5));
    assert_eq!(
        d.media.tracks.iter().find(|t| t.node == marker).unwrap().at(d.time()),
        held
    );
    step(&mut d, |d| {
        d.set_class(a, "important", true);
    });
    assert!(!d.media.tracks.iter().any(|t| t.node == marker));
    step(&mut d, |d| {
        d.set_class(a, "important", false);
        d.set_class(a, "paused", false);
    });
    assert_eq!(
        d.media.tracks.iter().find(|t| t.node == marker).unwrap().at(d.time()),
        held
    );
    step(&mut d, |d| {
        d.set_class(a, "gone", true);
    });
    assert!(!d.media.tracks.iter().any(|t| t.node == marker));
    assert!(
        d.animation_events()
            .iter()
            .any(|e| e.node == a && e.pseudo == PseudoElement::Marker && e.kind == AnimationEventKind::Cancel)
    );
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
}

#[test]
fn marker_color_transitions_match_static_rendering_and_do_not_animate_body_text() {
    for position in ["inside", "outside"] {
        let html = format!(
            r#"<style>
body{{margin:0;padding:40px;background:white;font-size:24px;line-height:32px}}
li{{list-style-position:{position};color:black}}
li::marker{{content:'X ';color:red;transition:all 1s linear}}
.on::marker{{color:blue;opacity:0;transform:translateX(80px);background:yellow}}
</style><body><ol><li id="a">Body</li></ol></body>"#
        );
        let mut d = Document::from_html("markers.html", &html);
        let a = id(&d, "a");
        step(&mut d, |_| {});
        step(&mut d, |d| {
            d.set_class(a, "on", true);
        });
        assert!(d.media.tracks.iter().any(|t| t.property == Animatable::Color));
        assert!(d.media.tracks.iter().all(|t| matches!(
            t.property,
            Animatable::Color | Animatable::TextFillColor | Animatable::TextStrokeColor
        )));
        for time in [0.2, 0.4, 0.8] {
            step(&mut d, |d| d.set_time(time));
            let f = d.current().unwrap().clone();
            let actual = d.render(&f, 1.);
            let mut still = Document::from_html("still.html", &html);
            still.set_stylesheet(
                "sample.css",
                &format!(
                    "li::marker{{transition:none;color:rgb({} 0 {})}}",
                    255. * (1. - time),
                    255. * time
                ),
            );
            let f = still.frame(viewport());
            let expected = still.render(&f, 1.);
            assert!(
                actual.pixels == expected.pixels,
                "{position} {time}: animated/static pixels differ"
            );
        }
    }
}

#[test]
fn marker_text_paint_keyframes_match_static_values_and_inheritance_boundaries() {
    for (property, from, to, middle, own, base) in [
        ("color", "rgb(254 0 0)", "rgb(0 0 254)", "rgb(127 0 127)", "green", ""),
        (
            "text-shadow",
            "0px 0px 0px rgb(254 0 0)",
            "8px 4px 0px rgb(0 0 254)",
            "4px 2px 0px rgb(127 0 127)",
            "none",
            "color:transparent",
        ),
        (
            "-webkit-text-fill-color",
            "rgb(254 0 0)",
            "rgb(0 0 254)",
            "rgb(127 0 127)",
            "green",
            "",
        ),
        (
            "-webkit-text-stroke-color",
            "rgb(254 0 0)",
            "rgb(0 0 254)",
            "rgb(127 0 127)",
            "green",
            "-webkit-text-stroke-width:2px;-webkit-text-fill-color:transparent",
        ),
        (
            "-webkit-text-stroke-width",
            "2px",
            "6px",
            "6px",
            "1px",
            "-webkit-text-stroke-color:rgb(254 0 0);-webkit-text-fill-color:transparent",
        ),
    ] {
        for position in ["inside", "outside"] {
            for on_marker in [false, true] {
                let target = if on_marker { "li::marker" } else { "ol" };
                let own_rule = if on_marker {
                    String::new()
                } else {
                    format!("li::marker{{{property}:{own}}}")
                };
                let html = format!(
                    r#"<style>
body{{margin:0;padding:40px;background:white;font-size:24px;line-height:40px}}
ol{{{base}}} li{{list-style-position:{position}}}li::marker{{content:'X '}}
{target}{{animation:p 2s linear both;{property}:{from}}}{own_rule}
@keyframes p{{from{{{property}:{from}}}to{{{property}:{to}}}}}
</style><body><ol><li>Body</li></ol></body>"#
                );
                let mut d = Document::from_html("marker-paint.html", &html);
                step(&mut d, |_| {});
                step(&mut d, |d| d.set_time(1.));
                let f = d.current().unwrap().clone();
                let actual = d.render(&f, 1.);
                let mut still = Document::from_html("still.html", &html);
                still.set_stylesheet("sample.css", &format!("{target}{{animation:none;{property}:{middle}}}"));
                let f = still.frame(viewport());
                let expected = still.render(&f, 1.);
                assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
                assert!(still.diagnostics().is_empty(), "{:?}", still.diagnostics());
                assert!(
                    actual.pixels == expected.pixels,
                    "{property} {position} marker={on_marker}"
                );
            }
        }
    }
}
