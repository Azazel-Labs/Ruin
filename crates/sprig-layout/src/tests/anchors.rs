//! CSS anchor positioning: boxes placed against the boxes they name.

use super::*;

const BUTTON: &str = r#"<div id="b"></div><div id="t"></div>"#;
const BASE: &str = "body { margin: 0 } #b { anchor-name: --b; margin: 50px 0 0 100px; width: 80px; height: 20px }
     #t { height: 10px; width: 40px }";

fn tip(css: &str) -> Rect {
    page(BUTTON, &format!("{BASE} {css}"), fixed(400.0, 300.0))
        .by_id("t")
        .rect
}

#[test]
fn a_tooltip_goes_under_its_button() {
    let css = "#t { position: absolute; position-anchor: --b; top: anchor(bottom); left: anchor(left); width: anchor-size(width) }";
    assert_eq!(tip(css), Rect::new(100.0, 70.0, 80.0, 10.0));
    // Naming the anchor in the function does the same.
    let css = "#t { position: absolute; top: anchor(--b bottom); left: anchor(--b left) }";
    assert_eq!(tip(css), Rect::new(100.0, 70.0, 40.0, 10.0));
}

#[test]
fn far_insets_measure_from_the_far_edges() {
    // Over the button, its right edges lined up.
    let css = "#t { position: fixed; position-anchor: --b; bottom: anchor(top); right: anchor(right) }";
    assert_eq!(tip(css), Rect::new(140.0, 40.0, 40.0, 10.0));
    let css =
        "#t { position: absolute; position-anchor: --b; left: calc(anchor(center) - 20px); top: anchor(outside) }";
    // The outside of a top inset is the bottom edge.
    assert_eq!(tip(css), Rect::new(120.0, 70.0, 40.0, 10.0));
}

#[test]
fn a_missing_anchor_is_the_fallback_or_auto() {
    let css = "#t { position: absolute; top: anchor(--none bottom, 7px); left: anchor(--none left) }";
    // `left` is auto: where the box would be in flow.
    assert_eq!(tip(css), Rect::new(0.0, 7.0, 40.0, 10.0));
    // A side across the inset's axis means nothing either.
    let css = "#t { position: absolute; position-anchor: --b; top: anchor(left, 3px) }";
    assert_eq!(tip(css).y, 3.0);
    // Nor do anchors on a box that isn't absolutely positioned.
    let css =
        "#t { position: relative; position-anchor: --b; top: anchor(bottom, 5px); width: anchor-size(width, 9px) }";
    assert_eq!(tip(css), Rect::new(0.0, 75.0, 9.0, 10.0));
}

#[test]
fn anchors_are_found_inside_the_containing_block() {
    let html = r#"<div id="cb"><div id="b"></div><div id="t"></div></div><div id="out"></div>"#;
    let css = "body { margin: 0 } #cb { position: relative; margin: 20px; padding: 10px; height: 100px }
        #b { anchor-name: --b; margin-left: 30px; width: 50px; height: 20px }
        #out { anchor-name: --out; height: 5px }
        #t { position: absolute; position-anchor: --b; top: anchor(bottom); left: anchor(right); width: 4px; height: 4px }";
    let p = page(html, css, fixed(400.0, 300.0));
    // The button's bottom right is 10 + 20 down and 10 + 30 + 50 across the containing block's border box.
    assert_eq!(p.by_id("t").rect, Rect::new(20.0 + 90.0, 20.0 + 30.0, 4.0, 4.0));
    // One outside it can't be its anchor.
    let css = format!("{css} #t {{ position-anchor: --out; top: anchor(bottom, 1px) }}");
    let p = page(html, &css, fixed(400.0, 300.0));
    assert_eq!(p.by_id("t").rect.y, 21.0);
}

#[test]
fn the_last_box_of_a_name_is_the_anchor() {
    let html = r#"<div class="a" id="first"><div class="a" id="inner"></div></div><div id="t"></div>"#;
    let css = "body { margin: 0 } .a { anchor-name: --a; height: 30px } #inner { margin-left: 15px; height: 10px }
        #t { position: absolute; top: anchor(--a bottom); left: anchor(--a left); width: 1px; height: 1px }";
    let p = page(html, css, fixed(400.0, 300.0));
    assert_eq!(p.by_id("t").rect, Rect::new(15.0, 10.0, 1.0, 1.0));
}

#[test]
fn an_anchor_inside_the_positioned_box_is_not_its_anchor() {
    let html = r#"<div id="t"><div id="b"></div></div>"#;
    let css = "body { margin: 0 } #b { anchor-name: --b; height: 5px }
        #t { position: absolute; position-anchor: --b; top: anchor(bottom, 2px); width: 10px }";
    assert_eq!(page(html, css, fixed(400.0, 300.0)).by_id("t").rect.y, 2.0);
}

#[test]
fn a_tip_follows_an_anchor_in_a_box_laid_out_alone() {
    // The anchor is in a row of a fixed size, which lays out alone as its text changes; the tip outside it is
    // placed again all the same, as a fresh layout places it.
    let html = r#"<div class="list"><div class="row"><div id="a">0</div></div><div id="t"></div></div>"#;
    let css = ".list { position: relative; height: 200px }
        .row { position: absolute; top: 10px; left: 0; width: 300px; height: 24px; display: flex }
        #a { anchor-name: --a }
        #t { position: absolute; top: anchor(--a bottom); left: anchor(--a right); width: 5px; height: 5px }";
    let vp = fixed(400.0, 240.0);
    let (mut tree, atoms, styles) = styled(html, css, vp);
    let id = atoms.get("a").unwrap();
    let a = tree
        .descendants(tree.root())
        .find(|&n| tree.element(n).is_some_and(|e| e.id == Some(id)))
        .unwrap();
    let t = tree.children(a).next().unwrap();
    let mut engine = TextEngine::new();
    let mut live = Layouter::default();
    let mut last = live.layout(&tree, &atoms, &styles, &mut engine, vp, None);
    let (mut moved, mut texts) = (Vec::new(), Vec::new());
    for i in 0..6usize {
        let NodeKind::Text(s) = &mut tree.get_mut(t).unwrap().kind else {
            panic!("text")
        };
        *s = "word ".repeat(i * 3 + 1).into();
        texts.clear();
        if let Some(new) = live.update(
            &tree,
            &atoms,
            &styles,
            &mut engine,
            vp,
            &[t],
            &mut last,
            &mut moved,
            &mut texts,
        ) {
            live.recycle(std::mem::replace(&mut last, new));
        }
        let fresh = layout(&tree, &atoms, &styles, &mut TextEngine::new(), vp);
        assert_same_layout(&last, &fresh, &format!("at {i}"));
    }
}
