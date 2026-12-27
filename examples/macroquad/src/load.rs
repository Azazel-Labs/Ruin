//! Pages from files, read as macroquad reads its own: from the disk, an app's assets, or the web.

use std::pin::pin;
use std::task::{Context, Poll, Waker};

use macroquad::Error;
use macroquad::file::load_file;
use macroquad::logging::warn;
use ruin::{Document, PageFiles};

/// Whether pages are made again when their files change.
pub(crate) const LIVE: bool = cfg!(all(
    debug_assertions,
    not(any(target_family = "wasm", target_os = "android", target_os = "ios"))
));

/// Seconds between looks at a page's files.
const LOOK_EVERY: f64 = 0.5;

/// A page's files, looked at now and then for changes.
pub(crate) struct Watch {
    path: String,
    files: PageFiles,
    next: f64,
}

impl Watch {
    /// The page made again, if its HTML or a style sheet changed since it was read. `now` is in seconds.
    pub fn changed(&mut self, now: f64) -> Option<Document> {
        if now < self.next {
            return None;
        }
        self.next = now + LOOK_EVERY;
        let changed = self.files.texts().any(|path| {
            let bytes = at_once(load_file(path)).and_then(Result::ok);
            bytes.is_some_and(|bytes| self.files.differs(path, &bytes))
        });
        if !changed {
            return None;
        }
        let (doc, watch) = at_once(open(&self.path))?.ok()?;
        self.files = watch.files;
        Some(doc)
    }
}

/// What `future` gives without waiting. Files on a disk are read at once.
fn at_once<T>(future: impl Future<Output = T>) -> Option<T> {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => Some(value),
        Poll::Pending => None,
    }
}

/// The document of `html`, with emoji to draw.
#[cfg_attr(not(feature = "emoji"), allow(unused_mut))]
pub(crate) fn document(name: &str, html: &str) -> Document {
    let mut doc = Document::from_html(name, html);
    #[cfg(feature = "emoji")]
    ruin_emoji::add_to(&mut doc);
    doc
}

/// Reads the page at `path`, and the style sheets, animations, images and fonts it links to, from beside it. What's
/// wrong with it is logged, as `ruin check` prints it; it's an error only when the page itself can't be read.
pub(crate) async fn open(path: &str) -> Result<(Document, Watch), Error> {
    let html = String::from_utf8(load_file(path).await?).map_err(|_| Error::UnknownError("the page isn't UTF-8"))?;
    let mut doc = document(path, &html);
    let mut files = PageFiles::new(path, &doc);
    // A style sheet names files of its own, and so on until there are no more.
    loop {
        let wanted = files.wanted(&mut doc);
        if wanted.is_empty() {
            break;
        }
        for file in wanted {
            let bytes = load_file(&file).await.map_err(|e| e.to_string());
            files.give(&mut doc, &file, bytes.as_deref().map_err(String::clone));
        }
    }
    report(&doc);
    let watch = Watch {
        path: path.to_owned(),
        files,
        next: 0.0,
    };
    Ok((doc, watch))
}

/// Logs what's wrong with a page.
pub(crate) fn report(doc: &Document) {
    let found = doc.diagnostics();
    if !found.is_empty() {
        warn!("{}", doc.render_diagnostics(&found));
    }
}
