//! Multi-column layout: content laid out in columns side by side, flowing from one into the next.

use super::*;

const CSS: &str = "body { margin: 0; font-size: 16px; line-height: 20px }";

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

fn at(r: Rect, x: f32, y: f32, w: f32, h: f32) -> bool {
    close(r.x, x) && close(r.y, y) && close(r.w, w) && close(r.h, h)
}

fn multicol(html: &str, css: &str) -> Page {
    page(html, &format!("{CSS} {css}"), fixed(800.0, 600.0))
}

impl Page {
    fn column_text(&self, s: &str) -> &TextLayout {
        self.result
            .texts
            .iter()
            .find(|t| t.content.text.as_str().starts_with(s))
            .unwrap_or_else(|| panic!("no text {s:?}"))
    }

    /// Where each of text `s`'s lines starts on the page: its first glyph's left, and the line's top.
    fn lines(&self, s: &str) -> Vec<(f32, f32)> {
        let t = self.column_text(s);
        let p = &t.paragraph;
        p.lines
            .iter()
            .map(|l| {
                let g = p.glyphs[l.glyphs.clone()].first().map_or(0.0, |g| g.x);
                (t.rect.x + t.shift(l) + g, t.rect.y + l.top)
            })
            .collect()
    }
}

const BLOCKS: &str = r#"<div id="m"><div id="a"></div><div id="b"></div><div id="c"></div></div>"#;

#[test]
fn blocks_are_balanced_across_the_columns() {
    let p = multicol(
        BLOCKS,
        "#m { column-count: 3; column-gap: 30px; width: 330px; column-rule: 1px solid } #m > div { height: 50px }",
    );
    // Columns 90 wide, 30 apart, each holding a block.
    assert!(at(p.by_id("m").rect, 0.0, 0.0, 330.0, 50.0), "{:?}", p.by_id("m").rect);
    assert!(at(p.by_id("a").rect, 0.0, 0.0, 90.0, 50.0), "{:?}", p.by_id("a").rect);
    assert!(at(p.by_id("b").rect, 120.0, 0.0, 90.0, 50.0), "{:?}", p.by_id("b").rect);
    assert!(at(p.by_id("c").rect, 240.0, 0.0, 90.0, 50.0), "{:?}", p.by_id("c").rect);
    // A gap between each two, as tall as the columns.
    let m = p.result.box_index(p.by_id("m").node).unwrap();
    let gaps = p.result.gaps(m).unwrap().axis(crate::style::computed::RuleAxis::Column);
    let of = |g: &Gap| (g.middle, g.segments[0].start, g.segments[0].end);
    assert_eq!(
        gaps.iter().map(of).collect::<Vec<_>>(),
        [(105.0, 0.0, 50.0), (225.0, 0.0, 50.0)]
    );
}

#[test]
fn padding_and_border_hold_the_columns() {
    let p = multicol(
        BLOCKS,
        "#m { column-count: 3; column-gap: 30px; width: 330px; padding: 10px; border: 5px solid }
         #m > div { height: 50px }",
    );
    assert!(at(p.by_id("m").rect, 0.0, 0.0, 360.0, 80.0), "{:?}", p.by_id("m").rect);
    assert!(
        at(p.by_id("b").rect, 135.0, 15.0, 90.0, 50.0),
        "{:?}",
        p.by_id("b").rect
    );
}

#[test]
fn column_width_sets_how_many_fit() {
    // (350 + 20) / (100 + 20) is 3: three columns, grown to fill the box.
    let p = multicol(
        BLOCKS,
        "#m { column-width: 100px; column-gap: 20px; width: 350px } #m > div { height: 50px }",
    );
    let w = 370.0 / 3.0 - 20.0;
    assert!(
        at(p.by_id("c").rect, 2.0 * (w + 20.0), 0.0, w, 50.0),
        "{:?}",
        p.by_id("c").rect
    );
}

#[test]
fn the_gap_is_normal_one_em() {
    let p = multicol(BLOCKS, "#m { columns: 3; width: 332px } #m > div { height: 50px }");
    // (332 - 2 * 16) / 3 is 100.
    assert!(
        at(p.by_id("b").rect, 116.0, 0.0, 100.0, 50.0),
        "{:?}",
        p.by_id("b").rect
    );
}

#[test]
fn lines_flow_from_one_column_into_the_next() {
    let p = multicol(
        r#"<div id="m">a<br>b<br>c<br>d<br>e</div>"#,
        "#m { column-count: 2; column-gap: 20px; width: 220px }",
    );
    // Five lines balanced: three in the first column, two in the second.
    assert!(at(p.by_id("m").rect, 0.0, 0.0, 220.0, 60.0), "{:?}", p.by_id("m").rect);
    let lines = p.lines("a");
    assert_eq!(lines.len(), 5);
    let tops: Vec<f32> = lines.iter().map(|l| l.1).collect();
    assert_eq!(tops, [0.0, 20.0, 40.0, 0.0, 20.0]);
    assert!(lines[..3].iter().all(|l| l.0 < 100.0), "{lines:?}");
    assert!(lines[3..].iter().all(|l| (120.0..130.0).contains(&l.0)), "{lines:?}");
}

#[test]
fn a_block_of_plain_text_breaks_across_the_columns() {
    // Three lines a paragraph, one paragraph after another: the second breaks after its first line.
    let p = multicol(
        r#"<div id="m"><p id="p">a a a</p><p id="q">b b b</p><p id="r">c c</p></div>"#,
        "#m { column-count: 2; column-gap: 20px; width: 220px; orphans: 1; widows: 1 }
         p { margin: 0; padding: 0 95px 0 0 } #q { background: red }",
    );
    assert!(at(p.by_id("m").rect, 0.0, 0.0, 220.0, 80.0), "{:?}", p.by_id("m").rect);
    let tops = |s: &str| p.lines(s).iter().map(|l| l.1).collect::<Vec<f32>>();
    assert_eq!(tops("a"), [0.0, 20.0, 40.0]);
    assert_eq!(tops("b"), [60.0, 0.0, 20.0]);
    assert_eq!(tops("c"), [40.0, 60.0]);
    let q = p.lines("b");
    assert!(
        q[0].0 < 100.0 && q[1..].iter().all(|l| (120.0..130.0).contains(&l.0)),
        "{q:?}"
    );
    // The box is in the first column as far as it goes there.
    assert!(at(p.by_id("q").rect, 0.0, 60.0, 100.0, 20.0), "{:?}", p.by_id("q").rect);
}

#[test]
fn orphans_and_widows_keep_lines_together() {
    let html = r#"<div id="m">a<br>b<br>c<br>d<br>e<br>f</div>"#;
    let p = multicol(html, "#m { column-count: 2; width: 200px }");
    assert!(close(p.by_id("m").rect.h, 60.0));
    // Four lines left before a break at least: four in the first column, two in the second.
    let p = multicol(html, "#m { column-count: 2; width: 200px; orphans: 4 }");
    assert!(close(p.by_id("m").rect.h, 80.0), "{:?}", p.by_id("m").rect);
    let tops: Vec<f32> = p.lines("a").iter().map(|l| l.1).collect();
    assert_eq!(tops, [0.0, 20.0, 40.0, 60.0, 0.0, 20.0]);
}

#[test]
fn a_spanner_goes_across_the_columns_between_the_sets_before_and_after() {
    let p = multicol(
        r#"<div id="m"><div id="a"></div><div id="b"></div><h2 id="s"></h2><div id="c"></div><div id="d"></div></div>"#,
        "#m { column-count: 2; column-gap: 0; width: 200px } #m > div { height: 40px }
         #s { column-span: all; height: 30px; margin: 10px 0 }",
    );
    assert!(at(p.by_id("a").rect, 0.0, 0.0, 100.0, 40.0), "{:?}", p.by_id("a").rect);
    assert!(
        at(p.by_id("b").rect, 100.0, 0.0, 100.0, 40.0),
        "{:?}",
        p.by_id("b").rect
    );
    assert!(at(p.by_id("s").rect, 0.0, 50.0, 200.0, 30.0), "{:?}", p.by_id("s").rect);
    assert!(at(p.by_id("c").rect, 0.0, 90.0, 100.0, 40.0), "{:?}", p.by_id("c").rect);
    assert!(
        at(p.by_id("d").rect, 100.0, 90.0, 100.0, 40.0),
        "{:?}",
        p.by_id("d").rect
    );
    assert!(close(p.by_id("m").rect.h, 130.0), "{:?}", p.by_id("m").rect);
}

#[test]
fn breaks_before_and_inside_are_kept() {
    // A forced break puts the second block at the top of the next column, though the first would hold both.
    let p = multicol(
        BLOCKS,
        "#m { column-count: 3; width: 300px; column-gap: 0 } #a { height: 20px } #b { height: 20px; break-before: column }
         #c { height: 60px }",
    );
    assert!(
        at(p.by_id("b").rect, 100.0, 0.0, 100.0, 20.0),
        "{:?}",
        p.by_id("b").rect
    );
    // A box that avoids breaks inside it isn't broken when it needn't be.
    let p = multicol(
        r#"<div id="m"><div id="a"></div><div id="b"><div id="i"></div><div id="j"></div></div></div>"#,
        "#m { column-count: 2; width: 200px; column-gap: 0 } #a { height: 40px }
         #b { break-inside: avoid } #i, #j { height: 20px }",
    );
    assert!(
        at(p.by_id("b").rect, 100.0, 0.0, 100.0, 40.0),
        "{:?}",
        p.by_id("b").rect
    );
    assert!(
        at(p.by_id("j").rect, 100.0, 20.0, 100.0, 20.0),
        "{:?}",
        p.by_id("j").rect
    );
}

#[test]
fn a_broken_box_goes_on_in_the_next_column() {
    let p = multicol(
        r#"<div id="m"><div id="b"><div id="i"></div><div id="j"></div></div></div>"#,
        "#m { column-count: 2; width: 200px; column-gap: 0 } #i, #j { height: 30px }",
    );
    // The box is in the first column as far as it goes there; its second child is at the second's top.
    assert!(at(p.by_id("b").rect, 0.0, 0.0, 100.0, 30.0), "{:?}", p.by_id("b").rect);
    assert!(at(p.by_id("i").rect, 0.0, 0.0, 100.0, 30.0), "{:?}", p.by_id("i").rect);
    assert!(
        at(p.by_id("j").rect, 100.0, 0.0, 100.0, 30.0),
        "{:?}",
        p.by_id("j").rect
    );
}

#[test]
fn a_box_of_a_set_height_overflows_into_more_columns() {
    let p = multicol(
        r#"<div id="m"><div id="a"></div><div id="b"></div><div id="c"></div><div id="d"></div></div>"#,
        "#m { column-count: 2; column-fill: auto; height: 40px; width: 200px; column-gap: 0 }
         #m > div { height: 20px }",
    );
    // Filled one after another, 40 tall: the third column is past the box's right edge.
    assert!(at(p.by_id("b").rect, 0.0, 20.0, 100.0, 20.0), "{:?}", p.by_id("b").rect);
    assert!(
        at(p.by_id("c").rect, 100.0, 0.0, 100.0, 20.0),
        "{:?}",
        p.by_id("c").rect
    );
    let p = multicol(
        r#"<div id="m"><div id="a"></div><div id="b"></div><div id="c"></div><div id="d"></div><div id="e"></div></div>"#,
        "#m { column-count: 2; height: 40px; width: 200px; column-gap: 0 } #m > div { height: 20px }",
    );
    assert!(
        at(p.by_id("e").rect, 200.0, 0.0, 100.0, 20.0),
        "{:?}",
        p.by_id("e").rect
    );
    assert!(close(p.by_id("m").rect.h, 40.0));
}

#[test]
fn intrinsic_widths_are_the_columns_together() {
    // Floated, it's as wide as its widest content in each column, and the gaps.
    let p = multicol(
        BLOCKS,
        "#m { float: left; column-count: 3; column-gap: 10px } #m > div { width: 50px; height: 10px }",
    );
    assert!(close(p.by_id("m").rect.w, 170.0), "{:?}", p.by_id("m").rect);
    // `column-width` is the least each is, when the content is narrower.
    let p = multicol(
        BLOCKS,
        "#m { float: left; column-count: 2; column-width: 80px; column-gap: 10px } #m > div { width: 50px; height: 10px }",
    );
    assert!(close(p.by_id("m").rect.w, 170.0), "{:?}", p.by_id("m").rect);
}

#[test]
fn right_to_left_columns_go_from_the_right() {
    let p = multicol(
        BLOCKS,
        "#m { direction: rtl; column-count: 3; column-gap: 30px; width: 330px } #m > div { height: 50px }",
    );
    assert!(at(p.by_id("a").rect, 240.0, 0.0, 90.0, 50.0), "{:?}", p.by_id("a").rect);
    assert!(at(p.by_id("c").rect, 0.0, 0.0, 90.0, 50.0), "{:?}", p.by_id("c").rect);
}

#[test]
fn updates_match_a_fresh_layout() {
    let html = r#"<div id="m">a<br>b<br>c<br>d<br>e<br>f</div>"#;
    let (tree, atoms, styles) = styled(
        html,
        &format!("{CSS} #m {{ column-count: 2; width: 200px }}"),
        fixed(800.0, 600.0),
    );
    let mut engine = TextEngine::new();
    let mut l = Layouter::default();
    let first = l.layout(&tree, &atoms, &styles, &mut engine, fixed(800.0, 600.0), None);
    let again = l.layout(&tree, &atoms, &styles, &mut engine, fixed(800.0, 600.0), Some(&[]));
    assert_same_layout(&first, &again, "laid out again");
    let fresh = layout(&tree, &atoms, &styles, &mut engine, fixed(800.0, 600.0));
    assert_same_layout(&again, &fresh, "fresh");
}

#[test]
fn indented_justified_and_hyphenated_lines_keep_their_spacing_in_columns() {
    let words = "Text in col&shy;umns keeps its in&shy;dent, its jus&shy;ti&shy;fied lines and its hy&shy;phens \
                 where lines break at soft hy&shy;phens, all the way down both of the col&shy;umns here";
    let p = multicol(
        &format!(r#"<div id="m">{words}</div>"#),
        "#m { column-count: 2; column-gap: 20px; width: 220px; text-indent: 30px; text-align: justify }",
    );
    let t = p.column_text("Text in");
    let para = &t.paragraph;
    let lines = p.lines("Text in");
    assert!(lines.len() >= 4, "{lines:?}");
    // The first line is indented; the rest start at their column's left.
    assert!(close(lines[0].0, 30.0), "{lines:?}");
    assert!(
        lines[1..].iter().all(|l| close(l.0, 0.0) || close(l.0, 120.0)),
        "{lines:?}"
    );
    assert!(lines.iter().any(|l| close(l.0, 120.0)), "{lines:?}");
    // Every line but the last fills its column, a hyphen and all.
    let text = t.content.text.as_str();
    let mut hyphens = 0;
    for l in &para.lines[..para.lines.len() - 1] {
        let end = t.rect.x + t.shift(l) + l.x + l.width;
        let last = &para.glyphs[l.glyphs.end - 1];
        // A line of one word has nothing to widen, so it's set at its start.
        let word = !text[l.range.clone()].trim_end().contains(' ');
        assert!(
            end <= 220.01 && (close(end, 100.0) || close(end, 220.0) || word),
            "{end}"
        );
        if text[last.cluster as usize..].starts_with('\u{ad}') {
            assert!(last.advance > 1.0);
            hyphens += 1;
        }
    }
    assert!(hyphens > 0);
}

/// A box with words in it that's taller than they are can be broken below them.
#[test]
fn a_tall_box_of_text_is_balanced_past_its_words() {
    let p = multicol(
        r#"<div id="m"><div id="a">one</div></div>"#,
        "#m { column-count: 2; column-gap: 10px; width: 210px } #a { height: 60px }",
    );
    // Its line in the first column, and the rest of it in the second.
    assert!(close(p.by_id("m").rect.h, 40.0), "{:?}", p.by_id("m").rect);
}

/// The baseline of columns is the highest of their first lines', not the first column's.
#[test]
fn columns_line_up_by_their_highest_first_line() {
    let p = multicol(
        r#"<div id="f"><div id="m"><div id="a">one</div><div id="b">two</div></div><div id="c">three</div></div>"#,
        "#f { display: flex; align-items: baseline } #m { column-count: 2; column-gap: 10px; width: 210px }
         #m > div { break-inside: avoid; height: 100px } #a { padding-top: 40px; box-sizing: border-box }
         #c { margin-top: 30px }",
    );
    // The second column's line is at its top, so the box beside it, 30 down, takes it with it.
    assert!(close(p.by_id("b").rect.y, 30.0), "{:?}", p.by_id("b").rect);
    assert!(close(p.by_id("c").rect.y, 30.0), "{:?}", p.by_id("c").rect);
}

/// Lines that run down the page aren't cut at a column's end.
#[test]
fn a_box_of_vertical_text_stays_in_one_column() {
    let height = |css: &str| {
        let p = multicol(
            r#"<div id="m"><div id="a">WORD</div></div>"#,
            &format!("#m {{ column-count: 2; width: 210px }} #a {{ writing-mode: vertical-rl; {css} }}"),
        );
        (p.by_id("m").rect.h, p.by_id("a").rect.h)
    };
    for css in ["", "height: 90px"] {
        let (columns, text) = height(css);
        assert!(text > 40.0 && close(columns, text), "{columns} for {text}");
    }
}
