//! The browser that isn't one: a [`Browser`] shows web pages, HTML and CSS written for browsers, with Ruin.
//!
//! **Experimental**, behind the `browser` feature: what it shows and its API may change in any release.
//!
//! It shows a page and the style sheets and images it links to, laid out and drawn as Ruin draws any page, and
//! follows the links that are clicked, with a history to go back and forward through. What Ruin can't show, it
//! leaves out and goes on: an element it doesn't know is a run of text, a property it doesn't support is
//! skipped, an image it can't read is empty. None of that is hidden from the developer, though:
//! [`Browser::diagnostics`] has every one, as the `ruin check` of a page written for Ruin would. It just isn't
//! the page's reader's problem.
//!
//! # Where pages come from
//!
//! Ruin fetches nothing itself: the browser asks for what it needs, as [`Request`]s, and the host answers them.
//! A host with an HTTP stack of its own (an engine's, an async runtime's) makes a [`Browser::queued`], takes
//! its requests with [`Browser::next_request`], and answers each when it can, from any thread, through a
//! [`Responder`]; the browser takes the answers at its next [`Browser::poll`], and shows a new page once it and
//! its style sheets are in, as a browser does. A host that reads things where it stands passes a [`Fetch`]
//! instead, which answers each request as it's made: [`Files`] for this machine's files, [`Web`] for the web
//! (feature `web`), or a closure. `data:` addresses are read by the browser itself.
//!
//! # Scripts
//!
//! It runs none. A page shows what its markup and style sheets say, as a browser with scripts turned off shows
//! it (`<noscript>` included). A host with a scripting engine of its own plugs it in with
//! [`Browser::set_scripting`]: it gets the page's scripts in order, and the page's [`Document`] to change.
//!
//! # Drawing it
//!
//! Its page is a [`Document`] of its own, apart from the host's UI, so its style sheets can't restyle the
//! host's, and it has its own focus. The host draws it in a box of its UI, a `canvas` ([`BROWSER`]), sized to
//! the box, and passes it the input that lands there.
//!
//! ```
//! use ruin::components::browser::Browser;
//!
//! let mut site = std::collections::HashMap::from([
//!     ("https://example.org/", "<h1>Home</h1><a href=about.html>About</a><script>track()</script>"),
//!     ("https://example.org/about.html", "<h1>About</h1>"),
//! ]);
//! let mut browser = Browser::new(move |url: &str| {
//!     site.get(url).map(|page| page.as_bytes().to_vec()).ok_or_else(|| format!("{url} isn't here"))
//! });
//! browser.navigate("https://example.org/").unwrap();
//! assert_eq!(browser.scripts_skipped(), 1);
//! browser.navigate("about.html").unwrap();
//! assert_eq!(browser.url(), "https://example.org/about.html");
//! browser.back();
//! assert_eq!(browser.url(), "https://example.org/");
//! ```
//!
//! The same, with the host answering in its own time:
//!
//! ```
//! use ruin::components::browser::{Browser, Navigation, Response};
//!
//! let mut browser = Browser::queued();
//! browser.navigate("https://example.org/").unwrap();
//! assert!(browser.is_loading());
//! let request = browser.next_request().unwrap();
//! // Later, from the network's thread:
//! let responder = browser.responder();
//! responder.respond(request.id, Ok(Response::new("<title>Home</title>")));
//! // Next frame:
//! assert_eq!(browser.poll(), Some(Navigation::Loaded("https://example.org/".into())));
//! assert_eq!(browser.title().as_deref(), Some("Home"));
//! ```

use crate::Change;
use std::collections::VecDeque;

use crate::document::{Diagnostic, Document, EventCursor, EventKind, FaceInfo, NodeId};

use crate::components::{Component, NONE};

mod fetch;
mod load;
mod request;
mod script;
pub mod url;

#[cfg(feature = "web")]
pub use fetch::Web;
pub use fetch::{Fetch, Files};
pub use request::{Request, RequestId, RequestKind, Responder, Response};
pub use script::{Script, Scripting};

/// What a [`Browser`] adds to Ruin's user-agent style sheet for pages written for browsers, under
/// [`BROWSER_CSS_NAME`]: the page scrolls in the browser's box, elements browsers hide are hidden, and what
/// Ruin doesn't play (video, frames) gets a stand-in of about the right size.
pub const BROWSER_CSS: &str = include_str!("browser.css");

/// The name [`BROWSER_CSS`] is added under, as a user-agent sheet.
pub const BROWSER_CSS_NAME: &str = "<ruin-browser>";

/// The box in the host's UI a [`Browser`]'s page is drawn in: a `canvas`, which the host draws into with its
/// renderer between its own drawing. Size the page to its box with [`Browser::document_mut`]'s update.
pub const BROWSER: Component = Component {
    name: "browser",
    markup: "<canvas class=\"ru-browser\"></canvas>",
    parts: NONE,
};

/// The address a [`Browser`] starts at, showing an empty page.
pub const BLANK: &str = "about:blank";

/// What a navigation did: see [`Browser::poll`] and [`Browser::follow`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Navigation {
    /// A page is shown, from this address.
    Loaded(String),
    /// A page was asked for, from this address: it's shown once the host answers ([`Browser::queued`]).
    Requested(String),
    /// The page scrolled to the place this address names (`#fragment`) on it.
    Scrolled(String),
    /// The link is to something other than a page (`mailto:`, `tel:`, another app): the host's to open, or not.
    External(String),
    /// The page couldn't be loaded: the browser shows why, in its place.
    Failed { url: String, error: String },
}

/// Shows web pages with Ruin: see [the module](self).
pub struct Browser {
    doc: Document,
    /// The page's address, and the address its relative links resolve against (its `<base href>`, or itself).
    url: String,
    base: String,
    history: Vec<String>,
    /// Where in `history` the page is.
    at: usize,
    scripting: Option<Box<dyn Scripting>>,
    events: EventCursor,
    /// Scripts the page has that weren't run, for want of an engine.
    skipped: usize,
    /// Problems loading the page that its document doesn't know about: a script that couldn't be fetched.
    problems: Vec<Diagnostic>,
    /// The place a `#fragment` names, to scroll to once the page is laid out.
    fragment: Option<String>,
    loader: load::Loader,
    /// What loads did that no call returned: a page the host's answer finished loading.
    outcomes: VecDeque<Navigation>,
    /// The fonts the host added, for every page.
    fonts: Vec<(String, Vec<u8>, FaceInfo)>,
    /// How many pages have been shown.
    shown: u64,
}

impl Browser {
    /// A browser showing an empty page, which reads pages and what they link to with `fetch`, as it asks for
    /// them.
    pub fn new(fetch: impl Fetch + 'static) -> Browser {
        Browser::with_loader(load::Loader::new(Some(Box::new(fetch))))
    }

    /// A browser showing an empty page, whose requests the host answers in its own time: see
    /// [`Browser::next_request`].
    pub fn queued() -> Browser {
        Browser::with_loader(load::Loader::new(None))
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

    fn with_loader(loader: load::Loader) -> Browser {
        let mut browser = Browser {
            doc: Document::new(),
            url: BLANK.into(),
            base: BLANK.into(),
            history: vec![BLANK.into()],
            at: 0,
            scripting: None,
            events: EventCursor::default(),
            skipped: 0,
            problems: Vec::new(),
            fragment: None,
            loader,
            outcomes: VecDeque::new(),
            fonts: Vec::new(),
            shown: 0,
        };
        browser.show_markup(BLANK.into(), "");
        browser.outcomes.clear();
        browser
    }

    /// Runs pages' scripts with `engine`, from the next page loaded on; `None` runs none.
    pub fn set_scripting(&mut self, engine: Option<Box<dyn Scripting>>) -> Change {
        let change = Change::when(self.scripting.is_some() || engine.is_some());
        self.scripting = engine;
        change
    }

    /// The page shown, to update and draw as any page is.
    pub fn document(&self) -> &Document {
        &self.doc
    }

    /// The page shown, to update, draw and give input to as any page is.
    pub fn document_mut(&mut self) -> &mut Document {
        &mut self.doc
    }

    /// Adds a font face for `font-family: <family>` to this page and every page after it; whether it's a font.
    /// (A font added to [`Browser::document_mut`] is that page's alone.) The host's other settings of the page
    /// carry on to the next by themselves: its job pool, registered effects, media preferences, input and resolution, and whether
    /// installed fonts are used.
    pub fn add_font(&mut self, family: &str, data: Vec<u8>, info: FaceInfo) -> bool {
        let read = self.doc.add_font(family, data.clone(), info);
        if read {
            self.fonts.push((family.into(), data, info));
        }
        read
    }

    /// How many pages the browser has shown, counting the empty one it starts with: a host that keeps things
    /// about the page (node handles, its renderer's state) knows from a change that the page isn't the same.
    pub fn pages_shown(&self) -> u64 {
        self.shown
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

    /// Everything about the page Ruin didn't show as a browser would, or couldn't load: its markup's and style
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

    /// Whether a page is on its way: asked for, or in with its style sheets still to come. The page shown stays
    /// until it's in.
    pub fn is_loading(&self) -> bool {
        self.loader.is_loading()
    }

    /// The address of the page on its way, if one is.
    pub fn loading_url(&self) -> Option<&str> {
        self.loader.loading_url()
    }

    /// The next thing the browser needs the host to fetch, for a [`Browser::queued`] browser (one with a
    /// [`Fetch`] asks it instead). Answer it with [`Browser::respond`], or from anywhere with a
    /// [`Browser::responder`].
    pub fn next_request(&mut self) -> Option<Request> {
        self.loader.next_request()
    }

    /// Whether the browser still wants an answer to request `id`: one for a page it has left isn't, and a host
    /// can drop work on it.
    pub fn wants(&self, id: RequestId) -> bool {
        self.loader.wants(id)
    }

    /// Answers request `id` now: its bytes, or why there are none.
    pub fn respond(&mut self, id: RequestId, result: Result<Response, String>) {
        self.loader.responder().respond(id, result);
        self.pump();
    }

    /// Answers this browser's requests from anywhere: they're taken at its next [`Browser::poll`].
    pub fn responder(&self) -> Responder {
        self.loader.responder()
    }

    /// Loads the page at `address`, resolved against the page's (so a relative one works as a link's `href`
    /// does), after the page in the history, dropping any ahead of it. With a [`Fetch`], it's loaded before
    /// this returns, and a failure shows why in its place and is returned. A [`Browser::queued`] browser asks
    /// for it and returns: [`Browser::poll`] reports it once it's in.
    pub fn navigate(&mut self, address: &str) -> Result<(), String> {
        let url = url::resolve(&self.base, address);
        self.history.truncate(self.at + 1);
        self.history.push(url.clone());
        self.at += 1;
        self.load(url)
    }

    /// Shows `html` as the page at `address`, after the page in the history: for markup the host has already,
    /// or made itself. What it links to is asked for as a page's would be.
    pub fn show_html(&mut self, address: &str, html: &str) {
        let url = url::resolve(&self.base, address);
        self.history.truncate(self.at + 1);
        self.history.push(url.clone());
        self.at += 1;
        let before = self.outcomes.len();
        self.show_markup(url, html);
        self.outcomes.truncate(before);
    }

    /// Loads the page again.
    pub fn reload(&mut self) -> Result<(), String> {
        self.load(self.history[self.at].clone())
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

    /// Acts on what came in since the last call: takes the host's answers to requests (showing a page whose
    /// answers are all in), follows a link that was clicked, scrolls to a `#fragment` once the page is laid out,
    /// and lets the scripting engine run. Call it each frame, after giving the page its input and before
    /// updating it. Returns what a navigation did, one each call.
    pub fn poll(&mut self) -> Option<Navigation> {
        self.pump();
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
        went.or_else(|| self.outcomes.pop_front())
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
                    Ok(()) if self.is_loading() => Navigation::Requested(url),
                    Ok(()) => Navigation::Loaded(url),
                    Err(error) => Navigation::Failed { url, error },
                })
            }
            Some(_) => Some(Navigation::External(url)),
        }
    }

    /// Starts loading `url`, and returns how it went when it finished before returning.
    fn load(&mut self, url: String) -> Result<(), String> {
        let before = self.outcomes.len();
        self.start(url);
        let done: Vec<Navigation> = self.outcomes.drain(before..).collect();
        match done.into_iter().last() {
            Some(Navigation::Failed { error, .. }) => Err(error),
            _ => Ok(()),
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
                let tree = self.doc.tree();
                let html = tree.children(tree.root()).find(|&n| tree.element(n).is_some());
                html.is_none_or(|h| self.doc.scroll_to(h, (0.0, 0.0)).changed())
            }
        }
    }
}

#[cfg(test)]
mod tests;
