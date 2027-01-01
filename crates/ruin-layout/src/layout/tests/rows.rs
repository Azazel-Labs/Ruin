//! Plain rows and columns of items laid out the short way against the whole algorithm (see
//! `flow::compute::flexbox::plain`).

use super::*;
use crate::flow::compute::flexbox::plain::{PLAIN_COLUMNS, PLAIN_ROWS, THE_LONG_WAY};

/// `html` styled by `css` and laid out at `width` the short way, then the long one, and how many rows and columns were
/// plain.
fn both_ways(html: &str, css: &str, width: f32, engine: &mut TextEngine) -> ([LayoutResult; 2], [usize; 2]) {
    let viewport = fixed(width, 500.0);
    let (tree, atoms, styles) = styled(html, css, viewport);
    PLAIN_ROWS.set(0);
    PLAIN_COLUMNS.set(0);
    let mut lay_out = |long| {
        THE_LONG_WAY.set(long);
        let laid = Layouter::default().layout(&tree, &atoms, &styles, engine, viewport, None);
        THE_LONG_WAY.set(false);
        laid
    };
    let short = lay_out(false);
    let plain = [PLAIN_ROWS.get(), PLAIN_COLUMNS.get()];
    let long = lay_out(true);
    assert_eq!([PLAIN_ROWS.get(), PLAIN_COLUMNS.get()], plain, "the long way is long");
    ([short, long], plain)
}

/// Asserts that `a` and `b` are the same to the bit.
fn assert_just_as(a: &LayoutResult, b: &LayoutResult, what: &str) {
    assert_same_layout(a, b, what);
    for (x, y) in a.boxes.iter().zip(&b.boxes) {
        assert_eq!(x.rect, y.rect, "{what}: {:?}", x.node);
    }
    for (x, y) in a.texts.iter().zip(&b.texts) {
        assert_eq!(x.rect, y.rect, "{what}: {:?}", x.content.text);
    }
}

const ROWS: &str = r#"<div class="list">
    <div class="row"><span class="a">Row 12</span><span class="b">0.37</span></div>
    <div class="row"><span class="a">A longer name that wraps when it has to</span><b class="b">12,345</b></div>
    <div class="row"><span class="a">re&shy;gion&shy;al i&shy;i</span></div>
    <div class="row"><i class="icon"></i><div class="a"><p>Title</p><p class="sub">and what's under it</p></div>
        <button class="b">Open</button></div>
    <div class="row"><div class="a row"><span>in</span><span class="b">a row</span></div><span class="b">out</span></div>
    <div class="row">text by itself <em class="b">and with</em> <span class="pin">x</span></div>
    <div class="row"><div class="a"><span class="pin">y</span>held</div><div class="b"></div></div>
</div>
<div class="line"><div class="row"><span class="a">one</span><span class="b">two</span></div> beside text</div>
<div class="beside"><div class="row"><span class="a">one</span><span class="b">two</span></div><p>as tall<br>as this</p></div>"#;

const BASE: &str = ".row { display: flex; padding: 2px 8.3px; border-bottom: 1px solid }
    .icon { width: 13.7px; height: 9px } p { margin: 0 } .sub { font-size: 11px }
    .beside { display: flex; align-items: baseline }";

const ITEMS: &[&str] = &[
    "",
    ".b { flex-grow: 1 }",
    ".a { flex: 1 } .b { margin-left: 6px }",
    ".a { flex: 1 1 auto } .b { flex: 2 1 auto }",
    ".a { flex-grow: 0.3 } .b { flex: none }",
    ".a { flex: 0 0 60px }",
    ".a { width: 70.3px; padding: 1px 2px } .b { height: 30px }",
    ".a { width: 70px; box-sizing: content-box; padding: 3px; border: 1px solid }",
    ".a { width: 1px; padding: 0 5px; flex-grow: 1 }",
    ".a { overflow: hidden; white-space: nowrap; text-overflow: ellipsis }",
    ".a { overflow: hidden; flex-grow: 1 }",
    ".b { overflow: scroll }",
    ".a { min-width: 0 } .b { min-width: 80px }",
    ".b { max-width: 20px; max-height: 5px }",
    ".b { margin-left: auto }",
    ".b { margin: auto }",
    ".b { margin: -3px 4px 5px -2px }",
    ".b { margin: 2% }",
    ".b { align-self: center } .a { align-self: flex-end }",
    ".b { align-self: stretch; height: auto } .a { align-self: self-end }",
    ".b { align-self: baseline } .a { align-self: baseline; font-size: 20px }",
    ".b { align-self: last baseline } .a { align-self: last baseline; font-size: 20px }",
    ".b { order: -1 }",
    ".b { position: relative }",
    ".b { position: relative; left: 4px; bottom: 2px }",
    ".b { position: absolute }",
    ".pin { position: absolute } .a { position: relative }",
    ".pin { position: absolute; top: 1px }",
    ".b { display: none }",
    ".b { display: grid; grid-template-columns: 1fr 1fr }",
    ".a { aspect-ratio: 2; height: 12px }",
    ".b { height: 100% }",
    ".b { width: 30% }",
    ".b { width: min-content } .a { width: max-content }",
    ".b { padding: 4%; border: 1px solid }",
    ".b { letter-spacing: -4px }",
    ".b { float: left; clear: both }",
    ".b { min-height: 40.3px } .a { min-height: 3px }",
    ".b { min-height: 30px; flex-grow: 1 } .a { flex-shrink: 0 }",
    ".b { min-height: 30px; margin: -4px 1px } .a { min-height: 9px; margin: -2px 0; overflow: hidden }",
    ".b { min-height: 20px; box-sizing: content-box; padding: 3px } .a { min-height: 20px; height: 7px; padding: 4px }",
    ".b { min-height: 10%; max-height: 50% }",
    ".b { min-height: 0; padding: 2.3px; flex-shrink: 0 } .a { min-height: 0; height: 1px; padding: 2.7px }",
    ".b { width: fit-content; padding: 0 3px } .a { width: fit-content; align-self: center }",
    ".b { height: 20.7px; flex-grow: 2 } .a { height: 3px; overflow: hidden }",
];

/// Lays [`ROWS`] out both ways with each of `boxes` as the style of a row and each of [`ITEMS`], and gives how many were
/// plain rows and plain columns.
fn compare(boxes: &[&str]) -> [usize; 2] {
    let mut engine = TextEngine::new();
    let mut plain = [0; 2];
    // Each row's style with each item's at one width, and those that have a style by themselves at every width.
    for (i, row) in boxes.iter().enumerate() {
        for (j, item) in ITEMS.iter().enumerate() {
            for (k, width) in [420.0, 163.7, 60.0].into_iter().enumerate() {
                if i > 0 && j > 0 && (i * 7 + j) % 9 != k {
                    continue;
                }
                let css = format!("{BASE} .row {{ {row} }} {item}");
                let what = format!("{row:?} {item:?} at {width}");
                let ([short, long], n) = both_ways(ROWS, &css, width, &mut engine);
                assert_just_as(&short, &long, &what);
                plain[0] += n[0];
                plain[1] += n[1];
            }
        }
    }
    plain
}

/// A row comes out as the whole algorithm lays it out, whatever its style and its items' styles have, whether that's a
/// plain row's or not.
#[test]
fn a_plain_row_lays_out_as_the_whole_algorithm_has_it() {
    let rows = [
        "",
        "justify-content: space-between",
        "justify-content: space-around; gap: 3.3px",
        "justify-content: space-evenly",
        "justify-content: center; gap: 7px 5px",
        "justify-content: flex-end; align-items: center",
        "justify-content: right; align-items: flex-end",
        "align-items: start; height: 41.3px",
        "height: 41.3px; box-sizing: content-box",
        "height: 1px; align-items: center",
        "align-items: safe center; height: 5px",
        "align-items: baseline",
        "align-items: last baseline",
        "align-content: center; height: 60px",
        "align-content: flex-start; height: 60px",
        "min-height: 50px",
        "max-height: 12px",
        "min-width: 300px",
        "max-width: 90px",
        "width: 50%",
        "width: 200px; height: 50%",
        "width: max-content",
        "width: min-content",
        "aspect-ratio: 4",
        "flex-direction: row-reverse",
        "flex-direction: column",
        "flex-wrap: wrap",
        "flex-wrap: wrap-reverse; gap: 4px",
        "direction: rtl",
        "gap: 5%",
        "padding: 3% 1px",
        "overflow: hidden",
        "overflow: scroll",
        "contain: layout",
        "position: relative; top: 3px",
        "position: absolute",
        "display: inline-flex",
        "writing-mode: vertical-rl",
        "margin: 3px auto; width: 120px",
        "font-size: 7.3px; border: 0.7px solid",
    ];
    let [plain, _] = compare(&rows);
    assert!(plain > 1000, "{plain} rows laid out the short way");
}

/// So does a column.
#[test]
fn a_plain_column_lays_out_as_the_whole_algorithm_has_it() {
    let columns = [
        "",
        "align-items: flex-start; gap: 4px",
        "align-items: center; gap: 3.3px 1px; padding: 8px; border: 1px solid",
        "align-items: flex-end; height: 141.3px",
        "align-items: start; justify-content: center; height: 141.3px; gap: 1.7px",
        "justify-content: space-between; height: 200px",
        "justify-content: space-around; height: 200px; box-sizing: content-box",
        "justify-content: space-evenly; height: 9px",
        "justify-content: flex-end; min-height: 100px",
        "align-items: safe center",
        "align-items: baseline",
        "align-items: last baseline",
        "align-content: center",
        "align-content: flex-end; height: 160px; align-items: center",
        "max-height: 30px",
        "min-width: 300px",
        "max-width: 90px",
        "width: 50%; height: 50%",
        "width: max-content",
        "width: min-content; gap: 0.3px",
        "width: 1px; padding: 2px 5px",
        "aspect-ratio: 4",
        "flex-direction: column-reverse",
        "flex-wrap: wrap; height: 40px",
        "flex-wrap: wrap",
        "direction: rtl",
        "gap: 5%",
        "padding: 3% 1px",
        "overflow: hidden",
        "overflow: scroll",
        "overflow: hidden; height: 30px",
        "contain: layout",
        "position: relative; top: 3px",
        "position: absolute",
        "position: absolute; inset: 3px",
        "display: inline-flex; gap: 2px",
        "writing-mode: vertical-rl",
        "margin: 3px auto; width: 120px",
        "font-size: 7.3px; border: 0.7px solid; gap: 1.1px",
        "flex: 1; line-height: 1.37",
    ]
    .map(|column| format!("flex-direction: column; {column}"));
    let [_, plain] = compare(&columns.each_ref().map(String::as_str));
    assert!(plain > 1000, "{plain} columns laid out the short way");
}

/// The rows of an ordinary list are laid out the short way: in a list that scrolls, in cards, and in one another.
#[test]
fn the_rows_of_a_list_are_plain() {
    let mut engine = TextEngine::new();
    let css = ".row { display: flex; justify-content: space-between; padding: 2px 8px; border-bottom: 1px solid }
        .list { height: 90px; overflow-y: scroll }";
    let html = r#"<div class="list">
        <div class="row"><span>Row 1</span><span>0.37</span></div>
        <div class="row"><span>Row 2</span><span>0.74</span></div></div>
        <div class="row"><div class="row"><span>in</span></div><span>out</span></div>"#;
    let (_, [plain, _]) = both_ways(html, css, 400.0, &mut engine);
    assert!(plain >= 4, "{plain}");
}

/// So are cards that stack a few texts and a button, in a grid.
#[test]
fn the_columns_of_cards_are_plain() {
    let mut engine = TextEngine::new();
    let css = ".cards { display: grid; grid-template-columns: repeat(2, 1fr); gap: 3.7px }
        .card { display: flex; flex-direction: column; align-items: flex-start; gap: 4px; padding: 8.3px;
            border: 1px solid }
        .card * { padding: 2px 0; margin: 0 } button { min-height: 24px; box-sizing: border-box }";
    let card = "<div class='card'><p>A title</p><p>and what's under it</p><button>Open</button></div>";
    let html = format!("<div class='cards'>{}</div>", card.repeat(4));
    for width in [400.0, 401.0, 403.3, 210.0] {
        let ([short, long], [_, plain]) = both_ways(&html, css, width, &mut engine);
        assert_just_as(&short, &long, "cards");
        assert!(plain >= 4, "{plain}");
    }
}

#[test]
fn normal_self_alignment_stretches_a_flex_item_in_a_centered_row() {
    let p = page(
        r#"<div id="row"><div id="a"></div><div id="b"></div></div>"#,
        "body { margin: 0 } #row { display: flex; align-items: center; height: 50px }
         #row > div { width: 20px } #a { align-self: auto } #b { align-self: normal }",
        fixed(100.0, 100.0),
    );
    assert_eq!(p.by_id("a").rect, Rect::new(0.0, 25.0, 20.0, 0.0));
    assert_eq!(p.by_id("b").rect, Rect::new(20.0, 0.0, 20.0, 50.0));
}
