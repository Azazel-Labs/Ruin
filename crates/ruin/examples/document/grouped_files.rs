//! Grouped file results in a recycled list. No file outside the requested chunks is created.
//!
//! `cargo run -p ruin --example grouped_files` drives the list without a screen.
//! Add `--features window` to scroll through the same directory in a window.

use ruin::pages::{ChildRequest, Children, Groups};
use ruin::{Document, VirtualList};

const PAGE: &str = r#"<html><head><style>
    body { margin: 16px; color: #dae1eb; background: #121823; font-size: 14px }
    h1 { font-size: 18px }
    #files { height: 280px; overflow-y: scroll; background: #192332 }
    .file { display: flex; justify-content: space-between; align-items: center;
            height: 28px; padding: 0 12px; box-sizing: border-box }
    .file:hover { background: #33455a }
    .file span:last-child { color: #9aaec3 }
    .folder { background: #26394b; font-weight: bold }
    .pending { color: #9aaec3 }
</style></head><body><h1>Project files</h1><div id="files">
    <div class="file"><span>name</span><span>location</span></div>
</div></body></html>"#;

const FOLDERS: usize = 16_384;
const DEEP: usize = 8_000;
const CHUNK: usize = 16;

fn count(folder: usize) -> usize {
    match folder {
        DEEP => 150_000,
        0 => 0,
        1 | 2 => 1,
        _ => folder % 33,
    }
}

struct Browser {
    groups: Groups<usize>,
    files: Children<usize, String>,
    list: VirtualList,
}

impl Browser {
    fn new(doc: &mut Document) -> Self {
        let groups = Groups::new((0..FOLDERS).map(|id| (id, count(id)))).unwrap();
        let scroller = doc.element_by_id("files").unwrap();
        let list = VirtualList::new(doc, scroller, groups.len()).unwrap();
        Self {
            groups,
            files: Children::new(CHUNK),
            list,
        }
    }

    fn request(&mut self, doc: &Document) -> Vec<ChildRequest<usize>> {
        self.files.request_groups(&self.groups, self.list.window(doc))
    }

    // A worker in an app would carry the token with its database query and return both the
    // token and the chunk. Only accepted replies can refresh a row.
    fn deliver(&mut self, job: ChildRequest<usize>) -> bool {
        let group = *job.parent();
        let range = job.range();
        let files = range.clone().map(|n| format!("frame-{n:06}.png")).collect();
        if !self.files.finish(job, Ok((count(group), files))) {
            return false;
        }
        let start = self.groups.header(&group).unwrap() + 1;
        for index in range {
            self.list.refresh_item(start + index);
        }
        true
    }

    fn sync(&mut self, doc: &mut Document) {
        self.list.sync(doc, |doc, row, index| {
            let group = self.groups.window(index..index + 1).next().unwrap();
            let id = *group.key;
            doc.set_class(row.node, "folder", group.header);
            if group.header {
                doc.set_class(row.node, "pending", false);
                doc.set_text(row.texts[0], &format!("Folder {id}"));
                doc.set_text(row.texts[1], &format!("{} files", group.count));
            } else {
                let name = self.files.get(&id, group.items.start);
                doc.set_class(row.node, "pending", name.is_none());
                doc.set_text(row.texts[0], name.map(String::as_str).unwrap_or("Loading..."));
                doc.set_text(row.texts[1], &format!("/project/{id}/"));
            }
        });
    }
}

#[cfg(feature = "window")]
fn main() -> Result<(), String> {
    use ruin::window::{Options, run_app};

    run_app(
        "Project files",
        Document::from_html("files.html", PAGE),
        Options::default(),
        Box::new(|_, _| {
            let mut browser = None;
            Box::new(move |doc, _| {
                if doc.current().is_none() {
                    return;
                }
                let view = browser.get_or_insert_with(|| Browser::new(doc));
                for request in view.request(doc) {
                    view.deliver(request);
                }
                view.sync(doc);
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
    let mut doc = Document::from_html("files.html", PAGE);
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
        assert_eq!(read(&view, &doc, row, 1), format!("{} files", count(group)));
    }
    view.list.scroll_to_item(&mut doc, 0);
    load(&mut view, &mut doc);
    assert!(view.files.get(&DEEP, file).is_none());
    assert_eq!(read(&view, &doc, 2, 1), "/project/1/");
}
