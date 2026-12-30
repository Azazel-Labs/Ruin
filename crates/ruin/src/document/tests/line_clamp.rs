//! `line-clamp`: a block keeps its first lines, as tall as they are, and the last ends in `…` when more were
//! cut; changes to the clamp, the text or the width draw as a fresh frame does.

use super::*;

const PAGE: &str = r#"<html><head><style>
    body { margin: 0; font-size: 20px; line-height: 25px; color: #000 }
    p { width: 120px; margin: 0 }
    #a { line-clamp: 2 }
    #a.all { line-clamp: none }
    #a.wide { width: 2000px }
    #b { -webkit-line-clamp: 2 }
    #c { line-clamp: 2; white-space: pre }
    #d { line-clamp: 1; overflow: hidden }
    #d.all { line-clamp: none }
    #i { display: inline-block; width: 10px; height: 10px; background: #f00 }
</style></head><body>
    <p id="a">A long paragraph of words wrapping over several lines here</p>
    <p id="b">Fits in one</p>
    <p id="c">one
two
three</p>
    <p id="d">A first line, then <span id="i"></span></p>
</body></html>"#;

/// The glyph runs drawn in the box of `n`: each run's glyphs' x and y on the page.
fn glyphs_in(doc: &Document, n: NodeId) -> Vec<(f32, f32)> {
    let frame = doc.current().unwrap();
    let b = frame.layout.box_of(n).unwrap().rect;
    let list = &frame.display_list;
    list.cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Glyphs { origin, glyphs, .. } => {
                Some(list.run(*glyphs).iter().map(|g| (origin[0] + g.x, origin[1] + g.y)))
            }
            _ => None,
        })
        .flatten()
        .filter(|&(_, y)| y > b.y && y <= b.y + b.h)
        .collect()
}

fn height(doc: &Document, n: NodeId) -> f32 {
    doc.current().unwrap().layout.box_of(n).unwrap().rect.h
}

/// How many distinct baselines the glyphs are on.
fn lines(glyphs: &[(f32, f32)]) -> usize {
    let mut ys: Vec<i32> = glyphs.iter().map(|g| g.1.round() as i32).collect();
    ys.sort_unstable();
    ys.dedup();
    ys.len()
}

#[test]
fn a_clamped_block_keeps_its_first_lines_and_ends_in_an_ellipsis() {
    let mut doc = Document::from_html("clamp.html", PAGE);
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let [a, b, c] = ["a", "b", "c"].map(|id| doc.element_by_id(id).unwrap());
    // Two lines tall, with glyphs on two lines only, the last a lone `…` at the end of the second.
    assert_eq!(height(&doc, a), 50.0);
    let kept = glyphs_in(&doc, a);
    assert_eq!(lines(&kept), 2, "{kept:?}");
    let (ex, ey) = *kept.last().unwrap();
    assert!(kept[..kept.len() - 1].iter().all(|g| g.0 < ex || g.1 < ey), "{kept:?}");
    let edge = doc.current().unwrap().layout.box_of(a).unwrap().rect.right();
    assert!(ex < edge, "{ex} inside {edge}");
    // Text that fits isn't cut, and the prefixed name means the same.
    assert_eq!(height(&doc, b), 25.0);
    assert_eq!(glyphs_in(&doc, b).len(), "Fits in one".len());
    // Lines the text breaks itself are clamped too: "one", "two…".
    assert_eq!(height(&doc, c), 50.0);
    assert_eq!(glyphs_in(&doc, c).len(), 3 + 3 + 1);

    let class = |doc: &mut Document, n, name: &str, on| step(doc, |d| assert!(d.set_class(n, name, on).changed()));
    class(&mut doc, a, "all", true);
    assert!(height(&doc, a) > 50.0);
    assert!(lines(&glyphs_in(&doc, a)) > 2);
    class(&mut doc, a, "all", false);
    assert_eq!(height(&doc, a), 50.0);
    // Wide enough for one line, nothing is cut.
    class(&mut doc, a, "wide", true);
    assert_eq!(height(&doc, a), 25.0);
    let all = "A long paragraph of words wrapping over several lines here";
    assert_eq!(glyphs_in(&doc, a).len(), all.len());
    class(&mut doc, a, "wide", false);
    // New text, longer then shorter.
    let text = doc.tree().children(b).next().unwrap();
    step(&mut doc, |d| {
        _ = d.set_text(text, "Now it runs on for more lines than two")
    });
    assert_eq!(height(&doc, b), 50.0);
    assert_eq!(lines(&glyphs_in(&doc, b)), 2);
    step(&mut doc, |d| _ = d.set_text(text, "Short"));
    assert_eq!(height(&doc, b), 25.0);
    assert_eq!(glyphs_in(&doc, b).len(), 5);

    // A box on a cut line sits just below the text, clipped.
    let (d, i) = (doc.element_by_id("d").unwrap(), doc.element_by_id("i").unwrap());
    let top = |doc: &Document, n| doc.current().unwrap().layout.box_of(n).unwrap().rect.y;
    assert_eq!(height(&doc, d), 25.0);
    assert!(top(&doc, i) >= top(&doc, d) + 25.0);
    class(&mut doc, d, "all", true);
    assert!(top(&doc, i) < top(&doc, d) + height(&doc, d));
    class(&mut doc, d, "all", false);
    assert!(top(&doc, i) >= top(&doc, d) + 25.0);
}
