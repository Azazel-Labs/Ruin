//! The retained widgets sample, its quest board built with `ui!`.

use crate::samples3d_tests::Page;

/// The quest board's rows are a component of the app's own: each is built, and its button finishes its quest and
/// pays its reward.
#[test]
fn the_quest_boards_rows_are_built_by_its_component() {
    let mut page = Page::open("widgets.rs");
    let doc = &page.doc;
    let rows: Vec<_> = doc
        .tree()
        .descendants(doc.tree().root())
        .filter(|&n| doc.selector(n).starts_with("div.quest"))
        .collect();
    assert_eq!(rows.len(), 3);
    let words = |doc: &sprig::Document, n| -> String {
        doc.tree()
            .descendants(n)
            .filter_map(|n| doc.tree().node(n).text())
            .collect()
    };
    assert!(words(doc, rows[0]).contains("Clear the cellar of rats15 g"));
    let gold = doc
        .tree()
        .descendants(doc.tree().root())
        .find(|&n| doc.selector(n) == "span.gold")
        .unwrap();
    assert_eq!(words(doc, gold), "40 gold");
    let button = doc
        .tree()
        .descendants(rows[0])
        .find(|&n| doc.selector(n).contains("sp-button"))
        .unwrap();
    let r = page.doc.drawn_rect(button).unwrap();
    let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
    page.input(x, y, None);
    page.click((x, y));
    page.steps(2);
    assert_eq!(words(&page.doc, gold), "55 gold");
}
