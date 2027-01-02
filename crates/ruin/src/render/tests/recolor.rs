//! Boxes that only change color, patched in place: what a fresh core draws.

use super::*;

const VIEW: Viewport = Viewport {
    width: 300.0,
    height: 300.0,
    auto_height: false,
};

/// Cards themed and hovered (fills and borders recolored, a border that rounds more or splits its colors,
/// a dashed one, one whose background fades), each frame patched as a fresh core draws it.
#[test]
fn boxes_recolored_patch_as_a_fresh_core_draws() {
    let html = r##"<html id="h"><head><style>
        body { margin: 0; background: white }
        .c { margin: 4px; width: 60px; height: 20px; background: #eee; border: 1px solid #ccc; border-radius: 4px }
        .dark .c { background: #333; border-color: #555 }
        .c.dash { border-style: dashed }
        .c:hover { border-radius: 8px; background: #abc }
        .dark .c.split { border-top-color: red }
        .c.fade { transition: background-color 1s }
    </style></head><body>
        <div class="c" id="a"></div><div class="c dash"></div><div class="c split"></div><div class="c fade"></div>
        <div class="c"></div>
    </body></html>"##;
    let mut doc = Document::from_html("recolor.html", html);
    doc.update(VIEW);
    let mut list = doc.current().unwrap().display_list.clone();
    let mut core = RenderCore::new(8192);
    core.prepare(&list, doc.engine_mut());
    let h = doc.element_by_id("h").unwrap();
    let a = doc.element_by_id("a").unwrap();
    let steps: [&dyn Fn(&mut Document); 4] = [
        &|d| assert!(d.set_class(h, "dark", true).changed()),
        &|d| _ = d.set_hovered(User::FIRST, Some(a)),
        &|d| _ = d.set_hovered(User::FIRST, None),
        &|d| assert!(d.set_class(h, "dark", false).changed()),
    ];
    let mut patched = 0;
    for (k, step) in steps.iter().enumerate() {
        step(&mut doc);
        let Damage::Paint(ranges) = doc.update(VIEW) else {
            panic!("step {k} repaints");
        };
        list.patch_scaled(&doc.current().unwrap().display_list, &ranges, 1.0);
        if core.patch(&list, &ranges, doc.engine_mut()) {
            patched += 1;
        }
        let mut fresh = RenderCore::new(8192);
        fresh.prepare(&list, doc.engine_mut());
        assert_eq!(drawn(&core), drawn(&fresh), "step {k}");
    }
    assert!(patched >= 3, "{patched} of 4 patched");
}

/// Gradients (linear, radial, conic, repeating, tiled, hard-stopped) recolored: each patch writes their stops and
/// ramps over their old ones, uploading only those, and draws what a fresh core does.
#[test]
fn gradients_recolored_write_their_ramps_in_place() {
    let html = r##"<html id="h"><head><style>
        body { margin: 0; background: white }
        div { margin: 2px; width: 80px; height: 24px }
        #l { background: linear-gradient(90deg, #f00, #0f0 30%, #ff0 60%, #0ff 80%, #00f) }
        #r { background: radial-gradient(circle, #fff 0 20%, #f0c 40%, transparent 60%) }
        #c { background: conic-gradient(#f00, #ff0 90deg, #0ff 200deg, #00f 300deg, #f00) }
        #p { background: repeating-linear-gradient(45deg, #123 0 4px, #abc 4px 8px, #fed 12px) }
        #t { background: radial-gradient(circle, #fff 0 1px, transparent 1.6px) 0 0 / 9px 7px }
        .dark #l { background: linear-gradient(90deg, #800, #080 30%, #880 60%, #088 80%, #008) }
        .dark #r { background: radial-gradient(circle, #000 0 20%, #c0f 40%, transparent 60%) }
        .dark #c { background: conic-gradient(#0f0, #f0f 90deg, #00f 200deg, #f00 300deg, #0f0) }
        .dark #p { background: repeating-linear-gradient(45deg, #321 0 4px, #cba 4px 8px, #def 12px) }
        .dark #t { background: radial-gradient(circle, #fc0 0 1px, transparent 1.6px) 0 0 / 9px 7px }
        .moved #l { background: linear-gradient(90deg, #f00, #0f0 50%, #ff0 70%, #0ff 85%, #00f) }
    </style></head><body>
        <div id="l"></div><div id="r"></div><div id="c"></div><div id="p"></div><div id="t"></div>
    </body></html>"##;
    let mut doc = Document::from_html("gradients.html", html);
    doc.update(VIEW);
    let mut list = doc.current().unwrap().display_list.clone();
    let mut core = RenderCore::new(8192);
    core.prepare(&list, doc.engine_mut());
    let mut replay = Replay::default();
    replay.apply(&mut core, "first");
    assert!(
        core.cpu_colds.iter().any(|c| c.aux1[0] & GRADIENT_RAMP != 0),
        "the gradients have ramps"
    );
    let stops = core.cpu_stops.len();
    let h = doc.element_by_id("h").unwrap();
    // A step, its change, and what share of the stops' bytes it may upload at most.
    type Step<'a> = (&'a str, &'a dyn Fn(&mut Document), u64);
    let steps: [Step<'_>; 4] = [
        ("dark", &|d| assert!(d.set_class(h, "dark", true).changed()), 1),
        ("light", &|d| assert!(d.set_class(h, "dark", false).changed()), 1),
        // A stop that moves bakes a new strip, the same size, in the same place.
        ("moved", &|d| assert!(d.set_class(h, "moved", true).changed()), 2),
        ("back", &|d| assert!(d.set_class(h, "moved", false).changed()), 2),
    ];
    for (name, step, divide) in steps {
        step(&mut doc);
        let Damage::Paint(ranges) = doc.update(VIEW) else {
            panic!("{name} repaints");
        };
        list.patch_scaled(&doc.current().unwrap().display_list, &ranges, 1.0);
        assert!(core.patch(&list, &ranges, doc.engine_mut()), "{name}: patched");
        // In place: the stops buffer didn't grow, and only stops were written; one gradient's alone when only it
        // changed.
        assert_eq!(core.cpu_stops.len(), stops, "{name}: stops written over their old ones");
        assert!(
            core.writes().all(|w| w.buffer == Buffer::Stops),
            "{name}: only stops written"
        );
        let bytes = (stops * size_of::<StopRecord>()) as u64;
        assert!(
            core.uploaded <= bytes / divide,
            "{name}: {} of {bytes} bytes uploaded",
            core.uploaded
        );
        replay.apply(&mut core, name);
        let mut fresh = RenderCore::new(8192);
        fresh.prepare(&list, doc.engine_mut());
        assert_eq!(drawn(&core), drawn(&fresh), "{name}");
    }
}
