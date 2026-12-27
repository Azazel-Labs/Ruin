//! A page's files, read through Unreal's file system, which looks in the game's packed files too, and looked at again
//! while the game is made.

use std::time::{Duration, Instant};

use ruin::{Document, PageFiles, Severity};

use crate::ViewBase;

/// The time between two looks at a page's files.
const LOOK_EVERY: Duration = Duration::from_millis(500);

pub(crate) struct Files {
    page: String,
    files: PageFiles,
    /// When each was last changed, by its path.
    times: Vec<(String, u64)>,
    next: Instant,
}

impl Files {
    /// Opens the page at `path` with all it links to. `make` sets its document up before they're read.
    pub fn open(
        view: &impl ViewBase,
        path: &str,
        make: impl FnOnce(&mut Document),
    ) -> Result<(Document, Files), String> {
        let html = String::from_utf8(read(view, path)?).map_err(|_| "it isn't UTF-8".to_owned())?;
        let mut doc = Document::from_html(path, &html);
        make(&mut doc);
        let mut files = PageFiles::new(path, &doc);
        files.load(&mut doc, |file| read(view, file));
        // A picture may be a texture that the game has yet to give.
        let wrong = |d: &ruin::Diagnostic| d.severity == Severity::Error && d.code != "missing-image";
        let found: Vec<_> = doc.diagnostics().into_iter().filter(wrong).collect();
        if !found.is_empty() {
            ferreal::warn!("Ruin: {}", doc.render_diagnostics(&found));
        }
        let mut files = Files {
            page: path.to_owned(),
            files,
            times: Vec::new(),
            next: Instant::now() + LOOK_EVERY,
        };
        files.note_times(view);
        Ok((doc, files))
    }

    pub fn page(&self) -> &str {
        &self.page
    }

    /// Reads what values and changes from the game have named since, each once.
    pub fn load(&mut self, view: &impl ViewBase, doc: &mut Document) {
        self.files.load(doc, |file| {
            read(view, file).inspect_err(|why| ferreal::warn!("Ruin: can't load {file}: {why}"))
        });
    }

    /// Whether a file of the page changed since it was read. It looks twice a second, and never in a shipping build.
    pub fn changed(&mut self, view: &impl ViewBase) -> bool {
        let now = Instant::now();
        if now < self.next || !view.watches_files() {
            return false;
        }
        self.next = now + LOOK_EVERY;
        self.note_times(view)
    }

    /// Notes when each file was last changed, and returns whether what's in one it had noted is something else now.
    fn note_times(&mut self, view: &impl ViewBase) -> bool {
        let mut changed = false;
        for path in self.files.paths() {
            let time = view.file_time(path);
            match self.times.iter_mut().find(|(p, _)| p == path) {
                None => self.times.push((path.to_owned(), time)),
                Some((_, was)) if *was != time && time != 0 => {
                    *was = time;
                    changed |= self.files.differs(path, &view.read_file(path));
                }
                Some(_) => {}
            }
        }
        changed
    }
}

fn read(view: &impl ViewBase, path: &str) -> Result<Vec<u8>, String> {
    match view.file_time(path) {
        0 => Err(format!("there's no file at {path}")),
        _ => Ok(view.read_file(path)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::Host;

    #[test]
    fn a_page_opens_again_when_what_is_in_its_files_changes() {
        let host = Host::default();
        assert!(Files::open(&host, "ui/hud.html", |_| {}).is_err());
        host.write(
            "ui/hud.html",
            "<link rel=stylesheet href=../css/hud.css><p id=hp>100</p>",
        );
        host.write("css/hud.css", "p { width: 40px }");
        let (mut doc, mut files) = Files::open(&host, "ui/hud.html", |_| {}).unwrap();
        doc.update(ruin::Viewport {
            width: 100.0,
            height: 100.0,
            auto_height: false,
        });
        let hp = doc.element_by_id("hp").unwrap();
        assert_eq!(doc.element_rect(hp).map(|r| r.w), Some(40.0));
        let changed = |files: &mut Files| {
            files.next = Instant::now();
            files.changed(&host)
        };
        assert!(!changed(&mut files));
        // Saved again with nothing changed, as editors do.
        host.write("css/hud.css", "p { width: 40px }");
        assert!(!changed(&mut files));
        host.write("css/hud.css", "p { width: 60px }");
        assert!(changed(&mut files));
        assert!(!changed(&mut files), "it says so once");
    }
}
