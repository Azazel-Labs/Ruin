//! How far a box scrolls: its end padding comes after what's in its flow, last margins with it, but not after what only
//! overflows that (<https://drafts.csswg.org/css-overflow-3/#scrollable>).

use super::*;

/// A document with the font Ahem, whose letters are squares.
fn ahem(html: &str) -> Document {
    let mut doc = Document::from_html("ends.html", html);
    assert!(doc.add_font(
        "Ahem",
        include_bytes!("../../../../../conform/fonts/Ahem.ttf").to_vec(),
        Default::default()
    ));
    step(&mut doc, |_| {});
    doc
}

/// A scroller 100 by 100 with 10 of padding, with `style` and `content`.
fn scroller(style: &str, content: &str) -> Document {
    ahem(&format!(
        "<style>#a {{ font: 10px/20px Ahem; width: 100px; height: 100px; padding: 10px;
        overflow: auto; scrollbar-width: none; position: relative }} .more {{ margin: 0 33px 44px 0 }}
        .up {{ position: relative; top: -20px }} .pad {{ padding-bottom: 35px }} .gone {{ display: none }}</style>
        <div id='a' style='{style}'>{content}</div>"
    ))
}

fn range(doc: &Document) -> (f32, f32) {
    doc.scroll_range(doc.element_by_id("a").unwrap()).unwrap()
}

/// Each with how far Chrome 159 scrolls it, across and down (`one_axis` only down: it scrolls no further than a script
/// takes it across).
#[rustfmt::skip]
const CASES: &[(&str, &str, &str, (f32, f32))] = &[
    ("row_mr", "", "<div style='width:150px;height:10px;margin-right:20px'></div>", (70.0, 0.0)),
    ("mb_mixed", "", "<div style='height:150px;margin-bottom:30px'><div style='height:150px;margin-bottom:-10px'></div></div>", (0.0, 80.0)),
    ("auto_mixed", "", "<div style='margin-bottom:-10px'><div style='height:150px;margin-bottom:30px'></div></div>", (0.0, 70.0)),
    ("through", "", "<div style='height:150px;margin-bottom:10px'></div><div style='margin:40px 0'></div>", (0.0, 90.0)),
    ("nested_overflow", "", "<div style='height:50px'><div style='height:150px;margin-bottom:30px'></div></div>", (0.0, 40.0)),
    ("nested_bfc", "", "<div style='height:50px;display:flow-root'><div style='height:150px;margin-bottom:30px'></div></div>", (0.0, 40.0)),
    ("float", "", "<div style='float:left;width:150px;height:150px;margin:0 20px 20px 0'></div>", (70.0, 70.0)),
    ("float_nested", "", "<div><div style='float:left;width:150px;height:150px;margin:0 20px 20px 0'></div></div>", (40.0, 40.0)),
    ("text_wide", "", "xxxxxxxxxxxxxxx", (50.0, 0.0)),
    ("text_wide_nowrap", "white-space:nowrap;", "xxxxx xxxxx xxxxx", (70.0, 0.0)),
    ("text_nested", "", "<div>xxxxxxxxxxxxxxx</div>", (40.0, 0.0)),
    ("inline_block", "", "<span style='display:inline-block;width:150px;height:150px;margin:0 20px 20px 0'></span>", (70.0, 77.0)),
    ("inline_span_mr", "", "<span style='margin-right:20px;padding-right:10px'>xxxxxxxxxxxxxxx</span>", (80.0, 0.0)),
    ("rel_up", "", "<div style='position:relative;top:-50px;height:150px'></div>", (0.0, 50.0)),
    ("rel_down", "", "<div style='position:relative;top:50px;left:50px;height:60px;width:100px'></div>", (40.0, 0.0)),
    ("flex_grow", "display:flex;", "<div style='flex:none;width:150px;height:150px;margin:0 20px 20px 0'></div>", (70.0, 70.0)),
    ("flex_wrap", "display:flex;flex-wrap:wrap;", "<div style='width:60px;height:80px;margin:0 20px 20px 0'></div><div style='width:60px;height:80px;margin:0 20px 20px 0'></div>", (0.0, 100.0)),
    ("flex_jc_center", "display:flex;justify-content:center;", "<div style='flex:none;width:150px;height:10px'></div>", (25.0, 0.0)),
    ("grid_tracks", "display:grid;grid-template:150px/150px;", "<div style='width:10px;height:10px'></div>", (50.0, 50.0)),
    ("grid_empty", "display:grid;grid-template:150px/150px;", "", (50.0, 50.0)),
    ("grid_item_over", "display:grid;grid-template:50px/50px;", "<div style='width:150px;height:150px;margin:0 20px 20px 0'></div>", (40.0, 40.0)),
    ("grid_gap", "display:grid;grid-template:80px 80px/80px 80px;gap:10px;", "<div></div>", (70.0, 70.0)),
    ("grid_rel", "display:grid;", "<div style='position:relative;top:50px;height:60px'></div>", (0.0, 0.0)),
    ("table", "", "<table style='margin-bottom:20px;border-spacing:0'><tr><td style='padding:0;height:150px;width:150px'></td></tr></table>", (0.0, 70.0)),
    ("absolute", "", "<div style='position:absolute;left:0;top:150px;width:20px;height:20px'></div>", (0.0, 50.0)),
    ("absolute_within", "", "<div style='position:absolute;left:0;top:100px;width:20px;height:20px'></div>", (0.0, 0.0)),
    ("out_of_a_child", "", "<div style='height:20px'><div style='width:150px;height:150px'></div></div>", (40.0, 40.0)),
    ("one_axis", "overflow:hidden auto;", "<div style='width:150px;height:150px;margin:0 20px 20px 0'></div>", (0.0, 70.0)),
    ("mr_small", "", "<div style='width:95px;height:10px;margin-right:20px'></div>", (15.0, 0.0)),
    ("mr_auto_w", "", "<div style='height:10px;margin-right:-20px'></div>", (10.0, 0.0)),
    ("vlr", "writing-mode:vertical-lr;", "<div style='width:150px;margin-right:20px'></div>", (70.0, 0.0)),
    ("vlr_nest", "writing-mode:vertical-lr;", "<div><div style='width:150px;margin-right:20px'></div></div>", (70.0, 0.0)),
    ("text_end_lines", "", "xx<br>xx<br>xx<br>xx<br>xx<br>xx<br>xx", (0.0, 40.0)),
    ("text_line_height", "line-height:5px;", "<div>xx</div><div style='font-size:60px'>x</div>", (0.0, 0.0)),
    ("padding_child", "", "<div style='height:150px;padding-bottom:20px'><div style='margin-bottom:30px;height:150px'></div></div>", (0.0, 70.0)),
    ("sticky", "", "<div style='height:150px'></div><div style='position:sticky;bottom:0;height:20px;margin-bottom:10px'></div>", (0.0, 80.0)),
    ("contents", "", "<div style='display:contents'><div style='height:150px;margin-bottom:20px'></div></div>", (0.0, 70.0)),
    ("minh_child", "", "<div style='min-height:150px'><div style='height:20px;margin-bottom:30px'></div></div>", (0.0, 50.0)),
    ("small_mb", "", "<div style='height:95px;margin-bottom:20px'></div>", (0.0, 15.0)),
    ("mb_exact", "", "<div style='height:100px;margin-bottom:-5px'></div>", (0.0, 0.0)),
    ("hidden_inside", "", "<div style='height:50px;overflow:hidden'><div style='height:150px;margin-bottom:30px'></div></div>", (0.0, 0.0)),
    ("gridlanes_flexcol", "display:flex;flex-direction:column;", "<div style='flex:none;height:150px;width:150px;margin:0 20px 20px 0'></div>", (70.0, 70.0)),
];

#[test]
fn the_end_padding_comes_after_what_is_in_the_flow() {
    let wrong: Vec<String> = CASES
        .iter()
        .filter_map(|&(name, style, content, right)| {
            let got = range(&scroller(style, content));
            (got != right).then(|| format!("{name}: {got:?}, not {right:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// With scrollbars that take room, each with how far Chrome 159 scrolls it: what's in it clears the bars, whether it's
/// in its flow or not.
#[rustfmt::skip]
const BARS: &[(&str, &str, &str, (f32, f32))] = &[
    ("absolute", "", BIG, (45.0, 45.0)),
    ("absolute_one_bar", "overflow-x:hidden;", BIG, (0.0, 30.0)),
    ("absolute_within", "", "<div style='position:absolute;left:0;top:0;width:104px;height:104px'></div>", (0.0, 0.0)),
    ("absolute_under", "", "<div style='position:absolute;left:0;top:0;width:110px;height:110px'></div>", (5.0, 5.0)),
    ("out_of_a_child", "", "<div style='height:20px;width:20px'><div style='width:150px;height:150px'></div></div>", (55.0, 55.0)),
    ("in_flow", "", "<div style='width:150px;height:150px'></div>", (65.0, 65.0)),
    ("in_flex", "display:flex;", "<div style='flex:none;width:150px;height:150px'></div>", (65.0, 65.0)),
    ("rtl", "direction:rtl;", "<div style='position:absolute;right:0;top:0;width:20px;height:150px'></div>", (0.0, 45.0)),
    ("both", "scrollbar-gutter:stable both-edges;", BIG, (60.0, 45.0)),
    ("vertical_lr", "writing-mode:vertical-lr;", BIG, (45.0, 45.0)),
    ("vertical_rl", "writing-mode:vertical-rl;", "<div style='position:absolute;right:0;top:0;width:20px;height:150px'></div>", (0.0, 45.0)),
    ("columns", "columns:2;column-gap:0;column-fill:auto;line-height:20px;", "xx<br>xx<br>xx<br>xx<br>xx<br>xx<br>xx<br>xx<br>xx<br>xx<br>xx<br>xx<br>xx<br>xx<br>xx<br>xx<br>xx<br>xx<br>xx<br>xx", (127.5, 0.0)),
    ("no_bars", "scrollbar-width:none;", BIG, (30.0, 30.0)),
];
const BIG: &str = "<div style='position:absolute;left:0;top:0;width:150px;height:150px'></div>";

#[test]
fn what_is_scrolled_to_its_end_clears_the_scrollbars() {
    let mut wrong = Vec::new();
    for &(name, style, content, right) in BARS {
        let mut doc = ahem(&format!(
            "<style>#a {{ width: 100px; height: 100px; padding: 10px; overflow: scroll; position: relative }}</style>
            <div id='a' style='{style}'>{content}</div>"
        ));
        step(&mut doc, |d| d.set_scrollbar_width(15.0));
        let got = range(&doc);
        if got != right {
            wrong.push(format!("{name}: {got:?}, not {right:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// web-platform-tests' `css-overflow/scrollable-overflow-padding.html` and `scrollable-overflow-self-collapsing.html`.
#[test]
fn the_end_padding_comes_after_the_last_margin() {
    let tall = |content: &str| {
        let doc = ahem(&format!(
            "<style>#a {{ width: 100px; height: 100px; padding: 10px 5px; overflow: auto; scrollbar-width: none }}
            .t {{ height: 200px }} </style><div id='a'>{content}</div>"
        ));
        range(&doc).1 + 120.0
    };
    assert_eq!(tall("<div class='t' style='margin-bottom: 50px'></div>"), 270.0);
    assert_eq!(
        tall("<div><div class='t' style='margin-bottom: 50px'></div></div>"),
        270.0
    );
    // What's empty is at the end of the margins before it, and adds its own where that's more.
    assert_eq!(tall("<div class='t'></div><div style='margin-top: 50px'></div>"), 270.0);
    assert_eq!(
        tall("<div class='t' style='margin-bottom: 30px'></div><div style='margin: -10px 0'></div>"),
        240.0
    );
}

/// A change that only layout takes in leaves the range as a fresh document has it.
#[test]
fn ranges_follow_changes() {
    let kinds = [
        ("", "<div id='k'>{}</div>"),
        ("", "<div><div id='k'>{}</div></div>"),
        ("", "xx <span id='k'>{}</span>"),
        ("display: flex", "<div style='flex: none' id='k'>{}</div>"),
        ("display: grid", "<div id='k'>{}</div>"),
        ("display: grid; grid-template: 150px / 150px", "<div id='k'>{}</div>"),
        ("writing-mode: vertical-rl", "<div id='k'>{}</div>"),
        ("columns: 2", "<div id='k'>{}</div>"),
    ];
    let inner = "<div style='width: 150px; height: 130px' id='i'>xxxxx</div>";
    for (style, content) in kinds {
        let content = content.replace("{}", inner);
        let mut doc = scroller(style, &content);
        let first = range(&doc);
        let [a, k, i] = ["a", "k", "i"].map(|n| doc.element_by_id(n).unwrap());
        let on = [
            (k, "more"),
            (k, "up"),
            (i, "more"),
            (i, "up"),
            (k, "pad"),
            (a, "pad"),
            (i, "gone"),
        ];
        let off = [
            (a, "pad"),
            (i, "gone"),
            (i, "up"),
            (k, "more"),
            (k, "pad"),
            (i, "more"),
            (k, "up"),
        ];
        let changes = on
            .map(|(n, c)| (n, c, true))
            .into_iter()
            .chain(off.map(|(n, c)| (n, c, false)));
        for (node, class, on) in changes {
            step(&mut doc, |d| _ = d.set_class(node, class, on));
            let kept = doc.scroll_ranges.iter().find(|(n, _)| *n == a).map(|&(_, r)| r);
            let fresh = doc.frame(viewport());
            let fresh = scroll_range_in(&fresh.styles, &fresh.layout, a);
            assert_eq!(kept, fresh, "{style} {content}: {class} {on}");
        }
        assert_eq!(range(&doc), first, "{style} {content}");
    }
}
