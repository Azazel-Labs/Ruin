use super::*;
use crate::document::{Damage, Viewport};

fn viewport() -> Viewport {
    Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    }
}

const HTML: &str = r#"<html><head><style>
        body { margin: 0; font-size: 12px }
        #list { height: 100px; overflow-y: scroll; background: #eee; margin: 10px 30px 0 20px; padding: 0 5px }
        .row { display: flex; justify-content: space-between; padding: 4px 8px; border-bottom: 1px solid #ccc }
        .row.odd { background: #fafafa }
    </style></head><body><div id="list">
        <div class="row" style="color: #333"><span>label</span><span>value</span></div>
    </div></body></html>"#;

fn bind(doc: &mut Document, row: &Row, item: usize) {
    doc.set_text(row.texts[0], &format!("Item {item}"));
    doc.set_text(row.texts[1], &format!("{}", item * 7));
    doc.set_class(row.node, "odd", item % 2 == 1);
}

/// Syncs, updates, and checks the live frame against one made from scratch.
fn step(doc: &mut Document, list: &mut VirtualList) -> Damage {
    list.sync(doc, bind);
    let damage = doc.update(viewport());
    let live = doc.current().unwrap().display_list.clone();
    let fresh = doc.frame(viewport()).display_list;
    assert_eq!(live, fresh, "after {damage:?}");
    damage
}

fn text(doc: &Document, node: NodeId) -> &str {
    doc.tree().node(node).text().unwrap()
}

/// A list keeps a screenful of rows however long it is, rewrites only the rows a scroll brings into view,
/// and matches a frame made from scratch at every step.
#[test]
fn a_long_list_keeps_a_screenful_of_rows() {
    let mut doc = Document::from_html("list.html", HTML);
    let scroller = doc.element_by_id("list").unwrap();
    assert_eq!(
        VirtualList::new(&mut doc, scroller, 1).unwrap_err(),
        VirtualListError::NoFrame
    );
    doc.update(viewport());
    let mut list = VirtualList::new(&mut doc, scroller, 1_000_000).unwrap();
    let h = list.row_height();
    assert!(h > 12.0, "{h}");
    let rows = list.rows().len();
    assert_eq!(list.window(&doc), 0..rows);
    assert_eq!(rows, (100.0 / h).ceil() as usize + 1);
    assert_eq!(step(&mut doc, &mut list), Damage::Full);
    assert_eq!(text(&doc, list.row_of(0).unwrap().texts[0]), "Item 0");
    assert_eq!(doc.scroll_range(scroller).unwrap().1, 1_000_000.0 * h - 100.0);
    // Rows are in the list, as wide as what it holds.
    let layout = &doc.current().unwrap().layout;
    let content = layout.box_of(scroller).unwrap().content_box();
    let row = layout.box_of(list.row_of(0).unwrap().node).unwrap().rect;
    assert_eq!((row.x, row.y, row.w, row.h), (content.x, content.y, content.w, h));

    // A scroll within a row moves nothing but the content.
    doc.scroll_by(scroller, (0.0, h / 2.0));
    assert!(!list.sync(&mut doc, bind));
    assert!(matches!(step(&mut doc, &mut list), Damage::Paint(_) | Damage::None));

    // A scroll past a row moves that one row to the other end.
    doc.scroll_by(scroller, (0.0, h));
    let mut bound = Vec::new();
    list.sync(&mut doc, |doc, row, item| {
        bound.push(item);
        bind(doc, row, item)
    });
    assert_eq!(bound, [rows]);
    assert!(matches!(step(&mut doc, &mut list), Damage::Paint(_)));
    assert_eq!(list.rows().len(), rows);

    // A jump binds every row.
    assert!(list.scroll_to_item(&mut doc, 500_000).changed());
    assert_eq!(list.window(&doc), 500_000..500_000 + rows);
    step(&mut doc, &mut list);
    let top = doc.hit_test(40.0, 12.0).unwrap();
    assert_eq!(list.item_at(&doc, top), Some(500_000));
    assert_eq!(text(&doc, list.row_of(500_001).unwrap().texts[0]), "Item 500001");

    // Data that changed binds again.
    list.refresh_item(500_001);
    let mut bound = Vec::new();
    list.sync(&mut doc, |_, _, item| bound.push(item));
    assert_eq!(bound, [500_001]);
    list.refresh();
    step(&mut doc, &mut list);

    // Fewer items than rows hide the rest; more bring them back.
    list.set_count(&mut doc, 3);
    assert_eq!(list.window(&doc), 0..3);
    step(&mut doc, &mut list);
    assert_eq!(doc.scroll_offset(scroller), (0.0, 0.0));
    assert!(list.row_of(3).is_none());
    assert_eq!(text(&doc, list.row_of(2).unwrap().texts[0]), "Item 2");
    list.set_count(&mut doc, 1_000);
    step(&mut doc, &mut list);
    assert!(list.row_of(rows - 1).is_some());
}

/// A list grows rows when its view grows taller, and starts with one row (hidden) when it has no items.
#[test]
fn rows_grow_with_the_view() {
    let mut doc = Document::from_html("list.html", HTML);
    doc.update(viewport());
    let scroller = doc.element_by_id("list").unwrap();
    let mut list = VirtualList::new(&mut doc, scroller, 0).unwrap();
    assert_eq!(list.window(&doc), 0..0);
    assert_eq!(list.rows().len(), 1);
    step(&mut doc, &mut list);
    assert!(list.row_of(0).is_none());
    list.set_count(&mut doc, 100);
    let window = list.window(&doc);
    step(&mut doc, &mut list);
    let rows = list.rows().len();
    assert_eq!(window, 0..rows);
    assert!(rows > 1);
    doc.set_attr(scroller, "style", Some("height: 200px"));
    step(&mut doc, &mut list);
    // The rows it grows are drawn into the list where they go.
    assert!(matches!(step(&mut doc, &mut list), Damage::Splice(_)));
    assert!(list.rows().len() > rows);
    assert_eq!(
        text(&doc, list.row_of(list.rows().len() - 1).unwrap().texts[0]),
        format!("Item {}", list.rows().len() - 1)
    );
}

/// Rows that change height keep their items, the item at the top of the view stays there, near the list's end
/// too, and what's drawn matches a page made from scratch.
#[test]
fn rows_change_height() {
    let mut doc = Document::from_html("list.html", HTML);
    doc.update(viewport());
    let scroller = doc.element_by_id("list").unwrap();
    let mut list = VirtualList::new(&mut doc, scroller, 1000).unwrap();
    step(&mut doc, &mut list);
    let h = list.row_height();
    for (top, height) in [(0, h * 2.0), (400, h), (900, h * 3.0), (900, h)] {
        list.scroll_to_item(&mut doc, top);
        step(&mut doc, &mut list);
        list.set_row_height(&mut doc, height);
        assert_eq!(list.row_height(), height);
        for _ in 0..3 {
            step(&mut doc, &mut list);
        }
        assert_eq!(doc.scroll_offset(scroller).1, top as f32 * height, "{top} at {height}");
        let row = list.row_of(top).expect("the item at the top has a row");
        assert_eq!(text(&doc, row.texts[0]), format!("Item {top}"));
        assert_eq!(doc.element_rect(row.node).unwrap().h, height);
        let live = doc.current().unwrap().display_list.clone();
        assert_eq!(live, doc.frame(viewport()).display_list, "{top} at {height}");
    }
}

/// On a page of automatic height, rows that scroll into view are bound and repainted in place, as on a page
/// of a set height, and every frame matches one made from scratch.
#[test]
fn rows_scroll_in_place_on_an_automatic_page() {
    let vp = Viewport {
        auto_height: true,
        ..viewport()
    };
    let mut doc = Document::from_html("list.html", HTML);
    doc.update(vp);
    let scroller = doc.element_by_id("list").unwrap();
    let mut list = VirtualList::new(&mut doc, scroller, 1_000).unwrap();
    let h = list.row_height();
    let texts = |doc: &mut Document, row: &Row, item: usize| {
        doc.set_text(row.texts[0], &format!("Item {item}"));
        doc.set_text(row.texts[1], &format!("{}", item * 7));
    };
    list.sync(&mut doc, texts);
    doc.update(vp);
    for k in 1..=12 {
        // Values of every width, so rows' texts move inside them.
        doc.scroll_to(scroller, (0.0, k as f32 * h * 1.5));
        assert!(list.sync(&mut doc, texts));
        let damage = doc.update(vp);
        assert!(matches!(damage, Damage::Paint(_)), "{k}: {damage:?}");
        let live = doc.current().unwrap().display_list.clone();
        let fresh = doc.frame(vp).display_list;
        assert_eq!(live, fresh, "{k}");
        let kept = doc.scroll_ranges.iter().find(|(n, _)| *n == scroller).map(|&(_, r)| r);
        assert_eq!(kept, doc.scroll_range(scroller), "{k}");
    }
    // How far the list scrolls was taken in from the rows laid out again, after the first.
    let updates = doc.extents.iter().find(|e| e.node == scroller).unwrap().updates;
    assert!(updates >= 10, "{updates}");
}

/// Items inserted and removed keep the rows that show them, moved: a new item at the top binds one row, and
/// every row shows its item's data after inserts and removes anywhere, matching a frame made from scratch.
#[test]
fn inserts_and_removes_keep_rows_bound() {
    let mut doc = Document::from_html("list.html", HTML);
    doc.update(viewport());
    let scroller = doc.element_by_id("list").unwrap();
    // Each item's data is an id, kept in a model the list follows.
    let mut ids: Vec<usize> = (0..50).collect();
    let mut next = ids.len();
    let mut list = VirtualList::new(&mut doc, scroller, ids.len()).unwrap();
    let rows = list.rows().len();
    let mut bound = Vec::new();
    let sync = |doc: &mut Document, list: &mut VirtualList, ids: &[usize], bound: &mut Vec<usize>| {
        bound.clear();
        list.sync(doc, |doc, row, item| {
            bound.push(item);
            doc.set_text(row.texts[0], &format!("Id {}", ids[item]));
        });
        let damage = doc.update(viewport());
        let live = doc.current().unwrap().display_list.clone();
        assert_eq!(live, doc.frame(viewport()).display_list);
        assert_eq!(
            doc.scroll_range(scroller).unwrap().1,
            ids.len() as f32 * list.row_height() - 100.0
        );
        let first = list.first(doc);
        for (item, id) in ids.iter().enumerate().skip(first).take(rows) {
            let row = list.row_of(item).unwrap_or_else(|| panic!("item {item} has a row"));
            assert_eq!(text(doc, row.texts[0]), format!("Id {id}"), "item {item}");
            let y = doc.translate(row.node).unwrap().1;
            assert_eq!(y, item as f32 * list.row_height(), "item {item}");
        }
        damage
    };
    sync(&mut doc, &mut list, &ids, &mut bound);

    // A feed: the oldest item leaves the end and a new one comes in at the top, binding one row.
    for _ in 0..rows + 3 {
        list.remove(&mut doc, ids.len() - 1, 1);
        ids.pop();
        list.insert(&mut doc, 0, 1);
        ids.insert(0, next);
        next += 1;
        let damage = sync(&mut doc, &mut list, &ids, &mut bound);
        assert_eq!(bound, [0]);
        assert!(matches!(damage, Damage::Paint(_)), "{damage:?}");
    }

    // Scrolled down, items inserted and removed above the view keep its rows.
    doc.scroll_to(scroller, (0.0, 10.0 * list.row_height()));
    sync(&mut doc, &mut list, &ids, &mut bound);
    list.insert(&mut doc, 2, 3);
    ids.splice(2..2, [next, next + 1, next + 2]);
    next += 3;
    sync(&mut doc, &mut list, &ids, &mut bound);
    assert!(bound.len() <= 3, "{bound:?}");
    list.remove(&mut doc, 0, 2);
    ids.drain(0..2);
    sync(&mut doc, &mut list, &ids, &mut bound);
    assert!(bound.len() <= 2, "{bound:?}");

    // In the view and past its end, and more than there are.
    list.insert(&mut doc, 12, 2);
    ids.splice(12..12, [next, next + 1]);
    next += 2;
    sync(&mut doc, &mut list, &ids, &mut bound);
    list.remove(&mut doc, 11, 3);
    ids.drain(11..14);
    sync(&mut doc, &mut list, &ids, &mut bound);
    list.insert(&mut doc, usize::MAX, 1);
    ids.push(next);
    sync(&mut doc, &mut list, &ids, &mut bound);
    list.remove(&mut doc, 20, usize::MAX);
    ids.truncate(20);
    sync(&mut doc, &mut list, &ids, &mut bound);
    list.remove(&mut doc, 0, 0);
    list.insert(&mut doc, 0, 0);
    sync(&mut doc, &mut list, &ids, &mut bound);
    assert!(bound.is_empty(), "{bound:?}");
}

#[test]
fn needs_a_scroller_with_one_template() {
    let mut doc = Document::from_html(
        "bad.html",
        r#"<body><div id="plain"><p>a</p></div><div id="two" style="overflow-y: scroll; height: 50px"><p>a</p><p>b</p></div></body>"#,
    );
    doc.update(viewport());
    let plain = doc.element_by_id("plain").unwrap();
    let two = doc.element_by_id("two").unwrap();
    assert_eq!(
        VirtualList::new(&mut doc, plain, 5).unwrap_err(),
        VirtualListError::NotScrolling
    );
    assert_eq!(
        VirtualList::new(&mut doc, two, 5).unwrap_err(),
        VirtualListError::NoTemplate
    );
}
