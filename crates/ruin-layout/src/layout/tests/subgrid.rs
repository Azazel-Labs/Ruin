//! `subgrid`: a grid in a grid that has the tracks it's in for its own.

use super::*;
use crate::style::computed::RuleAxis;

const CSS: &str = "body { margin: 0; font-size: 16px; line-height: 20px } .g, .s { display: grid }";

fn laid(html: &str, css: &str) -> Page {
    page(html, &format!("{CSS} {css}"), fixed(800.0, 600.0))
}

fn at(p: &Page, id: &str) -> [f32; 4] {
    let r = p.by_id(id).rect;
    [r.x, r.y, r.w, r.h]
}

/// The parts of cards side by side start at the same height, whichever is taller.
#[test]
fn the_parts_of_cards_line_up() {
    let html = r#"<div class="g"><div class="s"><i id="a" style="height: 20px"></i><i id="b" style="height: 50px"></i></div
        ><div class="s"><i id="c" style="height: 40px"></i><i id="d" style="height: 10px"></i></div></div>"#;
    let css = ".g { grid-template-columns: 100px 100px; gap: 10px } i { display: block }
        .s { grid-row: span 2; grid-template-rows: subgrid }";
    let p = laid(html, css);
    assert_eq!(at(&p, "b"), [0.0, 50.0, 100.0, 50.0]);
    assert_eq!(at(&p, "d"), [110.0, 50.0, 100.0, 10.0]);
    // By themselves they don't.
    let p = laid(html, &format!("{css} .s {{ grid-template-rows: none }}"));
    assert_eq!((at(&p, "b")[1], at(&p, "d")[1]), (20.0, 50.0));
}

/// What a subgrid has at its edges takes room in the tracks there, and a gap of its own that's wider or narrower takes or
/// gives half the difference at each side.
#[test]
fn its_padding_and_its_own_gap_are_inside_the_tracks() {
    let html = r#"<div class="g"><div class="s" id="s"><i id="a"></i><i id="b"></i><i id="c"></i></div></div>"#;
    let css = ".g { width: max-content; grid-template-columns: repeat(3, auto); column-gap: 10px }
        .s { grid-column: 1 / -1; grid-template-columns: subgrid; padding: 0 5px 0 7px; border-left: 1px solid }
        i { display: block; width: 30px; height: 10px }";
    let p = laid(html, css);
    assert_eq!(at(&p, "s")[2], 38.0 + 10.0 + 30.0 + 10.0 + 35.0);
    assert_eq!([at(&p, "a")[0], at(&p, "b")[0], at(&p, "c")[0]], [8.0, 48.0, 88.0]);
    let p = laid(html, &format!("{css} .s {{ column-gap: 30px }}"));
    // The tracks are 48, 50 and 45 wide, and what's in them starts 10 later than they do after the first.
    assert_eq!(at(&p, "s")[2], 48.0 + 10.0 + 50.0 + 10.0 + 45.0);
    assert_eq!([at(&p, "a")[0], at(&p, "b")[0], at(&p, "c")[0]], [8.0, 68.0, 128.0]);
    let p = laid(
        html,
        &format!("{css} .s {{ column-gap: 0 }} i {{ width: auto }} .g {{ grid-template-columns: repeat(3, 50px) }}"),
    );
    assert_eq!(at(&p, "b"), [55.0, 0.0, 60.0, 10.0]);
}

/// The rows of one in another are the outermost grid's too.
#[test]
fn they_nest() {
    let html = r#"<div class="g"><div class="s" id="s"><div class="s" id="t"><i id="a" style="height: 60px"></i><i id="b"></i></div></div
        ><i id="c" style="grid-column: 2; grid-row: 2; height: 10px"></i></div>"#;
    let css = "i { display: block; min-height: 5px } .s { grid-row: 1 / span 2; grid-template-rows: subgrid } .t { padding-top: 3px }
        .g { grid-template-columns: 50px 50px; grid-template-rows: auto auto } #t { padding-top: 3px }";
    let p = laid(html, css);
    assert_eq!(at(&p, "c")[1], 63.0);
    assert_eq!(at(&p, "b")[1], 63.0);
    assert_eq!(at(&p, "s")[3], 73.0);
}

/// It can use the names of the lines it's between, and add its own.
#[test]
fn it_has_the_names_of_its_lines() {
    let html = r#"<div class="g"><div class="s"><i id="a"></i><i id="b"></i><i id="c"></i></div></div>"#;
    let css = "i { display: block; height: 10px; grid-row: 1 }
        .g { grid-template-columns: [x] 10px [main-start] 20px [y] 30px [main-end] 40px }
        .s { grid-column: main; grid-template-columns: subgrid [in] [] [out] }
        #a { grid-column: y } #b { grid-column: main } #c { grid-column: in / out }";
    let p = laid(html, css);
    assert_eq!(at(&p, "a"), [30.0, 0.0, 30.0, 10.0]);
    assert_eq!(at(&p, "b"), [10.0, 0.0, 50.0, 10.0]);
    assert_eq!(at(&p, "c"), [10.0, 0.0, 50.0, 10.0]);
}

/// With nothing said, it's as many tracks long as it names, less one.
#[test]
fn it_spans_as_many_tracks_as_it_names() {
    let html = r#"<div class="g"><div class="s" id="s"><i id="a"></i></div></div>"#;
    let wide = |of: &str| {
        let css =
            format!(".g {{ grid-template-columns: repeat(4, 10px) }} .s {{ grid-template-columns: subgrid {of} }}");
        at(&laid(html, &css), "s")[2]
    };
    assert_eq!(wide(""), 10.0);
    assert_eq!(wide("[a] [b] [c]"), 20.0);
    assert_eq!(wide("repeat(2, [a] [b])"), 30.0);
}

/// An item past its last track goes in the last: it has none of its own.
#[test]
fn it_makes_no_tracks() {
    let html = r#"<div class="g"><div class="s"><i id="a"></i><i id="b"></i></div></div>"#;
    let css = "i { display: block; height: 10px; grid-row: 1 } .g { grid-template-columns: 10px 20px }
        .s { grid-column: span 2; grid-template-columns: subgrid } #a { grid-column: 5 } #b { grid-area: 2 / span 9 }";
    let p = laid(html, css);
    assert_eq!(at(&p, "a")[..3], [10.0, 0.0, 20.0]);
    assert_eq!(at(&p, "b")[..3], [0.0, 10.0, 30.0]);
}

/// It's a grid of its own out of a grid, or laid out apart from it.
#[test]
fn it_needs_a_grid_around_it() {
    let html = r#"<div class="g"><div class="s" id="s"><i id="a"></i></div></div>"#;
    let wide = |css: &str| {
        let css = format!(
            ".g {{ grid-template-columns: 30px 40px }} .s {{ grid-column: span 2; width: 50px; grid-template-columns: subgrid }}
             i {{ display: block; height: 10px }} {css}"
        );
        at(&laid(html, &css), "a")[2]
    };
    assert_eq!(wide(""), 30.0);
    for css in [
        ".g { display: block }",
        ".g { display: flex }",
        ".s { contain: layout }",
        ".s { container-type: inline-size }",
        ".s { position: absolute }",
    ] {
        assert_eq!(wide(css), 50.0, "{css}");
    }
}

/// Text that runs down in a page where it runs across: its columns are the page's rows.
#[test]
fn one_turned_has_the_tracks_of_the_other_axis() {
    let html = r#"<div class="g"><div class="s"><i id="a"></i><i id="b"></i></div></div>"#;
    let css = "i { display: block; height: 10px } .g { grid-template: 30px 40px / 100px; width: 100px }
        .s { grid-row: span 2; writing-mode: vertical-lr; grid-template-columns: subgrid }";
    let p = laid(html, css);
    assert_eq!([at(&p, "a")[1], at(&p, "b")[1]], [0.0, 30.0]);
    let p = laid(html, &format!("{css} .s {{ direction: rtl }} i {{ height: auto }}"));
    assert_eq!(at(&p, "a")[1..], [30.0, at(&p, "a")[2], 40.0]);
    assert_eq!(at(&p, "b")[1..], [0.0, at(&p, "b")[2], 30.0]);
}

/// In masonry: what's in a card that could go in any column counts in each.
#[test]
fn columns_of_lanes_are_shared_too() {
    let html = r#"<div class="g"><i id="a"></i><div class="s" id="s"><i id="b"></i><i id="c"></i></div></div>"#;
    let css = ".g { display: grid-lanes; grid-template-columns: repeat(3, auto); width: max-content; gap: 10px; fit-tolerance: 0px }
        .s { grid-column: span 2; grid-template-columns: subgrid } i { display: block; height: 10px; width: 20px } #c { width: 40px }";
    let p = laid(html, css);
    assert_eq!(at(&p, "s"), [50.0, 0.0, 90.0, 10.0]);
    assert_eq!([at(&p, "b")[0], at(&p, "c")[0]], [50.0, 100.0]);
}

/// Its gaps are its own, though the tracks aren't, and there are lines in them with nothing in it.
#[test]
fn lines_are_drawn_in_its_gaps() {
    let html = r#"<div class="g"><div class="s" id="s"></div></div>"#;
    let css = ".g { grid-template-columns: 30px 40px; column-gap: 10px }
        .s { grid-column: span 2; grid-template: 25px / subgrid; column-rule: 2px solid; column-gap: 4px }";
    let p = laid(html, css);
    let s = p.result.box_index(p.by_id("s").node).unwrap();
    let gaps = p.result.gaps(s).cloned().expect("gaps");
    let [gap] = gaps.axis(RuleAxis::Column) else {
        panic!("one gap: {gaps:?}")
    };
    assert_eq!((gap.middle, gap.size), (35.0, 4.0));
    assert_eq!((gap.segments[0].start, gap.segments[0].end), (0.0, 25.0));
}
