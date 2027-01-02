//! A page's files, read through Unreal's file system, which looks in the game's packed files too, and looked at again
//! while the game is made.

use std::sync::Arc;
use std::time::{Duration, Instant};

use ruin::cook::{self, Cooked};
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
        let mut doc = Document::from_cooked(path, &html, cooked(view, path).as_ref());
        make(&mut doc);
        let mut files = PageFiles::new(path, &doc);
        files.load(&mut doc, |file| read(view, file));
        if let Some(wrong) = wrong(&doc) {
            ferreal::warn!("Ruin: {wrong}");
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

/// Cooks the page at `path` for a packaged game: what goes beside it, and what's wrong with the page.
pub(crate) fn cook(view: &impl ViewBase, path: &str) -> Result<(Vec<u8>, Option<String>), String> {
    let (doc, _) = PageFiles::open(path, |file| read(view, file))?;
    Ok((doc.cook(), wrong(&doc)))
}

/// What the cook made of the page at `path`, in a packaged game. One of another build of Ruin's isn't used.
fn cooked(view: &impl ViewBase, path: &str) -> Option<Arc<Cooked>> {
    let bytes = read(view, &cook::beside(path)).ok()?;
    match Cooked::read(bytes) {
        Ok(cooked) => Some(Arc::new(cooked)),
        Err(why) => {
            ferreal::warn!("Ruin: {path} is parsed, though it's cooked: {why}");
            None
        }
    }
}

/// The errors in a page and its files, with their lines.
fn wrong(doc: &Document) -> Option<String> {
    // A picture may be a texture that the game has yet to give.
    let wrong = |d: &ruin::Diagnostic| d.severity == Severity::Error && d.code != "missing-image";
    let found: Vec<_> = doc.diagnostics().into_iter().filter(wrong).collect();
    (!found.is_empty()).then(|| doc.render_diagnostics(&found))
}

/// Adds a style sheet after the page's own, or replaces the one under `name`. What's wrong in it is the error, though the
/// rest of it counts.
pub fn style(doc: &mut Document, name: &str, css: &str) -> Result<(), String> {
    doc.set_stylesheet(name, css);
    let mut found = doc.diagnostics();
    found.retain(|d| d.severity == Severity::Error && doc.sources().get(d.source).name == name);
    if found.is_empty() {
        Ok(())
    } else {
        Err(doc.render_diagnostics(&found))
    }
}

pub(crate) fn read(view: &impl ViewBase, path: &str) -> Result<Vec<u8>, String> {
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
    fn a_cooked_page_opens_as_it_does_from_its_text() {
        let host = Host::default();
        assert!(cook(&host, "ui/hud.html").is_err());
        host.write(
            "ui/hud.html",
            "<link rel=stylesheet href=../css/hud.css>\n<p id=hp>100</p>",
        );
        host.write("css/hud.css", "p { width: 40px;\n heigth: 5px }");
        let (bytes, wrong) = cook(&host, "ui/hud.html").unwrap();
        let wrong = wrong.unwrap();
        assert!(wrong.contains("css/hud.css:2"), "{wrong}");
        host.write_bytes("ui/hud.html.cooked", &bytes);
        let cooked = cooked(&host, "ui/hud.html").unwrap();
        assert_eq!(cooked.used(), (2, 0));
        let width = |host: &Host| {
            let (mut doc, _) = Files::open(host, "ui/hud.html", |_| {}).unwrap();
            doc.update(ruin::Viewport {
                width: 100.0,
                height: 100.0,
                auto_height: false,
            });
            let hp = doc.element_by_id("hp").unwrap();
            doc.element_rect(hp).map(|r| r.w)
        };
        assert_eq!(width(&host), Some(40.0));
        // What the files say goes, whatever was cooked, and so does what another build cooked.
        host.write("css/hud.css", "p { width: 60px }");
        assert_eq!(width(&host), Some(60.0));
        host.write("ui/hud.html.cooked", "another build's");
        assert_eq!(width(&host), Some(60.0));
    }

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
