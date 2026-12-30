//! Tables: how wide columns are, how tall rows are, and where what's in them goes. Sizes are by hand, from CSS Tables 3.

use super::*;

const CSS: &str = "body { margin: 0 } table { border-spacing: 0 } td, th { padding: 0 } i { display: block }";

fn table(html: &str, css: &str) -> Page {
    page(html, &format!("{CSS} {css}"), fixed(800.0, 600.0))
}

/// The boxes `ids` names, each as `[x, y, width, height]`.
#[track_caller]
fn at(p: &Page, boxes: &[(&str, [f32; 4])]) {
    for (id, want) in boxes {
        let r = p.by_id(id).rect;
        let got = [r.x, r.y, r.w, r.h];
        assert!(
            got.iter().zip(want).all(|(a, b)| (a - b).abs() < 0.01),
            "#{id} is {got:?}, not {want:?}"
        );
    }
}

/// A block `w` by `h`, for a cell to hold.
fn block(w: u32, h: u32) -> String {
    format!("<i style='width: {w}px; height: {h}px'></i>")
}

#[test]
fn columns_are_as_wide_as_their_widest_cell_and_rows_as_tall_as_their_tallest() {
    let p = table(
        &format!(
            "<table id='t'><tr id='r'><td id='a'>{}</td><td id='b'>{}</td></tr><tr><td id='c'>{}</td><td id='d'>{}</td></tr></table>",
            block(30, 10),
            block(40, 20),
            block(50, 5),
            block(10, 5)
        ),
        "table { border-spacing: 4px 2px }",
    );
    at(
        &p,
        &[
            ("t", [0.0, 0.0, 102.0, 31.0]),
            ("r", [4.0, 2.0, 94.0, 20.0]),
            ("a", [4.0, 2.0, 50.0, 20.0]),
            ("b", [58.0, 2.0, 40.0, 20.0]),
            ("c", [4.0, 24.0, 50.0, 5.0]),
            ("d", [58.0, 24.0, 40.0, 5.0]),
        ],
    );
}

#[test]
fn what_is_left_of_a_table_goes_to_the_columns_with_no_width_by_what_they_need() {
    let p = table(
        &format!(
            "<table id='t'><tr><td id='a' style='width: 60px'></td><td id='b'>{}</td><td id='c'>{}</td></tr></table>",
            block(10, 5),
            block(30, 5)
        ),
        "table { width: 260px }",
    );
    // 160 left for two columns that need 10 and 30.
    at(
        &p,
        &[
            ("a", [0.0, 0.0, 60.0, 5.0]),
            ("b", [60.0, 0.0, 50.0, 5.0]),
            ("c", [110.0, 0.0, 150.0, 5.0]),
        ],
    );
}

#[test]
fn a_percentage_is_of_the_table_which_grows_until_it_holds() {
    let cells = format!(
        "<tr><td id='a' style='width: 25%'>{}</td><td id='b'>{}</td></tr>",
        block(20, 5),
        block(20, 5)
    );
    let p = table(&format!("<table id='t' style='width: 200px'>{cells}</table>"), "");
    at(&p, &[("a", [0.0, 0.0, 50.0, 5.0]), ("b", [50.0, 0.0, 150.0, 5.0])]);
    // 20 is a quarter of 80.
    let p = table(&format!("<table id='t'>{cells}</table>"), "");
    at(&p, &[("t", [0.0, 0.0, 80.0, 5.0]), ("a", [0.0, 0.0, 20.0, 5.0])]);
}

#[test]
fn a_cell_over_columns_and_rows_grows_them_when_it_needs_more() {
    let p = table(
        &format!(
            "<table id='t'><tr><td id='a' colspan='2'>{}</td><td id='b' rowspan='2'>{}</td></tr>\
             <tr><td id='c'>{}</td><td id='d'>{}</td></tr></table>",
            block(80, 10),
            block(10, 50),
            block(10, 10),
            block(30, 10)
        ),
        "",
    );
    at(
        &p,
        &[
            // 80 over columns that need 10 and 30, and 50 over rows of 10 and 10.
            ("t", [0.0, 0.0, 90.0, 50.0]),
            ("a", [0.0, 0.0, 80.0, 25.0]),
            ("b", [80.0, 0.0, 10.0, 50.0]),
            ("c", [0.0, 25.0, 20.0, 25.0]),
            ("d", [20.0, 25.0, 60.0, 25.0]),
        ],
    );
}

#[test]
fn a_fixed_table_goes_by_its_columns_and_first_row_alone() {
    let p = table(
        &format!(
            "<table id='t'><col style='width: 50px'><tr><td id='a'></td><td id='b' style='width: 25%; padding: 0 5px'></td>\
             <td id='c'></td></tr><tr><td>{}</td><td></td><td></td></tr></table>",
            block(300, 5)
        ),
        "table { table-layout: fixed; width: 200px }",
    );
    // A percentage has the cell's padding beside it.
    at(
        &p,
        &[
            ("t", [0.0, 0.0, 200.0, 5.0]),
            ("a", [0.0, 0.0, 50.0, 0.0]),
            ("b", [50.0, 0.0, 60.0, 0.0]),
            ("c", [110.0, 0.0, 90.0, 0.0]),
        ],
    );
}

#[test]
fn captions_go_over_or_under_and_headers_and_footers_first_and_last() {
    let row = |id: &str, h: u32| format!("<tr id='{id}'><td>{}</td></tr>", block(40, h));
    let p = table(
        &format!(
            "<table id='t'><caption id='over'>{}</caption><caption id='under'>{}</caption><tfoot>{}</tfoot><tbody>{}</tbody>\
             <thead>{}</thead></table>",
            block(60, 7),
            block(10, 9),
            row("foot", 11),
            row("body", 12),
            row("head", 13)
        ),
        "#under { caption-side: bottom }",
    );
    // A caption's words can make its table wider: its least width counts.
    at(
        &p,
        &[
            ("t", [0.0, 0.0, 60.0, 52.0]),
            ("over", [0.0, 0.0, 60.0, 7.0]),
            ("head", [0.0, 7.0, 60.0, 13.0]),
            ("body", [0.0, 20.0, 60.0, 12.0]),
            ("foot", [0.0, 32.0, 60.0, 11.0]),
            ("under", [0.0, 43.0, 60.0, 9.0]),
        ],
    );
}

#[test]
fn a_cell_puts_its_content_where_it_is_aligned() {
    let cell = |id: &str, align: &str| {
        format!("<td style='vertical-align: {align}'><i id='{id}' style='width: 10px; height: 10px'></i></td>")
    };
    let p = table(
        &format!(
            "<table><tr>{}{}{}<td>{}</td></tr></table>",
            cell("top", "top"),
            cell("middle", "middle"),
            cell("bottom", "bottom"),
            block(10, 50)
        ),
        "",
    );
    at(
        &p,
        &[
            ("top", [0.0, 0.0, 10.0, 10.0]),
            ("middle", [10.0, 20.0, 10.0, 10.0]),
            ("bottom", [20.0, 40.0, 10.0, 10.0]),
        ],
    );
}

#[test]
fn a_shared_border_takes_half_its_width_from_each_side_and_the_widest_is_drawn() {
    let p = table(
        &format!(
            "<table id='t'><tr><td id='a'>{}</td><td id='b'>{}</td></tr></table>",
            block(20, 20),
            block(20, 20)
        ),
        "table { border-collapse: collapse } td { border: 2px solid red } #b { border: 6px solid blue }",
    );
    at(
        &p,
        &[
            // The table's half of the outer borders is 1 on the left and 3 on the other sides, as is the first cell's.
            ("t", [0.0, 0.0, 54.0, 32.0]),
            ("a", [1.0, 3.0, 24.0, 26.0]),
            ("b", [25.0, 3.0, 26.0, 26.0]),
        ],
    );
    let Some(TableMark::Table {
        collapsed: true,
        lines: Some(lines),
        ..
    }) = p.result.table_mark(p.result.box_index(p.by_id("t").node).unwrap())
    else {
        panic!("a table that draws its cells' borders");
    };
    let between = lines
        .0
        .iter()
        .find(|l| l.down && l.rect.x > 10.0 && l.rect.x < 40.0)
        .unwrap();
    assert_eq!((between.rect.w, between.owner), (6.0, p.by_id("b").node));
}

#[test]
fn a_hidden_border_wins_and_draws_nothing() {
    let p = table(
        "<table id='t'><tr><td></td><td id='b'></td></tr></table>",
        "table { border-collapse: collapse } td { border: 10px solid red; width: 20px; height: 20px }
         #b { border-style: hidden }",
    );
    let Some(TableMark::Table { lines: Some(lines), .. }) =
        p.result.table_mark(p.result.box_index(p.by_id("t").node).unwrap())
    else {
        panic!("a table that draws its cells' borders");
    };
    // The first cell's three other sides.
    assert_eq!(lines.0.len(), 3);
    assert!(lines.0.iter().all(|l| l.owner != p.by_id("b").node));
}

#[test]
fn collapsed_rows_and_columns_take_their_room_away_and_change_no_other() {
    let rows = |css: &str| {
        table(
            &format!(
                "<table id='t'><col id='c1'><col id='c2'><tr id='r1'><td id='a'>{}</td><td>{}</td></tr><tr id='r2'><td>{}</td>\
                 <td id='d'>{}</td></tr></table>",
                block(30, 10),
                block(10, 10),
                block(10, 20),
                block(50, 20)
            ),
            css,
        )
    };
    at(&rows(""), &[("t", [0.0, 0.0, 80.0, 30.0])]);
    // The first row still makes its column 30 wide, and the second column its row 20 tall.
    at(
        &rows("#r1 { visibility: collapse }"),
        &[("t", [0.0, 0.0, 80.0, 20.0]), ("d", [30.0, 0.0, 50.0, 20.0])],
    );
    at(
        &rows("#c2 { visibility: collapse }"),
        &[("t", [0.0, 0.0, 30.0, 30.0]), ("a", [0.0, 0.0, 30.0, 10.0])],
    );
}

#[test]
fn cells_without_a_row_and_rows_without_a_table_get_one() {
    let p = table(
        "<div id='box'><div id='a' class='cell'></div><div id='b' class='cell'></div><p id='after'></p></div>",
        ".cell { display: table-cell; width: 30px; height: 20px } p { margin: 0; height: 5px }",
    );
    at(
        &p,
        &[
            ("box", [0.0, 0.0, 800.0, 25.0]),
            ("a", [0.0, 0.0, 30.0, 20.0]),
            ("b", [30.0, 0.0, 30.0, 20.0]),
            ("after", [0.0, 20.0, 800.0, 5.0]),
        ],
    );
}

#[test]
fn an_inline_element_with_nothing_in_it_has_a_cell() {
    let p = table(
        "<table><tr id='r'><td class='c'></td></tr><tr><td class='c'></td><i></i><td id='b' class='c'></td></tr>\
         <tr> <!-- --> <td id='c' class='c'></td></tr></table>",
        ".c { width: 30px; height: 20px } table { border-spacing: 5px } #r::before { content: ' ' }",
    );
    // Three columns, the middle one with nothing in it; white space of the page's own has no cell.
    at(&p, &[("b", [45.0, 30.0, 30.0, 20.0]), ("c", [5.0, 55.0, 30.0, 20.0])]);
}

#[test]
fn right_to_left_columns_go_leftward() {
    let p = table(
        &format!(
            "<table id='t' dir='rtl'><tr><td id='a'>{}</td><td id='b'>{}</td></tr></table>",
            block(30, 10),
            block(50, 10)
        ),
        "table { width: 80px }",
    );
    let t = p.by_id("t").rect.x;
    at(&p, &[("a", [t + 50.0, 0.0, 30.0, 10.0]), ("b", [t, 0.0, 50.0, 10.0])]);
}

#[test]
fn a_tables_height_is_shared_among_its_rows() {
    let p = table(
        &format!(
            "<table id='t'><tr id='a'><td>{}</td></tr><tr id='b'><td>{}</td></tr></table>",
            block(10, 10),
            block(10, 30)
        ),
        "table { height: 80px }",
    );
    at(
        &p,
        &[
            ("t", [0.0, 0.0, 10.0, 80.0]),
            ("a", [0.0, 0.0, 10.0, 20.0]),
            ("b", [0.0, 20.0, 10.0, 60.0]),
        ],
    );
}

/// A page with a row that's vertical and clips and a cell that's `contain: size`: none of the three applies there.
#[test]
fn rows_and_cells_leave_out_what_doesnt_apply_to_them() {
    let p = table(
        &format!(
            "<table><tr id='r'><td id='a'>{}</td><td id='b'>{}</td></tr></table>",
            block(30, 10),
            block(40, 20)
        ),
        "tr { writing-mode: vertical-rl; overflow: hidden } td { writing-mode: horizontal-tb; contain: size }",
    );
    at(
        &p,
        &[
            ("r", [0.0, 0.0, 70.0, 20.0]),
            ("a", [0.0, 0.0, 30.0, 20.0]),
            ("b", [30.0, 0.0, 40.0, 20.0]),
        ],
    );
}

#[test]
fn a_vertical_tables_columns_go_down_and_an_upright_ones_never_up() {
    let cells = format!(
        "<tr><td id='a'>{}</td><td id='b'>{}</td></tr>",
        block(10, 30),
        block(10, 40)
    );
    let css = "table { writing-mode: vertical-lr; direction: rtl }";
    let p = table(&format!("<table>{cells}</table>"), css);
    at(&p, &[("b", [0.0, 0.0, 10.0, 40.0]), ("a", [0.0, 40.0, 10.0, 30.0])]);
    let p = table(
        &format!("<table style='text-orientation: upright'>{cells}</table>"),
        css,
    );
    at(&p, &[("a", [0.0, 0.0, 10.0, 30.0]), ("b", [0.0, 30.0, 10.0, 40.0])]);
}

#[test]
fn a_table_isnt_broken_across_columns() {
    let row = |id: &str| format!("<tr><td id='{id}'>{}</td></tr>", block(20, 30));
    let p = table(
        &format!(
            "<div>{}<table id='t'>{}{}</table></div>",
            block(20, 50),
            row("a"),
            row("b")
        ),
        "div { columns: 2; column-gap: 0; width: 200px; height: 80px; column-fill: auto }",
    );
    at(
        &p,
        &[
            ("t", [100.0, 0.0, 20.0, 60.0]),
            ("a", [100.0, 0.0, 20.0, 30.0]),
            ("b", [100.0, 30.0, 20.0, 30.0]),
        ],
    );
}

/// Two rows of a `vertical-rl` table: the first is on the right, and the borders between them are the cells' left and
/// right ones on the page.
#[test]
fn a_vertical_tables_cells_share_the_borders_the_page_has_between_them() {
    let p = table(
        &format!(
            "<table id='t'><tr><td id='a'>{}</td></tr><tr><td id='b'>{}</td></tr></table>",
            block(20, 30),
            block(20, 30)
        ),
        "table { border-collapse: collapse; writing-mode: vertical-rl } #a { border-left: 6px solid red }
         #b { border-right: 2px solid blue }",
    );
    at(
        &p,
        &[
            ("t", [0.0, 0.0, 46.0, 30.0]),
            ("a", [23.0, 0.0, 23.0, 30.0]),
            ("b", [0.0, 0.0, 23.0, 30.0]),
        ],
    );
    assert_eq!(p.by_id("a").border, [0.0, 0.0, 0.0, 3.0]);
    assert_eq!(p.by_id("b").border, [0.0, 3.0, 0.0, 0.0]);
    let Some(TableMark::Table { lines: Some(lines), .. }) =
        p.result.table_mark(p.result.box_index(p.by_id("t").node).unwrap())
    else {
        panic!("a table that draws its cells' borders");
    };
    let [line] = &*lines.0 else {
        panic!("one line, not {:?}", lines.0)
    };
    assert_eq!((line.rect, line.down), (Rect::new(20.0, 0.0, 6.0, 30.0), true));
    assert_eq!((line.owner, line.side), (p.by_id("a").node, 3));
}
