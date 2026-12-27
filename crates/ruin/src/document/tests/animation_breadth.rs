use super::*;

#[test]
fn interrupted_inline_radius_transition_retains_box_relative_start() {
    let html = r#"<html><head><style>
        body { width:100px; margin:10px; background:white }
        span { background:orange; border:2px solid blue; border-radius:0;
            transition:border-radius 1s linear }
        span.on { border-radius:min(30%, 12px) }
    </style></head><body><span id="p">Words wrapping onto several lines</span></body></html>"#;
    let vp = Viewport {
        width: 150.0,
        height: 150.0,
        auto_height: false,
    };
    let mut doc = Document::from_html("interrupt.html", html);
    doc.update(vp);
    let p = doc.element_by_id("p").unwrap();
    doc.set_class(p, "on", true);
    doc.update(vp);
    doc.set_time(0.4);
    doc.update(vp);
    // Change to another target rather than reverse: start at 40% of the original target.
    doc.set_attr(p, "style", Some("border-radius:4px"));
    doc.update(vp);
    doc.set_time(0.9);
    assert_eq!(doc.update(vp), Damage::None);
    let frame = doc.current().unwrap().clone();
    let mut still = Document::from_html("still.html", html);
    still.set_attr(
        still.element_by_id("p").unwrap(),
        "style",
        Some("transition:none; border-radius:calc(min(6%, 2.4px) + 2px)"),
    );
    let expected = still.frame(vp);
    assert!(still.diagnostics().is_empty(), "{:?}", still.diagnostics());
    assert_eq!(doc.render(&frame, 1.0), still.render(&expected, 1.0));
}

#[test]
fn inline_radius_tracks_resolve_each_fragment_and_leave_nested_decorations_alone() {
    let html = r#"<html><head><style>
        body { margin:12px; width:110px; background:white; font-size:16px }
        #p { background:#fa8; border:2px solid #438; padding:2px 4px;
            box-shadow:2px 1px 3px 1px #555; animation:round 1s linear both }
        #nested { background:#28d; border-radius:2px; border:1px solid #333 }
        @keyframes round { from { border-radius:0 } to { border-radius:min(35%, 18px) } }
    </style></head><body><span id="p">Several <span id="nested">nested words</span> wrap onto multiple lines</span></body></html>"#;
    let vp = Viewport {
        width: 160.0,
        height: 180.0,
        auto_height: false,
    };
    for direction in ["ltr", "rtl"] {
        let html = html.replace("font-size:16px", &format!("font-size:16px; direction:{direction}"));
        let mut doc = Document::from_html("inline-radius.html", &html);
        doc.update(vp);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
            doc.set_time(t);
            assert_eq!(doc.update(vp), Damage::None);
            let frame = doc.current().unwrap().clone();
            assert_eq!(frame.display_list, doc.frame(vp).display_list, "fresh at {t}");
            let mut still = Document::from_html("still.html", &html);
            still.set_attr(
                still.element_by_id("p").unwrap(),
                "style",
                Some(&format!(
                    "animation:none; border-radius:min({}%, {}px)",
                    35.0 * t,
                    18.0 * t
                )),
            );
            let expected = still.frame(vp);
            assert!(still.diagnostics().is_empty(), "{:?}", still.diagnostics());
            // An ellipse's corners are kept to a 64th of a pixel, at both ends and between them.
            let (actual, expected) = (doc.render(&frame, 1.5), still.render(&expected, 1.5));
            let error = (actual.pixels.iter().zip(&expected.pixels)).map(|(a, b)| a.abs_diff(*b));
            let error = error.max().unwrap_or(0);
            assert!(
                error <= 4,
                "static CSS {direction} at {t}: maximum channel error {error}"
            );
        }
        // A relayout changes the fragment widths and count; new bindings must match a fresh frame.
        doc.set_attr(doc.body().unwrap(), "style", Some("width:85px"));
        doc.update(vp);
        let frame = doc.current().unwrap().clone();
        assert_eq!(frame.display_list, doc.frame(vp).display_list);
    }
}

#[test]
fn shadow_lists_grow_from_none_without_repainting_and_match_static_css() {
    let html = r#"<html><head><style>
        body { margin: 0; background: white }
        #p { width: 60px; height: 35px; margin: 25px; background: #ddd; border-radius: 10px;
            transition: box-shadow 1s linear, border-radius 1s linear }
        #p.on { border-radius: 0; box-shadow: 8px -4px 12px 4px rgba(0,0,0,0.5),
            inset -4px 8px 4px 2px rgba(0,0,255,0.75) }
    </style></head><body><div id="p"></div></body></html>"#;
    let vp = Viewport {
        width: 128.0,
        height: 100.0,
        auto_height: false,
    };
    let mut doc = Document::from_html("shadows.html", html);
    doc.update(vp);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let p = doc.element_by_id("p").unwrap();
    doc.set_class(p, "on", true);
    doc.update(vp);
    let mut cpu = crate::paint::cpu::Renderer::new();
    for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
        doc.set_time(t);
        let damage = doc.update(vp);
        if t > 0.0 && t < 1.0 {
            assert_eq!(damage, Damage::None);
        }
        let frame = doc.current().unwrap().clone();
        let fresh = doc.frame(vp);
        assert_eq!(frame.display_list, fresh.display_list, "fresh at {t}");
        let actual = doc.render(&frame, 1.0);
        let incremental = cpu
            .render(
                &frame.display_list,
                doc.engine_mut(),
                (damage == Damage::None).then_some(&[]),
            )
            .clone();
        assert_eq!(incremental, actual, "CPU patch at {t}");
        let mut still = Document::from_html("still.html", html);
        still.set_attr(still.element_by_id("p").unwrap(), "style", Some(&format!(
            "transition:none; border-radius:{}px; box-shadow:{}px {}px {}px {}px rgba(0,0,0,{}), inset {}px {}px {}px {}px rgba(0,0,255,{})",
            10.0*(1.0-t), 8.0*t, -4.0*t, 12.0*t, 4.0*t, 0.5*t,
            -4.0*t, 8.0*t, 4.0*t, 2.0*t, 0.75*t)));
        let expected = still.frame(vp);
        assert_eq!(actual, still.render(&expected, 1.0), "static CSS at {t}");
    }
}

#[test]
fn incompatible_shadow_transition_changes_immediately() {
    let mut doc = Document::from_html(
        "shadow-discrete.html",
        r#"<html><head><style>
        #p { width:60px; height:40px; box-shadow:2px 2px 4px red; transition:box-shadow 1s linear }
        #p.on { box-shadow:inset 8px 6px 2px blue }
    </style></head><body><div id="p"></div></body></html>"#,
    );
    doc.update(viewport());
    doc.set_class(doc.element_by_id("p").unwrap(), "on", true);
    doc.update(viewport());
    assert!(
        !doc.current()
            .unwrap()
            .display_list
            .tracks
            .iter()
            .any(|t| t.property == Animatable::BoxShadow)
    );
}

#[test]
fn inline_shadow_keyframes_draw_fragments_when_the_underlying_style_has_none() {
    let html = r#"<html><head><style>
        body { margin:12px; width:90px; background:white; font-size:16px }
        span { animation:glow 1s linear both }
        @keyframes glow { from { box-shadow:none } to { box-shadow:4px 2px 6px 2px rgba(255,0,0,0.6) } }
    </style></head><body><span id="p">Several words wrap onto lines</span></body></html>"#;
    let vp = Viewport {
        width: 140.0,
        height: 140.0,
        auto_height: false,
    };
    let mut doc = Document::from_html("inline-shadow.html", html);
    doc.update(vp);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert!(
        doc.current()
            .unwrap()
            .display_list
            .cmds
            .iter()
            .filter(|c| matches!(c, Cmd::AnimatedShadow(_)))
            .count()
            >= 2
    );
    for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
        doc.set_time(t);
        assert_eq!(doc.update(vp), Damage::None);
        let frame = doc.current().unwrap().clone();
        let mut still = Document::from_html("still.html", html);
        still.set_attr(
            still.element_by_id("p").unwrap(),
            "style",
            Some(&format!(
                "animation:none; box-shadow:{}px {}px {}px {}px rgba(255,0,0,{})",
                4.0 * t,
                2.0 * t,
                6.0 * t,
                2.0 * t,
                0.6 * t
            )),
        );
        let expected = still.frame(vp);
        assert_eq!(doc.render(&frame, 1.0), still.render(&expected, 1.0), "inline at {t}");
    }
}

#[test]
fn corner_radius_interpolates_before_overlap_reduction_and_keeps_color_tracks() {
    let html = r#"<html><head><style>
        body { margin: 0; background: white }
        #p { width: 80px; height: 40px; background: red; border-radius: 64px;
            transition: border-radius 1s linear, background-color 1s linear }
        #p.on { border-radius: 0; background: blue }
    </style></head><body><div id="p"></div></body></html>"#;
    let mut doc = Document::from_html("radius.html", html);
    doc.update(viewport());
    let p = doc.element_by_id("p").unwrap();
    step(&mut doc, |d| {
        d.set_class(p, "on", true);
    });
    let list = &doc.current().unwrap().display_list;
    assert!(
        list.animated.windows(2).any(|a| a[0].0 == a[1].0),
        "color and radius share a fill"
    );
    let mut cpu = crate::paint::cpu::Renderer::new();
    for time in [0.0, 0.25, 0.5, 0.75, 1.0] {
        doc.set_time(time);
        let damage = doc.update(viewport());
        if time > 0.0 && time < 1.0 {
            assert_eq!(damage, Damage::None);
        }
        let frame = doc.current().unwrap().clone();
        let fresh = doc.frame(viewport());
        assert_eq!(frame.display_list, fresh.display_list);
        let incremental = cpu
            .render(
                &frame.display_list,
                doc.engine_mut(),
                (damage == Damage::None).then_some(&[]),
            )
            .pixels
            .clone();
        assert_eq!(incremental, doc.render(&frame, 1.0).pixels);
        let mut still = Document::from_html("still.html", html);
        still.set_attr(
            still.element_by_id("p").unwrap(),
            "style",
            Some(&format!(
                "border-radius: {}px; background-color: rgb({}% 0% {}%); transition: none",
                64.0 * (1.0 - time),
                100.0 * (1.0 - time),
                100.0 * time
            )),
        );
        let expected = still.frame(viewport());
        assert_eq!(
            doc.render(&frame, 1.0).pixels,
            still.render(&expected, 1.0).pixels,
            "at {time}"
        );
    }
}

#[test]
fn inline_elements_of_one_line_animate_their_own_backgrounds_and_borders() {
    // Three of one color at times of their own, one that never changes, and one over several lines.
    let html = r#"<html><head><style>
        body { margin: 10px; width: 220px; background: white; font-size: 16px }
        i { background: black; border: 1px solid black }
        #a { animation: lit 1s linear 1s both } #b { animation: lit 1s linear both } #c { animation: lit 1s linear 2s both }
        #d { animation: edge 3s linear both }
        @keyframes lit { from { background-color: black } to { background-color: white } }
        @keyframes edge { from { border-color: black } to { border-color: white } }
    </style></head><body><p><i id="a">one</i> and <i id="b">two</i> <i>still</i> <i id="c">three words that wrap onto
        more lines</i> <i id="d">edge</i></p></body></html>"#;
    let vp = Viewport {
        width: 240.0,
        height: 180.0,
        auto_height: false,
    };
    for mode in ["horizontal-tb", "vertical-rl"] {
        let html = html.replace("font-size: 16px", &format!("font-size: 16px; writing-mode: {mode}"));
        let mut doc = Document::from_html("inline.html", &html);
        doc.update(vp);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        for t in [0.0, 0.5, 1.5, 2.25, 3.0] {
            doc.set_time(t);
            assert_eq!(doc.update(vp), Damage::None);
            let frame = doc.current().unwrap().clone();
            assert_eq!(frame.display_list, doc.frame(vp).display_list, "fresh at {t}");
            let mut still = Document::from_html("still.html", &html);
            let gray = |from: f64, over: f64| {
                let v = ((t - from) / over).clamp(0.0, 1.0) * 100.0;
                format!("color-mix(in srgb, white {v}%, black)")
            };
            for (id, property, from, over) in [
                ("a", "background-color", 1.0, 1.0),
                ("b", "background-color", 0.0, 1.0),
                ("c", "background-color", 2.0, 1.0),
                ("d", "border-color", 0.0, 3.0),
            ] {
                let style = format!("animation: none; {property}: {}", gray(from, over));
                still.set_attr(still.element_by_id(id).unwrap(), "style", Some(&style));
            }
            let expected = still.frame(vp);
            assert!(still.diagnostics().is_empty(), "{:?}", still.diagnostics());
            let (actual, expected) = (doc.render(&frame, 1.0), still.render(&expected, 1.0));
            let error = (actual.pixels.iter().zip(&expected.pixels)).map(|(a, b)| a.abs_diff(*b));
            let error = error.max().unwrap_or(0);
            assert!(error <= 2, "{mode} at {t}: off by {error}");
        }
    }
}
