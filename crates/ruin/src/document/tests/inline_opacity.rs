//! `opacity` on inline elements: what they draw in their text (backgrounds and borders of their line fragments,
//! glyphs, decoration lines, shadows, outlines), the inline elements in them and the boxes they hold are faded,
//! still or animated, and a live frame draws what a fresh one does.

use super::*;

// The border isn't quite opaque, as a background isn't filled to the edges of one that is.
const PAGE: &str = r#"<html><head><style>
    body { margin: 8px; width: 260px; font-size: 20px; background: white; color: black }
    .f { background: #c00; border: 2px solid rgba(0,0,204,0.9); text-decoration: underline; text-shadow: 2px 2px 0 #0a0;
         outline: 2px solid #f80 }
    .ib { display: inline-block; width: 30px; height: 14px; background: #0a0 }
    .on { opacity: 0.3 }
    .half { opacity: 0.5 }
    .slow { transition: opacity 1s linear }
    .keys { animation: out 1s linear forwards }
    @keyframes out { from { opacity: 1 } to { opacity: 0.2 } }
</style></head><body>
    <p id="p">Lead <span class="f" id="s">words that run on over a line break <b>bold</b>
    <span id="n">nested</span> <span class="ib" id="ib"></span></span> tail</p>
    <p>Box <span id="h">around <span class="ib" style="background: #088"></span> it</span> end</p>
</body></html>"#;

fn alpha(page: &str, a: f32) -> String {
    // The same page drawn with each color's alpha scaled: what fading every draw by `a` draws.
    page.replace("#c00", &format!("rgba(204,0,0,{a})"))
        .replace("rgba(0,0,204,0.9)", &format!("rgba(0,0,204,{})", 0.9 * a))
        .replace("#0a0", &format!("rgba(0,170,0,{a})"))
        .replace("#f80", &format!("rgba(255,136,0,{a})"))
        .replace(
            "color: black }",
            &format!("color: black }} #s {{ color: rgba(0,0,0,{a}) }}"),
        )
}

fn worst(a: &Image, b: &Image) -> u8 {
    assert_eq!((a.width, a.height), (b.width, b.height));
    a.pixels
        .iter()
        .zip(&b.pixels)
        .map(|(x, y)| x.abs_diff(*y))
        .max()
        .unwrap_or(0)
}

fn render(html: &str, class: Option<(&str, &str)>, time: f64) -> Image {
    let mut doc = Document::from_html("inline-opacity.html", html);
    let vp = viewport();
    doc.update(vp);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    if let Some((id, class)) = class {
        let el = doc.element_by_id(id).unwrap();
        for c in class.split(' ') {
            doc.set_class(el, c, true);
        }
        doc.update(vp);
    }
    doc.set_time(time);
    doc.update(vp);
    let frame = doc.current().unwrap().clone();
    doc.render_on_white(&frame, 1.0)
}

/// A faded inline element draws each thing in it at its opacity, as colors that much more transparent would:
/// its fragments on both lines, their borders and outlines, its text, underline and shadow, the inline elements
/// in it and the inline-block it holds.
#[test]
fn inline_opacity_fades_every_draw_inside() {
    let faded = render(PAGE, Some(("s", "on")), 0.0);
    let expected = render(&alpha(PAGE, 0.3), None, 0.0);
    let plain = render(PAGE, None, 0.0);
    assert!(worst(&faded, &plain) > 100, "the span fades");
    let w = worst(&faded, &expected);
    assert!(w <= 2, "faded as its colors at 30%: max channel difference {w}");
}

/// Faded by a transition or by keyframes, it's drawn at the opacity it has then.
#[test]
fn inline_opacity_animates() {
    // Halfway from 1 to 0.3, and from 1 to 0.2.
    for (class, a) in [("slow on", 0.65), ("keys", 0.6)] {
        let moving = render(PAGE, Some(("s", class)), 0.5);
        let expected = render(&alpha(PAGE, a), None, 0.0);
        let w = worst(&moving, &expected);
        assert!(w <= 3, "{class} halfway: max channel difference {w}");
    }
    // An inline-block with its own opacity in the fading span: its layer's track is the span's scaled by it.
    let held = PAGE.replace(r#"id="ib""#, r#"id="ib" style="opacity: 0.5""#);
    let moving = render(&held, Some(("s", "slow on")), 0.5);
    let ib = ".ib { display: inline-block; width: 30px; height: 14px; background: #0a0 }";
    let expected = render(
        &alpha(&held.replace(ib, &ib.replace("#0a0", "rgba(0,170,0,0.65)")), 0.65),
        None,
        0.0,
    );
    let w = worst(&moving, &expected);
    assert!(w <= 3, "held inline-block halfway: max channel difference {w}");
}

/// Fading an inline element in and out, changing how much, nesting another fade in it and animating it, the live
/// frame is what a fresh one draws, every step.
#[test]
fn inline_opacity_changes_match_a_fresh_frame() {
    let mut doc = Document::from_html("inline-opacity.html", PAGE);
    doc.update(viewport());
    let (s, n, h, ib) = (
        doc.element_by_id("s").unwrap(),
        doc.element_by_id("n").unwrap(),
        doc.element_by_id("h").unwrap(),
        doc.element_by_id("ib").unwrap(),
    );
    step(&mut doc, |d| _ = d.set_class(s, "on", true));
    step(&mut doc, |d| _ = d.set_class(s, "half", true));
    step(&mut doc, |d| _ = d.set_class(n, "half", true));
    step(&mut doc, |d| _ = d.set_class(ib, "half", true));
    step(&mut doc, |d| _ = d.set_class(s, "on", false));
    step(&mut doc, |d| _ = d.set_class(s, "half", false));
    step(&mut doc, |d| _ = d.set_class(h, "half", true));
    step(&mut doc, |d| _ = d.set_class(h, "half", false));
    // Transitions and keyframes start, run and end.
    step(&mut doc, |d| _ = d.set_class(s, "slow", true));
    step(&mut doc, |d| _ = d.set_class(s, "on", true));
    for t in [0.25, 0.5, 1.5] {
        step(&mut doc, |d| d.set_time(t));
    }
    step(&mut doc, |d| _ = d.set_class(s, "on", false));
    step(&mut doc, |d| d.set_time(1.75));
    step(&mut doc, |d| d.set_time(3.0));
    step(&mut doc, |d| _ = d.set_class(h, "keys", true));
    for t in [3.25, 3.5, 5.0] {
        step(&mut doc, |d| d.set_time(t));
    }
    // Its text changes while it's faded.
    let text = doc.tree().children(n).next().unwrap();
    step(&mut doc, |d| _ = d.set_class(s, "on", true));
    step(&mut doc, |d| _ = d.set_text(text, "nested and longer"));
}

/// A box around which an element gains or loses a box of its own, or goes from inline to `display: contents`
/// and back, or from shown to `display: none`, is faded by what's around it now: the live frame is what a fresh
/// one draws, and its opacity changing then is too.
#[test]
fn boxes_faded_by_ancestors_that_change_display_match_a_fresh_frame() {
    let page = PAGE
        .replace(
            "</style>",
            ".contents { display: contents } .none { display: none } .inl { display: inline } .blk { display: block }
         .in { display: inline-block; width: 20px; height: 10px; background: #088 }
         </style>",
        )
        .replace(
            "</body>",
            r#"<p>Wrap <span id="w" class="half">around <span class="in" id="wi"></span> it</span> end</p>
        <div id="d" class="half"><span class="in"></span> <b id="db"><span class="in"></span></b></div>
        </body>"#,
        );
    let mut doc = Document::from_html("inline-opacity-display.html", &page);
    doc.update(viewport());
    let (w, wi, d, db) = (
        doc.element_by_id("w").unwrap(),
        doc.element_by_id("wi").unwrap(),
        doc.element_by_id("d").unwrap(),
        doc.element_by_id("db").unwrap(),
    );
    // Inline to `display: contents`, which gives no opacity, and back, with the opacity changing in each.
    step(&mut doc, |doc| _ = doc.set_class(w, "contents", true));
    step(&mut doc, |doc| _ = doc.set_class(w, "half", false));
    step(&mut doc, |doc| _ = doc.set_class(w, "half", true));
    step(&mut doc, |doc| _ = doc.set_class(wi, "half", true));
    step(&mut doc, |doc| _ = doc.set_class(w, "contents", false));
    step(&mut doc, |doc| _ = doc.set_class(w, "on", true));
    // Hidden and shown again, faded.
    step(&mut doc, |doc| _ = doc.set_class(w, "none", true));
    step(&mut doc, |doc| _ = doc.set_class(w, "half", false));
    step(&mut doc, |doc| _ = doc.set_class(w, "none", false));
    step(&mut doc, |doc| _ = doc.set_class(w, "half", true));
    // A faded block that turns inline: its boxes' parent loses its box, and gains it back.
    step(&mut doc, |doc| _ = doc.set_class(d, "inl", true));
    step(&mut doc, |doc| _ = doc.set_class(db, "on", true));
    step(&mut doc, |doc| _ = doc.set_class(d, "inl", false));
    step(&mut doc, |doc| _ = doc.set_class(d, "contents", true));
    step(&mut doc, |doc| _ = doc.set_class(d, "contents", false));
    // An inline element that turns into a block in the same frame as a block turns inline, the count of boxes
    // the same.
    step(&mut doc, |doc| {
        doc.set_class(d, "inl", true);
        doc.set_class(w, "blk", true);
    });
    step(&mut doc, |doc| {
        doc.set_class(d, "inl", false);
        doc.set_class(w, "blk", false);
    });
    // Its inline ancestor hidden while it's faded, and its own opacity changing then.
    step(&mut doc, |doc| _ = doc.set_class(db, "none", true));
    step(&mut doc, |doc| _ = doc.set_class(db, "half", true));
    step(&mut doc, |doc| _ = doc.set_class(db, "none", false));
}

/// What a plain inline element sets but doesn't use (a transform, a size, a filter, relative insets) is
/// reported at its declaration; the same on an inline-block, a flex item or an image isn't.
#[test]
fn unused_inline_properties_warn() {
    let html = r#"<html><head><style>
        .t { transform: rotate(10deg) } .w { width: 40px } .f { filter: blur(2px) }
        .r { position: relative; top: 4px } .c { clip-path: circle(4px) }
        .ib { display: inline-block }
    </style></head><body>
        <p><span class="t">t</span> <span class="w">w</span> <span class="f">f</span> <span class="r">r</span>
        <span class="c">c</span> <span class="ib t w f r c">boxed</span> <span class="r" style="top: auto">x</span>
        <img class="t w f c" src="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg=="></p>
        <div style="display: flex"><span class="t w f r c">item</span></div>
    </body></html>"#;
    let mut doc = Document::from_html("inline-unused.html", html);
    doc.update(viewport());
    let d = &doc.current().unwrap().diagnostics;
    let codes: Vec<_> = d.iter().map(|d| (d.code, d.message.as_str())).collect();
    assert_eq!(d.len(), 5, "{codes:?}");
    for m in ["transform", "width", "filter", "insets", "clip-path"] {
        assert!(d.iter().any(|d| d.message.contains(m)), "no {m}: {codes:?}");
    }
}
