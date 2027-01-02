use super::*;

#[test]
fn growing_counters_reuse_their_own_glyphs_after_a_row_is_inserted() {
    let mut doc = Document::from_html(
        "counters.html",
        "<style>p{margin:0;white-space:nowrap}</style><section id='rows'><p id='a'>1</p><p id='b'>2</p><p>Still</p></section>",
    );
    doc.update(viewport());
    let rows = doc.element_by_id("rows").unwrap();
    let first = doc.element_by_id("a").unwrap();
    let a = doc.tree().children(first).next().unwrap();
    let b = doc.tree().children(doc.element_by_id("b").unwrap()).next().unwrap();
    for insert in [false, true] {
        if insert {
            step(&mut doc, |d| {
                d.insert_html(rows, Some(first), "<p>New row</p>").unwrap();
            });
        }
        for (node, value) in [(a, "12345678"), (b, "900000")] {
            step(&mut doc, |d| _ = d.set_text(node, value));
        }
        let room = doc.current().unwrap().display_list.glyphs.len();
        for (node, value) in [(a, "3"), (b, "0"), (a, "45678901"), (b, "789012"), (a, "4"), (b, "5")] {
            let damage = step(&mut doc, |d| _ = d.set_text(node, value));
            assert!(matches!(damage, Damage::Paint(_)), "{damage:?}");
            assert_eq!(doc.current().unwrap().display_list.glyphs.len(), room);
        }
    }
}

#[test]
fn initial_culled_paint_releases_unused_glyph_room_and_keeps_scroll_output_correct() {
    let rows = (0..200)
        .map(|i| format!("<div>Row {i}: a small visible window into a long list</div>"))
        .collect::<String>();
    let mut doc = Document::from_html(
        "paint-room.html",
        &format!(
            "<style>body{{margin:0}}#list{{height:40px;width:350px;overflow:auto}}#list>div{{height:20px;white-space:nowrap}}</style><section id='list'>{rows}</section>"
        ),
    );
    doc.update(viewport());
    let frame = doc.current().unwrap();
    let total: usize = frame.layout.texts.iter().map(|t| t.paragraph.glyphs.len()).sum();
    let painted = &frame.display_list.glyphs;
    assert!(total > 1000);
    assert!(!painted.is_empty());
    assert!(
        painted.capacity() < total / 4,
        "{} retained for {} drawn of {total}",
        painted.capacity(),
        painted.len()
    );
    let list = doc.element_by_id("list").unwrap();
    for dy in [180.0, 400.0, -300.0, 10000.0] {
        step(&mut doc, |page| {
            page.scroll_by(list, (0.0, dy));
        });
    }
    step(&mut doc, |page| {
        page.set_attr(list, "style", Some("height:120px"));
    });
}
