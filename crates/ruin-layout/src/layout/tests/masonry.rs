//! `display: grid-lanes`: items stacked in columns or rows, each in the emptiest.

use super::*;
use crate::layout::{Gap, Gaps};
use crate::style::computed::RuleAxis;

const CSS: &str = "body { margin: 0; font-size: 16px; line-height: 20px }
    #m { display: grid-lanes; gap: 10px; width: 320px; grid-template-columns: repeat(3, 100px) }";

/// A page of a box `m` that holds an item for each of `items`, which is its style.
fn stacked(items: &[&str], css: &str) -> Page {
    let mut html = String::from(r#"<div id="m">"#);
    for (n, style) in items.iter().enumerate() {
        html.push_str(&format!(r#"<div id="i{n}" style="{style}"></div>"#));
    }
    html.push_str("</div>");
    page(&html, &format!("{CSS} {css}"), fixed(800.0, 600.0))
}

/// Each item's left and top edge.
fn places(p: &Page, items: usize) -> Vec<(f32, f32)> {
    (0..items)
        .map(|n| p.by_id(&format!("i{n}")).rect)
        .map(|r| (r.x, r.y))
        .collect()
}

const FIVE: [&str; 5] = [
    "height: 50px",
    "height: 90px",
    "height: 20px",
    "height: 30px",
    "height: 10px",
];

#[test]
fn each_item_goes_in_the_emptiest_column() {
    let p = stacked(&FIVE, "#m { fit-tolerance: 0px }");
    assert_eq!(
        places(&p, 5),
        [(0.0, 0.0), (110.0, 0.0), (220.0, 0.0), (220.0, 30.0), (0.0, 60.0)]
    );
    // As tall as the longest column, and each item as wide as its own.
    assert_eq!(p.by_id("m").rect.h, 90.0);
    assert_eq!(p.by_id("i3").rect.w, 100.0);
}

/// Columns within the tolerance of the shortest are as good as it, so items go on in turn.
#[test]
fn items_go_on_in_turn_when_the_columns_are_nearly_as_long() {
    let items = ["height: 50px", "height: 45px", "height: 40px", "height: 20px"];
    let fourth = |css: &str| places(&stacked(&items, css), 4)[3];
    assert_eq!(fourth("#m { fit-tolerance: 0px }"), (220.0, 50.0));
    assert_eq!(fourth("#m { fit-tolerance: 10px }"), (0.0, 60.0));
    // `normal` is the size of the text.
    assert_eq!(fourth(""), (0.0, 60.0));
    assert_eq!(fourth("#m { font-size: 4px }"), (220.0, 50.0));
    assert_eq!(fourth("#m { fit-tolerance: 5% }"), (0.0, 60.0));
    // In turn whatever their lengths.
    let mut long = FIVE;
    long[0] = "height: 200px";
    assert_eq!(
        places(&stacked(&long, "#m { fit-tolerance: infinite }"), 5)[3],
        (0.0, 210.0)
    );
}

#[test]
fn one_that_spans_columns_goes_below_all_of_them() {
    let items = [
        "height: 50px",
        "height: 90px",
        "height: 20px",
        "height: 30px; grid-column: span 2",
        "height: 10px",
    ];
    let p = stacked(&items, "#m { fit-tolerance: 0px }");
    // Below the first two columns or the last two: the same, so the first.
    assert_eq!(places(&p, 5)[3..], [(0.0, 100.0), (220.0, 30.0)]);
    assert_eq!(p.by_id("i3").rect.w, 210.0);
    // `dense` fills what was left above it.
    let mut items = items.to_vec();
    items.push("height: 60px");
    items.push("height: 30px");
    let last = |css: &str| places(&stacked(&items, css), 7)[6];
    assert_eq!(last("#m { fit-tolerance: 0px }"), (220.0, 120.0));
    assert_eq!(last("#m { fit-tolerance: 0px; grid-auto-flow: dense }"), (0.0, 60.0));
}

#[test]
fn rows_are_filled_from_the_left() {
    let items = [
        "width: 50px",
        "width: 90px",
        "width: 20px",
        "width: 30px",
        "width: 10px",
    ];
    let css = "#m { grid-template: repeat(3, 40px) / none; fit-tolerance: 0px }";
    let p = stacked(&items, css);
    assert_eq!(
        places(&p, 5),
        [(0.0, 0.0), (0.0, 50.0), (0.0, 100.0), (30.0, 100.0), (60.0, 0.0)]
    );
    assert_eq!((p.by_id("m").rect.h, p.by_id("i0").rect.h), (140.0, 40.0));
    let p = stacked(&items, &format!("{css} #m {{ direction: rtl }}"));
    assert_eq!(places(&p, 2), [(270.0, 0.0), (230.0, 50.0)]);
}

/// From the bottom, from the last column, or both, and beside each other though the template is for columns.
#[test]
fn lanes_are_filled_from_the_far_ends() {
    let way = |way: &str| {
        places(
            &stacked(
                &FIVE,
                &format!("#m {{ fit-tolerance: 0px; grid-lanes-direction: {way} }}"),
            ),
            5,
        )
    };
    assert_eq!(
        way("fill-reverse"),
        [(0.0, 40.0), (110.0, 0.0), (220.0, 70.0), (220.0, 30.0), (0.0, 20.0)]
    );
    assert_eq!(
        way("track-reverse"),
        [(220.0, 0.0), (110.0, 0.0), (0.0, 0.0), (0.0, 30.0), (220.0, 60.0)]
    );
    assert_eq!(way("column fill-reverse track-reverse")[3], (0.0, 30.0));
    let wide = ["width: 50px; height: 20px", "width: 90px; height: 20px"];
    let css = "#m { grid-template-columns: none; fit-tolerance: 0px; grid-lanes-direction: row";
    assert_eq!(
        places(&stacked(&wide, &format!("{css} }}")), 2),
        [(0.0, 0.0), (60.0, 0.0)]
    );
    assert_eq!(
        places(&stacked(&wide, &format!("{css} fill-reverse }}")), 2),
        [(270.0, 0.0), (170.0, 0.0)]
    );
}

/// As wide as its content, a grid of `fr` columns is no wider than there's room for.
#[test]
fn fr_columns_fit_the_room() {
    let html = r#"<div id="g"><div>some words that wrap</div><div>on</div></div>"#;
    let css = "body { margin: 0; width: 120px } #g { float: left; display: grid; grid-template-columns: 1fr 1fr }";
    assert_eq!(page(html, css, fixed(800.0, 600.0)).by_id("g").rect.w, 120.0);
}

/// As many columns as fit of the width the widest item has.
#[test]
fn columns_repeat_as_often_as_their_content_fits() {
    let items = ["width: 70px; height: 10px"; 5];
    let p = stacked(
        &items,
        "#m { grid-template-columns: repeat(auto-fill, max-content); justify-content: start }",
    );
    assert_eq!(
        places(&p, 5),
        [(0.0, 0.0), (80.0, 0.0), (160.0, 0.0), (240.0, 0.0), (0.0, 20.0)]
    );
    // `auto-fit` drops those nothing is in.
    let p = stacked(
        &items[..2],
        "#m { grid-template-columns: repeat(auto-fit, minmax(70px, 1fr)) } #m > div { width: auto !important }",
    );
    assert_eq!(p.by_id("i1").rect, Rect::new(165.0, 0.0, 155.0, 10.0));
}

#[test]
fn an_item_is_aligned_in_the_room_up_to_the_next() {
    // The third item is below the one that spans, and the first of its column has room to spare.
    let items = [
        "height: 20px; align-self: end",
        "height: 60px",
        "height: 10px; grid-column: 1 / span 2",
        "width: 40px; height: 10px; justify-self: end",
    ];
    let p = stacked(&items, "#m { fit-tolerance: 0px }");
    assert_eq!(places(&p, 4), [(0.0, 40.0), (110.0, 0.0), (0.0, 70.0), (280.0, 0.0)]);
}

fn gaps(items: &[&str], css: &str) -> Gaps {
    let css = format!("#m {{ column-rule: 1px solid; row-rule: 1px solid; fit-tolerance: 0px }} {css}");
    let p = stacked(items, &css);
    let m = p.result.box_index(p.by_id("m").node).unwrap();
    p.result.gaps(m).cloned().expect("gaps")
}

/// Each gap's middle, and where it starts and ends in all.
fn ends(gaps: &[Gap]) -> Vec<(f32, [f32; 2])> {
    let ends = |g: &Gap| [g.segments[0].start, g.segments[g.segments.len() - 1].end];
    gaps.iter().map(|g| (g.middle, ends(g))).collect()
}

#[test]
fn lines_go_between_the_columns_and_the_items_of_each() {
    let g = gaps(&FIVE, "");
    assert_eq!(
        ends(g.axis(RuleAxis::Column)),
        [(105.0, [0.0, 90.0]), (215.0, [0.0, 90.0])]
    );
    let mut rows = ends(g.axis(RuleAxis::Row));
    rows.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(rows, [(25.0, [220.0, 320.0]), (55.0, [0.0, 100.0])]);
}

/// Filled from the bottom, the lines are as they'd be upside down.
#[test]
fn lines_follow_the_way_lanes_are_filled() {
    let g = gaps(&FIVE, "#m { grid-lanes-direction: fill-reverse }");
    assert_eq!(
        ends(g.axis(RuleAxis::Column)),
        [(105.0, [0.0, 90.0]), (215.0, [0.0, 90.0])]
    );
    let mut rows = ends(g.axis(RuleAxis::Row));
    rows.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(rows, [(35.0, [0.0, 100.0]), (65.0, [220.0, 320.0])]);
}

/// One that spans columns has a line before it in each, wherever its column starts, but not at the very top.
#[test]
fn an_item_that_isn_t_at_the_top_has_a_line_before_it() {
    let g = gaps(&["height: 40px", "height: 10px; grid-column: 1 / span 2"], "");
    let mut rows = ends(g.axis(RuleAxis::Row));
    rows.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(rows, [(45.0, [0.0, 100.0]), (45.0, [110.0, 210.0])]);
}

#[test]
fn the_smallest_and_largest_widths_are_its_columns() {
    let html = r#"<div id="f"><div id="m"><div id="i0">a bb</div><div id="i1">ccc</div></div></div>"#;
    let width = |css: &str| {
        let css = format!(
            "body {{ margin: 0; font: 20px/20px sans-serif }} #m {{ display: inline-grid-lanes; gap: 10px;
             grid-template-columns: 30px auto }} #i1 {{ width: 50px; height: 10px }} #i0 {{ width: 20px; height: 10px }} {css}"
        );
        page(html, &css, fixed(800.0, 600.0)).by_id("m").rect.w
    };
    assert_eq!(width(""), 90.0);
    assert_eq!(width("#m { width: min-content }"), 90.0);
    assert_eq!(width("#f { width: 10px }"), 90.0);
}
