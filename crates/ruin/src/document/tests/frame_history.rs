use super::*;

fn last(doc: &Document) -> FrameRecord {
    *doc.frame_history().last().expect("a record")
}

#[test]
fn each_update_records_its_path_and_why_it_fell_back() {
    let mut doc = Document::from_html("live.html", LIVE);
    doc.update(viewport());
    let first = last(&doc);
    assert_eq!(
        (first.path, first.fallback),
        (PaintPath::Full, Some(Fallback::FirstFrame))
    );
    assert_eq!(first.frame, 0);
    // Nothing changed.
    step(&mut doc, |_| {});
    assert_eq!(last(&doc).path, PaintPath::None);
    // A color: patched in place, one element restyled by a class.
    let a = doc.element_by_id("a").unwrap();
    step(&mut doc, |d| _ = d.set_class(a, "dark", true));
    let r = last(&doc);
    assert_eq!((r.path, r.fallback), (PaintPath::Patch, None));
    assert!(r.restyled >= 1 && r.class_causes == 1, "{r:?}");
    assert_eq!(doc.restyle_causes().len(), 1);
    assert_eq!(doc.restyle_causes()[0].0, a);
    // Hover is a state change.
    step(&mut doc, |d| _ = d.set_state(a, ElementState::HOVER, true));
    assert_eq!(last(&doc).state_causes, 1);
    // A style sheet added runs the whole pipeline.
    step(&mut doc, |d| d.set_stylesheet("more.css", "p { margin: 3px }"));
    assert_eq!(
        (last(&doc).path, last(&doc).fallback),
        (PaintPath::Full, Some(Fallback::Restructured))
    );
    assert_eq!(doc.frame_history().count(), 5);
    assert!(
        doc.frame_history()
            .zip(doc.frame_history().skip(1))
            .all(|(a, b)| a.frame + 1 == b.frame)
    );
}

#[test]
fn a_layout_that_changes_shape_is_spliced_unless_a_layer_comes_or_goes() {
    let mut doc = Document::from_html("layout.html", LAYOUT);
    doc.update(viewport());
    let r3 = doc.element_by_id("r3").unwrap();
    step(&mut doc, |d| _ = d.set_class(r3, "gone", true));
    let r = last(&doc);
    assert_eq!((r.path, r.fallback), (PaintPath::Splice, None), "{r:?}");
    assert!(r.relaid >= 1, "{r:?}");
    // A group drawn in a layer that goes: paint splices, a renderer takes the list whole, and the record says why.
    let html = r#"<style>body { margin: 0 } .gone { display: none }
        #g { isolation: isolate; opacity: 0.5 }</style><main><p>before</p><div id="g"><p>in</p></div><p>after</p></main>"#;
    let mut doc = Document::from_html("layer.html", html);
    doc.update(viewport());
    let g = doc.element_by_id("g").unwrap();
    step(&mut doc, |d| _ = d.set_class(g, "gone", true));
    let r = last(&doc);
    assert_eq!(
        (r.path, r.fallback),
        (PaintPath::Reshape, Some(Fallback::LayerSpliced)),
        "{r:?}"
    );
    // For the group's element, which opened the layer.
    assert_eq!(r.element, Some(g), "{r:?}");
    let why = crate::render::why_rebuilt(&r).expect("built whole, to a renderer");
    assert_eq!(
        (why.paint, why.node),
        (Some((PaintPath::Reshape, Fallback::LayerSpliced)), Some(g))
    );
}

/// A box drawn again whole in a patch, one that opens a layer a renderer can't splice in (a box fading out of a
/// mask, here), names itself in the record.
#[test]
fn a_box_drawn_again_with_a_layer_names_itself() {
    let html = r#"<style>body { margin: 0 } #m { width: 40px; height: 20px; background: red;
        mask-image: linear-gradient(black, transparent) } .hide { opacity: 0 } #m.blue { background: blue }</style><p>before</p><div id="m"></div>"#;
    let mut doc = Document::from_html("mask.html", html);
    doc.update(viewport());
    let m = doc.element_by_id("m").unwrap();
    step(&mut doc, |d| _ = d.set_class(m, "hide", true));
    let r = last(&doc);
    assert_eq!(
        (r.path, r.fallback, r.element),
        (PaintPath::Reshape, Some(Fallback::LayerSpliced), Some(m)),
        "{r:?}"
    );
    // Shown again, and something else after that changes in place: named only while it's why.
    step(&mut doc, |d| _ = d.set_class(m, "hide", false));
    assert_eq!(last(&doc).element, Some(m));
    step(&mut doc, |d| _ = d.set_class(m, "blue", true));
    let r = last(&doc);
    assert_eq!((r.path, r.element), (PaintPath::Patch, None), "{r:?}");
}

#[test]
fn a_viewport_dependent_resize_says_so() {
    let html = r#"<style>body { margin: 0 } p { font-size: 4vw }</style><p>Grows with the window</p>"#;
    let mut doc = Document::from_html("vw.html", html);
    doc.update(viewport());
    doc.update(Viewport {
        width: 400.0,
        ..viewport()
    });
    let r = last(&doc);
    assert_eq!((r.path, r.fallback), (PaintPath::Full, Some(Fallback::ViewportResized)));
    assert!(r.resized);
}

#[test]
fn the_history_is_a_fixed_ring_and_can_be_turned_off() {
    let mut doc = Document::from_html("live.html", LIVE);
    for _ in 0..HISTORY_CAPACITY + 10 {
        doc.update(viewport());
    }
    let frames: Vec<u64> = doc.frame_history().map(|r| r.frame).collect();
    assert_eq!(frames.len(), HISTORY_CAPACITY);
    assert_eq!(frames[0], 10);
    assert_eq!(*frames.last().unwrap(), HISTORY_CAPACITY as u64 + 9);
    doc.note_render(RenderNote {
        path: "patch",
        fallback: None,
        cmd: None,
        element: None,
        uploaded: 64,
        instances: 3,
    });
    assert_eq!(last(&doc).render.map(|n| n.uploaded), Some(64));
    // A host that times the update itself says so, for the last record alone.
    let before = doc.frame_history().nth(HISTORY_CAPACITY - 2).unwrap().timings.total;
    doc.note_update_time(std::time::Duration::from_millis(7));
    assert_eq!(last(&doc).timings.total, std::time::Duration::from_millis(7));
    assert_eq!(
        doc.frame_history().nth(HISTORY_CAPACITY - 2).unwrap().timings.total,
        before
    );
    doc.set_frame_history(false);
    doc.update(viewport());
    assert_eq!(doc.frame_history().count(), HISTORY_CAPACITY);
    assert_eq!(last(&doc).frame, HISTORY_CAPACITY as u64 + 9);
}

#[test]
fn update_detail_lists_what_was_touched() {
    let mut doc = Document::from_html("live.html", LIVE);
    doc.update(viewport());
    doc.record_update_detail();
    let a = doc.element_by_id("a").unwrap();
    step(&mut doc, |d| _ = d.set_class(a, "wide", true));
    let detail = doc.take_update_detail().unwrap();
    assert!(detail.restyled.contains(&a), "{detail:?}");
    assert!(detail.relaid.contains(&a), "{detail:?}");
    assert!(!detail.passes.is_empty());
    assert!(doc.take_update_detail().is_none());
}
