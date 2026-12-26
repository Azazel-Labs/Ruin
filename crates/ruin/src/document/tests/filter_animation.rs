use super::*;

#[test]
fn filters_capture_content_outside_the_requested_image() {
    let mut doc = Document::from_html(
        "offscreen.html",
        r#"<html><head><style>
        body {margin:0; background:white}
        #p {position:absolute; left:-30px; top:10px; width:10px; height:10px;
            background:black; filter:drop-shadow(40px 0px 0px black)}
    </style></head><body><div id="p"></div></body></html>"#,
    );
    let vp = Viewport {
        width: 40.0,
        height: 40.0,
        auto_height: false,
    };
    let frame = doc.frame(vp);
    let image = doc.render(&frame, 1.0);
    assert_eq!(image.pixel(15, 15), [0, 0, 0, 255]);
    assert_eq!(image.pixel(5, 15), [255; 4]);
}

#[test]
fn filter_capture_padding_preserves_host_coordinates() {
    let mut doc = Document::from_html(
        "host-filter.html",
        r#"<style>
        body {margin:0; background:white}
        canvas {position:absolute; left:10px; top:12px; width:20px; height:16px;
            filter:drop-shadow(4px 0px 0px black)}
    </style><canvas></canvas>"#,
    );
    let frame = doc.frame(Viewport {
        width: 50.0,
        height: 50.0,
        auto_height: false,
    });
    let mut calls = 0;
    let image = crate::paint::cpu::render_with(&frame.display_list, doc.engine_mut(), &mut |slot| {
        calls += 1;
        assert_eq!(slot.region, (10, 12, 20, 16));
        assert_eq!(slot.shape.rect.x, 10.0);
        assert_eq!(slot.shape.rect.y, 12.0);
        Some(Image {
            width: 20,
            height: 16,
            pixels: [255, 0, 0, 255].repeat(320),
        })
    });
    assert_eq!(calls, 1);
    assert_eq!(image.pixel(15, 15), [255, 0, 0, 255]);
    assert_eq!(image.pixel(32, 15), [0, 0, 0, 255]);
}

#[test]
fn filter_transition_matches_static_function_arguments_without_repainting() {
    let html = r#"<html><head><style>
        body { margin:18px; background:white }
        #p { width:44px; height:30px; background:#e64; border-radius:6px; transition:filter 1s linear }
        #p.on { filter:blur(2px) hue-rotate(180deg) brightness(0.6) drop-shadow(6px -4px 3px #0088) }
    </style></head><body><div id="p"></div></body></html>"#;
    let vp = Viewport {
        width: 100.0,
        height: 80.0,
        auto_height: false,
    };
    let mut doc = Document::from_html("filter-animation.html", html);
    doc.update(vp);
    let p = doc.element_by_id("p").unwrap();
    doc.set_class(p, "on", true);
    doc.update(vp);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let mut cpu = crate::paint::cpu::Renderer::new();
    for time in [0.0, 0.25, 0.5, 0.75, 1.0] {
        doc.set_time(time);
        let damage = doc.update(vp);
        if time > 0.0 && time < 1.0 {
            assert_eq!(damage, Damage::None);
        }
        let frame = doc.current().unwrap().clone();
        assert_eq!(frame.display_list, doc.frame(vp).display_list);
        let actual = doc.render(&frame, 1.0);
        assert_eq!(
            *cpu.render(
                &frame.display_list,
                doc.engine_mut(),
                (damage == Damage::None).then_some(&[])
            ),
            actual
        );
        let mut still = Document::from_html("still.html", html);
        still.set_attr(still.element_by_id("p").unwrap(), "style", Some(&format!(
            "transition:none; filter:blur({}px) hue-rotate({}deg) brightness({}) drop-shadow({}px {}px {}px rgba(0,0,136,{}))",
            2.0*time, 180.0*time, 1.0 - 0.4*time, 6.0*time, -4.0*time, 3.0*time, (136.0/255.0)*time)));
        let expected = still.frame(vp);
        assert!(still.diagnostics().is_empty(), "{:?}", still.diagnostics());
        assert_eq!(actual, still.render(&expected, 1.0), "static filter at {time}");
    }
}

#[test]
fn incompatible_filter_transitions_change_immediately() {
    let mut doc = Document::from_html(
        "filter-discrete.html",
        r#"<style>
        #p {filter:blur(4px); transition:filter 1s linear} #p.on {filter:brightness(0.5)}
        </style><div id="p">Text</div>"#,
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
            .any(|t| t.property == Animatable::Filter)
    );
}
