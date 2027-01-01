//! Where the gaps are that a box has lines in.

use super::*;
use crate::layout::{Gap, GapKind, Gaps};
use crate::style::computed::RuleAxis;

const CSS: &str = "body { margin: 0 } #m { column-rule: 1px solid; row-rule: 1px solid }";

fn gaps(html: &str, css: &str) -> Option<Gaps> {
    let p = page(html, &format!("{CSS} {css}"), fixed(800.0, 600.0));
    let m = p.result.box_index(p.by_id("m").node).unwrap();
    p.result.gaps(m).cloned()
}

/// Each gap's middle, and where its segments go.
fn shape(gaps: &[Gap]) -> Vec<(f32, Vec<[f32; 2]>)> {
    let segments = |g: &Gap| g.segments.iter().map(|s| [s.start, s.end]).collect();
    gaps.iter().map(|g| (g.middle, segments(g))).collect()
}

const FOUR: &str = r#"<div id="m"><div id="a"></div><div></div><div></div><div></div></div>"#;

#[test]
fn a_grid_has_a_gap_between_each_two_tracks() {
    let g = gaps(
        FOUR,
        "#m { display: grid; grid-template: 50px 50px / 40px 40px; gap: 10px 20px; width: 130px; height: 120px; padding: 5px }",
    )
    .unwrap();
    assert_eq!(g.kind, GapKind::Grid);
    // As long as the tracks across it, however big the box is.
    assert_eq!(
        shape(g.axis(RuleAxis::Column)),
        [(55.0, vec![[5.0, 55.0], [65.0, 115.0]])]
    );
    assert_eq!(shape(g.axis(RuleAxis::Row)), [(60.0, vec![[5.0, 45.0], [65.0, 105.0]])]);
    assert_eq!(g.joints.len(), 1);
    assert_eq!((g.joints[0].across, g.joints[0].down), (20.0, 10.0));
    let s = &g.axis(RuleAxis::Column)[0].segments;
    assert_eq!((s[0].joints, s[1].joints), ([None, Some(0)], [Some(0), None]));
    assert!(s.iter().all(|s| s.beside == [true; 2] && !s.crossed && !s.flanked));
}

#[test]
fn right_to_left_a_line_between_rows_starts_at_the_right() {
    let g = gaps(
        FOUR,
        "#m { display: grid; grid-template: 50px 50px / 40px 40px; gap: 10px 20px; width: 100px; direction: rtl }",
    )
    .unwrap();
    let row = &g.axis(RuleAxis::Row)[0];
    assert!(row.backwards);
    assert_eq!(shape(g.axis(RuleAxis::Row)), [(55.0, vec![[100.0, 60.0], [40.0, 0.0]])]);
    assert_eq!(g.axis(RuleAxis::Column)[0].middle, 50.0);
}

#[test]
fn an_item_over_a_gap_crosses_it() {
    let g = gaps(
        r#"<div id="m"><div id="a"></div><div></div></div>"#,
        "#m { display: grid; grid-template: 50px 50px 50px / 40px 40px; gap: 10px; width: 90px } #a { grid-area: 1 / 1 / 3 / 3 }",
    )
    .unwrap();
    let column = &g.axis(RuleAxis::Column)[0].segments;
    assert_eq!(
        column.iter().map(|s| s.crossed).collect::<Vec<_>>(),
        [true, true, false]
    );
    // The item goes over the first row gap on both sides of the joint there.
    assert_eq!(
        column.iter().map(|s| s.flanked).collect::<Vec<_>>(),
        [true, false, false]
    );
    // The last row has an item in its first column alone.
    assert_eq!(column[2].beside, [true, false]);
    let rows = g.axis(RuleAxis::Row);
    assert!(rows[0].segments.iter().all(|s| s.crossed));
    assert!(rows[1].segments.iter().all(|s| !s.crossed));
}

#[test]
fn the_gutters_around_collapsed_tracks_are_one_gap() {
    let g = gaps(
        r#"<div id="m"><div id="a"></div><div id="b"></div></div>"#,
        "#m { display: grid; grid-template-columns: repeat(auto-fit, 40px); gap: 10px; width: 240px; height: 50px }
         #a { grid-column: 1 } #b { grid-column: 4 }",
    )
    .unwrap();
    assert_eq!(shape(g.axis(RuleAxis::Column)), [(45.0, vec![[0.0, 50.0]])]);
}

#[test]
fn a_flex_box_has_gaps_between_its_items_and_its_lines() {
    let g = gaps(
        FOUR,
        "#m { display: flex; flex-wrap: wrap; gap: 10px 20px; width: 130px } #m > div { width: 40px; height: 30px }
         #a { width: 50px !important }",
    )
    .unwrap();
    assert_eq!(g.kind, GapKind::Flex);
    // Two lines of two. Each gap between items goes as far as its line does, and is counted on from the line before.
    assert_eq!(
        shape(g.axis(RuleAxis::Column)),
        [(60.0, vec![[0.0, 30.0]]), (50.0, vec![[40.0, 70.0]])]
    );
    assert_eq!(g.axis(RuleAxis::Column)[1].at, [1, 2]);
    // The gap between the lines meets both of them where they overlap.
    assert_eq!(shape(g.axis(RuleAxis::Row)), [(35.0, vec![[0.0, 40.0], [70.0, 130.0]])]);
    assert_eq!(g.joints.len(), 1);
    assert_eq!((g.joints[0].across, g.joints[0].down), (30.0, 10.0));
    let joints = |k: usize| g.axis(RuleAxis::Column)[k].segments[0].joints;
    assert_eq!((joints(0), joints(1)), ([None, Some(0)], [Some(0), None]));
}

#[test]
fn lines_filled_from_the_far_side_are_counted_from_there() {
    let g = gaps(
        FOUR,
        "#m { display: flex; flex-flow: row wrap-reverse; gap: 10px 20px; width: 100px }
         #m > div { width: 40px; height: 30px }",
    )
    .unwrap();
    let columns = g.axis(RuleAxis::Column);
    // The first line is the lower one, and its gap still goes down from its top.
    assert_eq!(shape(columns), [(50.0, vec![[40.0, 70.0]]), (50.0, vec![[0.0, 30.0]])]);
    assert_eq!(columns[0].segments[0].joints, [Some(0), None]);
    assert_eq!(columns[1].segments[0].joints, [None, Some(0)]);
}

#[test]
fn a_flex_column_s_items_have_rows_between_them() {
    let g = gaps(
        FOUR,
        "#m { display: flex; flex-flow: column wrap; gap: 10px 20px; width: 200px; height: 70px; align-content: start }
         #m > div { width: 40px; height: 30px }",
    )
    .unwrap();
    assert_eq!(
        shape(g.axis(RuleAxis::Row)),
        [(35.0, vec![[0.0, 40.0]]), (35.0, vec![[60.0, 100.0]])]
    );
    assert_eq!(
        shape(g.axis(RuleAxis::Column)),
        [(50.0, vec![[0.0, 30.0], [40.0, 70.0]])]
    );
}

#[test]
fn vertical_lines_turn_the_gaps_with_the_box() {
    let g = gaps(
        FOUR,
        "#m { display: grid; grid-template: 50px 50px / 40px 40px; gap: 10px 20px; width: 110px; height: 100px; writing-mode: vertical-rl }",
    )
    .unwrap();
    // Between columns a line goes across the page, and between rows down it.
    let (r, down) = g.line(RuleAxis::Column, &g.axis(RuleAxis::Column)[0], 2.0, 0.0, 110.0);
    assert_eq!((r.x, r.y, r.w, r.h, down), (0.0, 49.0, 110.0, 2.0, false));
    let (r, down) = g.line(RuleAxis::Row, &g.axis(RuleAxis::Row)[0], 2.0, 0.0, 30.0);
    assert_eq!((r.x, r.y, r.w, r.h, down), (54.0, 0.0, 2.0, 30.0, true));
}

#[test]
fn a_hairline_is_on_a_whole_pixel() {
    let g = gaps(
        FOUR,
        "#m { display: grid; grid-template: 50px 50px / 40px 40px; gap: 10px; width: 90px }",
    )
    .unwrap();
    let gap = &g.axis(RuleAxis::Column)[0];
    let x = |width: f32| g.line(RuleAxis::Column, gap, width, 0.0, 50.0).0.x;
    assert_eq!((gap.middle, gap.size), (45.0, 10.0));
    assert_eq!((x(1.0), x(2.0), x(5.0)), (45.0, 44.0, 42.5));
    assert_eq!((x(10.0), x(11.0)), (40.0, 39.5));
}

#[test]
fn a_gap_between_columns_goes_on_past_a_box_that_spans_them() {
    let g = gaps(
        r#"<div id="m"><div></div><h2></h2><div></div><div></div><div></div></div>"#,
        "#m { columns: 3; column-gap: 10px; width: 110px } #m div { height: 20px } h2 { column-span: all; height: 5px; margin: 0 }",
    )
    .unwrap();
    assert_eq!(g.kind, GapKind::Columns);
    let columns = g.axis(RuleAxis::Column);
    let ends = vec![[0.0, 20.0], [25.0, 45.0]];
    assert_eq!(shape(columns), [(35.0, ends.clone()), (75.0, ends)]);
    assert_eq!((columns[0].at, columns[1].at), ([0, 2], [1, 2]));
    // One column is filled over the box, and all three under it.
    let beside = |k: usize| columns[k].segments.iter().map(|s| s.beside).collect::<Vec<_>>();
    assert_eq!(beside(0), [[true, false], [true, true]]);
    assert_eq!(beside(1), [[false, false], [true, true]]);
}

#[test]
fn only_boxes_with_lines_in_their_gaps_have_them_noted() {
    let css = "#m { display: grid; grid-template: 50px 50px / 40px 40px; gap: 10px; row-rule: none";
    assert!(gaps(FOUR, &format!("{css}; column-rule: none }}")).is_none());
    assert!(gaps(FOUR, &format!("{css} }}")).is_some());
    // Nor is a grid with nothing in it, or a block.
    assert!(
        gaps(
            r#"<div id="m"></div>"#,
            "#m { display: grid; grid-template: 9px 9px / 9px 9px }"
        )
        .is_none()
    );
    assert!(gaps(FOUR, "").is_none());
}

#[test]
fn a_page_has_lines_between_so_many_cells_and_no_more() {
    use crate::layout::MOST_CELLS;
    let grid = |id: &str, at: &str| format!(r#"<div id="{id}" class="g"><b></b><b style="grid-area: {at}"></b></div>"#);
    let css = "body { margin: 0 } .g { display: grid; rule: 1px solid; gap: 1px }";
    let shown = |html: &str| {
        let p = page(html, css, fixed(800.0, 600.0));
        let of = |id: &str| {
            p.result
                .gaps(p.result.box_index(p.by_id(id).node).unwrap())
                .unwrap()
                .clone()
        };
        let (a, b, c) = (of("a"), of("b"), of("c"));
        let out: Vec<_> = p.result.without_lines().collect();
        assert_eq!(
            out.len(),
            usize::from(a.left_out) + usize::from(b.left_out) + usize::from(c.left_out)
        );
        [a, b, c].map(|g| (g.cells, g.axis(RuleAxis::Column).len(), g.left_out))
    };
    // A box with too many has none, however many it has, and those after it have theirs.
    let html = [grid("a", "2 / 2"), grid("b", "30000 / 30000"), grid("c", "3 / 2")].concat();
    assert_eq!(shown(&html), [(4, 1, false), (10_000 * 10_000, 0, true), (6, 1, false)]);
    // All the page's boxes share them out, in order.
    assert_eq!(MOST_CELLS, 512 * 512);
    let html = [grid("a", "512 / 511"), grid("b", "512 / 2"), grid("c", "512 / 1")].concat();
    assert_eq!(
        shown(&html),
        [(512 * 511, 510, false), (1024, 0, true), (512, 0, false)]
    );
}

#[test]
fn many_sets_of_many_columns_have_no_lines() {
    let html = format!(
        r#"<div id="m">{}</div>"#,
        r#"<div>a</div><div class="all"></div>"#.repeat(300)
    );
    let css = "#m { columns: 1000; column-gap: 1px } #m div { height: 9px } .all { column-span: all }";
    let g = gaps(&html, css).unwrap();
    assert_eq!((g.cells, g.left_out), (300 * 999, true));
    assert!(g.axis(RuleAxis::Column).is_empty());
}

#[test]
fn a_column_rule_continues_with_the_grid_or_flex_line() {
    for display in ["grid; grid: 40px 50px / 40px 40px", "flex; flex-wrap: wrap"] {
        let g = gaps(
            &format!("<section>{FOUR}</section>"),
            &format!(
                "section {{ columns: 2; column-gap: 20px; column-fill: auto; height: 70px; width: 200px }}
                 #m {{ display: {display}; gap: 10px }}
                 #m > div {{ width: 40px; height: 40px }} #m > div:nth-child(n+3) {{ height: 50px }}"
            ),
        )
        .unwrap();
        let columns = g.axis(RuleAxis::Column);
        let parts: Vec<_> = columns
            .iter()
            .flat_map(|g| g.segments.iter().map(|s| [g.middle, s.start, s.end]))
            .collect();
        assert_eq!(
            parts,
            [[45.0, 0.0, 40.0], [45.0, 50.0, 70.0], [155.0, 0.0, 30.0]],
            "{display}"
        );
        assert_eq!(columns.last().unwrap().segments[0].joints[0], None);
        assert_eq!(g.axis(RuleAxis::Row)[0].middle, 45.0);
    }
}

#[test]
fn a_row_gap_cut_at_a_column_edge_does_not_continue_into_the_next_column() {
    for (row, gap) in [(90, 10), (90, 20), (100, 200)] {
        let p = page(
            &format!("<section>{FOUR}</section>"),
            &format!(
                "{CSS} section {{ columns: 2; column-gap: 20px; column-fill: auto; height: 100px; width: 200px }}
                 #m {{ display: grid; grid: repeat(2, {row}px) / 40px 40px; gap: {gap}px 10px }}"
            ),
            fixed(400.0, 300.0),
        );
        let index = p.result.box_index(p.by_id("m").node).unwrap();
        let g = p.result.gaps(index).unwrap();
        assert!(g.axis(RuleAxis::Row).is_empty());
        assert_eq!(p.by_id("m").rect.h, 100.0);
        let parts: Vec<_> = p.result.continuations(index).collect();
        assert_eq!(parts, [Rect::new(110.0, 0.0, 90.0, row as f32)]);
        assert_eq!(
            shape(g.axis(RuleAxis::Column)),
            [(45.0, vec![[0.0, 100.0]]), (155.0, vec![[0.0, row as f32]])]
        );
    }
}

#[test]
fn flex_and_lane_rules_stop_at_their_own_edges_before_a_break() {
    for display in [
        "flex; flex-wrap: wrap",
        "grid-lanes; grid-template-rows: repeat(2, 40px)",
    ] {
        let rows = if display.starts_with("grid-lanes") {
            "#m > div:nth-child(-n+2) { grid-row: 1 } #m > div:nth-child(n+3) { grid-row: 2 }"
        } else {
            ""
        };
        let g = gaps(
            &format!("<section>{FOUR}</section>"),
            &format!(
                "section {{ columns: 2; column-gap: 20px; column-fill: auto; height: 50px; width: 200px }}
                 #m {{ display: {display}; gap: 10px }}
                 #m > div {{ width: 40px; height: 40px }} {rows}"
            ),
        )
        .unwrap();
        assert_eq!(
            shape(g.axis(RuleAxis::Column)),
            [(45.0, vec![[0.0, 40.0]]), (155.0, vec![[0.0, 40.0]])],
            "{display}"
        );
    }
}
