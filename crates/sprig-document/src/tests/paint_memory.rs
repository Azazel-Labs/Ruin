use super::*;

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
