// A file browser with 16,384 groups. Only the chunks under the viewport
// are requested, even when jumping deep into a 150,000-file directory.
use ruin::pages::{ChildRequest, Children, Groups};
use ruin::{Document, EventCursor, EventKind, NodeId, VirtualList};

pub(crate) fn mount(doc: &mut Document, body: NodeId) {
    doc.set_event_log(true);
    doc.set_stylesheet(
        "files",
        r#"
        body { margin: 0; padding: 18px; color: #e4edf5; background: #10151d; font: 14px sans-serif; }
        h1 { font-size: 23px; margin: 0; }
        .heading, .tools { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; }
        .heading { justify-content: space-between; }
        #folder { color: #88dcce; font-size: 13px; }
        .tools { margin: 12px 0; }
        .tools button { padding: 7px 10px; color: #e4edf5; background: #253347; border-radius: 5px;
                        font-size: 13px; border: 1px solid #344960; }
        .tools button:hover { background: #344962; }
        .tools button:disabled { opacity: .5; }
        .tools #deep { background: #72dfce; color: #082223; font-weight: 600; }
        #files { height: max(220px, calc(100vh - 186px)); overflow-y: scroll; background: #161f2b; }
        .file { display: flex; justify-content: space-between; align-items: center; color: #e4edf5;
                height: 28px; padding: 0 18px; width: 100%; box-sizing: border-box; border: 0;
                background: transparent; border-radius: 0; font-size: 14px; }
        .file:hover { background: #33455a; }
        .file span:last-child { color: #a1b4cf; }
        .folder { background: #253347; font-weight: 600; color: #acece5; padding-left: 9px; }
        .pending { color: #9aaec3; }
        .selected { background: #20505a; }
        #selection { margin-top: 12px; color: #b2c3db; font-size: 13px; }
        @media (max-width: 540px) {
            body { padding: 10px; }
            .file { padding: 0 8px; font-size: 12px; }
            .tools button { padding: 6px 8px; font-size: 12px; }
            #files { height: max(140px, calc(100vh - 210px)); }
        }
    "#,
    );
    doc.insert_html(
        body,
        None,
        r#"
        <div class="heading"><h1>Project files</h1><span id="folder">16,384 folders</span></div>
        <div class="tools">
          <button id="first">Start</button><button id="next">Next folder</button>
          <button id="deep">Jump to file 100,015</button><button id="last">Last folder</button>
          <button id="locate" disabled>Find selection</button>
        </div>
        <div id="files"><button class="file"><span>Loading...</span><span>Path</span></button></div>
        <div id="selection">Choose a file, jump to another folder, then find your selection.</div>
    "#,
    )
    .unwrap();
}

const FOLDERS: usize = 16_384;
const DEEP: usize = 8_000;
const CHUNK: usize = 16;

fn file_count(n: usize) -> String {
    if n == 1 { "1 file".into() } else { format!("{n} files") }
}

fn count(folder: usize) -> usize {
    match folder {
        DEEP => 150_000,
        0 => 0,
        1 | 2 => 1,
        _ => folder % 33,
    }
}

pub(crate) struct Browser {
    cursor: EventCursor,
    pending: Vec<ChildRequest<usize>>,
    selected: Option<usize>,
    groups: Groups<usize>,
    files: Children<usize, String>,
    list: VirtualList,
}

impl Browser {
    pub(crate) fn new(doc: &mut Document) -> Self {
        let groups = Groups::new((0..FOLDERS).map(|id| (id, count(id)))).unwrap();
        let scroller = doc.element_by_id("files").unwrap();
        let list = VirtualList::new(doc, scroller, groups.len()).unwrap();
        Self {
            cursor: EventCursor::default(),
            selected: None,
            pending: Vec::new(),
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
            doc.set_class(row.node, "selected", self.selected == Some(index));
            doc.set_attr(
                row.node,
                "aria-pressed",
                Some(if self.selected == Some(index) { "true" } else { "false" }),
            );
            if group.header {
                doc.set_class(row.node, "pending", false);
                doc.set_text(row.texts[0], &format!("Folder {id}"));
                doc.set_text(row.texts[1], &file_count(group.count));
            } else {
                let name = self.files.get(&id, group.items.start);
                doc.set_class(row.node, "pending", name.is_none());
                doc.set_text(row.texts[0], name.map(String::as_str).unwrap_or("Loading..."));
                doc.set_text(row.texts[1], &format!("/project/{id}/"));
            }
        });
    }

    pub(crate) fn frame(&mut self, doc: &mut Document) {
        for event in self.cursor.read(doc).to_vec() {
            if event.kind != EventKind::Activated {
                continue;
            }
            let first = self.list.window(doc).start;
            let current = self.groups.window(first..first + 1).next().map_or(0, |g| *g.key);
            let destination = match doc.attr(event.node, "id") {
                Some("first") => Some(0),
                Some("deep") => Some(self.groups.header(&DEEP).unwrap() + 1 + 100_015),
                Some("next") => self.groups.header(&((current + 1) % FOLDERS)),
                Some("last") => self.groups.header(&(FOLDERS - 1)),
                Some("locate") => self.selected,
                _ => {
                    if let Some(index) = self.list.item_at(doc, event.node) {
                        let group = self.groups.window(index..index + 1).next().unwrap();
                        let id = *group.key;
                        let selected = if group.header {
                            format!("Folder {id}   /   {}", file_count(group.count))
                        } else {
                            format!("/project/{id}/frame-{:06}.png", group.items.start)
                        };
                        if let Some(old) = self.selected.replace(index) {
                            self.list.refresh_item(old);
                        }
                        self.list.refresh_item(index);
                        doc.set_text(doc.element_by_id("selection").unwrap(), &selected);
                        doc.set_attr(doc.element_by_id("locate").unwrap(), "disabled", None);
                    }
                    None
                }
            };
            if let Some(index) = destination {
                self.list.scroll_to_item(doc, index);
            }
        }
        // A request made in one frame is delivered on the next. Move the window
        // first so a jump during loading can discard the previous replies.
        let requests = self.request(doc);
        for job in std::mem::replace(&mut self.pending, requests).into_iter().rev() {
            self.deliver(job);
        }
        self.sync(doc);
        let visible = self.list.window(doc);
        if let Some(group) = self.groups.window(visible).next() {
            let caption = format!("Folder {}   /   {}", group.key, file_count(group.count));
            doc.set_text(doc.element_by_id("folder").unwrap(), &caption);
        }
    }
}
