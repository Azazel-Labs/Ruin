use super::*;

const VERTICAL: &str = r#"<html><head><style>
    body { margin: 0; font-size: 14px }
    .v { writing-mode: vertical-rl; height: 120px; padding: 4px; margin-block-start: 6px }
    .lr { writing-mode: vertical-lr }
    .h { writing-mode: horizontal-tb }
    .tcu { text-combine-upright: all }
    .tall { height: 200px }
    .up { text-orientation: upright; letter-spacing: 2px }
    .row { display: flex; gap: 4px }
</style></head><body>
    <p id="p">Across the page</p>
    <div class="v" id="v">縦書きの<span id="s">文章</span>、<span class="tcu" id="n">12</span>月 and words</div>
    <div class="row"><div class="v" id="f">flex item</div><div id="g">beside</div></div>
</body></html>"#;

/// Vertical boxes and text update in place as a fresh frame lays them out, through writing-mode changes too.
#[test]
fn vertical_text_updates_as_a_fresh_frame() {
    let mut doc = Document::from_html("vertical", VERTICAL);
    doc.update(viewport());
    let v = doc.element_by_id("v").unwrap();
    let f = doc.element_by_id("f").unwrap();
    let s = doc.element_by_id("s").unwrap();
    let p = doc.element_by_id("p").unwrap();
    let n = doc.element_by_id("n").unwrap();
    for action in 0..13 {
        step(&mut doc, |d| match action {
            1 => {
                d.set_attr(v, "class", Some("v tall"));
            }
            2 => {
                d.set_attr(v, "class", Some("v lr"));
            }
            3 => {
                d.set_attr(f, "class", Some("v h"));
            }
            4 => {
                d.set_attr(p, "class", Some("v"));
            }
            5 => {
                assert!(
                    d.set_text(d.tree().children(s).next().unwrap(), "もっと長い文章です")
                        .changed()
                );
            }
            6 => {
                d.set_attr(p, "class", None);
            }
            7 => {
                d.set_attr(f, "class", Some("v"));
            }
            8 => {
                d.set_attr(v, "class", Some("v"));
            }
            9 => {
                d.set_attr(v, "class", Some("v up"));
            }
            10 => {
                assert!(d.set_text(d.tree().children(n).next().unwrap(), "100").changed());
            }
            11 => {
                d.set_attr(n, "class", None);
            }
            12 => {
                assert!(d.set_text(d.tree().children(n).next().unwrap(), "7").changed());
            }
            _ => {}
        });
    }
}

/// Points over vertical text hit the inline element drawn there, turned onto the page with it.
#[test]
fn vertical_text_is_hit_where_it_is_drawn() {
    let mut doc = Document::from_html("vertical", VERTICAL);
    doc.update(viewport());
    let s = doc.element_by_id("s").unwrap();
    let r = doc.element_rect(s).unwrap();
    // A column: taller than wide.
    assert!(r.h > r.w, "{r:?}");
    assert_eq!(doc.hit_test(r.x + r.w / 2.0, r.y + r.h / 2.0), Some(s));
}

/// A writing mode, or an orientation, that changes with nothing else about the box.
#[test]
fn a_writing_mode_changes_by_itself() {
    let html = "<html><body><p id='p'>words 縦書き</p><p>after</p></body></html>";
    let mut doc = Document::from_html("vertical", html);
    doc.update(viewport());
    let p = doc.element_by_id("p").unwrap();
    let wide = doc.drawn_rect(p).unwrap().w;
    for style in [
        "writing-mode: vertical-rl",
        "writing-mode: vertical-rl; text-orientation: upright",
        "writing-mode: sideways-rl",
        "writing-mode: vertical-lr",
        "",
    ] {
        step(&mut doc, |d| {
            d.set_attr(p, "style", Some(style));
        });
        assert_eq!(doc.drawn_rect(p).unwrap().w == wide, style.is_empty(), "{style}");
    }
}

/// `ch` is as long as a `0` is along the line, and follows the way the digits stand.
#[test]
fn ch_is_along_the_line() {
    let html = "<html><head><style>div { display: inline-block; writing-mode: vertical-rl; font: 20px inter }
        #b { height: 5ch }</style></head><body><div id='a'>00000</div><div id='b'></div></body></html>";
    let mut doc = Document::from_html("vertical", html);
    doc.update(viewport());
    let ids = ["a", "b"].map(|id| doc.element_by_id(id).unwrap());
    let mut last = 0.0;
    for style in ["", "text-orientation: upright"] {
        step(&mut doc, |d| {
            for n in ids {
                d.set_attr(n, "style", Some(style));
            }
        });
        let [text, box_] = ids.map(|n| doc.drawn_rect(n).unwrap().h);
        assert!((text - box_).abs() < 0.1 && box_ > last, "{style}: {text} {box_}");
        last = box_;
    }
}
