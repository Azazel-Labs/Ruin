//! The browser that isn't one: a [`Browser`] shows web pages, HTML and CSS written for browsers, with Sprig.
//!
//! It reads a page and the style sheets and images it links to through a [`Fetch`] the host gives it, lays
//! them out and draws them as Sprig draws any page, and follows the links that are clicked, with a history to
//! go back and forward through. What Sprig can't show, it leaves out and goes on: an element it doesn't know is
//! a run of text, a property it doesn't support is skipped, an image it can't read is empty. None of that is
//! hidden from the developer, though: [`Browser::diagnostics`] has every one, as the `sprig check` of a page
//! written for Sprig would. It just isn't the page's reader's problem.
//!
//! It runs no scripts. A page shows what its markup and style sheets say, as a browser with scripts turned off
//! shows it (`<noscript>` included). A host with a scripting engine of its own plugs it in with
//! [`Browser::set_scripting`]: it gets the page's scripts in order, and the page's [`Document`] to change.
//!
//! Its page is a [`Document`] of its own, apart from the host's UI, so its style sheets can't restyle the
//! host's, and it has its own focus. The host draws it in a box of its UI, a `canvas` ([`BROWSER`]), sized to
//! the box, and passes it the input that lands there.
//!
//! ```
//! use sprig_components::browser::Browser;
//!
//! let mut site = std::collections::HashMap::from([
//!     ("https://example.org/", "<h1>Home</h1><a href=about.html>About</a><script>track()</script>"),
//!     ("https://example.org/about.html", "<h1>About</h1>"),
//! ]);
//! let mut browser = Browser::new(move |url: &str| {
//!     site.remove(url).map(|page| page.as_bytes().to_vec()).ok_or_else(|| format!("{url} isn't here"))
//! });
//! browser.navigate("https://example.org/").unwrap();
//! assert_eq!(browser.scripts_skipped(), 1);
//! browser.navigate("about.html").unwrap();
//! assert_eq!(browser.url(), "https://example.org/about.html");
//! browser.back();
//! assert_eq!(browser.url(), "https://example.org/");
//! ```

use sprig_document::{Diagnostic, Document, EventCursor, EventKind, NodeId, Origin};

use crate::{Component, NONE};

mod fetch;
mod script;
pub mod url;

#[cfg(feature = "web")]
pub use fetch::Web;
pub use fetch::{Fetch, Files};
pub use script::{Script, Scripting};

/// What a [`Browser`] adds to Sprig's user-agent style sheet for pages written for browsers, under
/// [`BROWSER_CSS_NAME`]: the page scrolls in the browser's box, elements browsers hide are hidden, and what Sprig
/// doesn't lay out or play yet (tables, video, frames) gets a stand-in of about the right size.
pub const BROWSER_CSS: &str = include_str!("browser.css");

/// The name [`BROWSER_CSS`] is added under, as a user-agent sheet.
pub const BROWSER_CSS_NAME: &str = "<sprig-browser>";

/// The box in the host's UI a [`Browser`]'s page is drawn in: a `canvas`, which the host draws into with its
/// renderer between its own drawing. Size the page to its box with [`Browser::document_mut`]'s update.
pub const BROWSER: Component = Component {
    name: "browser",
    markup: "<canvas class=\"sp-browser\"></canvas>",
    parts: NONE,
};

/// The address a [`Browser`] starts at, showing an empty page.
pub const BLANK: &str = "about:blank";

/// What following a link did: see [`Browser::poll`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Navigation {
    /// A page was loaded from this address.
    Loaded(String),
    /// The page scrolled to the place this address names (`#fragment`) on it.
    Scrolled(String),
    /// The link is to something other than a page (`mailto:`, `tel:`, another app): the host's to open, or not.
    External(String),
    /// The page couldn't be loaded: the browser shows why, in its place.
    Failed { url: String, error: String },
}

/// Shows web pages with Sprig: see [the module](self).
pub struct Browser {
    doc: Document,
    /// The page's address, and the address its relative links resolve against (its `<base href>`, or itself).
    url: String,
    base: String,
    history: Vec<String>,
    /// Where in `history` the page is.
    at: usize,
    fetch: Box<dyn Fetch>,
    scripting: Option<Box<dyn Scripting>>,
    events: EventCursor,
    /// Scripts the page has that weren't run, for want of an engine.
    skipped: usize,
    /// Problems loading the page that its document doesn't know about: a script that couldn't be fetched.
    problems: Vec<Diagnostic>,
    /// The place a `#fragment` names, to scroll to once the page is laid out.
    fragment: Option<String>,
}

impl Browser {
    /// A browser showing an empty page, which reads pages and what they link to with `fetch`.
    pub fn new(fetch: impl Fetch + 'static) -> Browser {
        let mut browser = Browser {
            doc: Document::new(),
            url: BLANK.into(),
            base: BLANK.into(),
            history: vec![BLANK.into()],
            at: 0,
            fetch: Box::new(fetch),
            scripting: None,
            events: EventCursor::default(),
            skipped: 0,
            problems: Vec::new(),
            fragment: None,
        };
        browser.show(BLANK.into(), "");
        browser
    }

    /// A browser that reads pages from this machine's files: see [`Files`].
    pub fn files() -> Browser {
        Browser::new(Files::new())
    }

    /// A browser that reads pages from the web, and from this machine's files: see [`Web`] (feature `web`).
    #[cfg(feature = "web")]
    pub fn web() -> Browser {
        Browser::new(Web::new())
    }

    /// Runs pages' scripts with `engine`, from the next page loaded on; `None` runs none.
    pub fn set_scripting(&mut self, engine: Option<Box<dyn Scripting>>) {
        self.scripting = engine;
    }

    /// The page shown, to update and draw as any page is.
    pub fn document(&self) -> &Document {
        &self.doc
    }

    /// The page shown, to update, draw and give input to as any page is.
    pub fn document_mut(&mut self) -> &mut Document {
        &mut self.doc
    }

    /// The page's address.
    pub fn url(&self) -> &str {
        &self.url
    }

    /// The page's `<title>`, its whitespace collapsed, if it has one.
    pub fn title(&self) -> Option<String> {
        let tree = self.doc.tree();
        let title = self.doc.atoms().get("title")?;
        let node = tree
            .descendants(tree.root())
            .find(|&n| tree.element(n).is_some_and(|e| e.tag == title))?;
        let text: String = tree.descendants(node).filter_map(|n| tree.get(n)?.text()).collect();
        let words: Vec<&str> = text.split_whitespace().collect();
        (!words.is_empty()).then(|| words.join(" "))
    }

    /// Everything about the page Sprig didn't show as a browser would, or couldn't load: its markup's and style
    /// sheets' diagnostics, missing images and style sheets, scripts that weren't run.
    pub fn diagnostics(&self) -> Vec<Diagnostic> {
        let mut all = self.doc.diagnostics();
        all.extend(self.problems.iter().cloned());
        all
    }

    /// How many of the page's scripts weren't run, for want of a scripting engine.
    pub fn scripts_skipped(&self) -> usize {
        self.skipped
    }

    /// Loads the page at `address`, resolved against the page's (so a relative one works as a link's `href`
    /// does), after the page in the history, dropping any ahead of it. A failure shows why in its place, and is
    /// returned.
    pub fn navigate(&mut self, address: &str) -> Result<(), String> {
        let url = url::resolve(&self.base, address);
        self.history.truncate(self.at + 1);
        self.history.push(url.clone());
        self.at += 1;
        self.load(url)
    }

    /// Shows `html` as the page at `address`, after the page in the history: for markup the host has already,
    /// or made itself. What it links to is fetched as a page's would be.
    pub fn show_html(&mut self, address: &str, html: &str) {
        let url = url::resolve(&self.base, address);
        self.history.truncate(self.at + 1);
        self.history.push(url.clone());
        self.at += 1;
        self.show(url, html);
    }

    /// Loads the page again.
    pub fn reload(&mut self) -> Result<(), String> {
        self.load(self.url.clone())
    }

    pub fn can_go_back(&self) -> bool {
        self.at > 0
    }

    pub fn can_go_forward(&self) -> bool {
        self.at + 1 < self.history.len()
    }

    /// Loads the page before this one in the history, if there is one.
    pub fn back(&mut self) -> Option<Result<(), String>> {
        self.can_go_back().then(|| {
            self.at -= 1;
            self.load(self.history[self.at].clone())
        })
    }

    /// Loads the page after this one in the history, if there is one.
    pub fn forward(&mut self) -> Option<Result<(), String>> {
        self.can_go_forward().then(|| {
            self.at += 1;
            self.load(self.history[self.at].clone())
        })
    }

    /// Acts on the frame's input to the page: follows a link that was clicked, scrolls to a `#fragment` once the
    /// page is laid out, and lets the scripting engine run. Call it each frame, after giving the page its input
    /// and before updating it. Returns what following a link did.
    pub fn poll(&mut self) -> Option<Navigation> {
        let activated: Vec<NodeId> = (self.events.read(&self.doc).iter())
            .filter(|e| e.kind == EventKind::Activated)
            .map(|e| e.node)
            .collect();
        let link = activated.into_iter().filter_map(|n| self.link_at(n)).last();
        if let Some(engine) = &mut self.scripting {
            engine.poll(&mut self.doc);
        }
        let went = link.and_then(|href| self.follow(&href));
        if let Some(fragment) = self.fragment.take()
            && !self.scroll_to_fragment(&fragment)
        {
            self.fragment = Some(fragment);
        }
        went
    }

    /// Follows a link to `href`, as clicking it does.
    pub fn follow(&mut self, href: &str) -> Option<Navigation> {
        let url = url::resolve(&self.base, href);
        match url::scheme(&url).as_deref() {
            // A link that runs a script does nothing without an engine; with one, the engine's handlers act.
            Some("javascript") => None,
            Some("http" | "https" | "file" | "about" | "data") | None => {
                let (page, fragment) = url::split_fragment(&url);
                if page == url::split_fragment(&self.url).0
                    && let Some(fragment) = fragment
                {
                    self.history.truncate(self.at + 1);
                    self.history.push(url.clone());
                    self.at += 1;
                    self.url = url.clone();
                    self.fragment = Some(fragment.to_string());
                    return Some(Navigation::Scrolled(url));
                }
                Some(match self.navigate(&url) {
                    Ok(()) => Navigation::Loaded(url),
                    Err(error) => Navigation::Failed { url, error },
                })
            }
            Some(_) => Some(Navigation::External(url)),
        }
    }

    /// The `href` of the link `node` is in, if it's in one.
    fn link_at(&self, node: NodeId) -> Option<String> {
        let tree = self.doc.tree();
        let a = self.doc.atoms().get("a")?;
        let href = self.doc.atoms().get("href")?;
        let mut at = Some(node);
        while let Some(n) = at {
            if let Some(e) = tree.element(n)
                && e.tag == a
                && let Some(h) = e.attr(href)
            {
                return Some(h.value.to_string());
            }
            at = tree.get(n)?.parent();
        }
        None
    }

    /// Scrolls to the element `fragment` names (by `id`, or an `a`'s `name`); whether the page is laid out yet
    /// to do it. A fragment naming nothing, or `top`, scrolls to the top.
    fn scroll_to_fragment(&mut self, fragment: &str) -> bool {
        let target = self.doc.element_by_id(fragment).or_else(|| {
            let tree = self.doc.tree();
            let a = self.doc.atoms().get("a")?;
            let name = self.doc.atoms().get("name")?;
            tree.descendants(tree.root()).find(|&n| {
                tree.element(n)
                    .is_some_and(|e| e.tag == a && e.attr(name).is_some_and(|v| v.value.as_str() == fragment))
            })
        });
        match target {
            Some(n) => self.doc.scroll_into_view(n).is_some(),
            None => {
                let html = self.root_element();
                html.is_none_or(|h| self.doc.scroll_to(h, (0.0, 0.0)))
            }
        }
    }

    fn root_element(&self) -> Option<NodeId> {
        let tree = self.doc.tree();
        tree.children(tree.root()).find(|&n| tree.element(n).is_some())
    }

    /// Fetches the page at `url` and shows it, or shows why it can't.
    fn load(&mut self, url: String) -> Result<(), String> {
        if url == BLANK {
            self.show(url, "");
            return Ok(());
        }
        let (page, fragment) = url::split_fragment(&url);
        let fetched = match url::data(page) {
            Some(data) => data.map(|bytes| (bytes, None)),
            None => self.fetch.fetch_followed(page),
        };
        match fetched {
            Ok((bytes, landed)) => {
                // Moved by a redirect: the page is where it landed, with the fragment it was asked for.
                let url = match landed {
                    Some(landed) => {
                        let landed = match fragment {
                            Some(f) if url::split_fragment(&landed).1.is_none() => format!("{landed}#{f}"),
                            _ => landed,
                        };
                        self.history[self.at] = landed.clone();
                        landed
                    }
                    None => url,
                };
                self.show(url, &decode(&bytes));
                Ok(())
            }
            Err(error) => {
                let page = format!(
                    "<html><head><title>Can't open the page</title></head><body>\
                     <h1>Can't open the page</h1><p>{}</p><p>{}</p></body></html>",
                    escape(&url),
                    escape(&error)
                );
                self.show(url, &page);
                Err(error)
            }
        }
    }

    /// Shows `html` as the page at `url`: loads what it links to and runs its scripts, if there's an engine.
    fn show(&mut self, url: String, html: &str) {
        if let Some(engine) = &mut self.scripting {
            engine.unload(&mut self.doc);
        }
        let mut doc = Document::from_html(&url, html);
        complete(&mut doc);
        doc.set_stylesheet_with_origin(BROWSER_CSS_NAME, BROWSER_CSS, Origin::UserAgent);
        if self.scripting.is_some() {
            // A browser running scripts hides what's for those that don't.
            doc.set_stylesheet_with_origin(
                "<sprig-browser-scripting>",
                "noscript { display: none }",
                Origin::UserAgent,
            );
        }
        doc.set_event_log(true);
        self.doc = doc;
        self.base = self.base_href().map_or_else(|| url.clone(), |h| url::resolve(&url, &h));
        self.url = url;
        self.problems.clear();
        self.events = EventCursor::default();
        self.fragment = url::split_fragment(&self.url).1.map(str::to_string);

        let (base, fetch) = (&self.base, &mut self.fetch);
        self.doc.load_links_with(|href| {
            let url = url::resolve(base, href);
            let bytes = get(&mut **fetch, &url)?;
            Ok((url, decode(&bytes)))
        });
        self.doc
            .load_images_with(|src| get(&mut **fetch, &url::resolve(base, src)));
        self.run_scripts();
    }

    /// The page's `<base href>`, if it has one.
    fn base_href(&self) -> Option<String> {
        let tree = self.doc.tree();
        let base = self.doc.atoms().get("base")?;
        let href = self.doc.atoms().get("href")?;
        tree.descendants(tree.root())
            .find_map(|n| Some(tree.element(n).filter(|e| e.tag == base)?.attr(href)?.value.to_string()))
    }

    /// Hands the page's scripts to the engine in page order, or counts them as skipped without one.
    fn run_scripts(&mut self) {
        let scripts = self.scripts();
        let Some(engine) = &mut self.scripting else {
            self.skipped = scripts.len();
            return;
        };
        self.skipped = 0;
        for (node, src, kind) in scripts {
            let tree = self.doc.tree();
            let (url, text) = match src {
                Some(src) => {
                    let url = url::resolve(&self.base, &src);
                    match get(&mut *self.fetch, &url) {
                        Ok(bytes) => (Some(url), decode(&bytes)),
                        Err(e) => {
                            if let Some(n) = tree.get(node)
                                && let Some(source) = n.source
                            {
                                self.problems.push(Diagnostic::error(
                                    "missing-script",
                                    source,
                                    n.span,
                                    format!("can't load the script `{url}`: {e}"),
                                ));
                            }
                            continue;
                        }
                    }
                }
                None => (None, inline_text(&self.doc, node)),
            };
            engine.run(&mut self.doc, &Script { node, url, text, kind });
        }
    }

    /// The page's `script` elements in page order, with their `src` and `type`.
    fn scripts(&self) -> Vec<(NodeId, Option<String>, String)> {
        let tree = self.doc.tree();
        let atoms = self.doc.atoms();
        let Some(script) = atoms.get("script") else {
            return Vec::new();
        };
        let attr = |n: NodeId, name: &str| {
            let name = atoms.get(name)?;
            Some(tree.element(n)?.attr(name)?.value.to_string())
        };
        tree.descendants(tree.root())
            .filter(|&n| tree.element(n).is_some_and(|e| e.tag == script))
            .map(|n| {
                let kind = attr(n, "type").unwrap_or_default().trim().to_ascii_lowercase();
                (n, attr(n, "src"), kind)
            })
            .collect()
    }
}

/// The bytes at `url`: what a `data:` address holds, or what `fetch` gets.
fn get(fetch: &mut dyn Fetch, url: &str) -> Result<Vec<u8>, String> {
    url::data(url).unwrap_or_else(|| fetch.fetch(url))
}

/// The code of an inline `script`: its source text, between its start tag and its end tag, which Sprig's tree
/// doesn't keep.
fn inline_text(doc: &Document, node: NodeId) -> String {
    let Some(n) = doc.tree().get(node) else {
        return String::new();
    };
    let Some(source) = n.source else {
        return String::new();
    };
    let text = &doc.sources().get(source).text;
    let start = (n.span.end as usize).min(text.len());
    let rest = &text[start..];
    let end = rest
        .as_bytes()
        .windows(8)
        .position(|w| w.eq_ignore_ascii_case(b"</script"))
        .unwrap_or(rest.len());
    rest[..end].to_string()
}
/// Gives a page the `html` and `body` elements a browser makes when its markup leaves them out, so its style
/// sheets' (and [`BROWSER_CSS`]'s) `html` and `body` rules have them to match: what isn't metadata goes in the
/// body, in its order.
fn complete(doc: &mut Document) {
    const HEAD: &[&str] = &["head", "title", "meta", "link", "style", "script", "base", "template"];
    let tag = |doc: &Document, n: NodeId| {
        let e = doc.tree().element(n)?;
        let name = ["html", "body"].into_iter().chain(HEAD.iter().copied());
        name.into_iter().find(|&name| doc.atoms().get(name) == Some(e.tag))
    };
    let root = doc.tree().root();
    let top: Vec<NodeId> = doc.tree().children(root).collect();
    let html = match top.iter().find(|&&n| tag(doc, n) == Some("html")) {
        Some(&html) => html,
        None => {
            let Ok(html) = doc.create_element(root, None, "html", &[]) else {
                return;
            };
            for n in top {
                let _ = doc.move_node(n, html, None);
            }
            html
        }
    };
    if doc.body().is_some() {
        return;
    }
    let inside: Vec<NodeId> = doc.tree().children(html).collect();
    let Ok(body) = doc.create_element(html, None, "body", &[]) else {
        return;
    };
    // Metadata before the content stays out of the body, as a browser leaves it in the head.
    let mut content = false;
    for n in inside {
        let meta = tag(doc, n).is_some_and(|t| HEAD.contains(&t));
        let blank = doc
            .tree()
            .get(n)
            .and_then(|n| n.text())
            .is_some_and(|t| t.trim().is_empty());
        content |= !meta && !blank;
        if content {
            let _ = doc.move_node(n, body, None);
        }
    }
}

/// A page's or style sheet's bytes as text: UTF-8 (without its byte-order mark), with what isn't UTF-8 shown as
/// `�`.
fn decode(bytes: &[u8]) -> String {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    String::from_utf8_lossy(bytes).into_owned()
}

/// `text` safe to put in markup.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

#[cfg(test)]
mod tests;
