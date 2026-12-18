//! The browser that isn't one: web pages, HTML and CSS written for browsers, shown with Sprig, fetched by the
//! host's own HTTP code.
//!
//! Experimental: only in a library built with the `browser` feature, and declared when `SPRIG_FEATURE_BROWSER` is
//! defined before this header is included. Its functions may change in any release.
//!
//! A browser asks for what it needs (a page, its style sheets, images and scripts) as requests, and the host
//! answers each whenever it has the bytes, from any thread. It shows a new page once the page and its style sheets
//! are in. Its page is a document of its own ([`sprig_browser_document`]), updated, drawn and given input as any
//! is. It runs no scripts: a page shows what its markup and style sheets say.
//!
//! ```c
//! SprigBrowser *browser = sprig_browser_new();
//! SprigDocument *page = sprig_browser_document(browser); // the same pointer whatever page is shown
//! sprig_browser_navigate(browser, "https://example.org/", SPRIG_NUL);
//! for (;;) {
//!     SprigRequest request;
//!     while (sprig_browser_next_request(browser, &request)) {
//!         my_http_get(request.url, request.id); // answers later with sprig_responder_respond
//!     }
//!     sprig_document_pointer_move(page, mouse_x, mouse_y); // input, as for any document
//!     SprigNavigation went;
//!     if (sprig_browser_poll(browser, &went) && went.kind == SPRIG_NAVIGATION_EXTERNAL) {
//!         my_open_url(went.url); // a mailto: link, say
//!     }
//!     sprig_document_update(page, width, height, scale);
//!     sprig_core_update(core, page);
//! }
//! ```

use std::ffi::c_char;

use sprig::FaceInfo;
use sprig::components::browser::{Browser, Navigation, RequestId, RequestKind, Responder, Response};

use crate::document::SprigDocument;
use crate::ffi::{
    Fail, Handle, SPRIG_ERROR_FORMAT, SPRIG_ERROR_IO, SprigStatus, SprigStr, free, guard, keep, put, utf8, with,
    with_status,
};

/// A browser: the pages it has shown and is loading, and its page's document. Make one with
/// [`sprig_browser_new`] and free it with [`sprig_browser_free`].
pub struct SprigBrowser {
    browser: Browser,
    /// The page shown, as a document the host draws: its `doc` is the browser's page between calls, lent to the
    /// browser during them. Owned here, freed with the browser.
    page: *mut SprigDocument,
    /// The strings last handed out.
    out: [String; 2],
    poisoned: bool,
}

impl Handle for SprigBrowser {
    const NAME: &'static str = "browser";

    fn poisoned(&mut self) -> &mut bool {
        &mut self.poisoned
    }
}

impl Drop for SprigBrowser {
    fn drop(&mut self) {
        // SAFETY: `page` came from `Box::into_raw` when the browser was made, and goes with it.
        unsafe { free(self.page) }
    }
}

impl SprigBrowser {
    /// Runs `f` on the browser with its page lent to it. A page it shows in its place becomes the page's
    /// document, as a new document: a core that drew the last page draws it from scratch.
    fn lend<T>(&mut self, f: impl FnOnce(&mut Browser) -> T) -> T {
        // SAFETY: the browser owns `page`, and the caller of every entry point promises the page isn't used by
        // another call while the browser is.
        let page = unsafe { &mut *self.page };
        let shown = self.browser.pages_shown();
        std::mem::swap(&mut page.doc, self.browser.document_mut());
        let result = f(&mut self.browser);
        std::mem::swap(&mut page.doc, self.browser.document_mut());
        if self.browser.pages_shown() != shown {
            page.new_page();
        }
        result
    }
}

/// What a request is for: [`SPRIG_REQUEST_PAGE`], [`SPRIG_REQUEST_STYLE_SHEET`], [`SPRIG_REQUEST_IMAGE`],
/// [`SPRIG_REQUEST_SCRIPT`] or [`SPRIG_REQUEST_FONT`].
pub type SprigRequestKind = u32;

/// A page to show.
pub const SPRIG_REQUEST_PAGE: SprigRequestKind = 0;
/// A style sheet a page links to. The page is shown once all of its are answered.
pub const SPRIG_REQUEST_STYLE_SHEET: SprigRequestKind = 1;
/// An image a page or its style sheets name.
pub const SPRIG_REQUEST_IMAGE: SprigRequestKind = 2;
/// A script a page names. A browser with no scripting engine never asks for one.
pub const SPRIG_REQUEST_SCRIPT: SprigRequestKind = 3;
/// A font file a page's `@font-face` rules name: TrueType, OpenType or WOFF2.
pub const SPRIG_REQUEST_FONT: SprigRequestKind = 4;

/// Something a browser needs: the bytes at `url`, an absolute address without a `#fragment`. Answer it by its
/// `id` (never 0).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SprigRequest {
    pub id: u64,
    pub kind: SprigRequestKind,
    pub url: SprigStr,
}

/// What a navigation did: one of the `SPRIG_NAVIGATION_` values.
pub type SprigNavigationKind = u32;

/// A page is shown, from `url`.
pub const SPRIG_NAVIGATION_LOADED: SprigNavigationKind = 0;
/// A page was asked for, from `url`: it's shown once its answers are in.
pub const SPRIG_NAVIGATION_REQUESTED: SprigNavigationKind = 1;
/// The page scrolled to the place `url` names (`#fragment`) on it.
pub const SPRIG_NAVIGATION_SCROLLED: SprigNavigationKind = 2;
/// A link to something other than a page (`mailto:`, `tel:`, another app): the host's to open, or not.
pub const SPRIG_NAVIGATION_EXTERNAL: SprigNavigationKind = 3;
/// The page at `url` couldn't be loaded, for the reason in `error`: the browser shows why, in its place.
pub const SPRIG_NAVIGATION_FAILED: SprigNavigationKind = 4;

/// What a navigation did, and where to. `error` is empty unless it failed.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SprigNavigation {
    pub kind: SprigNavigationKind,
    pub url: SprigStr,
    pub error: SprigStr,
}

/// Makes a browser showing an empty page (`about:blank`), whose requests the host answers. Returns null on a
/// failure.
#[unsafe(no_mangle)]
pub extern "C" fn sprig_browser_new() -> *mut SprigBrowser {
    guard(std::ptr::null_mut(), || {
        let mut browser = Browser::queued();
        // The page lives in the document handle between calls; the browser keeps an empty one in its place.
        let doc = std::mem::replace(browser.document_mut(), sprig::Document::new());
        let page = Box::into_raw(Box::new(SprigDocument::new(doc)));
        Ok(Box::into_raw(Box::new(SprigBrowser {
            browser,
            page,
            out: Default::default(),
            poisoned: false,
        })))
    })
}

/// Frees a browser and its page's document. Null does nothing. Answers its responders give after are dropped.
///
/// # Safety
///
/// `browser` is null or a browser from this library that isn't used again, and its document isn't either.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_browser_free(browser: *mut SprigBrowser) {
    // SAFETY: the caller promises `browser` is null or made by `Box::into_raw` and not used again.
    unsafe { free(browser) }
}

/// The page the browser shows, as a document to update, draw and give input to as any document is: the same
/// pointer whatever page is shown, valid until the browser is freed. Don't free it, and don't use it during a
/// call on its browser. When the browser shows another page, the document is a new one from then on: its node
/// handles, templates and classes are gone, a core draws it from scratch, and it needs an update before a core
/// can draw it (poll the browser before updating its page each frame). Null on a failure.
///
/// # Safety
///
/// `browser` is null or a live browser.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_browser_document(browser: *mut SprigBrowser) -> *mut SprigDocument {
    // SAFETY: the caller promises `browser` is null or live.
    unsafe { with(browser, std::ptr::null_mut(), |b| Ok(b.page)) }
}

/// A browser's navigation that ended as it began: an error page shows why it failed.
fn went(result: Result<(), String>) -> Result<(), Fail> {
    result.map_err(|e| Fail::new(SPRIG_ERROR_IO, e))
}

/// Loads the page at `address` (resolved against the page's, so a relative one works as a link does), after the
/// page in the history. The browser asks for it, and shows it once it's in ([`sprig_browser_poll`] says when);
/// the page shown stays until then. Fails with [`SPRIG_ERROR_IO`] when the address can't be loaded at all (a
/// `data:` address that doesn't decode): an error page shows why.
///
/// # Safety
///
/// `browser` is null or a live browser; `address` points to `len` readable bytes (to a NUL byte, for
/// `SPRIG_NUL`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_browser_navigate(
    browser: *mut SprigBrowser,
    address: *const c_char,
    len: usize,
) -> SprigStatus {
    // SAFETY: the caller promises `browser` is null or live, and `len` readable bytes at `address`.
    unsafe {
        with_status(browser, |b| {
            let address = utf8(address, len, "address")?;
            b.lend(|browser| went(browser.navigate(address)))
        })
    }
}

/// Shows `html` as the page at `address`, after the page in the history: markup the host has already, or made
/// itself. What it links to is asked for as a page's would be.
///
/// # Safety
///
/// `browser` is null or a live browser; `address` and `html` point to as many readable bytes as their lengths say.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_browser_show_html(
    browser: *mut SprigBrowser,
    address: *const c_char,
    address_len: usize,
    html: *const c_char,
    html_len: usize,
) -> SprigStatus {
    // SAFETY: the caller promises `browser` is null or live, and the strings readable.
    unsafe {
        with_status(browser, |b| {
            let address = utf8(address, address_len, "address")?;
            let html = utf8(html, html_len, "html")?;
            b.lend(|browser| browser.show_html(address, html));
            Ok(())
        })
    }
}

/// Loads the page again. Fails as [`sprig_browser_navigate`] does.
///
/// # Safety
///
/// `browser` is null or a live browser.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_browser_reload(browser: *mut SprigBrowser) -> SprigStatus {
    // SAFETY: the caller promises `browser` is null or live.
    unsafe { with_status(browser, |b| b.lend(|browser| went(browser.reload()))) }
}

/// Loads the page before this one in the history. Fails with
/// [`SPRIG_ERROR_RANGE`](crate::ffi::SPRIG_ERROR_RANGE) when there's none, and as [`sprig_browser_navigate`] does.
///
/// # Safety
///
/// `browser` is null or a live browser.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_browser_back(browser: *mut SprigBrowser) -> SprigStatus {
    // SAFETY: the caller promises `browser` is null or live.
    unsafe {
        with_status(browser, |b| {
            let back = b
                .lend(Browser::back)
                .ok_or_else(|| Fail::range("there's no page before this one"))?;
            went(back)
        })
    }
}

/// Loads the page after this one in the history. Fails with
/// [`SPRIG_ERROR_RANGE`](crate::ffi::SPRIG_ERROR_RANGE) when there's none, and as [`sprig_browser_navigate`] does.
///
/// # Safety
///
/// `browser` is null or a live browser.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_browser_forward(browser: *mut SprigBrowser) -> SprigStatus {
    // SAFETY: the caller promises `browser` is null or live.
    unsafe {
        with_status(browser, |b| {
            let forward = b
                .lend(Browser::forward)
                .ok_or_else(|| Fail::range("there's no page after this one"))?;
            went(forward)
        })
    }
}

/// Whether there's a page before this one in the history.
///
/// # Safety
///
/// `browser` is null or a live browser.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_browser_can_go_back(browser: *mut SprigBrowser) -> bool {
    // SAFETY: the caller promises `browser` is null or live.
    unsafe { with(browser, false, |b| Ok(b.browser.can_go_back())) }
}

/// Whether there's a page after this one in the history.
///
/// # Safety
///
/// `browser` is null or a live browser.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_browser_can_go_forward(browser: *mut SprigBrowser) -> bool {
    // SAFETY: the caller promises `browser` is null or live.
    unsafe { with(browser, false, |b| Ok(b.browser.can_go_forward())) }
}

/// Takes what came in since the last call and acts on it: the host's answers (showing a page whose answers are
/// all in), a link that was clicked, a `#fragment` to scroll to once the page is laid out. Call it each frame,
/// after giving the page its input and before updating it. Returns whether a navigation happened, and writes
/// what it did to `out` (unless null): one each call. Its strings are valid until the next call on the browser.
///
/// # Safety
///
/// `browser` is null or a live browser; `out` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_browser_poll(browser: *mut SprigBrowser, out: *mut SprigNavigation) -> bool {
    // SAFETY: the caller promises `browser` is null or live, and `out` null or writable.
    unsafe {
        with(browser, false, |b| {
            let Some(went) = b.lend(Browser::poll) else {
                return Ok(false);
            };
            let (kind, url, error) = match went {
                Navigation::Loaded(url) => (SPRIG_NAVIGATION_LOADED, url, String::new()),
                Navigation::Requested(url) => (SPRIG_NAVIGATION_REQUESTED, url, String::new()),
                Navigation::Scrolled(url) => (SPRIG_NAVIGATION_SCROLLED, url, String::new()),
                Navigation::External(url) => (SPRIG_NAVIGATION_EXTERNAL, url, String::new()),
                Navigation::Failed { url, error } => (SPRIG_NAVIGATION_FAILED, url, error),
            };
            let [url_out, error_out] = &mut b.out;
            let navigation = SprigNavigation {
                kind,
                url: keep(url_out, &url),
                error: keep(error_out, &error),
            };
            put(out, navigation);
            Ok(true)
        })
    }
}

/// The next thing the browser needs fetched: returns whether there is one, and writes it to `out` (unless null).
/// Its `url` is valid until the next call on the browser. Each request is handed out once.
///
/// # Safety
///
/// `browser` is null or a live browser; `out` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_browser_next_request(browser: *mut SprigBrowser, out: *mut SprigRequest) -> bool {
    // SAFETY: the caller promises `browser` is null or live, and `out` null or writable.
    unsafe {
        with(browser, false, |b| {
            let Some(request) = b.browser.next_request() else {
                return Ok(false);
            };
            let kind = match request.kind {
                RequestKind::Page => SPRIG_REQUEST_PAGE,
                RequestKind::StyleSheet => SPRIG_REQUEST_STYLE_SHEET,
                RequestKind::Image => SPRIG_REQUEST_IMAGE,
                RequestKind::Script => SPRIG_REQUEST_SCRIPT,
                RequestKind::Font => SPRIG_REQUEST_FONT,
            };
            let request = SprigRequest {
                id: request.id.get(),
                kind,
                url: keep(&mut b.out[0], &request.url),
            };
            put(out, request);
            Ok(true)
        })
    }
}

/// Whether the browser still wants an answer to request `id`: one for a page it has left isn't, and the host can
/// drop work on it.
///
/// # Safety
///
/// `browser` is null or a live browser.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_browser_wants(browser: *mut SprigBrowser, id: u64) -> bool {
    // SAFETY: the caller promises `browser` is null or live.
    unsafe { with(browser, false, |b| Ok(b.browser.wants(RequestId::from_raw(id)))) }
}

/// The answer that got its bytes: `len` of them from `bytes` (copied), from `url` when a redirect moved the request
/// (empty for the address asked for).
///
/// # Safety
///
/// `bytes` points to `len` readable bytes (or is null, with `len` 0); `url` to `url_len` (or `SPRIG_NUL`).
unsafe fn response(bytes: *const u8, len: usize, url: *const c_char, url_len: usize) -> Result<Response, Fail> {
    let bytes = if len == 0 {
        Vec::new()
    } else if bytes.is_null() {
        return Err(Fail::null("bytes"));
    } else {
        // SAFETY: the caller promises `len` readable bytes at `bytes`.
        unsafe { std::slice::from_raw_parts(bytes, len) }.to_vec()
    };
    // SAFETY: passed on from the caller.
    let url = unsafe { utf8(url, url_len, "url") }?;
    Ok(if url.is_empty() {
        Response::new(bytes)
    } else {
        Response::moved(bytes, url)
    })
}

/// Answers request `id` with its bytes, now: `len` of them from `bytes` (copied), and `url`, where they came from
/// when a redirect moved the request (null or empty for the address asked for: a page's relative links resolve
/// against it). An answer the browser no longer wants is dropped.
///
/// # Safety
///
/// `browser` is null or a live browser; `bytes` points to `len` readable bytes (or is null, with `len` 0); `url`
/// to `url_len` (to a NUL byte, for `SPRIG_NUL`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_browser_respond(
    browser: *mut SprigBrowser,
    id: u64,
    bytes: *const u8,
    len: usize,
    url: *const c_char,
    url_len: usize,
) -> SprigStatus {
    // SAFETY: the caller promises `browser` is null or live, and the bytes and string readable.
    unsafe {
        with_status(browser, |b| {
            let answer = response(bytes, len, url, url_len)?;
            b.lend(|browser| browser.respond(RequestId::from_raw(id), Ok(answer)));
            Ok(())
        })
    }
}

/// Answers request `id` with why there are no bytes for it (not found, no network): the browser shows an error
/// page in place of a page, and goes on without a style sheet, image or script, listing it in its diagnostics.
///
/// # Safety
///
/// `browser` is null or a live browser; `reason` points to `len` readable bytes (to a NUL byte, for `SPRIG_NUL`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_browser_fail(
    browser: *mut SprigBrowser,
    id: u64,
    reason: *const c_char,
    len: usize,
) -> SprigStatus {
    // SAFETY: the caller promises `browser` is null or live, and `len` readable bytes at `reason`.
    unsafe {
        with_status(browser, |b| {
            let reason = utf8(reason, len, "reason")?.to_owned();
            b.lend(|browser| browser.respond(RequestId::from_raw(id), Err(reason)));
            Ok(())
        })
    }
}

/// Answers a browser's requests from any thread, and from several at once: a network callback, a worker. The
/// browser takes the answers at its next [`sprig_browser_poll`]. Make one with [`sprig_browser_responder`], and
/// free it with [`sprig_responder_free`]; it may outlive its browser, whose answers are then dropped.
pub struct SprigResponder {
    responder: Responder,
}

/// A responder for the browser's requests. Returns null on a failure.
///
/// # Safety
///
/// `browser` is null or a live browser.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_browser_responder(browser: *mut SprigBrowser) -> *mut SprigResponder {
    // SAFETY: the caller promises `browser` is null or live.
    unsafe {
        with(browser, std::ptr::null_mut(), |b| {
            let responder = b.browser.responder();
            Ok(Box::into_raw(Box::new(SprigResponder { responder })))
        })
    }
}

/// The responder `r` points to.
///
/// # Safety
///
/// `r` is null or a live responder, which may be in use by other threads: only shared borrows are made of one.
unsafe fn responder<'a>(r: *const SprigResponder) -> Result<&'a Responder, Fail> {
    // SAFETY: the caller promises `r` is null or live; a responder is only ever borrowed shared, and its answers
    // go through a mutex.
    unsafe { r.as_ref() }
        .map(|r| &r.responder)
        .ok_or_else(|| Fail::null("responder"))
}

/// [`sprig_browser_respond`] from any thread: the browser takes the answer at its next poll.
///
/// # Safety
///
/// `r` is null or a live responder; `bytes` points to `len` readable bytes (or is null, with `len` 0); `url` to
/// `url_len` (to a NUL byte, for `SPRIG_NUL`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_responder_respond(
    r: *const SprigResponder,
    id: u64,
    bytes: *const u8,
    len: usize,
    url: *const c_char,
    url_len: usize,
) -> SprigStatus {
    crate::ffi::status(|| {
        // SAFETY: the caller promises `r` is null or live, and the bytes and string readable.
        let (responder, answer) = unsafe { (responder(r)?, response(bytes, len, url, url_len)?) };
        responder.respond(RequestId::from_raw(id), Ok(answer));
        Ok(())
    })
}

/// [`sprig_browser_fail`] from any thread: the browser takes the answer at its next poll.
///
/// # Safety
///
/// `r` is null or a live responder; `reason` points to `len` readable bytes (to a NUL byte, for `SPRIG_NUL`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_responder_fail(
    r: *const SprigResponder,
    id: u64,
    reason: *const c_char,
    len: usize,
) -> SprigStatus {
    crate::ffi::status(|| {
        // SAFETY: the caller promises `r` is null or live, and `len` readable bytes at `reason`.
        let (responder, reason) = unsafe { (responder(r)?, utf8(reason, len, "reason")?) };
        responder.respond(RequestId::from_raw(id), Err(reason.to_owned()));
        Ok(())
    })
}

/// Frees a responder. Null does nothing.
///
/// # Safety
///
/// `r` is null or a responder from this library that no thread uses again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_responder_free(r: *mut SprigResponder) {
    // SAFETY: the caller promises `r` is null or made by `Box::into_raw` and not used again.
    unsafe { free(r) }
}

/// The page's address. Valid until the next call on the browser.
///
/// # Safety
///
/// `browser` is null or a live browser.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_browser_url(browser: *mut SprigBrowser) -> SprigStr {
    // SAFETY: the caller promises `browser` is null or live.
    unsafe {
        with(browser, SprigStr::EMPTY, |b| {
            let SprigBrowser { browser, out, .. } = b;
            Ok(keep(&mut out[0], browser.url()))
        })
    }
}

/// The page's `<title>`, its whitespace collapsed: empty when it has none. Valid until the next call on the
/// browser.
///
/// # Safety
///
/// `browser` is null or a live browser.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_browser_title(browser: *mut SprigBrowser) -> SprigStr {
    // SAFETY: the caller promises `browser` is null or live.
    unsafe {
        with(browser, SprigStr::EMPTY, |b| {
            let title = b.lend(|browser| browser.title()).unwrap_or_default();
            Ok(keep(&mut b.out[0], &title))
        })
    }
}

/// Whether a page is on its way: asked for, or in with its style sheets still to come. The page shown stays
/// until it's in.
///
/// # Safety
///
/// `browser` is null or a live browser.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_browser_is_loading(browser: *mut SprigBrowser) -> bool {
    // SAFETY: the caller promises `browser` is null or live.
    unsafe { with(browser, false, |b| Ok(b.browser.is_loading())) }
}

/// The address of the page on its way: empty when none is. Valid until the next call on the browser.
///
/// # Safety
///
/// `browser` is null or a live browser.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_browser_loading_url(browser: *mut SprigBrowser) -> SprigStr {
    // SAFETY: the caller promises `browser` is null or live.
    unsafe {
        with(browser, SprigStr::EMPTY, |b| {
            let SprigBrowser { browser, out, .. } = b;
            Ok(keep(&mut out[0], browser.loading_url().unwrap_or("")))
        })
    }
}

/// How many of the page's scripts weren't run.
///
/// # Safety
///
/// `browser` is null or a live browser.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_browser_scripts_skipped(browser: *mut SprigBrowser) -> usize {
    // SAFETY: the caller promises `browser` is null or live.
    unsafe { with(browser, 0, |b| Ok(b.browser.scripts_skipped())) }
}

/// Everything about the page Sprig didn't show as a browser would, or couldn't load, as text with source lines:
/// its markup's and style sheets' diagnostics, missing images and style sheets, scripts that weren't run. Empty
/// when there's nothing. For the developer: the page's reader isn't shown any of it. Valid until the next call on
/// the browser.
///
/// # Safety
///
/// `browser` is null or a live browser.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_browser_diagnostics(browser: *mut SprigBrowser) -> SprigStr {
    // SAFETY: the caller promises `browser` is null or live.
    unsafe {
        with(browser, SprigStr::EMPTY, |b| {
            let rendered = b.lend(|browser| {
                let mut all = browser.diagnostics();
                let doc = browser.document();
                if let Some(frame) = doc.current() {
                    all.extend(frame.diagnostics.iter().cloned());
                }
                doc.render_diagnostics(&all)
            });
            Ok(keep(&mut b.out[0], &rendered))
        })
    }
}

/// Adds a font face for `font-family: <family>` to the page and every page after it, as
/// [`sprig_document_add_font`](crate::text::sprig_document_add_font) does for one document (whose fonts are that
/// page's alone). The host's other settings of the page (media input and resolution, preferences, effects, the
/// job pool, system fonts) carry on to the next page by themselves.
///
/// # Safety
///
/// `browser` is null or a live browser; `family` points to `family_len` readable bytes; `data` to `data_len`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_browser_add_font(
    browser: *mut SprigBrowser,
    family: *const c_char,
    family_len: usize,
    data: *const u8,
    data_len: usize,
    weight: u16,
    max_weight: u16,
    italic: bool,
) -> SprigStatus {
    // SAFETY: the caller promises `browser` is null or live, and the string and data readable.
    unsafe {
        with_status(browser, |b| {
            let family = utf8(family, family_len, "family")?;
            if data.is_null() {
                return Err(Fail::null("data"));
            }
            let data = std::slice::from_raw_parts(data, data_len).to_vec();
            let info = FaceInfo {
                weight,
                italic,
                variable_weight: (max_weight != 0).then_some((weight, max_weight)),
            };
            if !b.lend(|browser| browser.add_font(family, data, info)) {
                return Err(Fail::new(
                    SPRIG_ERROR_FORMAT,
                    format!("the data for {family:?} isn't a font"),
                ));
            }
            Ok(())
        })
    }
}
