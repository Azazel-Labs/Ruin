//! Live tables: whatever changes in one, cells, rows, columns, captions, spans or the borders they share, it's laid out
//! and drawn as a fresh one is.

use super::*;

const STYLE: &str = "body { margin: 0; font-size: 14px } td, th { padding: 2px 4px }
    .collapse { border-collapse: collapse } .collapse td, .collapse th { border: 1px solid #888 }
    .loose { border-spacing: 6px 3px } .fixed { table-layout: fixed; width: 300px } .wide { width: 260px }
    .tall { height: 120px } .under { caption-side: bottom } .thick { border: 5px solid red !important }
    .dash { border-bottom: 3px dashed blue !important } .hidden { border-style: hidden !important }
    .red { background: #fcc } .blue { color: blue; border-color: #00f !important } .big { font-size: 22px }
    .middle { vertical-align: middle } .bottom { vertical-align: bottom } .base { vertical-align: baseline }
    .gone { visibility: collapse } .shown { visibility: visible } .none { display: none } .block { display: block } .row { display: table-row }
    .cell { display: table-cell } .noempty { empty-cells: hide } .rel { position: relative; top: 2px }
    .clip { overflow: hidden } .faded { opacity: 0.5 } .half { width: 50% } .padded { padding: 9px }
    .outlined { outline: 2px solid green } .rtl { direction: rtl } .abs { position: absolute } .float { float: left }
    .fill { background: linear-gradient(red, blue) } .turned { writing-mode: vertical-rl } .sized { contain: size }
    .round { border-radius: 8px } .stands { text-orientation: upright } .columns { columns: 2; width: 300px }
    .column { display: table-column } .held { contain: paint } .spaced::before { content: ' ' }";

fn page(body: &str) -> String {
    format!("<html><head><style>{STYLE}</style></head><body><p>Above</p>{body}<p>Below</p></body></html>")
}

const PAGES: [&str; 8] = [
    "<table><caption>What it's about</caption><colgroup><col><col class='red'><col></colgroup><thead><tr><th>One</th>\
     <th>Two</th><th>Three</th></tr></thead><tbody><tr><td>a</td><td>some more words</td><td></td></tr><tr>\
     <td rowspan='2'>b</td><td colspan='2'>c d e f</td></tr><tr><td>g</td><td>h</td></tr></tbody></table>",
    "<table class='collapse'><tr><td>1</td><td class='dash'>22</td></tr><tr class='red'><td>333</td><td>4444</td></tr>\
     <tr><td colspan='2'>5</td></tr></table>",
    "<div class='cell'>loose <b>cell</b></div><div class='cell'>and its neighbor</div><p>text <span>in <i class='cell'>\
     a</i><i class='cell'>table</i> of its own</span> goes on</p>",
    "<table class='loose wide tall'><tr><td><table class='collapse'><tr><td>in</td><td>side</td></tr></table></td>\
     <td><p>one</p><p>two</p></td></tr><tr><td class='bottom'>x</td><td class='base'>y <b class='big'>z</b></td></tr>\
     </table>",
    "<table class='fixed collapse'><col class='half'><tr><td><div>a</div></td><td>b</td><td>c</td></tr>loose words<tr>\
     <td>d</td></tr></table>",
    "<div class='columns'><p>some words before</p><table class='collapse'><tr><td>a</td><td class='turned tall'>b c</td></tr>\
     <tr class='red'><td>d</td><td>e</td></tr></table><p>and some after</p></div><table class='turned'><tr class='red'><td>f\
     </td><td>g h</td></tr><tr><td colspan='2'>i</td></tr></table>",
    "<table class='held'><caption>Its name</caption><tr><td>a</td><td>b</td></tr></table>\
     <div><div class='row'><div class='cell'>c</div><div class='cell'>d</div></div><div class='column red'></div>\
     <div class='column fill'></div></div>",
    "<table class='collapse'><tr class='spaced'><td>a</td></tr><tr><td>b</td><i></i><td>c</td><i> </i></tr></table>",
];

const CLASSES: [&str; 42] = [
    "collapse", "loose", "fixed", "wide", "tall", "under", "thick", "dash", "hidden", "red", "blue", "big", "middle",
    "bottom", "base", "gone", "none", "block", "row", "cell", "noempty", "rel", "clip", "faded", "half", "padded",
    "outlined", "rtl", "abs", "float", "fill", "red", "blue", "shown", "turned", "sized", "stands", "columns", "clip",
    "round", "column", "held",
];

/// Every element in the body.
fn elements(doc: &Document) -> Vec<NodeId> {
    let body = doc.body().unwrap();
    let mut out = Vec::new();
    let mut stack = vec![body];
    while let Some(n) = stack.pop() {
        if doc.tree().element(n).is_some() {
            if n != body {
                out.push(n);
            }
            stack.extend(doc.tree().children(n));
        }
    }
    out.sort_unstable();
    out
}

/// A change to a page: what kind it is, which element it's to, and two picks for it.
#[derive(Clone, Copy, Debug)]
struct Change(usize, usize, usize, usize);

impl Change {
    /// Makes it, and says what it was.
    fn make(self, d: &mut Document) -> String {
        let Change(kind, node, a, b) = self;
        let all = elements(d);
        let Some(&node) = all.get(node % all.len().max(1)) else {
            return String::new();
        };
        let name = d.tag_name(node).unwrap_or("").to_owned();
        let mut attr = |name: &str, value: &str| {
            d.set_attr(node, name, Some(value));
            format!("{name}={value}")
        };
        let what = match kind {
            0 => attr("colspan", ["1", "2", "3", "4"][b]),
            1 => attr("rowspan", ["0", "1", "2", "3"][b]),
            2 => {
                let kid = d.tree().children(node).find(|&c| d.tree().element(c).is_none());
                let text = ["", "x", "quite a few more words", "  "][b];
                if let Some(t) = kid {
                    d.set_text(t, text);
                }
                format!("text {text:?}")
            }
            3 => {
                let html = [
                    "<td>new</td>",
                    "<tr><td>new</td><td>row</td></tr>",
                    "<span>some text</span>",
                    "<caption>another</caption>",
                ][b];
                let _ = d.insert_html(node, None, html);
                format!("add {html}")
            }
            4 if b < 2 => {
                let _ = d.remove(node);
                "remove".into()
            }
            5 if name == "table" => match b {
                0 => attr("cellpadding", "7"),
                1 => attr("cellspacing", "1"),
                2 => attr("border", "1"),
                _ => attr("width", "200"),
            },
            _ => {
                let on = d.set_class(node, CLASSES[a], true);
                if !on.changed() {
                    d.set_class(node, CLASSES[a], false);
                }
                format!("{}{}", if on.changed() { "+" } else { "-" }, CLASSES[a])
            }
        };
        format!("{name} {}: {what}", node.index())
    }
}

/// Makes `changes` to page `html`, each as a fresh page has it.
fn shake(html: &str, changes: &[Change]) -> Vec<String> {
    let mut doc = Document::from_html("tables.html", &page(html));
    step(&mut doc, |_| {});
    let mut done = Vec::new();
    for &c in changes {
        step(&mut doc, |d| done.push(c.make(d)));
    }
    done
}

/// The fewest of `changes` that still go wrong, in words.
fn fewest(html: &str, mut changes: Vec<Change>) -> Vec<String> {
    let fails = |changes: &[Change]| std::panic::catch_unwind(|| shake(html, changes)).is_err();
    let mut k = 0;
    while k < changes.len() {
        let mut fewer = changes.clone();
        fewer.remove(k);
        if fails(&fewer) {
            changes = fewer;
        } else {
            k += 1;
        }
    }
    let mut doc = Document::from_html("tables.html", &page(html));
    doc.update(viewport());
    changes
        .iter()
        .map(|c| {
            let what = c.make(&mut doc);
            doc.update(viewport());
            what
        })
        .collect()
}

#[test]
fn changes_to_tables_are_as_fresh_pages_have_them() {
    let mut wrong = Vec::new();
    for (i, html) in PAGES.iter().enumerate() {
        for seed in 0..std::env::var("RUIN_TABLES").map_or(6, |v| v.parse().unwrap()) {
            let mut state = (seed * 10 + i as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
            let mut pick = |n: usize| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                (state >> 33) as usize % n
            };
            let changes: Vec<Change> = (0..25)
                .map(|_| Change(pick(12), pick(1000), pick(CLASSES.len()), pick(4)))
                .collect();
            if std::panic::catch_unwind(|| shake(html, &changes)).is_err() {
                wrong.push(format!("page {i}, seed {seed}: {:?}", fewest(html, changes)));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// `overflow` on a table is its grid's: its captions aren't cut, and what goes past the grid is, at its corners.
#[test]
fn a_table_that_clips_leaves_its_caption_alone() {
    let html = "<html><body><table id='t' style='overflow: hidden; border-radius: 8px; border-spacing: 0'>\
        <caption id='c'><div style='height: 5px'>Taller than its box</div></caption>\
        <tr><td style='padding: 0'><div style='width: 40px; height: 30px; white-space: nowrap'>wider than its cell</div>\
        </td></tr></table></body></html>";
    let mut doc = Document::from_html("tables.html", html);
    step(&mut doc, |_| {});
    let frame = doc.current().unwrap();
    let rect = |id| (frame.layout.box_of(doc.element_by_id(id).unwrap())).unwrap().rect;
    let (table, caption) = (rect("t"), rect("c"));
    let mut open: Vec<RRect> = Vec::new();
    let mut texts = Vec::new();
    for cmd in &frame.display_list.cmds {
        match cmd {
            Cmd::PushClip(r) => open.push(*r),
            Cmd::PopClip => _ = open.pop(),
            Cmd::Glyphs { .. } => texts.push(open.last().copied()),
            _ => {}
        }
    }
    assert_eq!(texts.len(), 2, "{texts:?}");
    assert!(texts[0].is_none(), "the caption is cut to {:?}", texts[0]);
    let cut = texts[1].expect("the cell isn't cut");
    assert_eq!(cut.rect.h, table.h - caption.h);
    assert_eq!(cut.radii, [8.0; 4]);
}

/// A column shows its background and nothing else of its own: the outline is the cell's, not the columns'.
#[test]
fn a_column_has_no_outline() {
    let outlines = |on: &str| {
        let html = format!(
            "<html><head><style>{on} {{ outline: 2px solid green }}</style></head><body><table><colgroup><col></colgroup>\
             <tr><td>cell</td></tr></table></body></html>"
        );
        let mut doc = Document::from_html("tables.html", &html);
        step(&mut doc, |_| {});
        let cmds = &doc.current().unwrap().display_list.cmds;
        cmds.iter().filter(|c| matches!(c, Cmd::Border { .. })).count()
    };
    assert_eq!(["col", "colgroup", "td"].map(outlines), [0, 0, 1]);
}

/// `contain: paint` on a table is all of its box's, its captions with it.
#[test]
fn a_table_that_contains_its_paint_cuts_its_caption_too() {
    let html = "<html><body><table id='t' style='contain: paint; width: 40px; table-layout: fixed'><caption style='width: 40px; \
        white-space: nowrap'>Wider than its table is</caption></table></body></html>";
    let mut doc = Document::from_html("tables.html", html);
    step(&mut doc, |_| {});
    let frame = doc.current().unwrap();
    let table = frame.layout.box_of(doc.element_by_id("t").unwrap()).unwrap().rect;
    let clip = frame.display_list.cmds.iter().find_map(|c| match c {
        Cmd::PushClip(r) => Some(r.rect),
        _ => None,
    });
    assert_eq!(clip.map(|c| (c.w, c.h)), Some((40.0, table.h)));
}

/// A column's background is under its cells' text, wherever the column is among the rows.
#[test]
fn a_column_after_the_rows_is_drawn_under_them() {
    let html = "<html><head><style>div > div { display: table-row } i { display: table-cell } \
        div > b { display: table-column; background: yellow }</style></head><body><div style='display: table'><div><i>one</i>\
        </div><b></b></div></body></html>";
    let mut doc = Document::from_html("tables.html", html);
    step(&mut doc, |_| {});
    let cmds = &doc.current().unwrap().display_list.cmds;
    let fill = cmds.iter().position(|c| matches!(c, Cmd::Fill { .. })).unwrap();
    let text = cmds.iter().position(|c| matches!(c, Cmd::Glyphs { .. })).unwrap();
    assert!(fill < text);
}
