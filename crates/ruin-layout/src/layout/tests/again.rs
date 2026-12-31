use super::*;

/// What a page with these children and rules is at one width after another, read out where the last left its boxes
/// from the third width on when `again`, and always the same as laid out afresh.
fn resizes(name: &str, html: &str, css: &str, again: bool) {
    let widths = [800.0, 700.0, 640.0, 1200.0, 300.0, 120.0, 800.0, 650.0, 651.5];
    for auto_height in [true, false] {
        let vp = |w: f32| Viewport {
            width: w,
            height: 900.0 - w / 2.0,
            auto_height,
        };
        let (tree, atoms, styles) = styled(html, css, vp(widths[0]));
        let mut engine = TextEngine::new();
        let mut live = Layouter::default();
        let mut last = live.layout(&tree, &atoms, &styles, &mut engine, vp(widths[0]), None);
        let (mut moved, mut texts) = (Vec::new(), Vec::new());
        for &w in &widths[1..] {
            let new = live.update(
                &tree,
                &atoms,
                &styles,
                &mut engine,
                vp(w),
                &[],
                &mut last,
                &mut moved,
                &mut texts,
            );
            if let Some(new) = new {
                assert!(!new.same_shape(&last) || again, "{name} at {w}: read again");
                live.recycle(std::mem::replace(&mut last, new));
            }
            let fresh = layout(&tree, &atoms, &styles, &mut TextEngine::new(), vp(w));
            assert_same_layout(&last, &fresh, &format!("{name} at {w}, grows: {auto_height}"));
            assert_eq!(last.size, fresh.size, "{name} at {w}: the page's size");
            assert_eq!(last.items, fresh.items, "{name} at {w}: the order drawn in");
            assert_eq!(last.by_node, fresh.by_node, "{name} at {w}: the boxes by element");
        }
        let want = if again { widths.len() - 2 } else { 0 };
        assert_eq!(live.read_again, want, "{name}: read again, grows: {auto_height}");
    }
}

/// A resized page's boxes and texts are read out by the last frame's lists, and come out as a fresh layout has them:
/// with boxes placed out of flow, over and under others, clipped, fixed, in lines of text and in flex rows of text.
#[test]
fn a_resized_page_is_read_out_by_the_last_ones_lists() {
    let mut cards = String::new();
    for i in 0..9 {
        cards += &format!(
            r#"<div class="card"><p class="label">A label that wraps when it's narrow {i}</p><p>{}</p><button>Open <b>it</b></button> and <input value="{i}"> after it<i class="pin">{i}</i></div>"#,
            i * 1234
        );
    }
    let html = format!(
        r#"<div class="grid">{cards}</div><div class="clip"><div class="tall">tall</div></div><div class="fixed">fixed</div><div class="low">last</div>"#
    );
    let base = ".grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; padding: 8px }
        .card { border: 1px solid; padding: 8px } .clip { height: 40px; overflow: hidden } .tall { height: 3000px }
        button { display: inline-flex; padding: 2px 8px } input { width: 40px }";
    for (name, extra) in [
        ("plain", ""),
        (
            "pinned",
            ".card { position: relative } .pin { position: absolute; right: 4px; bottom: -9px }",
        ),
        (
            "pinned to the page",
            ".pin { position: absolute; right: 4px; top: 50% }",
        ),
        ("pinned in its line", ".pin { position: absolute }"),
        (
            "stacked",
            ".card { position: relative; z-index: 1 } .label { position: relative; z-index: -1 } .low { position: relative; top: 30px }",
        ),
        ("fixed", ".fixed { position: fixed; bottom: -400px; width: 50% }"),
        (
            "flex",
            ".grid { display: flex; flex-wrap: wrap } .card { flex: 1 1 200px }",
        ),
        (
            "rows",
            ".card { display: flex; align-items: center; justify-content: flex-end }",
        ),
        ("clipped", ".card { overflow: hidden; height: 20px }"),
        (
            "scrolled",
            ".grid { overflow: auto; height: 100px } .low { margin-bottom: 70px }",
        ),
        (
            "percentages",
            ".card { padding: 2%; height: 10% } .label { margin: 0 5%; width: 60% }",
        ),
        ("right to left", "html { direction: rtl }"),
        ("turned", ".card { transform: rotate(3deg) } .low { opacity: 0.5 }"),
    ] {
        resizes(name, &html, &format!("{base} {extra}"), true);
    }
}

/// What more than places goes into is read out whole: lines in gaps, which come and go as a row wraps, columns, tables,
/// floats and vertical text.
#[test]
fn a_resized_page_with_more_than_places_is_read_out_whole() {
    let row = r#"<div class="row"><p>some words</p><p>some more words</p><p>and the last words of them</p></div>"#;
    for (name, html, css) in [
        (
            "rules",
            row,
            ".row { display: flex; flex-wrap: wrap; gap: 20px; row-rule: 2px solid }",
        ),
        ("columns", row, ".row { columns: 120px }"),
        ("floats", row, "p { float: left }"),
        ("vertical", row, "p { writing-mode: vertical-rl }"),
        (
            "table",
            "<table><tr><td>one</td><td>two and more</td></tr><tr><td>three</td><td>four</td></tr></table>",
            "",
        ),
    ] {
        resizes(name, html, css, false);
    }
}
