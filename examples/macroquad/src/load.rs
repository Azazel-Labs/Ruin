//! Pages from files, read as macroquad reads its own: from the disk, an app's assets, or the web.

use std::pin::pin;
use std::task::{Context, Poll, Waker};

use macroquad::Error;
use macroquad::file::{load_file, load_string};
use macroquad::logging::warn;
use ruin::Document;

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
    /// The page and its style sheets, each with its text as it was read: empty when it couldn't be.
    texts: Vec<(String, String)>,
    next: f64,
}

impl Watch {
    /// The page made again, if its HTML or a style sheet changed since it was read. `now` is in seconds.
    pub fn changed(&mut self, now: f64) -> Option<Document> {
        if now < self.next {
            return None;
        }
        self.next = now + LOOK_EVERY;
        let changed = self.texts.iter().any(|(path, was)| {
            // An editor that's writing a file may leave it empty for a moment.
            let text = at_once(load_string(path)).and_then(Result::ok);
            text.is_some_and(|text| !text.is_empty() && text != *was)
        });
        if !changed {
            return None;
        }
        let (doc, watch) = at_once(open(&self.path))?.ok()?;
        self.texts = watch.texts;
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
    let html = load_string(path).await?;
    let mut doc = document(path, &html);
    let mut texts = vec![(path.to_owned(), html)];

    let mut sheets = Vec::new();
    for href in doc.wanted_stylesheets() {
        let file = near(path, &href);
        let css = load_string(&file).await.map_err(|e| e.to_string());
        texts.push((file.clone(), css.clone().unwrap_or_default()));
        sheets.push((href, css.map(|css| (file, css))));
    }
    doc.load_links_with(|href| found(&sheets, href));

    let mut animations = Vec::new();
    for src in animations_of(&doc) {
        let json = load_string(&near(path, &src)).await.map_err(|e| e.to_string());
        animations.push((src, json));
    }
    doc.load_animations_with(|src| found(&animations, src));

    // After the animations, which name image files too.
    let mut images = Vec::new();
    for src in doc.wanted_images() {
        let bytes = load_file(&near(path, &src)).await.map_err(|e| e.to_string());
        images.push((src, bytes));
    }
    doc.load_images_with(|src| found(&images, src));

    // A font file that can't be read makes the next one of its rule wanted.
    loop {
        let wanted = doc.wanted_fonts();
        if wanted.is_empty() {
            break;
        }
        for src in wanted {
            let bytes = load_file(&near(path, &src)).await.map_err(|e| e.to_string());
            if let Err(why) = bytes.and_then(|bytes| doc.load_font(&src, &bytes)) {
                doc.font_failed(&src, why);
            }
        }
    }

    report(&doc);
    let watch = Watch {
        path: path.to_owned(),
        texts,
        next: 0.0,
    };
    Ok((doc, watch))
}

/// The file at `address` among those read.
fn found<T: Clone>(files: &[(String, Result<T, String>)], address: &str) -> Result<T, String> {
    let file = files.iter().find(|(a, _)| a == address);
    file.map_or_else(
        || Err("it wasn't read with the page".to_owned()),
        |(_, read)| read.clone(),
    )
}

/// The animation files the page's `lottie` elements play.
fn animations_of(doc: &Document) -> Vec<String> {
    let mut srcs: Vec<String> = Vec::new();
    for node in doc.tree().descendants(doc.tree().root()) {
        let lottie = doc
            .tree()
            .element(node)
            .is_some_and(|e| doc.atoms().name(e.tag) == "lottie");
        if let Some(src) = doc.attr(node, "src").filter(|_| lottie)
            && !srcs.iter().any(|s| s == src)
        {
            srcs.push(src.to_owned());
        }
    }
    srcs
}

/// The path of the file the page at `page` names `address`.
fn near(page: &str, address: &str) -> String {
    if address.starts_with('/') || address.contains("://") {
        return address.to_owned();
    }
    let mut parts: Vec<&str> = page.split(['/', '\\']).collect();
    parts.pop();
    for part in address.split('/') {
        match part {
            "." | "" => {}
            ".." if parts.last().is_some_and(|p| !matches!(*p, ".." | "." | "")) => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    parts.join("/")
}

/// Logs what's wrong with a page.
pub(crate) fn report(doc: &Document) {
    let found = doc.diagnostics();
    if !found.is_empty() {
        warn!("{}", doc.render_diagnostics(&found));
    }
}

#[cfg(test)]
mod tests {
    use super::near;

    #[test]
    fn links_are_beside_the_page() {
        for (page, address, path) in [
            ("hud.html", "hud.css", "hud.css"),
            ("ui/hud.html", "hud.css", "ui/hud.css"),
            ("ui/hud.html", "./img/a.png", "ui/img/a.png"),
            ("ui/hud.html", "../fonts/a.ttf", "fonts/a.ttf"),
            ("hud.html", "../fonts/a.ttf", "../fonts/a.ttf"),
            ("../ui/hud.html", "../../a.ttf", "../../a.ttf"),
            ("/game/ui/hud.html", "../a.ttf", "/game/a.ttf"),
            ("C:\\game\\hud.html", "a.ttf", "C:/game/a.ttf"),
            (
                "https://example.com/ui/hud.html",
                "a.ttf",
                "https://example.com/ui/a.ttf",
            ),
            ("ui/hud.html", "https://example.com/a.ttf", "https://example.com/a.ttf"),
        ] {
            assert_eq!(near(page, address), path, "{address} from {page}");
        }
    }
}
