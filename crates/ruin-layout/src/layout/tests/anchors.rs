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

// The button is 100 to 180 across and 50 to 70 down a 400 by 300 page, the tip 40 by 10.

#[test]
fn position_area_puts_a_box_in_a_cell_around_its_anchor() {
    let area = |a: &str| {
        tip(&format!(
            "#t {{ position: absolute; position-anchor: --b; position-area: {a} }}"
        ))
    };
    // One side alone spans the other axis, and is centered on the anchor there.
    assert_eq!(area("bottom"), Rect::new(120.0, 70.0, 40.0, 10.0));
    assert_eq!(area("bottom center"), Rect::new(120.0, 70.0, 40.0, 10.0));
    // Against the anchor's corner.
    assert_eq!(area("top left"), Rect::new(60.0, 40.0, 40.0, 10.0));
    assert_eq!(area("left top"), Rect::new(60.0, 40.0, 40.0, 10.0));
    // Spanning the anchor and the cell after it: lined up with the anchor's start.
    assert_eq!(area("right span-bottom"), Rect::new(180.0, 50.0, 40.0, 10.0));
    assert_eq!(area("span-left top"), Rect::new(140.0, 40.0, 40.0, 10.0));
    // Logical keywords: the block axis first, as for two of either axis.
    assert_eq!(area("block-end inline-start"), Rect::new(60.0, 70.0, 40.0, 10.0));
    assert_eq!(area("start"), Rect::new(60.0, 40.0, 40.0, 10.0));
    assert_eq!(area("end start"), Rect::new(60.0, 70.0, 40.0, 10.0));
    // `none`: where it would be in flow.
    assert_eq!(area("none").y, 70.0);
}

#[test]
fn a_cell_is_the_containing_block() {
    // Percentages are of the cell, 220 across; an auto width fits the content rather than filling it.
    let css = "#t { position: absolute; position-anchor: --b; position-area: right; width: 50% }";
    assert_eq!(tip(css), Rect::new(180.0, 55.0, 110.0, 10.0));
    let css = "#t { position: absolute; position-anchor: --b; position-area: right; width: auto }";
    assert_eq!(tip(css).w, 0.0);
    // Insets are from the cell's edges, and alignment in it is the box's own when it gives one.
    let css =
        "#t { position: absolute; position-anchor: --b; position-area: bottom right; top: 5px; justify-self: end }";
    assert_eq!(tip(css), Rect::new(360.0, 75.0, 40.0, 10.0));
    // Without the anchor, position-area does nothing.
    let css = "#t { position: absolute; position-anchor: --none; position-area: bottom right }";
    assert_eq!(tip(css), Rect::new(0.0, 70.0, 40.0, 10.0));
}

#[test]
fn anchor_center_centers_a_box_on_its_anchor() {
    let css = "#t { position: absolute; position-anchor: --b; top: anchor(bottom); justify-self: anchor-center }";
    assert_eq!(tip(css), Rect::new(120.0, 70.0, 40.0, 10.0));
    let css = "#t { position: absolute; position-anchor: --b; left: anchor(right); align-self: anchor-center }";
    assert_eq!(tip(css), Rect::new(180.0, 55.0, 40.0, 10.0));
    // Near the page's edge it stays on the page.
    let css = "#b { margin-left: 0; width: 20px }
        #t { position: absolute; position-anchor: --b; top: anchor(bottom); justify-self: anchor-center }";
    assert_eq!(tip(css).x, 0.0);
    // In flow, or with no anchor, it's center.
    let css = "#t { position: absolute; position-anchor: --none; place-self: anchor-center; inset: 0 }";
    assert_eq!(tip(css), Rect::new(180.0, 145.0, 40.0, 10.0));
}

#[test]
fn a_right_to_left_page_starts_the_inline_axis_on_the_right() {
    let css = "html { direction: rtl } #b { margin: 50px 100px 0 0 }
        #t { position: absolute; position-anchor: --b; position-area: inline-start }";
    // The button is 220 to 300 across: its inline start side is right of it.
    assert_eq!(tip(css), Rect::new(300.0, 55.0, 40.0, 10.0));
    let css = "html { direction: rtl } #b { margin: 50px 100px 0 0 }
        #t { position: absolute; position-anchor: --b; position-area: left }";
    assert_eq!(tip(css), Rect::new(180.0, 55.0, 40.0, 10.0));
}

#[test]
fn anchor_scope_keeps_a_name_to_its_subtree() {
    let html = r#"<div class="li"><div class="b"></div><div class="t" id="t1"></div></div>
        <div class="li"><div class="b"></div><div class="t" id="t2"></div></div><div class="t" id="t3"></div>"#;
    let css = "body { margin: 0 } .li { height: 50px } .b { anchor-name: --b; height: 20px }
        .t { position: absolute; top: anchor(--b bottom, 1px); width: 5px; height: 5px }";
    let ys = |css: &str| {
        let p = page(html, css, fixed(400.0, 300.0));
        ["t1", "t2", "t3"].map(|id| p.by_id(id).rect.y)
    };
    // Without a scope every tip is placed against the last button.
    assert_eq!(ys(css), [70.0, 70.0, 70.0]);
    // With one, each against its own, and one outside both has none.
    assert_eq!(ys(&format!("{css} .li {{ anchor-scope: --b }}")), [20.0, 70.0, 1.0]);
    assert_eq!(ys(&format!("{css} .li {{ anchor-scope: all }}")), [20.0, 70.0, 1.0]);
    assert_eq!(
        ys(&format!("{css} .li {{ anchor-scope: --other }}")),
        [70.0, 70.0, 70.0]
    );
}

#[test]
fn a_box_that_overflows_tries_its_fallbacks() {
    // To the left there's 100px, too little for 150; flipped, to the right, there's 220.
    let at = |rest: &str| {
        tip(&format!(
            "#t {{ position: absolute; position-anchor: --b; width: 150px; {rest} }}"
        ))
    };
    assert_eq!(
        at("position-area: left; position-try-fallbacks: flip-inline"),
        Rect::new(180.0, 55.0, 150.0, 10.0)
    );
    // Anchor functions move with the insets they're in.
    assert_eq!(
        at("right: anchor(left); top: anchor(top); position-try-fallbacks: flip-inline"),
        Rect::new(180.0, 50.0, 150.0, 10.0)
    );
    // An area in place of the box's own, the first that fits.
    assert_eq!(
        at("position-area: left; position-try-fallbacks: top left, top right, bottom"),
        Rect::new(180.0, 40.0, 150.0, 10.0)
    );
    // Its own place when it fits, and when nothing does.
    assert_eq!(
        at("position-area: right; position-try-fallbacks: flip-inline"),
        Rect::new(180.0, 55.0, 150.0, 10.0)
    );
    let own = tip("#t { position: absolute; position-anchor: --b; width: 410px; position-area: left }");
    assert_eq!(
        tip(
            "#t { position: absolute; position-anchor: --b; width: 410px; position-area: left; position-try-fallbacks: flip-inline, bottom }"
        ),
        own
    );
}

#[test]
fn flip_start_swaps_the_axes() {
    // Right of the button there's 220px, too little for 225; below it, 230.
    let css = "#t { position: absolute; position-anchor: --b; position-area: right; width: 225px; height: 10px; \
               position-try-fallbacks: flip-start }";
    assert_eq!(tip(css), Rect::new(135.0, 70.0, 10.0, 225.0));
    let css = "#t { position: absolute; position-anchor: --b; top: anchor(top); left: anchor(right); width: 225px; \
               height: 10px; position-try-fallbacks: flip-start }";
    // The insets swap, top with left, and so do the anchor's sides in them.
    assert_eq!(tip(css), Rect::new(100.0, 70.0, 10.0, 225.0));
}

#[test]
fn position_try_rules_replace_the_box_s_own_declarations() {
    let css = "@position-try --below { position-area: bottom; width: 30px } \
               #t { position: absolute; position-anchor: --b; position-area: left; width: 150px; \
               position-try-fallbacks: --missing, --below }";
    assert_eq!(tip(css), Rect::new(125.0, 70.0, 30.0, 10.0));
    // With a tactic after it.
    let css = "@position-try --wide-left { position-area: left; width: 90px } \
               #t { position: absolute; position-anchor: --b; position-area: left; width: 150px; \
               position-try-fallbacks: --wide-left flip-inline }";
    assert_eq!(tip(css), Rect::new(180.0, 55.0, 90.0, 10.0));
}

#[test]
fn position_try_order_tries_the_roomiest_first() {
    let at = |rest: &str| {
        tip(&format!(
            "#t {{ position: absolute; position-anchor: --b; position-area: left; width: 150px; {rest} }}"
        ))
    };
    // Under the button the cell is centered on it, 280 across and 230 down; to its right, 220 by 300.
    assert_eq!(
        at("position-try-fallbacks: bottom, flip-inline"),
        Rect::new(65.0, 70.0, 150.0, 10.0)
    );
    assert_eq!(
        at("position-try: most-height bottom, flip-inline"),
        Rect::new(180.0, 55.0, 150.0, 10.0)
    );
    assert_eq!(
        at("position-try: most-width flip-inline, bottom"),
        Rect::new(65.0, 70.0, 150.0, 10.0)
    );
}

#[test]
fn an_anchored_box_knows_what_scrolls_its_anchor() {
    // The menu's anchor is in a list that scrolls, in a panel that clips; the menu is outside both.
    let html = r#"<div id="panel"><div id="list"><div id="b"></div></div></div><div id="t"></div><div id="u"></div>"#;
    let css = "body { margin: 0 } #panel { overflow: hidden; height: 200px } #list { overflow: auto; height: 100px }
        #b { anchor-name: --b; height: 400px }
        #t { position: absolute; position-anchor: --b; position-area: bottom; width: 300px; position-visibility: no-overflow }
        #u { position: fixed; position-anchor: --none; top: anchor(bottom, 0px) }";
    let viewport = fixed(200.0, 300.0);
    let (tree, atoms, styles) = styled(html, css, viewport);
    let mut l = Layouter::default();
    let mut engine = TextEngine::new();
    l.layout(&tree, &atoms, &styles, &mut engine, viewport, None);
    let mut all = Vec::new();
    l.anchored(&mut all);
    let id = |n: NodeId| atoms.name(tree.element(n).unwrap().id.unwrap());
    let t = all.iter().find(|a| id(a.node) == "t").unwrap();
    assert_eq!(t.anchor.map(id), Some("b"));
    assert_eq!(t.clips.iter().map(|&n| id(n)).collect::<Vec<_>>(), ["list", "panel"]);
    // 300px wide in a page 200px wide, it overflows wherever it goes.
    assert!(t.overflows);
    let u = all.iter().find(|a| id(a.node) == "u").unwrap();
    assert_eq!(u.anchor, None);
    assert!(u.clips.is_empty() && !u.overflows);
    assert!(
        u.visibility
            .has(crate::style::anchor::PositionVisibility::ANCHORS_VISIBLE)
    );
}
