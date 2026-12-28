//! The lines in a box's gaps: changes to them, and to what moves the gaps, draw as a fresh frame does.

use super::*;

const PAGE: &str = r#"<html><head><style>
    body { margin: 0; font-size: 16px; line-height: 20px; color: #000 }
    #g { display: grid; grid-template-columns: auto auto 60px; gap: 10px; width: 260px; height: 200px;
         align-items: start; justify-items: start; align-content: start; column-rule: 2px solid #00f; row-rule: 4px solid #0a0 }
    #f { display: flex; flex-wrap: wrap; gap: 12px 8px; width: 200px; height: 140px; align-items: start;
         align-content: start; column-rule: 2px solid #00f; row-rule: 4px solid #0a0 }
    #f > div { flex: none; width: 60px }
    .off #g, .off #f { column-rule-style: none; row-rule-style: none }
    .red #g, .red #f { column-rule-color: #f00 }
    .current #g, .current #f { row-rule-color: currentColor; color: #808 }
    .lists #g, .lists #f { column-rule: 2px solid red, 6px double blue; row-rule-width: repeat(auto, 1px, 5px) }
    .breaks #g, .breaks #f { rule-break: intersection; rule-inset: 3px }
    .none #g { rule-break: none }
    .join #g, .join #f { rule-break: intersection; rule-inset: overlap-join }
    .over #g { rule-overlap: column-over-row }
    .beside #g { rule-visibility-items: between }
    .span #b { grid-column: span 2 }
    .down #b { grid-row: span 2 }
    .gap #g, .gap #f { gap: 20px }
    .rtl #g, .rtl #f { direction: rtl }
    .up #g, .up #f { writing-mode: vertical-rl }
    .column #f { flex-direction: column }
    .back #f { flex-flow: row-reverse wrap-reverse }
    .hidden #g, .hidden #f { visibility: hidden }
    .tight #g { overflow: auto; height: 30px }
</style></head><body>
    <div id="g"><div id="a">a</div><div id="b">b</div><div>c</div><div>d</div><div id="e">e</div></div>
    <div id="f"><div id="h">h</div><div>i</div><div>j</div><div>k</div><div>l</div></div>
</body></html>"#;

fn page() -> (Document, NodeId) {
    let mut doc = Document::from_html("gaps.html", PAGE);
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let g = doc.element_by_id("g").unwrap();
    let body = doc.tree().node(g).parent().unwrap();
    (doc, body)
}

/// How many borders are drawn: every line is one, or two when it's double.
fn lines(doc: &Document) -> usize {
    let cmds = &doc.current().unwrap().display_list.cmds;
    cmds.iter().filter(|c| matches!(c, Cmd::Border { .. })).count()
}

#[test]
fn changes_to_the_lines_draw_as_a_fresh_frame_does() {
    let (mut doc, body) = page();
    let shown = lines(&doc);
    assert!(shown > 0);
    for name in [
        "off", "red", "current", "lists", "breaks", "none", "join", "over", "beside", "span", "down", "gap", "rtl",
        "up", "column", "back", "hidden", "tight",
    ] {
        step(&mut doc, |d| assert!(d.set_class(body, name, true).changed()));
        step(&mut doc, |d| assert!(d.set_class(body, name, false).changed()));
    }
    assert_eq!(lines(&doc), shown);
    step(&mut doc, |d| assert!(d.set_class(body, "off", true).changed()));
    assert_eq!(lines(&doc), 0);
}

#[test]
fn lines_follow_gaps_that_text_moves() {
    let (mut doc, _) = page();
    for id in ["a", "b", "e", "h"] {
        let n = doc.element_by_id(id).unwrap();
        let text = doc.tree().children(n).next().unwrap();
        // Taller, then wider, in boxes that stay as big as they are.
        for to in ["two lines that wrap onto the next one", "wider words", "x", id] {
            step(&mut doc, |d| _ = d.set_text(text, to));
        }
    }
}

#[test]
fn lines_scroll_with_what_is_between_them() {
    let (mut doc, body) = page();
    step(&mut doc, |d| assert!(d.set_class(body, "tight", true).changed()));
    let g = doc.element_by_id("g").unwrap();
    // The line between the two rows, where it's drawn on the page.
    let row = |doc: &Document| {
        let mut at = vec![(0.0, 0.0)];
        let mut found = Vec::new();
        for c in &doc.current().unwrap().display_list.cmds {
            match c {
                Cmd::PushTransform([.., x, y]) => {
                    let (ox, oy) = *at.last().unwrap();
                    at.push((ox + x, oy + y));
                }
                Cmd::PopTransform => _ = at.pop(),
                Cmd::Border { outer, widths, .. } if widths[0] == 4.0 => {
                    found.push(outer.rect.y + at.last().unwrap().1);
                }
                _ => {}
            }
        }
        found[0]
    };
    let was = row(&doc);
    step(&mut doc, |d| _ = d.scroll_to(g, (0.0, 0.0)));
    step(&mut doc, |d| _ = d.scroll_by(g, (0.0, 6.0)));
    let moved = doc.scroll_offset(g).1;
    assert!(moved > 0.0, "nothing to scroll");
    assert_eq!(row(&doc), was - moved);
}

#[test]
fn grids_that_grow_past_the_most_lines_draw_as_a_fresh_frame_does() {
    let grid = r#"<div class="g"><b>a</b><b class="far">b</b></div>"#;
    let html = format!(
        r#"<html><head><style>
            body {{ margin: 0 }} .g {{ display: grid; gap: 1px; rule: 1px solid #00f; height: 60px; overflow: hidden }}
            .far {{ grid-area: 300 / 300 }}
            .more .far {{ grid-area: 400 / 400 }}
            .huge .far {{ grid-area: 30000 / 30000 }}
        </style></head><body><i id="i"></i>{grid}{grid}</body></html>"#
    );
    let mut doc = Document::from_html("gaps.html", &html);
    doc.update(viewport());
    let g = doc.element_by_id("i").unwrap();
    let body = doc.tree().node(g).parent().unwrap();
    let left_out = |doc: &mut Document| {
        let found = doc.frame(viewport()).diagnostics;
        assert!(found.iter().all(|d| d.code == "too-many-lines"), "{found:?}");
        found.len()
    };
    assert_eq!((left_out(&mut doc), lines(&doc)), (0, 4 * 299));
    for (name, without, drawn) in [("more", 1, 2 * 399), ("huge", 2, 0)] {
        step(&mut doc, |d| assert!(d.set_class(body, name, true).changed()));
        assert_eq!((left_out(&mut doc), lines(&doc)), (without, drawn), "{name}");
        step(&mut doc, |d| assert!(d.set_class(body, name, false).changed()));
        assert_eq!((left_out(&mut doc), lines(&doc)), (0, 4 * 299));
    }
}
