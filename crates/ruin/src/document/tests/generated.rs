use super::*;

const PAGE: &str = r#"<html><head><style>
    body { margin: 0; font-size: 14px }
    #p::before { content: "Start " }
    #p::after { content: " (" attr(data-n) ")"; color: red }
    .flagged::before { content: "\2691  "; font-weight: bold }
    .boxed::after { content: ""; display: block; width: 40px; height: 6px; background: #48f }
    .loud::after { color: blue }
    #p.quiet::before { content: none }
</style></head><body>
    <p id="p" data-n="3">body</p>
    <p id="q">plain</p>
</body></html>"#;

/// The texts of the live frame, in layout order.
fn texts(doc: &Document) -> Vec<String> {
    let layout = &doc.current().unwrap().layout;
    layout.texts.iter().map(|t| t.content.text.to_string()).collect()
}

#[test]
fn before_and_after_are_laid_out_around_the_children() {
    let mut doc = Document::from_html("generated.html", PAGE);
    doc.update(viewport());
    assert_eq!(texts(&doc), ["Start body (3)", "plain"]);
    // They're the element's generated boxes, not its children.
    let p = doc.element_by_id("p").unwrap();
    assert_eq!(doc.tree().children(p).count(), 1);
    let [before, after, ..] = doc.tree().generated(p);
    let after = after.unwrap();
    assert_eq!(doc.tree().rendered(p).count(), 3);
    // Styled as the rules for them say, inheriting from the element.
    let styles = &doc.current().unwrap().styles;
    assert_eq!(styles.get(after).unwrap().font_size, 14.0);
    assert_ne!(styles.get(after).unwrap().color, styles.get(p).unwrap().color);
    // A pointer over generated text is over the element.
    let t = &doc.current().unwrap().layout.texts[0];
    assert_eq!(doc.hit_test(t.rect.x + 2.0, t.rect.y + 2.0), Some(p));
    assert!(before.is_some());
}

#[test]
fn generated_boxes_follow_restyles_as_a_fresh_frame_has_them() {
    let mut doc = Document::from_html("generated.html", PAGE);
    doc.update(viewport());
    let (p, q) = (doc.element_by_id("p").unwrap(), doc.element_by_id("q").unwrap());
    // Added, recolored, retexted from an attribute, and taken away, each as a fresh frame has it.
    step(&mut doc, |d| _ = d.set_class(q, "flagged", true));
    assert_eq!(texts(&doc), ["Start body (3)", "\u{2691} plain"]);
    step(&mut doc, |d| _ = d.set_class(p, "loud", true));
    step(&mut doc, |d| _ = d.set_attr(p, "data-n", Some("12")));
    assert_eq!(texts(&doc)[0], "Start body (12)");
    step(&mut doc, |d| _ = d.set_class(p, "quiet", true));
    assert_eq!(texts(&doc)[0], "body (12)");
    step(&mut doc, |d| _ = d.set_class(q, "flagged", false));
    assert_eq!(texts(&doc)[1], "plain");
    // An empty one is a box of its own.
    step(&mut doc, |d| _ = d.set_class(q, "boxed", true));
    let after = doc.tree().generated(q)[1].unwrap();
    let b = doc.current().unwrap().layout.box_of(after).expect("a block box");
    assert_eq!((b.rect.w, b.rect.h), (40.0, 6.0));
    // Removing the element takes its generated boxes with it.
    step(&mut doc, |d| d.remove(p).unwrap());
    assert!(doc.tree().get(after).is_some());
    assert_eq!(doc.tree().generated_owners().count(), 1);
    step(&mut doc, |d| _ = d.set_class(q, "boxed", false));
    assert!(doc.tree().get(after).is_none() && !doc.tree().has_generated());
}

#[test]
fn generated_boxes_start_transition_and_stop_animation_tracks() {
    let html = r#"<html><head><style>
        body { margin: 0 }
        #p::before { content: ""; display: block; width: 24px; height: 12px;
            background: red; transition: background-color 1s linear }
        #p.on::before { background: blue }
        #p::after, #q.on::before { content: ""; display: block; width: 24px; height: 12px;
            background: red; animation: pulse 2s linear infinite }
        @keyframes pulse { from { opacity: 0.2 } to { opacity: 1 } }
        #p.gone::before, #p.gone::after, #q.gone::before { content: none }
    </style></head><body><div id="p"></div><div id="q"></div></body></html>"#;
    let mut doc = Document::from_html("generated-animation.html", html);
    doc.set_event_log(true);
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let p = doc.element_by_id("p").unwrap();
    let q = doc.element_by_id("q").unwrap();
    let event = &doc.animation_events()[0];
    assert_eq!(event.node, p);
    assert_eq!(event.pseudo, crate::style::selector::PseudoElement::After);
    let [Some(before), Some(after), ..] = doc.tree().generated(p) else {
        panic!("generated boxes")
    };
    assert!(
        doc.media
            .tracks
            .iter()
            .any(|t| t.node == after && t.animation.is_some())
    );
    step(&mut doc, |d| {
        d.set_class(p, "on", true);
        d.set_class(q, "on", true);
    });
    let added = doc.tree().generated(q)[0].unwrap();
    let event = &doc.animation_events()[0];
    assert_eq!(event.node, q);
    assert_eq!(event.pseudo, crate::style::selector::PseudoElement::Before);
    assert!(
        doc.media
            .tracks
            .iter()
            .any(|t| t.node == added && t.animation.is_some())
    );
    let track = doc.media.tracks.iter().find(|t| t.node == before).unwrap();
    assert_eq!(track.property, Animatable::BackgroundColor);
    assert!(track.animation.is_none());
    let mut cpu = crate::paint::cpu::Renderer::new();
    let mut previous = None;
    for time in [0.0, 0.25, 0.5] {
        doc.set_time(time);
        doc.update(viewport());
        let frame = doc.current().unwrap().clone();
        let fresh = doc.frame(viewport());
        assert_eq!(frame.display_list, fresh.display_list);
        let image = cpu
            .render(&frame.display_list, doc.engine_mut(), Some(&[]))
            .pixels
            .clone();
        assert_eq!(image, doc.render(&fresh, 1.0).pixels);
        assert!(previous.as_ref() != Some(&image));
        previous = Some(image);
    }
    doc.set_time(0.75);
    step(&mut doc, |d| {
        d.set_class(p, "gone", true);
        d.set_class(q, "gone", true);
    });
    assert_eq!(doc.animation_events().len(), 2);
    for event in doc.animation_events() {
        assert!([p, q].contains(&event.node));
        assert_eq!(event.kind, AnimationEventKind::Cancel);
        assert_eq!(event.elapsed, 0.75);
        assert_ne!(event.pseudo, crate::style::selector::PseudoElement::None);
    }
    assert!(doc.media.tracks.is_empty(), "removed pseudo-elements keep no tracks");
    assert!(!doc.is_animating());
    step(&mut doc, |d| {
        d.set_class(p, "gone", false);
    });
    assert!(doc.media.tracks.iter().any(|t| t.animation.is_some()));
    step(&mut doc, |d| {
        d.remove(p).unwrap();
    });
    assert!(doc.media.tracks.is_empty());
}

#[test]
fn generated_text_changes_keep_animation_identity_and_reused_slots_are_clean() {
    let mut doc = Document::from_html(
        "generated-identity.html",
        r#"<html><head><style>
        #p::before, #q.on::before { content: attr(data-text); display: block;
            width: 40px; height: 20px; background: red; animation: pulse 2s linear infinite }
        #p.gone::before { content: none }
        @keyframes pulse { to { opacity: 0.1 } }
        </style></head><body><div id="p"></div><div id="q"></div></body></html>"#,
    );
    doc.update(viewport());
    let p = doc.element_by_id("p").unwrap();
    let q = doc.element_by_id("q").unwrap();
    let generated = doc.tree().generated(p)[0].unwrap();
    let track = doc.media.tracks[0].clone();
    for (time, text) in [(0.2, "hello"), (0.4, ""), (0.6, "again")] {
        doc.set_time(time);
        step(&mut doc, |d| {
            d.set_attr(p, "data-text", Some(text));
        });
        assert_eq!(doc.tree().generated(p)[0], Some(generated));
        assert_eq!(doc.media.tracks[0].start, track.start);
    }
    step(&mut doc, |d| {
        d.set_class(p, "gone", true);
        d.set_class(q, "on", true);
    });
    let replacement = doc.tree().generated(q)[0].unwrap();
    assert!(doc.tree().get(generated).is_none());
    assert_eq!(doc.media.tracks.len(), 1);
    assert_eq!(doc.media.tracks[0].node, replacement);
    assert_eq!(doc.media.tracks[0].start, 0.6);
    doc.set_stylesheet("hide.css", "#q.on::before { content: none }");
    doc.update(viewport());
    assert!(
        doc.media.tracks.is_empty(),
        "full restyles also discard removed generated tracks"
    );
}
