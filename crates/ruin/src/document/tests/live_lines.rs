//! Boxes in a line of text that change how they're placed on a live page (positioned, floated or back in the line,
//! pictures and inline blocks among them, in a block or a table cell): each live frame draws what a fresh one does.

use super::*;

const PAGE: &str = r##"<html><head><style>
    body { margin: 8px; width: 300px; font-size: 16px; background: white }
    .abs { position: absolute }
    .rel { position: relative; top: 4px; left: 6px }
    .fl { float: left }
    .fr { float: right }
    .blk { display: block }
    .ib { display: inline-block; width: 20px; height: 12px; background: #0a0 }
    i { background: #c00 }
    span { background: #ccf }
    td { border: 1px solid #888 }
</style></head><body>
    <p>before <span id="x">one <i class="abs" id="xi">two</i> three</span> after</p>
    <p>a <svg id="s" width="16" height="12"><rect width="16" height="12" fill="#00c"/></svg> b
       <canvas id="c" width="14" height="10" style="background:#c80"></canvas> c <b class="ib" id="ib"></b> d</p>
    <table><tr><td id="td">cell <span id="y">in <i id="yi">it</i></span> <b class="ib" id="tib"></b></td></tr></table>
</body></html>"##;

fn page() -> Document {
    let mut doc = Document::from_html("live-lines.html", PAGE);
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc
}

/// Sets `class` on element `id` alone among the classes this test moves boxes with, then checks the live frame.
fn to(doc: &mut Document, id: &str, class: Option<&str>) {
    let el = doc.element_by_id(id).unwrap();
    step(doc, |doc| {
        for c in ["abs", "rel", "fl", "fr", "blk"] {
            doc.set_class(el, c, class == Some(c));
        }
    });
}

/// An inline element holding an absolutely positioned one, moved out of its line and back by every way there is,
/// and from one to another without going back.
#[test]
fn an_inline_element_that_changes_position_or_float_draws_as_a_fresh_frame() {
    let mut doc = page();
    for (from, then) in [
        (Some("abs"), None),
        (Some("rel"), None),
        (Some("fl"), None),
        (Some("fr"), None),
        (Some("blk"), None),
        (Some("abs"), Some("rel")),
        (Some("rel"), Some("abs")),
        (Some("fl"), Some("abs")),
        (Some("abs"), Some("fl")),
        (Some("rel"), Some("fl")),
        (Some("fl"), Some("rel")),
        (Some("fl"), Some("fr")),
    ] {
        to(&mut doc, "x", from);
        to(&mut doc, "x", then);
        to(&mut doc, "x", None);
    }
    // The one it holds, too, and both at once.
    for class in ["rel", "fl", "blk"] {
        to(&mut doc, "xi", Some(class));
        to(&mut doc, "x", Some("abs"));
        to(&mut doc, "x", Some("fl"));
        to(&mut doc, "x", None);
        to(&mut doc, "xi", Some("abs"));
    }
}

/// Pictures and an inline block in a line, each moved out of it and back the same ways.
#[test]
fn pictures_and_inline_blocks_that_change_position_or_float_draw_as_a_fresh_frame() {
    let mut doc = page();
    for id in ["s", "c", "ib"] {
        for (from, then) in [
            (Some("abs"), Some("rel")),
            (Some("rel"), Some("abs")),
            (Some("fl"), Some("abs")),
            (Some("abs"), None),
            (Some("rel"), None),
            (Some("fl"), None),
            (Some("blk"), None),
            (Some("fl"), Some("rel")),
        ] {
            to(&mut doc, id, from);
            to(&mut doc, id, then);
            to(&mut doc, id, None);
        }
    }
}

/// The same in a table cell's line.
#[test]
fn boxes_in_a_cells_line_that_change_position_or_float_draw_as_a_fresh_frame() {
    let mut doc = page();
    for id in ["y", "yi", "tib"] {
        for class in ["abs", "rel", "fl", "blk"] {
            to(&mut doc, id, Some(class));
            to(&mut doc, id, None);
        }
        to(&mut doc, id, Some("abs"));
        to(&mut doc, id, Some("rel"));
        to(&mut doc, id, Some("fl"));
        to(&mut doc, id, None);
    }
}
