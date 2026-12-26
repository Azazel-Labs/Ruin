use super::*;

#[test]
fn resuming_an_animation_reports_changed_tracks_even_when_its_commands_are_unchanged() {
    for values in ["opacity:0.2", "text-shadow:4px 2px 3px red"] {
        let html = format!(
            r#"<style>#p {{animation:a 2s linear infinite alternate}}
            @keyframes a {{to {{{values}}}}}</style><div id="p">Text</div>"#
        );
        let mut doc = Document::from_html("resume.html", &html);
        let vp = viewport();
        doc.update(vp);
        let p = doc.element_by_id("p").unwrap();
        doc.set_time(0.5);
        doc.set_attr(p, "style", Some("animation-play-state:paused"));
        assert!(matches!(doc.update(vp), Damage::Paint(_)), "pause {values}");
        doc.set_time(0.6);
        doc.set_attr(p, "style", Some("animation-play-state:running"));
        assert!(matches!(doc.update(vp), Damage::Paint(_)), "resume {values}");
    }
}

#[test]
fn animated_shadow_blur_matches_a_static_shadow_at_the_same_value() {
    let vp = Viewport {
        width: 160.0,
        height: 110.0,
        auto_height: false,
    };
    for (size, transform) in [(20, "none"), (64, "none"), (20, "rotate(90deg)")] {
        let html = format!(
            r#"<html><head><style>
            body {{margin:20px;background:white;color:transparent;font-size:{size}px}}
            #p {{width:80px;height:80px;transform:{transform};transform-origin:40px 40px;transition:text-shadow 1s linear}}
            #p.on {{text-shadow:8px 4px 6px red}}
        </style></head><body><div id="p">W</div></body></html>"#
        );
        let mut doc = Document::from_html("blur.html", &html);
        doc.update(vp);
        doc.set_class(doc.element_by_id("p").unwrap(), "on", true);
        doc.update(vp);
        for time in [0.25, 0.5, 0.75] {
            doc.set_time(time);
            doc.update(vp);
            let frame = doc.current().unwrap().clone();
            let actual = doc.render(&frame, 1.0);
            let mut still = Document::from_html("still.html", &html);
            still.set_attr(
                still.element_by_id("p").unwrap(),
                "style",
                Some(&format!(
                    "transition:none;text-shadow:{}px {}px {}px rgba(255,0,0,{time})",
                    8.0 * time,
                    4.0 * time,
                    6.0 * time
                )),
            );
            let frame = still.frame(vp);
            let expected = still.render(&frame, 1.0);
            let worst = actual
                .pixels
                .iter()
                .zip(&expected.pixels)
                .map(|(a, b)| a.abs_diff(*b))
                .max()
                .unwrap();
            assert!(
                worst <= 3,
                "size {size}, transform {transform}, time {time}: max channel difference {worst}"
            );
        }
    }
}

#[test]
fn text_shadows_inherit_live_tracks_and_respect_explicit_overrides() {
    let html = r#"<html><head><style>
        body {margin:15px; background:white; font-size:20px; color:transparent}
        #p {text-shadow:none; transition:text-shadow 1s linear}
        #p.on {text-shadow:8px 4px 0px #008}
        #own {text-shadow:1px 0px 0px red}
        #none {text-shadow:none}
        #inherit {text-shadow:inherit}
    </style></head><body><div id="p">A<span>B</span><span id="own">C</span><span id="none">D</span><span id="inherit">E</span></div></body></html>"#;
    let vp = Viewport {
        width: 180.0,
        height: 70.0,
        auto_height: false,
    };
    let mut doc = Document::from_html("shadow.html", html);
    doc.update(vp);
    doc.set_class(doc.element_by_id("p").unwrap(), "on", true);
    doc.update(vp);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let mut cached = crate::paint::cpu::Renderer::new();
    for time in [0.0, 0.25, 0.5, 0.75, 1.0] {
        doc.set_time(time);
        let damage = doc.update(vp);
        if time > 0.0 && time < 1.0 {
            assert_eq!(damage, Damage::None);
        }
        let frame = doc.current().unwrap().clone();
        assert_eq!(frame.display_list, doc.frame(vp).display_list, "fresh at {time}");
        let actual = doc.render(&frame, 1.0);
        assert_eq!(*cached.render(&frame.display_list, doc.engine_mut(), None), actual);
        let mut still = Document::from_html("still.html", html);
        still.set_attr(
            still.element_by_id("p").unwrap(),
            "style",
            Some(&format!(
                "transition:none;text-shadow:{}px {}px 0px rgba(0,0,136,{time})",
                8.0 * time,
                4.0 * time
            )),
        );
        let expected = still.frame(vp);
        assert_eq!(actual, still.render(&expected, 1.0), "static at {time}");
    }
}

#[test]
fn shadows_and_filters_in_current_color_transition_when_only_the_color_changes() {
    let html = r#"<html><head><style>
        #p { color: red; box-shadow: 2px 2px 4px currentColor; text-shadow: 1px 1px currentColor;
             filter: drop-shadow(2px 2px 2px currentColor); width: 40px; height: 20px;
             transition: color 1s, box-shadow 1s, text-shadow 1s, filter 1s, backdrop-filter 1s }
        #p.on { color: blue }
        #q { color: red; box-shadow: 2px 2px 4px green; filter: blur(2px); backdrop-filter: blur(1px);
             transition: color 1s, box-shadow 1s, text-shadow 1s, filter 1s, backdrop-filter 1s }
        #q.on { color: blue }
    </style></head><body><div id="p">P</div><div id="q">Q</div></body></html>"#;
    let mut doc = Document::from_html("current.html", html);
    let vp = viewport();
    doc.update(vp);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    for id in ["p", "q"] {
        doc.set_class(doc.element_by_id(id).unwrap(), "on", true);
    }
    doc.update(vp);
    let of = |doc: &Document, id| {
        let node = doc.element_by_id(id).unwrap();
        doc.transitions()
            .iter()
            .filter(|t| t.node == node)
            .map(|t| t.property)
            .collect::<Vec<_>>()
    };
    // What reads currentColor changes with it; lists without it, and no lists at all, start nothing.
    assert_eq!(
        of(&doc, "p"),
        [
            Animatable::Color,
            Animatable::BoxShadow,
            Animatable::TextShadow,
            Animatable::Filter
        ]
    );
    assert_eq!(of(&doc, "q"), [Animatable::Color]);
}
