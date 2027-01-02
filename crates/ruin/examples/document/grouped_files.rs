//! Grouped file results in a recycled list. No file outside the requested chunks is created.
//!
//! `cargo run -p ruin --example grouped_files` drives the list without a screen.
//! Add `--features window` to scroll through the same directory in a window.

include!("../playground/grouped_files.rs");

fn page() -> Document {
    let mut doc = Document::from_html("files.html", "<body></body>");
    let body = doc.body().unwrap();
    mount(&mut doc, body);
    doc
}

#[cfg(feature = "window")]
fn main() -> Result<(), String> {
    use ruin::window::{Options, run_app};

    run_app(
        "Project files",
        page(),
        Options::default(),
        Box::new(|_, _| {
            let mut browser = None;
            Box::new(move |doc, _| {
                if doc.current().is_none() {
                    return;
                }
                let view = browser.get_or_insert_with(|| Browser::new(doc));
                view.frame(doc);
            })
        }),
    )
}

#[cfg(not(feature = "window"))]
fn main() {
    exercise();
    println!("Grouped files, scroll jumps and stale replies passed.");
}

#[cfg(test)]
#[test]
fn grouped_file_browser() {
    exercise();
}

#[cfg(any(test, not(feature = "window")))]
fn exercise() {
    use ruin::Viewport;
    let viewport = Viewport {
        width: 600.0,
        height: 400.0,
        auto_height: false,
    };
    let mut doc = page();
    doc.update(viewport);
    let mut view = Browser::new(&mut doc);
    let draw = |view: &mut Browser, doc: &mut Document| {
        view.sync(doc);
        doc.update(viewport);
        let live = doc.current().unwrap().display_list.clone();
        assert_eq!(live, doc.frame(viewport).display_list);
        assert!(view.list.rows().len() <= 11);
        for i in view.list.window(doc) {
            let row = view.list.row_of(i).unwrap();
            assert_eq!(view.list.item_at(doc, row.node), Some(i));
        }
    };
    let read = |view: &Browser, doc: &Document, row, col: usize| {
        let n = view.list.row_of(row).unwrap().texts[col];
        doc.tree().get(n).unwrap().text().unwrap().to_owned()
    };
    let load = |view: &mut Browser, doc: &mut Document| {
        let requests = view.request(doc);
        assert!(requests.len() <= view.list.rows().len());
        for job in requests.into_iter().rev() {
            assert!(job.range().len() <= CHUNK);
            assert!(view.deliver(job));
        }
        draw(view, doc);
        assert!(view.request(doc).is_empty());
    };
    load(&mut view, &mut doc);
    assert_eq!(read(&view, &doc, 0, 0), "Folder 0");
    assert_eq!(read(&view, &doc, 0, 1), "0 files");
    assert_eq!(read(&view, &doc, 1, 1), "1 file");
    assert_eq!(read(&view, &doc, 2, 0), read(&view, &doc, 4, 0));
    assert_ne!(read(&view, &doc, 2, 1), read(&view, &doc, 4, 1));

    // Scroll past a page boundary inside a very large directory. Leave replies in flight.
    let file = 100_015;
    let target = view.groups.header(&DEEP).unwrap() + 1 + file;
    view.list.scroll_to_item(&mut doc, target);
    let old = view.request(&doc);
    assert_eq!(old.len(), 2);
    assert!(old.iter().all(|r| r.range().start > 99_000 && *r.parent() == DEEP));
    draw(&mut view, &mut doc);
    assert_eq!(read(&view, &doc, target, 0), "Loading...");
    view.list.scroll_to_item(&mut doc, 0);
    load(&mut view, &mut doc);
    view.list.scroll_to_item(&mut doc, target);
    let current = view.request(&doc);
    assert_eq!(current.len(), 2);
    for obsolete in old {
        assert!(!view.deliver(obsolete));
    }
    for reply in current.into_iter().rev() {
        assert!(view.deliver(reply));
        draw(&mut view, &mut doc);
    }
    assert_eq!(read(&view, &doc, target, 0), "frame-100015.png");
    assert_eq!(read(&view, &doc, target, 1), "/project/8000/");

    for group in (0..FOLDERS).rev().step_by(431) {
        let row = view.groups.header(&group).unwrap();
        view.list.scroll_to_item(&mut doc, row);
        load(&mut view, &mut doc);
        assert_eq!(read(&view, &doc, row, 0), format!("Folder {group}"));
        assert_eq!(read(&view, &doc, row, 1), file_count(count(group)));
    }
    view.list.scroll_to_item(&mut doc, 0);
    load(&mut view, &mut doc);
    assert!(view.files.get(&DEEP, file).is_none());
    assert_eq!(read(&view, &doc, 2, 1), "/project/1/");
    view.frame(&mut doc);
}
