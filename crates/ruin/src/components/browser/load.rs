//! Loading a page: asking for it and what it links to, taking the answers as they come, and showing it once it
//! and its style sheets are in.

use std::collections::{HashMap, VecDeque};

use crate::document::{Diagnostic, Document, EventCursor, NodeId, Origin};

use super::request::{Request, RequestId, RequestKind, Responder, Response};
use super::{BLANK, BROWSER_CSS, BROWSER_CSS_NAME, Browser, Fetch, Navigation, Script, url};

/// A [`Browser`]'s requests and what they're for.
pub(super) struct Loader {
    /// Answers requests as they're made; without one, the host does ([`Browser::queued`]).
    fetch: Option<Box<dyn Fetch>>,
    last_id: u64,
    /// Requests not handed out yet.
    outbox: VecDeque<Request>,
    /// Answers from the host, from any thread.
    responder: Responder,
    /// Answers taken, to act on in order.
    ready: VecDeque<(RequestId, Result<Response, String>)>,
    /// Requests whose answers are still wanted.
    wanted: HashMap<RequestId, Want>,
    /// The page on its way.
    page: Option<Pending>,
    /// The shown page's images that couldn't be had, by `src`, to report once its last image is answered.
    images_failed: Vec<(String, String)>,
    /// The shown page's scripts, in page order, and the first not run yet.
    scripts: Vec<Slot>,
    next_script: usize,
}

/// What an answer is for.
enum Want {
    Page,
    /// The page on its way's style sheet at this index of its [`Pending::sheets`].
    Sheet(usize),
    /// The shown page's image, by its `src` as the page has it.
    Image(String),
    /// The shown page's script at this index of [`Loader::scripts`].
    Script(usize),
    /// The shown page's font file, by its `src` as its `@font-face` rule has it.
    Font(String),
}

/// A page on its way.
struct Pending {
    /// Its address, with the `#fragment` it was asked for: where it landed, once it's in.
    url: String,
    /// Its document, once it's in, and the address its links resolve against.
    doc: Option<Document>,
    base: String,
    /// Its linked style sheets' `href`s, in page order, with their answers (name and text) once in.
    sheets: Vec<(String, Option<Sheet>)>,
    /// Why the page couldn't be had: what's shown is an error page.
    failed: Option<String>,
}

/// A style sheet's answer: its name and text, or why there are none.
type Sheet = Result<(String, String), String>;

/// One of a page's scripts.
struct Slot {
    node: NodeId,
    url: Option<String>,
    kind: String,
    /// Its code, once it's in, or why it couldn't be had.
    text: Option<Result<String, String>>,
}

impl Loader {
    pub(super) fn new(fetch: Option<Box<dyn Fetch>>) -> Loader {
        Loader {
            fetch,
            last_id: 0,
            outbox: VecDeque::new(),
            responder: Responder::default(),
            ready: VecDeque::new(),
            wanted: HashMap::new(),
            page: None,
            images_failed: Vec::new(),
            scripts: Vec::new(),
            next_script: 0,
        }
    }

    pub(super) fn is_loading(&self) -> bool {
        self.page.is_some()
    }

    pub(super) fn loading_url(&self) -> Option<&str> {
        self.page.as_ref().map(|p| p.url.as_str())
    }

    pub(super) fn next_request(&mut self) -> Option<Request> {
        self.outbox.pop_front()
    }

    pub(super) fn wants(&self, id: RequestId) -> bool {
        self.wanted.contains_key(&id)
    }

    pub(super) fn responder(&self) -> Responder {
        self.responder.clone()
    }

    /// Asks for `url`: the browser answers a `data:` address itself; anything else is a request.
    fn ask(&mut self, kind: RequestKind, url: String, want: Want) {
        self.last_id += 1;
        let id = RequestId(self.last_id);
        self.wanted.insert(id, want);
        match url::data(&url) {
            Some(data) => self.ready.push_back((id, data.map(Response::new))),
            None => self.outbox.push_back(Request { id, url, kind }),
        }
    }

    /// Stops wanting the page on its way and its style sheets.
    fn forget_page(&mut self) {
        self.wanted.retain(|_, w| !matches!(w, Want::Page | Want::Sheet(_)));
        self.outbox
            .retain(|r| !matches!(r.kind, RequestKind::Page | RequestKind::StyleSheet));
        self.page = None;
    }

    /// Stops wanting the shown page's images and scripts.
    fn forget_shown(&mut self) {
        self.wanted
            .retain(|_, w| !matches!(w, Want::Image(_) | Want::Script(_)));
        self.outbox
            .retain(|r| !matches!(r.kind, RequestKind::Image | RequestKind::Script));
        self.images_failed.clear();
        self.scripts.clear();
        self.next_script = 0;
    }
}

impl Browser {
    /// Starts loading the page at `url`.
    pub(super) fn start(&mut self, url: String) {
        if url == BLANK {
            self.show_markup(url, "");
            return;
        }
        self.loader.forget_page();
        let page = url::split_fragment(&url).0.to_string();
        self.loader.page = Some(Pending {
            url,
            doc: None,
            base: String::new(),
            sheets: Vec::new(),
            failed: None,
        });
        self.loader.ask(RequestKind::Page, page, Want::Page);
        self.pump();
    }

    /// Shows `html` as the page at `url`, once its style sheets are in.
    pub(super) fn show_markup(&mut self, url: String, html: &str) {
        self.loader.forget_page();
        self.loader.page = Some(Pending {
            url,
            doc: None,
            base: String::new(),
            sheets: Vec::new(),
            failed: None,
        });
        self.prepare(html, None);
        self.pump();
    }

    /// Acts on every answer there is, and has the [`Fetch`], if there is one, answer every request.
    pub(super) fn pump(&mut self) {
        loop {
            let answers = self.loader.responder.take();
            self.loader.ready.extend(answers);
            if let Some((id, result)) = self.loader.ready.pop_front() {
                self.answer(id, result);
                continue;
            }
            if let Some(fetch) = &mut self.loader.fetch
                && let Some(request) = self.loader.outbox.pop_front()
            {
                let result = fetch
                    .fetch_followed(&request.url)
                    .map(|(bytes, url)| Response { bytes, url });
                self.loader.ready.push_back((request.id, result));
                continue;
            }
            break;
        }
    }

    fn answer(&mut self, id: RequestId, result: Result<Response, String>) {
        let Some(want) = self.loader.wanted.remove(&id) else {
            return;
        };
        match want {
            Want::Page => self.page_in(result),
            Want::Sheet(i) => {
                if let Some(page) = &mut self.loader.page
                    && let Some(sheet) = page.sheets.get_mut(i)
                {
                    let url = url::resolve(&page.base, &sheet.0);
                    sheet.1 = Some(result.map(|r| (r.url.unwrap_or(url), decode(&r.bytes))));
                }
                self.show_if_ready();
            }
            Want::Image(src) => {
                let loaded = result.and_then(|r| self.doc.load_image(&src, &r.bytes).map_err(|e| e.to_string()));
                if let Err(e) = loaded {
                    self.loader.images_failed.push((src, e));
                }
                let waiting = self.loader.wanted.values().any(|w| matches!(w, Want::Image(_)));
                if !waiting && !self.loader.images_failed.is_empty() {
                    let failed = std::mem::take(&mut self.loader.images_failed);
                    self.doc.load_images_with(|src| {
                        let why = failed.iter().find(|(s, _)| s == src).map(|(_, e)| e.clone());
                        Err(why.unwrap_or_else(|| "it was never asked for".into()))
                    });
                }
            }
            Want::Font(src) => {
                match result.and_then(|r| self.doc.load_font(&src, &r.bytes)) {
                    Ok(()) => {}
                    Err(e) => self.doc.font_failed(&src, e),
                }
                self.ask_fonts();
            }
            Want::Script(i) => {
                if let Some(slot) = self.loader.scripts.get_mut(i) {
                    slot.text = Some(result.map(|r| decode(&r.bytes)));
                }
                self.run_ready_scripts();
            }
        }
    }

    /// Asks for the font files the shown page wants that aren't asked for yet: a rule's next file once one
    /// before it couldn't be had.
    fn ask_fonts(&mut self) {
        for src in self.doc.wanted_fonts() {
            if !self
                .loader
                .wanted
                .values()
                .any(|w| matches!(w, Want::Font(s) if *s == src))
            {
                let url = url::resolve(&self.base, &src);
                self.loader.ask(RequestKind::Font, url, Want::Font(src));
            }
        }
    }

    /// The page on its way is in, or couldn't be had.
    fn page_in(&mut self, result: Result<Response, String>) {
        let Some(page) = &mut self.loader.page else {
            return;
        };
        match result {
            Ok(response) => {
                // Moved by a redirect: the page is where it landed, with the fragment it was asked for.
                if let Some(landed) = response.url {
                    page.url = match url::split_fragment(&page.url).1 {
                        Some(f) if url::split_fragment(&landed).1.is_none() => format!("{landed}#{f}"),
                        _ => landed,
                    };
                    self.history[self.at] = page.url.clone();
                }
                self.prepare(&decode(&response.bytes), None);
            }
            Err(error) => {
                let html = format!(
                    "<html><head><title>Can't open the page</title></head><body>\
                     <h1>Can't open the page</h1><p>{}</p><p>{}</p></body></html>",
                    escape(&page.url),
                    escape(&error)
                );
                self.prepare(&html, Some(error));
            }
        }
    }

    /// Makes the page on its way's document from its markup, and asks for its style sheets.
    fn prepare(&mut self, html: &str, failed: Option<String>) {
        let Some(mut page) = self.loader.page.take() else {
            return;
        };
        let mut doc = Document::from_html(&page.url, html);
        complete(&mut doc);
        doc.set_stylesheet_with_origin(BROWSER_CSS_NAME, BROWSER_CSS, Origin::UserAgent);
        if self.scripting.is_some() {
            // A browser running scripts hides what's for those that don't.
            doc.set_stylesheet_with_origin(
                "<ruin-browser-scripting>",
                "noscript { display: none }",
                Origin::UserAgent,
            );
        }
        doc.set_event_log(true);
        page.base = base_href(&doc).map_or_else(|| page.url.clone(), |h| url::resolve(&page.url, &h));
        for href in doc.wanted_stylesheets() {
            let i = page.sheets.len();
            self.loader
                .ask(RequestKind::StyleSheet, url::resolve(&page.base, &href), Want::Sheet(i));
            page.sheets.push((href, None));
        }
        page.doc = Some(doc);
        page.failed = failed;
        self.loader.page = Some(page);
        self.show_if_ready();
    }

    /// Shows the page on its way once it and its style sheets are in, and asks for its images and scripts.
    /// Gives the page `doc` what the host set on the page shown, and its fonts.
    fn carry_settings(&mut self, doc: &mut Document) {
        let old = &mut self.doc;
        doc.set_jobs(old.jobs().clone());
        doc.set_effects(old.effects().clone());
        doc.set_layouts(old.layouts().clone());
        for look in old.claimed_looks() {
            doc.claim_look(look);
        }
        doc.set_media_preferences(old.media_preferences());
        doc.set_contrast_theme(old.contrast_theme());
        doc.set_media_input(old.media_input());
        doc.set_media_resolution(old.media_resolution());
        doc.set_system_fonts(old.engine_mut().system_fonts());
        for (family, data, info) in &self.fonts {
            doc.add_font(family, data.clone(), *info);
        }
    }

    fn show_if_ready(&mut self) {
        let ready = self
            .loader
            .page
            .as_ref()
            .is_some_and(|p| p.doc.is_some() && p.sheets.iter().all(|(_, s)| s.is_some()));
        if !ready {
            return;
        }
        let mut page = self.loader.page.take().expect("a page that's ready");
        let mut doc = page.doc.take().expect("a page that's in");
        // Again for what the sheets import: each time round loads some, and a page has only so many.
        loop {
            let wanted = doc.wanted_stylesheets();
            if wanted.is_empty() {
                break;
            }
            let asked = page.sheets.len();
            for href in wanted {
                if !page.sheets.iter().any(|(h, _)| *h == href) {
                    let url = url::resolve(&page.base, &href);
                    let i = page.sheets.len();
                    self.loader.ask(RequestKind::StyleSheet, url, Want::Sheet(i));
                    page.sheets.push((href, None));
                }
            }
            if page.sheets.len() > asked {
                page.doc = Some(doc);
                self.loader.page = Some(page);
                return;
            }
            doc.load_wanted(|href| {
                let answer = page.sheets.iter().find(|(h, s)| h == href && s.is_some());
                answer
                    .and_then(|(_, s)| s.clone())
                    .unwrap_or_else(|| Err("it was never asked for".into()))
            });
        }
        if let Some(engine) = &mut self.scripting {
            engine.unload(&mut self.doc);
        }
        self.loader.forget_shown();
        self.carry_settings(&mut doc);
        self.doc = doc;
        self.shown += 1;
        self.base = page.base;
        self.url = page.url;
        self.problems.clear();
        self.events = EventCursor::default();
        self.fragment = url::split_fragment(&self.url).1.map(str::to_string);
        self.outcomes.push_back(match page.failed {
            Some(error) => Navigation::Failed {
                url: self.url.clone(),
                error,
            },
            None => Navigation::Loaded(self.url.clone()),
        });

        for src in self.doc.wanted_images() {
            let url = url::resolve(&self.base, &src);
            self.loader.ask(RequestKind::Image, url, Want::Image(src));
        }
        self.ask_fonts();
        let scripts = scripts(&self.doc);
        if self.scripting.is_none() {
            self.skipped = scripts.len();
            return;
        }
        self.skipped = 0;
        for (i, (node, src, kind)) in scripts.into_iter().enumerate() {
            let slot = match src {
                Some(src) => {
                    let url = url::resolve(&self.base, &src);
                    self.loader.ask(RequestKind::Script, url.clone(), Want::Script(i));
                    Slot {
                        node,
                        url: Some(url),
                        kind,
                        text: None,
                    }
                }
                None => Slot {
                    node,
                    url: None,
                    kind,
                    text: Some(Ok(inline_text(&self.doc, node))),
                },
            };
            self.loader.scripts.push(slot);
        }
        self.run_ready_scripts();
    }

    /// Runs the page's scripts in page order, as far as those that are in go.
    fn run_ready_scripts(&mut self) {
        let Some(engine) = &mut self.scripting else {
            return;
        };
        let loader = &mut self.loader;
        while let Some(slot) = loader.scripts.get_mut(loader.next_script) {
            let Some(text) = slot.text.take() else {
                return;
            };
            loader.next_script += 1;
            match text {
                Ok(text) => {
                    let script = Script {
                        node: slot.node,
                        url: slot.url.clone(),
                        text,
                        kind: slot.kind.clone(),
                    };
                    engine.run(&mut self.doc, &script);
                }
                Err(e) => {
                    if let Some(n) = self.doc.tree().get(slot.node)
                        && let Some(source) = n.source
                    {
                        let url = slot.url.as_deref().unwrap_or_default();
                        self.problems.push(Diagnostic::error(
                            "missing-script",
                            source,
                            n.span,
                            format!("can't load the script `{url}`: {e}"),
                        ));
                    }
                }
            }
        }
    }
}

/// The page's `<base href>`, if it has one.
fn base_href(doc: &Document) -> Option<String> {
    let tree = doc.tree();
    let base = doc.atoms().get("base")?;
    let href = doc.atoms().get("href")?;
    tree.descendants(tree.root())
        .find_map(|n| Some(tree.element(n).filter(|e| e.tag == base)?.attr(href)?.value.to_string()))
}

/// The page's `script` elements in page order, with their `src` and `type`.
fn scripts(doc: &Document) -> Vec<(NodeId, Option<String>, String)> {
    let tree = doc.tree();
    let atoms = doc.atoms();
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

/// The code of an inline `script`: its source text, between its start tag and its end tag, which Ruin's tree
/// doesn't keep.
fn inline_text(doc: &Document, node: NodeId) -> String {
    let Some(n) = doc.tree().get(node) else {
        return String::new();
    };
    let Some(source) = n.source else {
        return String::new();
    };
    let source = doc.sources().get(source);
    // One that code made has no text there.
    if source.is_code() {
        return String::new();
    }
    let text = &source.text;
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
