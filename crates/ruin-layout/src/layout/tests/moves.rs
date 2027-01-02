//! Inline elements that `position: relative` moves: what's in them goes with them, and nothing else does.

use super::*;

const CSS: &str = "body { margin: 0 } div { font-size: 16px; line-height: 20px; width: 200px; height: 200px }
    .ib { display: inline-block; width: 10px; height: 10px } .float { float: left; width: 10px; height: 10px }
    .abs { position: absolute; width: 10px; height: 10px } .to { left: 7px; top: 3px }";

const HTML: &str = r#"<div id="d">one <span id="s">two <b class="ib" id="ib"></b><b class="float" id="f"></b><b class="abs" id="a"></b>
    three</span> four <b class="ib" id="after"></b></div>"#;

fn laid_out(css: &str) -> Page {
    page(HTML, &format!("{CSS} {css}"), fixed(400.0, 300.0))
}

/// Where each of the text's letters is on the page.
fn letters(p: &Page) -> Vec<(char, f32, f32)> {
    let t = &p.result.texts[0];
    let mut out = Vec::new();
    for line in &t.paragraph.lines {
        for g in &t.paragraph.glyphs[line.glyphs.clone()] {
            let c = t.content.text[g.cluster as usize..].chars().next().unwrap();
            let (x, y) = t.to_page(g.x + t.shift(line), g.y);
            out.push((c, x, y));
        }
    }
    out
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

#[test]
fn it_moves_what_is_in_it_alone_whichever_way_text_goes() {
    for mode in [
        "",
        "direction: rtl",
        "text-align: center",
        "writing-mode: vertical-rl",
        "writing-mode: vertical-lr",
        "writing-mode: sideways-lr",
        "writing-mode: vertical-lr; direction: rtl",
    ] {
        let still = laid_out(&format!("#d {{ {mode} }} span {{ position: relative }}"));
        let moved = laid_out(&format!(
            "#d {{ {mode} }} span {{ position: relative; left: 7px; top: 3px }}"
        ));
        for id in ["d", "after"] {
            assert_eq!(still.by_id(id).rect, moved.by_id(id).rect, "{id} {mode}");
        }
        for id in ["ib", "f", "a"] {
            let (a, b) = (still.by_id(id).rect, moved.by_id(id).rect);
            assert!(near(b.x, a.x + 7.0) && near(b.y, a.y + 3.0), "{id} {mode}: {a:?} {b:?}");
        }
        let (a, b) = (letters(&still), letters(&moved));
        assert_eq!(a.len(), b.len());
        let mut on = 0;
        for (a, b) in a.iter().zip(&b) {
            let by = if near(a.1, b.1) { (0.0, 0.0) } else { (7.0, 3.0) };
            assert!(near(b.1, a.1 + by.0) && near(b.2, a.2 + by.1), "{mode}: {a:?} {b:?}");
            on += usize::from(by.0 != 0.0);
        }
        // "two ", its inline block, and " three".
        assert!((10..=11).contains(&on), "{mode}: {on} moved");
    }
}

/// CSS 2.2, 9.4.3: one side that's `auto` is the other's opposite, and where neither is, it's the start's.
#[test]
fn which_inset_moves_it() {
    let at = |css: &str| {
        let still = laid_out("").by_id("ib").rect;
        let moved = laid_out(&format!("span {{ position: relative; {css} }}"))
            .by_id("ib")
            .rect;
        (moved.x - still.x, moved.y - still.y)
    };
    assert_eq!(at("right: 5px; bottom: 6px"), (-5.0, -6.0));
    assert_eq!(at("left: 4px; right: 5px; top: 2px; bottom: 6px"), (4.0, 2.0));
    assert_eq!(at("left: 10%"), (20.0, 0.0));
    let rtl = |css: &str| laid_out(&format!("#d {{ direction: rtl }} {css}")).by_id("ib").rect.x;
    assert_eq!(rtl("span { position: relative; left: 4px; right: 5px }"), rtl("") - 5.0);
}

#[test]
fn one_in_another_goes_with_both() {
    let html = r#"<div>a <i class="to" id="i">b <u class="to">c <b class="ib" id="b"></b></u> <b class="ib" id="c"></b></i></div>"#;
    let at = |css: &str, id: &str| {
        let r = page(html, &format!("{CSS} {css}"), fixed(400.0, 300.0)).by_id(id).rect;
        (r.x, r.y)
    };
    let css = "i, u { position: relative }";
    let by = |id: &str| (at(css, id).0 - at("", id).0, at(css, id).1 - at("", id).1);
    assert_eq!(by("b"), (14.0, 6.0));
    assert_eq!(by("c"), (7.0, 3.0));
}

/// What's placed by insets of its own in a moved element is placed in it where it's moved to.
#[test]
fn it_holds_what_is_placed_in_it_where_it_is() {
    let at = |css: &str| {
        let css = format!("span {{ position: relative; {css} }} #a {{ right: 0; bottom: 0 }}");
        let r = laid_out(&css).by_id("a").rect;
        (r.x, r.y)
    };
    let still = at("");
    assert_eq!(at("left: 7px; top: 3px"), (still.0 + 7.0, still.1 + 3.0));
}

/// CSS 2.2, 10.1: an inline element is the containing block of what's absolutely positioned in it, in a float or an inline
/// block in it too, and its box is as tall as its font, out to its padding, whatever the line's height.
#[test]
fn an_inline_element_holds_what_is_positioned_in_its_floats_and_inline_blocks() {
    let html = r#"<div id="d">one <span id="s">two <b class="ib"><i id="ib"></i></b><b class="float"><i id="f"></i></b><i id="a"></i>
        <b class="ib"><i id="fixed"></i></b></span> four <b class="ib"><i id="after"></i></b></div>"#;
    let css = "i { position: absolute; inset: 0 } #d { position: relative } #fixed { position: fixed }
        #s { position: relative; padding: 1px 6px 3px 9px; border: 2px solid }";
    let p = page(html, &format!("{CSS} {css}"), fixed(400.0, 300.0));
    let (all, held) = (p.by_id("d").rect, p.by_id("a").rect);
    // Three words, a space on each side of the boxes, two boxes, and the padding.
    let t = letters(&p);
    let at = |c: char| t.iter().find(|l| l.0 == c).unwrap().1;
    assert!(near(held.x, at('t') - 9.0), "{held:?}");
    // The font's ascent and descent, not the 20 px of the line.
    assert!(held.h > 4.0 + 16.0 && !near(held.h, 24.0), "{held:?}");
    for id in ["ib", "f"] {
        assert_eq!(p.by_id(id).rect, held, "{id}");
    }
    assert_eq!(p.by_id("fixed").rect, Rect::new(0.0, 0.0, 400.0, 300.0));
    assert_eq!(p.by_id("after").rect, all);
    // Raised, it takes what's in it with it.
    let raised = page(
        html,
        &format!("{CSS} {css} #s {{ vertical-align: 5px }}"),
        fixed(400.0, 300.0),
    );
    let now = raised.by_id("f").rect;
    assert!(near(now.h, held.h) && near(now.y, held.y), "{now:?} {held:?}");
}
