use super::*;
use crate::style::transition::AnimatedValue;

fn check(doc: &mut Document, width: f32, expected: f32) {
    let v = Viewport {
        width,
        height: 600.0,
        auto_height: false,
    };
    doc.update(v);
    let c = doc.element_by_id("c").unwrap();
    assert_eq!(doc.element_rect(c).unwrap().w, expected);
    let live = doc.current().unwrap().display_list.clone();
    let boxes: Vec<_> = doc
        .current()
        .unwrap()
        .layout
        .boxes
        .iter()
        .map(|b| (b.node, b.rect))
        .collect();
    let fresh = doc.frame(v);
    assert_eq!(live, fresh.display_list);
    assert_eq!(
        boxes,
        fresh.layout.boxes.iter().map(|b| (b.node, b.rect)).collect::<Vec<_>>()
    );
}

#[test]
fn style_media_combines_with_nested_queries_and_decodes_entities() {
    let mut d = Document::from_html(
        "media.html",
        r"
        <style>#c {width:10px;height:10px}</style>
        <style media='(width &lt; 600px)'>#c {width:20px}
            @media (width >= 400px) {#c {width:30px}}
        </style><div id='c'></div>",
    );
    for (w, expected) in [(800.0, 10.0), (500.0, 30.0), (300.0, 20.0), (800.0, 10.0)] {
        check(&mut d, w, expected);
    }
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
}

#[test]
fn repeated_links_keep_conditions_order_and_reload_every_occurrence() {
    let mut d = Document::from_html(
        "links.html",
        r"
        <link id='early' rel='StyleSheet' href='shared.css' media='(width < 600px)'>
        <style>#c {width:20px;height:10px}</style>
        <link id='late' rel='stylesheet' href='shared.css' media='(width >= 600px)'>
        <div id='c'></div>",
    );
    let mut reads = 0;
    d.load_links_with(|href| {
        reads += 1;
        Ok((href.into(), "#c {width:40px}".into()))
    });
    assert_eq!(reads, 2);
    check(&mut d, 800.0, 40.0);
    check(&mut d, 400.0, 20.0);
    d.set_stylesheet("shared.css", "#c {width:60px}");
    check(&mut d, 800.0, 60.0);
    check(&mut d, 400.0, 20.0);
    let early = d.element_by_id("early").unwrap();
    let late = d.element_by_id("late").unwrap();
    let parent = d.tree.node(late).parent().unwrap();
    d.move_node(early, parent, None).unwrap();
    check(&mut d, 400.0, 60.0);
    d.set_attr(late, "MEDIA", Some("print"));
    check(&mut d, 800.0, 20.0);
    d.set_attr(late, "media", None);
    check(&mut d, 800.0, 60.0);
    d.remove(early).unwrap();
    d.remove(late).unwrap();
    check(&mut d, 800.0, 20.0);
    assert!(!d.has_stylesheet("shared.css"));
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
}

#[test]
fn pending_links_use_current_order_and_skip_removed_owners() {
    let mut d = Document::from_html(
        "pending.html",
        r"
        <link id='a' rel='stylesheet' href='a.css'>
        <style id='s'>#c {width:20px;height:10px}</style>
        <link id='b' rel='stylesheet' href='b.css'><div id='c'></div>",
    );
    let a = d.element_by_id("a").unwrap();
    let b = d.element_by_id("b").unwrap();
    let s = d.element_by_id("s").unwrap();
    let parent = d.tree.node(s).parent().unwrap();
    d.remove(b).unwrap();
    d.move_node(a, parent, None).unwrap();
    d.set_attr(a, "media", Some("screen"));
    d.load_links_with(|href| {
        assert_eq!(href, "a.css");
        Ok((href.into(), "#c {width:40px}".into()))
    });
    check(&mut d, 800.0, 40.0);
    d.remove(s).unwrap();
    check(&mut d, 800.0, 40.0);
}

#[test]
fn linked_sheets_handed_over_one_at_a_time_keep_the_pages_order() {
    let mut d = Document::from_html(
        "links.html",
        r"
        <link rel='stylesheet' href='a.css'>
        <style>#c {width:20px;height:10px}</style>
        <link rel='stylesheet' href='b.css'><link rel='stylesheet' href='gone.css'><div id='c'></div>",
    );
    assert_eq!(d.wanted_stylesheets(), ["a.css", "b.css", "gone.css"]);
    // The last on the page comes first, and still beats the others.
    d.load_stylesheet("b.css", "#c {width:60px}");
    d.stylesheet_failed("gone.css", "not in the game's files");
    d.load_stylesheet("never.css", "#c {width:1px}");
    assert_eq!(d.wanted_stylesheets(), ["a.css"]);
    check(&mut d, 800.0, 60.0);
    d.load_stylesheet("a.css", "#c {width:40px}");
    assert!(d.wanted_stylesheets().is_empty());
    check(&mut d, 800.0, 60.0);
    let found = d.diagnostics();
    assert_eq!(found.iter().map(|d| d.code).collect::<Vec<_>>(), ["missing-stylesheet"]);
    assert!(found[0].message.contains("not in the game's files"), "{found:?}");
}

#[test]
fn media_attribute_mutations_start_transitions_and_match_fresh_frames() {
    let mut d = Document::from_html(
        "transition.html",
        r"
        <style>#c {width:20px;height:20px;opacity:.2;transition:opacity 2s linear}</style>
        <style id='s' media='print'>#c {opacity:1}</style><div id='c'></div>",
    );
    let s = d.element_by_id("s").unwrap();
    check(&mut d, 800.0, 20.0);
    d.set_attr(s, "media", Some(""));
    check(&mut d, 800.0, 20.0);
    assert_eq!(d.transitions().len(), 1);
    assert_eq!(d.transitions()[0].at(0.0), AnimatedValue::Opacity(0.2));
    d.set_time(1.0);
    check(&mut d, 800.0, 20.0);
    assert_eq!(d.transitions()[0].at(1.0), AnimatedValue::Opacity(0.6));
}

#[test]
fn sheet_conditions_gate_layer_declarations_and_keyframe_definitions() {
    let mut d = Document::from_html(
        "layers.html",
        r"
        <style id='s' media='(width >= 600px)'>@layer base, theme;
            @keyframes fade {from {opacity:.2} to {opacity:1}}
        </style><style>@layer theme, base;
            @layer base {#c {width:20px;height:10px;animation:fade 2s infinite}}
            @layer theme {#c {width:40px}}
        </style><div id='c'></div>",
    );
    check(&mut d, 400.0, 20.0);
    assert!(d.transitions().is_empty());
    check(&mut d, 800.0, 40.0);
    assert_eq!(d.transitions()[0].at(0.0), AnimatedValue::Opacity(0.2));
    let s = d.element_by_id("s").unwrap();
    d.set_attr(s, "media", Some("print"));
    check(&mut d, 800.0, 20.0);
    assert!(d.transitions().is_empty());
    d.set_attr(s, "media", None);
    check(&mut d, 400.0, 40.0);
    d.remove(s).unwrap();
    check(&mut d, 800.0, 20.0);
    assert!(d.transitions().is_empty());
}

#[test]
fn media_diagnostics_follow_attribute_values_and_are_replaced() {
    let mut d = Document::from_html(
        "invalid.html",
        r"
        <style>#c {width:10px;height:10px}</style>
        <style id='s' media='screen and, (width >= 600px)'>#c {width:20px}</style><div id='c'></div>",
    );
    check(&mut d, 800.0, 20.0);
    let s = d.element_by_id("s").unwrap();
    let diagnostics = d.diagnostics();
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].code, "invalid-media");
    let diag = &diagnostics[0];
    assert_eq!(
        &d.sources.get(diag.source).text[diag.span.start as usize..diag.span.end as usize],
        "screen and, (width >= 600px)"
    );
    d.set_attr(s, "media", Some("not (unknown-feature)"));
    check(&mut d, 800.0, 10.0);
    let diagnostics = d.diagnostics();
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].code, "unsupported-media-feature");
    let diag = &diagnostics[0];
    assert_eq!(
        &d.sources.get(diag.source).text[diag.span.start as usize..diag.span.end as usize],
        "not (unknown-feature)"
    );
    d.set_attr(s, "media", None);
    check(&mut d, 800.0, 20.0);
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
}

#[test]
fn media_changes_match_serial_and_worker_frames_for_large_pages() {
    let html = format!(
        "<style>.row {{height:10px;width:30px}}</style><style id='s' media='print'>.row {{width:60px}} .row::before {{content:'Wide'}}</style><div id='c'>{}</div>",
        "<div class='row'>Text</div>".repeat(800)
    );
    let mut serial = Document::from_html("jobs.html", &html);
    serial.set_jobs(Pool::serial());
    let mut workers = Document::from_html("jobs.html", &html);
    workers.set_jobs(Pool::new(crate::jobs::Scoped(4)));
    let ss = serial.element_by_id("s").unwrap();
    let ws = workers.element_by_id("s").unwrap();
    for media in ["print", "screen", "(width < 600px)", ""] {
        serial.set_attr(ss, "media", Some(media));
        workers.set_attr(ws, "media", Some(media));
        serial.update(viewport());
        workers.update(viewport());
        let live = workers.current().unwrap().display_list.clone();
        assert_eq!(live, serial.current().unwrap().display_list);
        assert_eq!(live, workers.frame(viewport()).display_list);
    }
}
