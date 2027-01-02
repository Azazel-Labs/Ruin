//! Boxes lined up by their first lines and by their last: `baseline`, `last baseline` and `baseline-source`.

use super::*;

const CSS: &str = "body { margin: 0; font-size: 16px; line-height: 20px } br { white-space: pre }";

/// Page `html` with `css` after this file's, laid out 400 pixels wide.
fn laid(html: &str, css: &str) -> Page {
    page(html, &format!("{CSS} {css}"), fixed(400.0, 300.0))
}

/// The baselines of the first and last lines of the text that starts with `s`, from the top of the page.
fn lines_of(p: &Page, s: &str) -> [f32; 2] {
    let t = p.result.texts.iter().find(|t| t.content.text.as_str().starts_with(s));
    let t = t.unwrap_or_else(|| panic!("no text starts with {s}"));
    let lines = &t.paragraph.lines;
    [&lines[0], &lines[lines.len() - 1]].map(|l| t.rect.y + l.baseline)
}

#[track_caller]
fn close(a: f32, b: f32) {
    assert!((a - b).abs() < 0.02, "{a} isn't {b}");
}

const THREE: &str = "<div id='f'><div id='a'>aa<br>ab</div><div id='b'>ba<br>bb<br>bc</div><div id='c'>ca</div></div>";
const PADS: &str = "#a { padding-bottom: 14px } #b { margin-bottom: 3px } #c { padding-top: 5px }";

#[test]
fn flex_items_line_up_by_their_last_lines() {
    for more in ["", "#f { height: 120px }", "#c { flex: 1 }", "#a { order: 1 }"] {
        let p = laid(
            THREE,
            &format!("#f {{ display: flex; align-items: last baseline }} {PADS} {more}"),
        );
        let [a, b, c] = ["aa", "ba", "ca"].map(|s| lines_of(&p, s)[1]);
        close(a, b);
        close(b, c);
        // As near the bottom as they go: the one with the most under its last line is at it.
        close(p.by_id("a").rect.bottom(), p.by_id("f").rect.bottom());
    }
}

/// What's lined up by a last line makes its flex line as tall as it needs, and those by a first line are another group.
#[test]
fn first_and_last_lines_are_two_groups() {
    let p = laid(
        THREE,
        &format!("#f {{ display: flex; align-items: last baseline }} {PADS} #c {{ align-self: first baseline }}"),
    );
    close(lines_of(&p, "aa")[1], lines_of(&p, "ba")[1]);
    // The only one of its group: at the top.
    close(p.by_id("c").rect.y, 0.0);
    // The three lines of the second, and the padding under the first.
    close(p.by_id("f").rect.h, 74.0);
}

#[test]
fn reversed_flex_lines_line_up_at_their_top() {
    let p = laid(
        THREE,
        &format!("#f {{ display: flex; flex-wrap: wrap-reverse; height: 120px; align-items: last baseline }} {PADS}"),
    );
    close(lines_of(&p, "aa")[1], lines_of(&p, "ba")[1]);
    close(lines_of(&p, "aa")[1], lines_of(&p, "ca")[1]);
    // The end of a line across a box in reverse is its top.
    close(p.by_id("b").rect.y, 0.0);
}

/// Along the lines, and in a column, there is no baseline to share.
#[test]
fn last_baseline_is_the_end_where_none_is_shared() {
    let p = laid(
        "<div id='f'><div id='a'>a</div></div><div id='g'><div id='b'>b</div></div>",
        "#f { display: flex; flex-direction: column; align-items: last baseline }
         #g { display: grid; justify-items: last baseline }",
    );
    close(p.by_id("a").rect.right(), 400.0);
    close(p.by_id("b").rect.right(), 400.0);
    // One wider than its place starts where that does.
    let p = laid(
        "<div id='f'><div id='a'>a</div></div><div id='g'><div id='b'>b</div></div>",
        "#f { display: flex; flex-direction: column; align-items: last baseline } #a, #b { width: 500px }
         #g { display: grid; grid-template-columns: 400px; justify-items: last baseline }",
    );
    close(p.by_id("a").rect.x, 0.0);
    close(p.by_id("b").rect.x, 0.0);
}

#[test]
fn grid_items_line_up_by_their_last_lines() {
    for more in ["", "#f { grid-auto-rows: 120px }", "#b { overflow: hidden }"] {
        let p = laid(
            THREE,
            &format!("#f {{ display: grid; grid-auto-flow: column; align-items: last baseline }} {PADS} {more}"),
        );
        let [a, b, c] = ["aa", "ba", "ca"].map(|s| lines_of(&p, s)[1]);
        close(a, b);
        close(b, c);
        close(p.by_id("a").rect.bottom(), p.by_id("f").rect.bottom());
    }
}

/// Grid items share a last line with those that end in the same row, wherever they start.
#[test]
fn grid_items_share_the_row_they_end_in() {
    let p = laid(
        "<div id='f'><div id='a'>aa<br>ab</div><div id='b'>ba</div><div id='c'>ca</div></div>",
        "#f { display: grid; grid-template-columns: 1fr 1fr; align-items: last baseline }
         #a { grid-row: 1 / 3; padding-bottom: 9px } #b { grid-area: 1 / 2 } #c { grid-area: 2 / 2 }",
    );
    close(lines_of(&p, "aa")[1], lines_of(&p, "ca")[1]);
    close(p.by_id("b").rect.y, 0.0);
}

/// What a box's own last line is, by what sits beside it: the last of its last row, line or block.
#[test]
fn boxes_have_a_last_line() {
    let inner = "<div id='i'><div>ia</div><div>ib</div><div>ic<br>id</div></div>";
    for (css, last) in [
        ("", "ic"),
        ("#i { display: flex; flex-wrap: wrap } #i > div { width: 100% }", "ic"),
        ("#i { display: flex; flex-direction: column }", "ic"),
        ("#i { display: flex; flex-direction: column-reverse }", "ia"),
        ("#i { display: grid }", "ic"),
        ("#i { display: grid; grid-template-columns: 1fr 1fr }", "ic"),
        ("#i { display: grid-lanes }", "ic"),
        ("#i { height: 100px; align-content: end }", "ic"),
    ] {
        for outer in ["display: flex", "display: grid; grid-auto-flow: column"] {
            let p = laid(
                &format!("<div id='o'>{inner}<div id='z'>zz</div></div>"),
                &format!("#o {{ {outer}; align-items: last baseline }} #i {{ width: 100px }} {css}"),
            );
            let (inside, beside) = (lines_of(&p, last)[1], lines_of(&p, "zz")[1]);
            assert!((inside - beside).abs() < 0.02, "{css} in {outer}: {inside}, {beside}");
        }
    }
}

/// A table's is its last row's, which is where that lines its cells up: by their first lines.
#[test]
fn a_tables_last_line_is_its_last_rows() {
    let p = laid(
        "<div id='o'><table id='t'><tr><td>ta</td></tr><tr><td>tb<br>tc</td></tr></table><div id='z'>zz</div></div>",
        "#o { display: flex; align-items: last baseline } td { padding: 0; vertical-align: baseline }",
    );
    close(lines_of(&p, "tb")[0], lines_of(&p, "zz")[0]);
}

#[test]
fn a_box_in_a_line_sits_on_the_line_it_is_told_to() {
    let two = "<p id='p'>word <span id='i'><span>ia</span><br><span>ib</span></span></p>";
    let grid = "<p id='p'>word <span id='i'><span>ia</span><span>ib</span></span></p>";
    for (html, css, line) in [
        (two, "display: inline-block", 1),
        (two, "display: inline-block; baseline-source: first", 0),
        (two, "display: inline-block; vertical-align: first baseline", 0),
        (two, "display: inline-block; overflow: hidden; baseline-source: last", 1),
        (grid, "display: inline-grid", 0),
        (grid, "display: inline-grid; baseline-source: last", 1),
        (
            grid,
            "display: inline-flex; flex-direction: column; baseline-source: last",
            1,
        ),
        (
            grid,
            "display: inline-flex; flex-direction: column; vertical-align: last",
            1,
        ),
        // The shorthand puts it back.
        (
            grid,
            "display: inline-grid; baseline-source: last; vertical-align: baseline",
            0,
        ),
    ] {
        let p = laid(html, &format!("p {{ margin: 0 }} #i {{ {css} }}"));
        let ours = if html == two {
            lines_of(&p, "ia")[line]
        } else {
            lines_of(&p, ["ia", "ib"][line])[0]
        };
        let word = lines_of(&p, "word")[0];
        assert!((ours - word).abs() < 0.02, "{css}: {ours}, {word}");
    }
}
