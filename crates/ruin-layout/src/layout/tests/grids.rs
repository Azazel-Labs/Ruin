//! Grids Chrome lays out as these do. Two of the conformance suite's pages build their track lists in JavaScript,
//! which Ruin doesn't run, so they're written out here instead.
use super::*;

/// Past 10000 tracks a grid's track list is cut short: an auto-fill repetition after 10000 fixed tracks gets none.
#[test]
fn an_auto_fill_repetition_past_the_track_limit_is_dropped() {
    let tracks = "1px ".repeat(21000);
    let p = page(
        r#"<div id="g"><div id="a"></div></div>"#,
        &format!(
            "body {{ margin: 0 }} #g {{ display: grid; width: 100px; height: 100px;
             grid-template-columns: repeat(10000, 0px) repeat(auto-fill, {tracks}) }}"
        ),
        fixed(800.0, 600.0),
    );
    assert_eq!(p.by_id("a").rect, Rect::new(0.0, 0.0, 0.0, 100.0));
}

/// An auto-fill repetition longer than the track limit repeats once and is cut at the limit.
#[test]
fn an_auto_fill_repetition_longer_than_the_track_limit_is_cut_at_it() {
    let tracks = "1px ".repeat(21000);
    let p = page(
        r#"<div id="g"><div id="a"></div></div>"#,
        &format!(
            "body {{ margin: 0 }} #g {{ display: grid; width: 100px; height: 100px; grid-auto-columns: 10px;
             grid-template-columns: repeat(auto-fill, {tracks}) }} #a {{ width: 1px; grid-column: 9000 / 9001 }}"
        ),
        fixed(800.0, 600.0),
    );
    assert_eq!(p.by_id("a").rect, Rect::new(8999.0, 0.0, 1.0, 100.0));
}

/// An item whose height is a percentage of its row is as wide as that height makes it, and an auto column (and a
/// shrink-to-fit grid) as wide as the item.
#[test]
fn columns_are_sized_again_for_items_with_percentage_heights() {
    let p = page(
        r#"<div id="g"><div id="a"></div><div id="b"></div><div id="c"></div></div>"#,
        "body { margin: 0 } #g { position: absolute; display: grid; grid-template-columns: auto auto auto;
         justify-content: start } #a { width: 10px; height: 100px }
         #b { height: 50%; aspect-ratio: 1; justify-self: start } #c { height: 100%; aspect-ratio: 2; justify-self: start }",
        fixed(800.0, 600.0),
    );
    assert_eq!(p.by_id("g").rect, Rect::new(0.0, 0.0, 260.0, 100.0));
    assert_eq!(p.by_id("b").rect, Rect::new(10.0, 0.0, 50.0, 50.0));
    assert_eq!(p.by_id("c").rect, Rect::new(60.0, 0.0, 200.0, 100.0));
}

#[test]
fn normal_self_alignment_overrides_the_grids_item_alignment() {
    let p = page(
        r#"<div id="g"><div id="a"></div><div id="n"></div><div id="x"></div><div id="y"></div>
           <div id="stretch"></div></div>"#,
        "body { margin: 0 } #g { position: relative; display: grid; grid: 50px / 100px; place-items: center }
         #g > div { position: absolute; grid-area: 1 / 1 / 2 / 2; width: 20px; height: 10px }
         #a { place-self: auto } #n { place-self: normal } #x { justify-self: normal } #y { align-self: normal }
         #g > #stretch { position: static; width: auto; height: auto; place-self: normal }",
        fixed(200.0, 100.0),
    );
    assert_eq!(p.by_id("a").rect, Rect::new(40.0, 20.0, 20.0, 10.0));
    assert_eq!(p.by_id("n").rect, Rect::new(0.0, 0.0, 20.0, 10.0));
    assert_eq!(p.by_id("x").rect, Rect::new(0.0, 20.0, 20.0, 10.0));
    assert_eq!(p.by_id("y").rect, Rect::new(40.0, 0.0, 20.0, 10.0));
    assert_eq!(p.by_id("stretch").rect, Rect::new(0.0, 0.0, 100.0, 50.0));
}
