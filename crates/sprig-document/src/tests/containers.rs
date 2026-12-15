use super::*;

const PAGE: &str = r#"<style>
    body { margin: 0 }
    .item, .leaf, .orphan, .never, .deep { height: 10px; width: 10px; background: #111 }
    .box { container-type: inline-size; width: 200px }
    .box.wide { width: 400px }
    .box.plain { container-type: normal }
    @container (width > 300px) { .item { height: 20px } }
    .panel { container: side / size; width: 100px; height: 30px }
    .panel.tall { height: 50px }
    .inner { container-type: inline-size; width: 80px }
    @container side (height > 40px) { .leaf { width: 30px } }
    @container (width < 90px) { .leaf { height: 7px } }
    @container (orientation: portrait) { .leaf { background: #f00 } }
    .self { container-type: inline-size; width: 120px; background: #222 }
    .self.narrow { width: 90px }
    @container (width > 100px) { .self::before { content: ""; display: block; height: 6px } }
    @container (width > 0px) { .orphan { height: 3px } }
    @container not (width > 100000px) { .orphan { width: 3px } }
    @container nameless (width > 0px) { .never { height: 3px } }
    .outer { container-type: inline-size; width: 200px }
    .outer.wide { width: 400px }
    .mid { container-type: inline-size; width: 150px }
    @container (width > 300px) {
        .mid { width: 350px }
        @container (min-width: 320px) { .deep { height: 30px } }
    }
</style>
<div class="box" id="box"><div class="item" id="item"></div></div>
<div class="panel" id="panel"><div class="inner"><div class="leaf" id="leaf"></div></div></div>
<div class="self" id="self"></div>
<div class="orphan" id="orphan"></div>
<div class="box"><div class="never" id="never"></div></div>
<div class="outer" id="outer"><div class="mid" id="mid"><div class="deep" id="deep"></div></div></div>"#;

/// `@container` rules apply as the nearest container that can answer them is sized: by name, by the axes its
/// `container-type` answers, the element itself for its pseudo-elements, and nested groups each against their
/// own container. Every update matches a fresh frame, including one where a container's answers change another
/// container's size, and so what that one answers.
#[test]
fn container_queries_follow_their_containers_sizes() {
    let mut doc = Document::from_html("containers.html", PAGE);
    let id = |doc: &Document, s: &str| doc.element_by_id(s).unwrap();
    let (bx, item, panel, leaf, me, orphan, never, outer, mid, deep) = (
        id(&doc, "box"),
        id(&doc, "item"),
        id(&doc, "panel"),
        id(&doc, "leaf"),
        id(&doc, "self"),
        id(&doc, "orphan"),
        id(&doc, "never"),
        id(&doc, "outer"),
        id(&doc, "mid"),
        id(&doc, "deep"),
    );
    step(&mut doc, |_| {});
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let rect = |doc: &Document, n| doc.element_rect(n).unwrap();

    // A container's width, as it changes.
    assert_eq!(rect(&doc, item).h, 10.0);
    step(&mut doc, |d| _ = d.set_class(bx, "wide", true));
    assert_eq!(rect(&doc, item).h, 20.0);
    step(&mut doc, |d| _ = d.set_class(bx, "wide", false));
    assert_eq!(rect(&doc, item).h, 10.0);
    // A container that stops being one answers nothing.
    step(&mut doc, |d| _ = d.set_class(bx, "wide", true));
    step(&mut doc, |d| _ = d.set_class(bx, "plain", true));
    assert_eq!(rect(&doc, item).h, 10.0);
    step(&mut doc, |d| _ = d.set_class(bx, "plain", false));
    assert_eq!(rect(&doc, item).h, 20.0);

    // By name, past a nearer container; a height query past one that only answers widths; a width query at
    // the nearest.
    assert_eq!((rect(&doc, leaf).w, rect(&doc, leaf).h), (10.0, 7.0));
    step(&mut doc, |d| _ = d.set_class(panel, "tall", true));
    assert_eq!(rect(&doc, leaf).w, 30.0);
    step(&mut doc, |d| _ = d.set_class(panel, "tall", false));
    assert_eq!(rect(&doc, leaf).w, 10.0);

    // A pseudo-element asks its own element, sized as if empty in the inline axis.
    assert_eq!(rect(&doc, me).h, 6.0);
    step(&mut doc, |d| _ = d.set_class(me, "narrow", true));
    assert_eq!(rect(&doc, me).h, 0.0);
    step(&mut doc, |d| _ = d.set_class(me, "narrow", false));
    assert_eq!(rect(&doc, me).h, 6.0);

    // With no container, or none of the name, a query is unknown: neither it nor its negation holds.
    assert_eq!((rect(&doc, orphan).w, rect(&doc, orphan).h), (10.0, 10.0));
    assert_eq!(rect(&doc, never).h, 10.0);

    // A container's answer resizes a container inside it, whose own answers then change.
    assert_eq!((rect(&doc, mid).w, rect(&doc, deep).h), (150.0, 10.0));
    step(&mut doc, |d| _ = d.set_class(outer, "wide", true));
    assert_eq!((rect(&doc, mid).w, rect(&doc, deep).h), (350.0, 30.0));
    step(&mut doc, |d| _ = d.set_class(outer, "wide", false));
    assert_eq!((rect(&doc, mid).w, rect(&doc, deep).h), (150.0, 10.0));
}

/// A container sized by the viewport answers as the viewport resizes, live as afresh.
#[test]
fn container_queries_follow_a_resized_viewport() {
    let mut doc = Document::from_html(
        "containers.html",
        r#"<style>
        body { margin: 0 }
        .box { container-type: inline-size; width: 50% }
        .item { height: 10px; background: #111 }
        @container (width >= 300px) { .item { height: 20px } }
        </style>
        <div class="box"><div class="item" id="item"></div></div>"#,
    );
    let item = doc.element_by_id("item").unwrap();
    for width in [800.0, 500.0, 700.0, 590.0] {
        let viewport = Viewport { width, ..viewport() };
        doc.update(viewport);
        let live = doc.current().unwrap().display_list.clone();
        assert_eq!(live, doc.frame(viewport).display_list, "at {width}");
        let expected = if width / 2.0 >= 300.0 { 20.0 } else { 10.0 };
        assert_eq!(doc.element_rect(item).unwrap().h, expected, "at {width}");
    }
}
