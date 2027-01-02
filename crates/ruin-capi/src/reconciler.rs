//! Another way to write Ruin's pages: what a front end of your own needs, such as markup with Lua in it, or a DSL in
//! your language. It says its whole page from top to bottom, again whenever something may have changed, and Ruin
//! matches that with what it said last time and changes only what differs. A matched element is the same node as
//! before, so it keeps its focus, scroll offset, typed text, hover and transitions.
//!
//! ```c
//! RuinReconciler *page = ruin_reconciler_new(doc, RUIN_NO_NODE);
//! // Each time:
//! ruin_reconciler_begin(page, doc);
//! ruin_reconciler_open(page, doc, &(RuinElement){.tag = ruin_str("ul"), .site = RUIN_HERE});
//! for (int i = 0; i < count; i++) {
//!     ruin_reconciler_open(page, doc, &(RuinElement){.tag = ruin_str("li"), .key = ruin_str(items[i].id)});
//!     ruin_reconciler_text(page, doc, ruin_str(items[i].name));
//!     ruin_reconciler_close(page, doc);
//! }
//! ruin_reconciler_close(page, doc);
//! if (ruin_reconciler_end(page, doc) == RUIN_CHANGED) { /* the next update draws something new */ }
//! ```
//!
//! An element with a key is matched with the last build's of the same tag and key in the same parent, wherever it was
//! among the others; one without, by its place among those of its tag without one. An attribute or a text is set when
//! what the front end says differs from what it last said, so one the app sets on the node itself stays until then, and
//! other nodes that the app puts among the front end's are left alone. No function here calls back.

use ruin::NodeId;
use ruin::document::EditError;
use ruin::reconcile::{Element, Reconciler};

use crate::document::{RUIN_NO_NODE, RuinDocument, RuinNode, handle_of};
use crate::ffi::{
    Fail, Handle, RUIN_CHANGE_FAILED, RUIN_CHANGED, RUIN_ERROR_PANIC, RUIN_ERROR_STATE, RUIN_OK, RUIN_UNCHANGED,
    RuinChange, RuinStatus, RuinStr, free, keep, last_failure, ruin_last_status, slice, string, utf8, with,
    with_change,
};
use crate::site::{RuinSite, names};
use crate::tree::RuinAttr;

/// Builds a front end's page in one node of the document it was made for, which each call is given too. Free it before
/// that document.
pub struct RuinReconciler {
    page: Reconciler,
    document: u64,
    out: String,
    poisoned: bool,
}

impl Handle for RuinReconciler {
    const NAME: &'static str = "reconciler";
    fn poisoned(&mut self) -> &mut bool {
        &mut self.poisoned
    }
}

/// An element as a front end says it, for [`ruin_reconciler_open`]. Everything but the tag may be left zero. Ruin copies
/// what it needs during the call.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinElement {
    pub tag: RuinStr,
    /// What tells it from its parent's other elements of the same tag, whatever order they come in: an item's id. Empty
    /// for none.
    pub key: RuinStr,
    /// Its attributes, `class`, `id` and `style` too. Of one given twice the first counts.
    #[cfg_attr(abi, optional)]
    pub attrs: *const RuinAttr,
    pub attr_count: usize,
    /// Where the author wrote it, for what's wrong with it to be reported there: `RUIN_HERE`, or the front end's own file
    /// and line. A null `file` for none.
    pub site: RuinSite,
}

/// Why a call was refused, as a failure.
fn refused(e: EditError) -> Fail {
    match e {
        EditError::Stale => Fail::new(
            RUIN_ERROR_STATE,
            "no build is under way, or what it builds in was removed from the page",
        ),
        _ => Fail::new(RUIN_ERROR_STATE, e.to_string()),
    }
}

/// Runs `f` on the reconciler and its document. A panic leaves both unusable.
///
/// # Safety
///
/// Each is null or live, and nothing else uses them during the call.
unsafe fn both<T>(
    r: *mut RuinReconciler,
    doc: *mut RuinDocument,
    fail: T,
    f: impl FnOnce(&mut RuinReconciler, &mut RuinDocument) -> Result<T, Fail>,
) -> T {
    // SAFETY: passed on from the caller, who promises both are null or live.
    unsafe {
        with(r, fail, |r| {
            let done = with(doc, None, |d| {
                if d.id != r.document {
                    return Err(Fail::new(
                        RUIN_ERROR_STATE,
                        "the reconciler was made for another document",
                    ));
                }
                f(r, d).map(Some)
            });
            done.ok_or_else(|| {
                let status = ruin_last_status();
                r.poisoned |= status == RUIN_ERROR_PANIC;
                last_failure(status)
            })
        })
    }
}

/// Whether it changed the page, as C has it.
fn told(change: ruin::Change) -> RuinChange {
    if change.changed() { RUIN_CHANGED } else { RUIN_UNCHANGED }
}

/// Makes a reconciler that builds in `root`, an element of the page: [`RUIN_NO_NODE`] for its body. What's in it
/// already stays, after what's built. Returns null on a failure.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(
    abi,
    returns(owned),
    free_before(doc),
    element(no = "the reconciler builds in it, with a handle of its own")
)]
pub unsafe extern "C" fn ruin_reconciler_new(doc: *mut RuinDocument, root: RuinNode) -> *mut RuinReconciler {
    // SAFETY: passed on from the caller.
    unsafe { make(doc, root, Reconciler::new) }
}

/// The same as [`ruin_reconciler_new`], after what's in `root` already: for what goes over a page that something else
/// makes, such as the dialogs and menus of a component that's deep in it. Several can share a root, and each leaves what the
/// others built alone. Returns null on a failure.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(
    abi,
    returns(owned),
    free_before(doc),
    element(no = "the reconciler builds in it, with a handle of its own")
)]
pub unsafe extern "C" fn ruin_reconciler_at_end(doc: *mut RuinDocument, root: RuinNode) -> *mut RuinReconciler {
    // SAFETY: passed on from the caller.
    unsafe { make(doc, root, Reconciler::at_end) }
}

/// # Safety
///
/// `doc` is null or a live document.
unsafe fn make(doc: *mut RuinDocument, root: RuinNode, new: fn(NodeId) -> Reconciler) -> *mut RuinReconciler {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, std::ptr::null_mut(), |d| {
            let root = if root == RUIN_NO_NODE {
                d.doc
                    .body()
                    .ok_or_else(|| Fail::new(RUIN_ERROR_STATE, "the page has no body"))?
            } else {
                d.node(root)?
            };
            if d.doc.tree().element(root).is_none() {
                return Err(Fail::range("the root isn't an element"));
            }
            Ok(Box::into_raw(Box::new(RuinReconciler {
                page: new(root),
                document: d.id,
                out: String::new(),
                poisoned: false,
            })))
        })
    }
}

/// Frees a reconciler; null does nothing. What it built stays in the page ([`ruin_reconciler_clear`] removes it).
///
/// # Safety
///
/// `r` is null, or a live reconciler that's not used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_reconciler_free(r: *mut RuinReconciler) {
    // SAFETY: the caller gives up a live reconciler, or null.
    unsafe { free(r) }
}

/// Starts a build. One that was started and not ended is given up on first, as [`ruin_reconciler_cancel`] does. Fails with
/// [`RUIN_ERROR_STATE`] when what it builds in is no longer in the page.
///
/// # Safety
///
/// `r` is null or a live reconciler, and `doc` null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_reconciler_begin(r: *mut RuinReconciler, doc: *mut RuinDocument) -> RuinStatus {
    // SAFETY: the caller promises both are null or live.
    unsafe {
        let done = both(r, doc, false, |r, d| {
            r.page.begin(&mut d.doc).map_err(refused)?;
            Ok(true)
        });
        if done { RUIN_OK } else { ruin_last_status() }
    }
}

/// Puts `element` next in what's open, and opens it: what follows goes into it until [`ruin_reconciler_close`]. Returns its
/// node, the last build's when it's matched with one. Returns [`RUIN_NO_NODE`] on a failure, and then nothing was opened,
/// so there's nothing to close: with [`RUIN_ERROR_STATE`] when there's no build under way, or when what it goes into was
/// removed from the page since it was opened.
///
/// # Safety
///
/// `r` is null or a live reconciler, and `doc` null or a live document. `element` is null or readable, as are the strings
/// and attributes it names.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_reconciler_open(
    r: *mut RuinReconciler,
    doc: *mut RuinDocument,
    element: *const RuinElement,
) -> RuinNode {
    // SAFETY: the caller promises both are null or live, and the element and what it names null or readable.
    unsafe {
        both(r, doc, RUIN_NO_NODE, |r, d| {
            let e = element.as_ref().ok_or_else(|| Fail::null("element"))?;
            let tag = utf8(e.tag, "tag")?;
            if tag.is_empty() {
                return Err(Fail::range("an element needs a tag"));
            }
            let key = utf8(e.key, "key")?;
            let given = slice(e.attrs, e.attr_count)?;
            // Most have few, which need no memory of their own.
            let (mut few, mut many) = ([("", ""); 16], Vec::new());
            let attrs = if given.len() <= few.len() {
                &mut few[..given.len()]
            } else {
                many.resize(given.len(), ("", ""));
                &mut many[..]
            };
            for (to, a) in attrs.iter_mut().zip(given) {
                *to = (utf8(a.name, "attribute name")?, utf8(a.value, "attribute value")?);
            }
            let mut said = Element::new(tag).attrs(attrs);
            if !key.is_empty() {
                said = said.key(key);
            }
            if !e.site.file.is_null() {
                let (file, function) = names(e.site)?;
                said = said.at(file, e.site.line, e.site.column).within(function);
            }
            Ok(handle_of(r.page.open(&mut d.doc, &said).map_err(refused)?))
        })
    }
}

/// Puts `text` next in what's open, and returns its node. Returns [`RUIN_NO_NODE`] when [`ruin_reconciler_open`] would.
///
/// # Safety
///
/// `r` is null or a live reconciler, and `doc` null or a live document. `text` is readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_reconciler_text(
    r: *mut RuinReconciler,
    doc: *mut RuinDocument,
    text: RuinStr,
) -> RuinNode {
    // SAFETY: the caller promises both are null or live, and the text readable.
    unsafe {
        both(r, doc, RUIN_NO_NODE, |r, d| {
            let text = string(text)?;
            Ok(handle_of(r.page.text(&mut d.doc, text).map_err(refused)?))
        })
    }
}

/// Closes the element last opened: the last build's in it that weren't in this one are removed. With none open it's a
/// problem in [`ruin_reconciler_diagnostics`], and nothing else.
///
/// # Safety
///
/// `r` is null or a live reconciler, and `doc` null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_reconciler_close(r: *mut RuinReconciler, doc: *mut RuinDocument) -> RuinStatus {
    // SAFETY: the caller promises both are null or live.
    unsafe {
        let done = both(r, doc, false, |r, d| {
            r.page.close(&mut d.doc);
            Ok(true)
        });
        if done { RUIN_OK } else { ruin_last_status() }
    }
}

/// Ends the build: what the last one had that this one didn't is removed. Says whether the build changed the page:
/// [`RUIN_UNCHANGED`] when there's nothing new to draw. An element that's still open is closed, and is a problem in
/// [`ruin_reconciler_diagnostics`].
///
/// # Safety
///
/// `r` is null or a live reconciler, and `doc` null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_reconciler_end(r: *mut RuinReconciler, doc: *mut RuinDocument) -> RuinChange {
    // SAFETY: the caller promises both are null or live.
    unsafe { both(r, doc, RUIN_CHANGE_FAILED, |r, d| Ok(told(r.page.end(&mut d.doc)))) }
}

/// Gives up on the build under way, as when the author's code fails halfway: what it built stays, and so does what it
/// hadn't come to yet, as the last build left it. The next build goes on from there. Says whether what was built changed
/// the page. Nothing happens when there's none under way.
///
/// # Safety
///
/// `r` is null or a live reconciler, and `doc` null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_reconciler_cancel(r: *mut RuinReconciler, doc: *mut RuinDocument) -> RuinChange {
    // SAFETY: the caller promises both are null or live.
    unsafe { both(r, doc, RUIN_CHANGE_FAILED, |r, d| Ok(told(r.page.cancel(&mut d.doc)))) }
}

/// Removes all that was built. The next build starts anew.
///
/// # Safety
///
/// `r` is null or a live reconciler, and `doc` null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_reconciler_clear(r: *mut RuinReconciler, doc: *mut RuinDocument) -> RuinStatus {
    // SAFETY: the caller promises both are null or live.
    unsafe {
        let done = both(r, doc, false, |r, d| {
            r.page.clear(&mut d.doc);
            Ok(true)
        });
        if done { RUIN_OK } else { ruin_last_status() }
    }
}

/// What was wrong with how the last build was put together, as text with source lines: two elements in one parent with
/// the same key, and opens and closes that don't pair up. Empty when nothing was. What's wrong with the elements
/// themselves is in [`ruin_document_diagnostics`](crate::document::ruin_document_diagnostics). Valid until the next call
/// on the reconciler.
///
/// # Safety
///
/// `r` is null or a live reconciler, and `doc` null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_reconciler_diagnostics(r: *mut RuinReconciler, doc: *mut RuinDocument) -> RuinStr {
    // SAFETY: the caller promises both are null or live.
    unsafe {
        both(r, doc, RuinStr::EMPTY, |r, d| {
            let rendered = d.doc.render_diagnostics(r.page.diagnostics());
            Ok(keep(&mut r.out, &rendered))
        })
    }
}

/// Gives the text of `file`, a front end's own source that elements are placed in ([`RuinElement`]'s `site`,
/// [`ruin_document_set_site`](crate::site::ruin_document_set_site)), for what's reported there to show the line. Give it
/// again when the file changes. Ruin copies it.
///
/// # Safety
///
/// `doc` is null or a live document; `file` and `text` are readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_source_text(
    doc: *mut RuinDocument,
    file: RuinStr,
    text: RuinStr,
) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live, and both strings readable.
    unsafe {
        with_change(doc, |d| {
            let file = utf8(file, "file")?;
            if file.is_empty() {
                return Err(Fail::range("the file needs a name"));
            }
            Ok(d.doc.set_source_text(file, utf8(text, "text")?))
        })
    }
}

/// Gives `component`, one of a front end's own, styles that reach its elements alone: those that
/// [`ruin_document_set_styled_by`] names it for. So its rules can be short, `button` or `.name`, whatever the rest of the
/// page has. What's wrong with them is reported in `file`, the author's, at the line and column it has in `css`: put spaces
/// and newlines for what's around it in the file. Given again, they take the place of those it had, and an empty `css`
/// takes those away.
///
/// A component's rule wins over one of the page's that's as specific. `@keyframes`, `@font-face` and `@property` name
/// things for the whole page.
///
/// # Safety
///
/// `doc` is null or a live document; `component`, `file` and `css` are readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_component_stylesheet(
    doc: *mut RuinDocument,
    component: RuinStr,
    file: RuinStr,
    css: RuinStr,
) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live, and the strings readable.
    unsafe {
        with_change(doc, |d| {
            let component = utf8(component, "component")?;
            if component.is_empty() {
                return Err(Fail::range("the component needs a name"));
            }
            let (file, css) = (utf8(file, "file")?, utf8(css, "css")?);
            Ok(d.doc.set_component_stylesheet(component, file, css))
        })
    }
}

/// Says which of a front end's components have their own styles reach element `node`
/// ([`ruin_document_set_component_stylesheet`]), in place of those it had: the component it's written in first, and then,
/// for the element a component is made of, the one that uses it. Of two whose rules are as specific, the later wins, so
/// whoever uses a component can style it. Call it after [`ruin_reconciler_open`] for the element; the same names as it has
/// are no change. No `count` is none.
///
/// # Safety
///
/// `doc` is null or a live document; `components` is null when `count` is 0, or has `count` readable strings.
#[cfg_attr(
    abi,
    element(no = "a front end says it of what it builds, and it isn't for its users")
)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_styled_by(
    doc: *mut RuinDocument,
    node: RuinNode,
    components: *const RuinStr,
    count: usize,
) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live, and `components` readable.
    unsafe {
        with_change(doc, |d| {
            let node = d.node(node)?;
            let given = slice(components, count)?;
            let names: Result<Vec<&str>, Fail> = given.iter().map(|&n| utf8(n, "component")).collect();
            Ok(d.doc.set_styled_by(node, &names?))
        })
    }
}
