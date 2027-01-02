//! Documents: a page from HTML and CSS, its input, and its updates.
//!
//! Positions given to and taken from a document are in the target's pixels, as given to `ruin_document_update`:
//! CSS pixels times its scale. Strings returned by a document stay valid until the next call on it.

#![cfg_attr(abi, values(RuinOutcome = RUIN_OUTCOME_*, RuinOrigin = RUIN_ORIGIN_*))]

use std::sync::atomic::Ordering;

use ruin::atomic::AtomicU64;
use ruin::{Damage, Document, Input, KeyOutcome, NodeId, Response, StyleError, Template, User, Viewport};

use crate::ffi::{
    Fail, Handle, RUIN_ERROR_FORMAT, RUIN_ERROR_IO, RUIN_ERROR_STATE, RuinChange, RuinStatus, RuinStr, free, guard,
    handle, keep, put, status, utf8, with, with_change, with_status,
};
use ruin::Change;

/// A page: its markup, style sheets, fonts, layout, input state and the frame its last update made. Make one with
/// [`ruin_document_from_html`] or [`ruin_document_open`], and free it with [`ruin_document_free`].
pub struct RuinDocument {
    pub(crate) doc: Document,
    /// Which document this is, for a core to tell when it's given another.
    pub(crate) id: u64,
    /// How many updates it had.
    pub(crate) seq: u64,
    /// What its last update changed, kept until the next update gives it back.
    pub(crate) damage: Option<Damage>,
    /// The target's size in pixels, and the scale, of the last update.
    pub(crate) size: (u32, u32),
    pub(crate) scale: f32,
    pub(crate) media_resolution_override: Option<ruin::MediaResolution>,
    /// Who input comes from.
    pub(crate) user: User,
    /// The last string handed out.
    pub(crate) out: String,
    /// The templates made, to find by their handles.
    pub(crate) templates: Vec<Template>,
    /// Registered class handles, addressed by the C class value.
    pub(crate) classes: Vec<ruin::ClassId>,
    /// What it was last cooked to.
    pub(crate) cooked: Vec<u8>,
    /// The files the host said it can't have.
    pub(crate) refused: crate::files::Refused,
    /// What the last check of the page found.
    pub(crate) problems: crate::problems::Problems,
    /// The strings of the last dropped item handed out.
    pub(crate) item_out: [String; 4],
    #[cfg(feature = "inspector")]
    pub(crate) inspector: Option<Box<crate::inspector::State>>,
    /// The changes to controls the host draws, waiting to be taken.
    pub(crate) look_changes: std::collections::VecDeque<ruin::document::LookChange>,
    /// The perf overlay, once it's been asked for.
    pub(crate) perf: Option<Box<crate::perf::Perf>>,
    /// A 3D view's frame being recorded (`ruin_view3d_begin`).
    #[cfg(feature = "views3d")]
    pub(crate) drawing3d: Option<Box<crate::views3d::Drawing3d>>,
    /// Goes with the document, for gizmos drawn in it to tell that it's gone.
    #[cfg(feature = "views3d")]
    pub(crate) alive: std::sync::Arc<()>,
    /// What the page drew, when the host last asked.
    pub(crate) shapes: crate::shapes::Shapes,
    /// The ranges of text last found, and the rectangles of the last one asked for.
    pub(crate) found: Vec<crate::marks::RuinTextRange>,
    pub(crate) text_rects: Vec<RuinRect>,
    /// Each user's accessibility tree, as the host was last given it.
    pub(crate) access: [Option<Box<crate::access::Feed>>; 8],
    poisoned: bool,
}

impl Handle for RuinDocument {
    const NAME: &'static str = "document";

    fn poisoned(&mut self) -> &mut bool {
        &mut self.poisoned
    }
}

/// A page that a Rust crate makes, and hands to C or C++ by its address for `ruin_model_*` and the rest: Unreal's plugin does.
impl From<Document> for RuinDocument {
    fn from(doc: Document) -> RuinDocument {
        RuinDocument::new(doc)
    }
}

impl std::ops::Deref for RuinDocument {
    type Target = Document;

    fn deref(&self) -> &Document {
        &self.doc
    }
}

impl std::ops::DerefMut for RuinDocument {
    fn deref_mut(&mut self) -> &mut Document {
        &mut self.doc
    }
}

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

impl RuinDocument {
    pub(crate) fn new(doc: Document) -> RuinDocument {
        RuinDocument {
            doc,
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            seq: 0,
            damage: None,
            size: (1, 1),
            scale: 1.0,
            media_resolution_override: None,
            user: User::FIRST,
            out: String::new(),
            templates: Vec::new(),
            classes: Vec::new(),
            cooked: Vec::new(),
            refused: Default::default(),
            problems: Default::default(),
            item_out: Default::default(),
            #[cfg(feature = "inspector")]
            inspector: None,
            look_changes: Default::default(),
            perf: None,
            #[cfg(feature = "views3d")]
            drawing3d: None,
            #[cfg(feature = "views3d")]
            alive: Default::default(),
            shapes: Default::default(),
            found: Vec::new(),
            text_rects: Vec::new(),
            access: Default::default(),
            poisoned: false,
        }
    }

    pub(crate) fn update_frame(&mut self, width: u32, height: u32, scale: f32) -> RuinDamage {
        if let Some(old) = self.damage.take() {
            self.doc.give_back_damage(old);
        }
        let (width, height) = (width.max(1), height.max(1));
        self.doc.set_media_resolution(
            self.media_resolution_override
                .unwrap_or_else(|| ruin::MediaResolution::dppx(scale).expect("validated scale")),
        );
        let damage = self.doc.update(Viewport {
            width: width as f32 / scale,
            height: height as f32 / scale,
            auto_height: false,
        });
        self.size = (width, height);
        self.scale = scale;
        self.seq += 1;
        let kind = match &damage {
            Damage::None => RUIN_DAMAGE_NONE,
            Damage::Paint(_) => RUIN_DAMAGE_PAINT,
            Damage::Splice(_) => RUIN_DAMAGE_SPLICE,
            Damage::Full => RUIN_DAMAGE_FULL,
        };
        self.damage = Some(damage);
        if let Some(perf) = self.perf.as_mut() {
            perf.update(&mut self.doc, self.size, scale);
        }
        #[cfg(feature = "inspector")]
        if let Some(inspector) = self.inspector.as_mut() {
            inspector.update(&mut self.doc, self.size, scale, kind != RUIN_DAMAGE_NONE);
        }
        kind
    }

    /// Makes this a new document for the page `doc` now holds, which replaced the one it held: a core draws it
    /// from scratch once it's updated, and what was made for the old page (templates, classes) is gone.
    #[cfg(feature = "browser")]
    pub(crate) fn new_page(&mut self) {
        self.id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        self.seq = 0;
        self.damage = None;
        self.templates.clear();
        self.classes.clear();
        self.refused = Default::default();
        self.item_out = Default::default();
        self.look_changes.clear();
        self.shapes = Default::default();
        // A shown perf overlay starts over on the new page.
        if let Some(perf) = self.perf.as_mut() {
            perf.restart();
        }
        #[cfg(feature = "inspector")]
        {
            self.inspector = None;
        }
    }

    /// The live node handle `h` stands for.
    pub(crate) fn node(&self, h: RuinNode) -> Result<NodeId, Fail> {
        NodeId::from_bits(h)
            .filter(|&n| self.doc.tree().get(n).is_some())
            .ok_or_else(|| Fail::range(format!("{h:#x} isn't a node of this document (removed, or never one)")))
    }

    /// A position in target pixels, in CSS pixels.
    pub(crate) fn css(&self, x: f32, y: f32) -> (f32, f32) {
        (x / self.scale, y / self.scale)
    }

    /// Sends `input` from the document's user, and says what it did.
    pub(crate) fn send(&mut self, input: Input<'_>) -> RuinResponse {
        // The perf overlay's key, and the pointer over it, before the inspector and the page.
        if crate::perf::hears(self, self.user)
            && let Some(perf) = self.perf.as_mut()
            && perf.input(input)
        {
            return RuinResponse {
                taken: true,
                ..RuinResponse::default()
            };
        }
        #[cfg(feature = "inspector")]
        if self.user == User::FIRST
            && let Some(inspector) = self.inspector.as_mut()
            && inspector.input(&mut self.doc, input)
        {
            // Overlay nodes never escape as outcomes belonging to the inspected page.
            return RuinResponse {
                taken: true,
                ..RuinResponse::default()
            };
        }
        let r = self.doc.input(self.user, input);
        self.response(r)
    }

    pub(crate) fn response(&mut self, r: Response) -> RuinResponse {
        let (outcome, node) = outcome(r.outcome);
        RuinResponse {
            taken: r.taken,
            outcome,
            node: node.map_or(RUIN_NO_NODE, handle_of),
            unscrolled_x: r.unscrolled.0 * self.scale,
            unscrolled_y: r.unscrolled.1 * self.scale,
        }
    }
}

/// An element or text node of a document: a number the document hands out, the same for the same node, 0 for none.
/// It stays the node's while the node is in the document; once the node is removed, the number names nothing (a
/// call given it fails with [`RUIN_ERROR_RANGE`](crate::ffi::RUIN_ERROR_RANGE)), even after its place is reused.
pub type RuinNode = u64;

/// No node.
pub const RUIN_NO_NODE: RuinNode = 0;

/// The handle of `node`: its id's bits, the same each time.
pub(crate) fn handle_of(node: NodeId) -> RuinNode {
    node.to_bits()
}

/// What a document's update changed, which a core redraws: nothing, some commands in place, a splice of commands
/// out and in, or everything. A core does what each needs by itself; it's for a host's own decisions (whether to
/// present a new frame, say).
pub type RuinDamage = u32;

/// Nothing changed: the last frame is still right (running transitions move with the clock alone).
pub const RUIN_DAMAGE_NONE: RuinDamage = 0;
/// Some commands changed in place: a color, a hover, a caret.
pub const RUIN_DAMAGE_PAINT: RuinDamage = 1;
/// Commands were taken out and others put in: a scroll container's children sliding into and out of view.
pub const RUIN_DAMAGE_SPLICE: RuinDamage = 2;
/// Everything is new.
pub const RUIN_DAMAGE_FULL: RuinDamage = 3;
/// The update failed: [`ruin_last_error`](crate::ffi::ruin_last_error) says why.
pub const RUIN_DAMAGE_ERROR: RuinDamage = u32::MAX;

/// What an input did that's the host's to act on (see [`RuinResponse::outcome`]): nothing.
pub const RUIN_OUTCOME_IGNORED: u32 = 0;
/// The focus moved to the node, and its scroll containers scrolled to show it.
pub const RUIN_OUTCOME_FOCUSED: u32 = 1;
/// Taken, with nothing more to do yet: Space pressing a button.
pub const RUIN_OUTCOME_PRESSED: u32 = 2;
/// The node, a button or link, was activated, as a click would: what that does is the host's to do.
pub const RUIN_OUTCOME_ACTIVATED: u32 = 3;
/// The node's value, a text field's or range input's, changed; the node, a checkbox or radio button, was checked
/// or unchecked; or the node, a select, chose another option: [`ruin_document_value`],
/// [`ruin_document_checked`](crate::controls::ruin_document_checked) and
/// [`ruin_document_selected_option`](crate::controls::ruin_document_selected_option) have it.
pub const RUIN_OUTCOME_EDITED: u32 = 4;
/// The caret or selection in the node, a text field, moved.
pub const RUIN_OUTCOME_CARET: u32 = 5;
/// Enter in the node, a text field: what submitting does is the host's to do. (Enter in a textarea types a line
/// break instead.)
pub const RUIN_OUTCOME_SUBMITTED: u32 = 6;
/// The user copied text: [`ruin_document_copied`] has it, for the host's clipboard.
pub const RUIN_OUTCOME_COPIED: u32 = 7;
/// The user cut text from the node: copied, and deleted.
pub const RUIN_OUTCOME_CUT: u32 = 8;
/// The user asked to paste into the node: the host sends its clipboard's text with
/// [`ruin_document_text`](crate::input::ruin_document_text).
pub const RUIN_OUTCOME_PASTE: u32 = 9;
/// A key scrolled the node, a scroll container.
pub const RUIN_OUTCOME_SCROLLED: u32 = 10;
/// A drag was dropped on the node, a drop target:
/// [`ruin_document_dropped_item`](crate::drag::ruin_document_dropped_item) has what it carried.
pub const RUIN_OUTCOME_DROPPED: u32 = 11;
/// An arrow found nowhere to go from the node, which keeps the focus and matches `:nav-blocked`. `taken` says
/// whether a wall stopped it (a `navscope`, a `nav-*` route to itself); when it's false, nothing on the whole
/// page lies that way, for a host that scrolls the page to scroll it.
pub const RUIN_OUTCOME_BLOCKED: u32 = 12;
/// Something newer than this header knows.
pub const RUIN_OUTCOME_OTHER: u32 = 255;

/// An outcome's number, and the node it names.
pub(crate) fn outcome(o: KeyOutcome) -> (u32, Option<NodeId>) {
    match o {
        KeyOutcome::Ignored => (RUIN_OUTCOME_IGNORED, None),
        KeyOutcome::Focused(n) => (RUIN_OUTCOME_FOCUSED, Some(n)),
        KeyOutcome::Pressed => (RUIN_OUTCOME_PRESSED, None),
        KeyOutcome::Activated(n) => (RUIN_OUTCOME_ACTIVATED, Some(n)),
        KeyOutcome::Edited(n) => (RUIN_OUTCOME_EDITED, Some(n)),
        KeyOutcome::Caret(n) => (RUIN_OUTCOME_CARET, Some(n)),
        KeyOutcome::Submitted(n) => (RUIN_OUTCOME_SUBMITTED, Some(n)),
        KeyOutcome::Copied(n) => (RUIN_OUTCOME_COPIED, Some(n)),
        KeyOutcome::Cut(n) => (RUIN_OUTCOME_CUT, Some(n)),
        KeyOutcome::Paste(n) => (RUIN_OUTCOME_PASTE, Some(n)),
        KeyOutcome::Scrolled(n) => (RUIN_OUTCOME_SCROLLED, Some(n)),
        KeyOutcome::Dropped(n) => (RUIN_OUTCOME_DROPPED, Some(n)),
        KeyOutcome::Blocked { node, .. } => (RUIN_OUTCOME_BLOCKED, Some(node)),
        _ => (RUIN_OUTCOME_OTHER, None),
    }
}

/// What an input did.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinResponse {
    /// Whether the page took it: the pointer is over one of its elements (the root and the body count when they have
    /// a background), a button went down on one, a key or text did something. A host that shares input with a game
    /// passes on what wasn't taken. `ruin_document_set_takes` has a page take the pointer all over, or nothing.
    pub taken: bool,
    /// What it did that's the host's to act on: [`RUIN_OUTCOME_IGNORED`] and the rest.
    #[cfg_attr(abi, values(RuinOutcome))]
    pub outcome: u32,
    /// The node the outcome names, or [`RUIN_NO_NODE`].
    pub node: RuinNode,
    /// Of a scroll, what no scroll container on the page took, in target pixels: the host scrolls its view by it,
    /// or passes it on.
    pub unscrolled_x: f32,
    pub unscrolled_y: f32,
}

/// A rectangle in target pixels.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// The response to give when an input fails: nothing taken.
pub(crate) const FAILED: RuinResponse = RuinResponse {
    taken: false,
    outcome: RUIN_OUTCOME_IGNORED,
    node: RUIN_NO_NODE,
    unscrolled_x: 0.0,
    unscrolled_y: 0.0,
};

/// Makes a document from a page's HTML, with its `<style>` elements. It opens no files: hand over those that the page names
/// ([`ruin_document_wanted_file`](crate::files::ruin_document_wanted_file)), or draw it without them. Problems in it are
/// diagnostics ([`ruin_document_diagnostics`]), not failures. Returns null on a failure (the HTML isn't UTF-8).
///
/// # Safety
///
/// `html` is readable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(owned))]
pub unsafe extern "C" fn ruin_document_from_html(html: RuinStr) -> *mut RuinDocument {
    guard(std::ptr::null_mut(), || {
        // SAFETY: the caller promises a readable `html`.
        let html = unsafe { utf8(html, "html") }?;
        Ok(opened(Document::from_html("page.html", html)))
    })
}

/// Makes a document from an HTML file at `path` (UTF-8), with the style sheets it links, read from beside it.
/// Returns null on a failure: [`RUIN_ERROR_IO`] when the file can't be read.
///
/// # Safety
///
/// `path` is readable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(owned))]
pub unsafe extern "C" fn ruin_document_open(path: RuinStr) -> *mut RuinDocument {
    guard(std::ptr::null_mut(), || {
        // SAFETY: the caller promises a readable `path`.
        let path = unsafe { utf8(path, "path") }?;
        let doc = Document::open(path).map_err(|e| Fail::new(RUIN_ERROR_IO, format!("can't read {path}: {e}")))?;
        Ok(opened(doc))
    })
}

/// A page of the host's, with the emoji the library was built with.
#[cfg_attr(not(feature = "emoji"), allow(unused_mut))]
pub(crate) fn opened(mut doc: Document) -> *mut RuinDocument {
    #[cfg(feature = "emoji")]
    ruin_emoji::add_to(&mut doc);
    Box::into_raw(Box::new(RuinDocument::new(doc)))
}

/// For live reload: carries what users did in `old`, an earlier version of the same page, over to `doc`, a new
/// one not updated yet. Scrolled places, focus, the text selection, and what's been typed, checked and picked
/// come along; elements are matched by `id`, or by their place under the nearest element with one. Their numbers are
/// others in `doc`, so look up again those you kept, or use [`ruin_document_find`]. A control
/// whose markup changed keeps the new markup's value. Registered effects are shared with the new page,
/// replacing its registrations; their host data is released after the last referencing page/frame. Defined
/// layouts are shared the same way. The worker pool is shared too, replacing the new page's pool. The inspector
/// moves to the new page, enabled and open as it was, unless that has its own open: its document stays the same one.
/// Free `old` after.
///
/// # Safety
///
/// `doc` and `old` are null or live, different documents.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_keep_state_from(doc: *mut RuinDocument, old: *mut RuinDocument) -> RuinStatus {
    if std::ptr::eq(doc, old) {
        return status(|| Err(Fail::new(RUIN_ERROR_STATE, "doc and old are the same document")));
    }
    // SAFETY: the caller promises both are null or live, and they're different, so the borrows don't overlap.
    unsafe {
        with_status(doc, |d| {
            let old = handle(old)?;
            d.doc.keep_state_from(&old.doc);
            d.media_resolution_override = old.media_resolution_override;
            d.doc.set_effects(old.doc.effects().clone());
            d.doc.set_layouts(old.doc.layouts().clone());
            #[cfg(feature = "inspector")]
            if d.inspector.as_ref().is_none_or(|i| i.overlay.is_none())
                && let Some(mut inspector) = old.inspector.take()
            {
                inspector.replace_page(&old.doc, &mut d.doc);
                d.inspector = Some(inspector);
            }
            Ok(())
        })
    }
}

/// Frees a document. Null does nothing. A core that drew it draws whatever it's given next from scratch.
///
/// # Safety
///
/// `doc` is null or a document from this library that isn't used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_free(doc: *mut RuinDocument) {
    // SAFETY: the caller promises `doc` is null or a document made by `Box::into_raw` and not used again.
    unsafe { free(doc) }
}

/// Adds an author style sheet after the page's own (`name` is for diagnostics).
///
/// # Safety
///
/// `doc` is null or a live document; `name` and `css` are readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_stylesheet(
    doc: *mut RuinDocument,
    name: RuinStr,
    css: RuinStr,
) -> RuinChange {
    // SAFETY: the caller promises the same document and string validity as the origin setter.
    unsafe { ruin_document_set_stylesheet_origin(doc, name, css, RUIN_ORIGIN_AUTHOR) }
}

/// Browser defaults; important declarations here outrank all other stylesheet origins.
pub const RUIN_ORIGIN_USER_AGENT: u32 = 0;
/// Host/user preferences, including accessibility overrides. Important user rules beat author rules.
pub const RUIN_ORIGIN_USER: u32 = 1;
/// Page and application styling, including inline styles.
pub const RUIN_ORIGIN_AUTHOR: u32 = 2;

/// Adds or replaces a named style sheet with a `RUIN_ORIGIN_*` origin. Normal priority is author, user, then user
/// agent; important priority reverses that order. An invalid origin fails with `RUIN_ERROR_RANGE` and changes
/// nothing. The strings are copied before returning.
///
/// # Safety
///
/// `doc` is null or a live document; `name` and `css` are readable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(origin = RuinOrigin))]
pub unsafe extern "C" fn ruin_document_set_stylesheet_origin(
    doc: *mut RuinDocument,
    name: RuinStr,
    css: RuinStr,
    origin: u32,
) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live, and the strings readable.
    unsafe {
        with_change(doc, |d| {
            let origin = match origin {
                RUIN_ORIGIN_USER_AGENT => ruin::style::Origin::UserAgent,
                RUIN_ORIGIN_USER => ruin::style::Origin::User,
                RUIN_ORIGIN_AUTHOR => ruin::style::Origin::Author,
                _ => return Err(Fail::range("unknown stylesheet origin")),
            };
            let name = utf8(name, "name")?;
            let css = utf8(css, "css")?;
            Ok(d.doc.set_stylesheet_with_origin(name, css, origin))
        })
    }
}

/// Decodes an image file's `len` bytes (PNG, JPEG, GIF, WebP, ICO, QOI, BMP, TGA, DDS or KTX2, whatever its name) and
/// shows it in every `img` whose `src` is `src`, replacing one given before under that name. Fails with
/// [`RUIN_ERROR_FORMAT`] when the bytes aren't an image it reads. The bytes are copied (or decoded) before it
/// returns.
///
/// # Safety
///
/// `doc` is null or a live document; `src` is readable; `bytes` points to `len` readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_load_image(
    doc: *mut RuinDocument,
    src: RuinStr,
    bytes: *const u8,
    len: usize,
) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live, and `src` and `bytes` readable.
    unsafe {
        with_status(doc, |d| {
            let src = utf8(src, "src")?;
            let bytes = byte_slice(bytes, len, "bytes")?;
            d.doc
                .load_image(src, bytes)
                .map_err(|e| Fail::new(RUIN_ERROR_FORMAT, format!("{src}: {e}")))
        })
    }
}

/// Shows `width` by `height` straight-alpha RGBA8 pixels, rows top to bottom (`width * height * 4` bytes at
/// `pixels`, copied before it returns), in every `img` whose `src` is `src`: for an image the host made or decoded
/// itself.
///
/// # Safety
///
/// `doc` is null or a live document; `src` is readable, and `pixels` to
/// `width * height * 4`.
#[unsafe(no_mangle)]
#[cfg_attr(abi, count(pixels = width * height * 4))]
pub unsafe extern "C" fn ruin_document_set_image_rgba(
    doc: *mut RuinDocument,
    src: RuinStr,
    width: u32,
    height: u32,
    pixels: *const u8,
) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live, `src` readable and `pixels` as many bytes as its size.
    unsafe {
        with_change(doc, |d| {
            let src = utf8(src, "src")?;
            let len = (width as usize)
                .checked_mul(height as usize)
                .and_then(|n| n.checked_mul(4))
                .ok_or_else(|| Fail::new(RUIN_ERROR_FORMAT, format!("{width} by {height} is too big")))?;
            let pixels = byte_slice(pixels, len, "pixels")?.to_vec();
            let image = ruin::image::Image::from_rgba8(width, height, pixels)
                .map_err(|e| Fail::new(RUIN_ERROR_FORMAT, format!("{src}: {e}")))?;
            Ok(d.doc.set_image(src, std::sync::Arc::new(image)))
        })
    }
}

/// Forgets the image given under `src`: the `img`s showing it are empty until another is.
///
/// # Safety
///
/// `doc` is null or a live document; `src` is readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_remove_image(doc: *mut RuinDocument, src: RuinStr) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live, and `src` readable.
    unsafe {
        with_status(doc, |d| {
            let src = utf8(src, "src")?;
            d.doc.remove_image(src);
            Ok(())
        })
    }
}

/// `len` bytes at `ptr`, which may be null only when `len` is 0.
///
/// # Safety
///
/// `ptr` is null or points to `len` readable bytes that stay unchanged while they're used.
pub(crate) unsafe fn byte_slice<'a>(ptr: *const u8, len: usize, what: &str) -> Result<&'a [u8], Fail> {
    match ptr.is_null() {
        true if len == 0 => Ok(&[]),
        true => Err(Fail::null(what)),
        // SAFETY: the caller promises `len` readable bytes at `ptr`.
        false => Ok(unsafe { std::slice::from_raw_parts(ptr, len) }),
    }
}

/// Sets the document's clock, in seconds: what transitions, animations and carets run on. A host sets it every
/// frame, before [`ruin_document_update`].
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_time(doc: *mut RuinDocument, seconds: f64) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with_change(doc, |d| Ok(d.doc.set_time(seconds))) }
}

/// Whether a transition or animation is running or an animated picture plays, so the clock moving changes what's drawn.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_is_animating(doc: *mut RuinDocument) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, false, |d| Ok(d.doc.is_animating())) }
}

/// When the document next changes by itself, in seconds on its own clock (`ruin_document_set_time`): the current time
/// while something moves with every frame, the time of its next frame when only animated pictures (GIF, WebP or PNG files)
/// play, and -1 when nothing does. A host that sleeps until then, unless there's input, draws no more often than the
/// document changes. It holds from an update to the next change.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, fails(-1))]
pub unsafe extern "C" fn ruin_document_next_frame_at(doc: *mut RuinDocument) -> f64 {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, -1.0, |d| Ok(d.doc.next_frame_at().unwrap_or(-1.0))) }
}

/// Has the host draw a frame when the document's clock comes to `seconds`, though nothing on the page moves before it: for
/// a timer of a front end's own. The soonest one asked for counts, and [`ruin_document_next_frame_at`] says it.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_wake_at(doc: *mut RuinDocument, seconds: f64) {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, (), |d| {
            d.doc.wake_at(seconds);
            Ok(())
        });
    }
}

/// Brings the document's frame up to date for a target `width` by `height` pixels at `scale` pixels per CSS pixel
/// (the page lays out `width / scale` CSS pixels wide), doing only the work what changed since the last update
/// needs, and returns what changed. Input sent since is part of it. Call it once a frame, then
/// `ruin_core_update`.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, fails(RUIN_DAMAGE_ERROR))]
pub unsafe extern "C" fn ruin_document_update(
    doc: *mut RuinDocument,
    width: u32,
    height: u32,
    scale: f32,
) -> RuinDamage {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, RUIN_DAMAGE_ERROR, |d| {
            if !(scale.is_finite() && scale > 0.0) {
                return Err(Fail::range(format!("a scale of {scale} isn't above 0")));
            }
            Ok(d.update_frame(width, height, scale))
        })
    }
}

/// Writes the size of the laid-out page, in target pixels, to `width` and `height` (either may be null): taller
/// than the target when the page scrolls.
///
/// # Safety
///
/// `doc` is null or a live document; `width` and `height` are null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, out(width, height))]
pub unsafe extern "C" fn ruin_document_page_size(
    doc: *mut RuinDocument,
    width: *mut f32,
    height: *mut f32,
) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live, and the outputs null or writable.
    unsafe {
        with_status(doc, |d| {
            let frame = d.doc.current().ok_or_else(not_updated)?;
            let (w, h) = frame.layout.size;
            put(width, w * d.scale);
            put(height, h * d.scale);
            Ok(())
        })
    }
}

fn not_updated() -> Fail {
    Fail::new(
        RUIN_ERROR_STATE,
        "the document has no frame yet: call ruin_document_update first",
    )
}

/// The element whose `id` attribute is `id`, or [`RUIN_NO_NODE`].
///
/// # Safety
///
/// `doc` is null or a live document; `id` is readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_element(doc: *mut RuinDocument, id: RuinStr) -> RuinNode {
    // SAFETY: the caller promises `doc` is null or live, and the string readable.
    unsafe {
        with(doc, RUIN_NO_NODE, |d| {
            let id = utf8(id, "id")?;
            Ok(d.doc.element_by_id(id).map_or(RUIN_NO_NODE, handle_of))
        })
    }
}

/// The element whose `id` attribute is `id`, as [`ruin_document_element`] finds it, for a program that keeps a name rather
/// than a number, and asks each time it uses the element. `last` is what this returned for the same name before, or
/// [`RUIN_NO_NODE`]: while that's still the one, it's returned without a search. When it isn't, as after the page was loaded
/// again or the element made anew, the page is searched. [`RUIN_NO_NODE`] when there's none.
///
/// With a `key`, it's the row with that key in the list whose `id` is `id`: the first element in it whose `data-key`
/// attribute is `key`, as `{{for …}}` puts on each row it makes when the list has one. A `key` with a null `ptr` is none.
///
/// # Safety
///
/// `doc` is null or a live document; `id` and `key` are readable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, optional(key, last), element(no = "it finds one by its name"))]
pub unsafe extern "C" fn ruin_document_find(
    doc: *mut RuinDocument,
    id: RuinStr,
    key: RuinStr,
    last: RuinNode,
) -> RuinNode {
    // SAFETY: the caller promises `doc` is null or live, and the strings readable.
    unsafe {
        with(doc, RUIN_NO_NODE, |d| {
            let id = utf8(id, "id")?;
            let key = if key.ptr.is_null() {
                None
            } else {
                Some(utf8(key, "key")?)
            };
            let found = d.doc.find_element(id, key, NodeId::from_bits(last));
            Ok(found.map_or(RUIN_NO_NODE, handle_of))
        })
    }
}

/// Replaces a text node's text, or an element's first text child's; an element with nothing in it gets the text as
/// its content. A `textarea`'s is its starting value, which shows until a user edits it. Fails with
/// [`RUIN_ERROR_RANGE`](crate::ffi::RUIN_ERROR_RANGE) for an element that holds only other elements (give the one the
/// text belongs in), and for one that never shows text of its own, such as `img` or `input`
/// (`ruin_document_set_value` sets a field's).
///
/// # Safety
///
/// `doc` is null or a live document; `text` is readable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(set))]
pub unsafe extern "C" fn ruin_document_set_text(doc: *mut RuinDocument, node: RuinNode, text: RuinStr) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live, and the string readable.
    unsafe {
        with_change(doc, |d| {
            let t = utf8(text, "text")?;
            let n = d.node(node)?;
            if !d.doc.takes_text(n) {
                let tag = d
                    .doc
                    .tree()
                    .element(n)
                    .map_or("document", |e| d.doc.atoms().name(e.tag));
                let why = if d.doc.tree().children(n).next().is_some() {
                    "holds only other elements: give the one the text belongs in"
                } else {
                    "never shows text of its own"
                };
                return Err(Fail::range(format!("node {node}, a `{tag}`, {why}")));
            }
            Ok(d.doc.set_text(n, t))
        })
    }
}

/// Adds class `name` to an element, or takes it away when `on` is false. The name must be one nonempty token without
/// ASCII whitespace (it fails with `RUIN_ERROR_FORMAT` otherwise). A removed node fails with `RUIN_ERROR_RANGE`, and
/// one that isn't an element with `RUIN_ERROR_STATE`. For repeated edits, register a class with `ruin_document_class`
/// and use `ruin_document_set_class_id`.
///
/// # Safety
///
/// `doc` is null or a live document; `name` is readable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(method))]
pub unsafe extern "C" fn ruin_document_set_class(
    doc: *mut RuinDocument,
    node: RuinNode,
    name: RuinStr,
    on: bool,
) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live, and the string readable.
    unsafe {
        with_change(doc, |d| {
            let name = utf8(name, "class")?;
            let n = d.node(node)?;
            let class = d.doc.class(name).map_err(crate::classes::failure)?;
            Ok(Change::when(
                d.doc
                    .set_class_id(n, class, on)
                    .result()
                    .map_err(crate::classes::failure)?,
            ))
        })
    }
}

/// Sets attribute `name` of an element to `value`, or removes it when `value` has a null `ptr`.
///
/// # Safety
///
/// `doc` is null or a live document; `name` and `value` are readable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, optional(value), element(method = set_attribute))]
pub unsafe extern "C" fn ruin_document_set_attr(
    doc: *mut RuinDocument,
    node: RuinNode,
    name: RuinStr,
    value: RuinStr,
) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live, and the strings readable.
    unsafe {
        with_change(doc, |d| {
            let name = utf8(name, "name")?;
            let value = if value.ptr.is_null() {
                None
            } else {
                Some(utf8(value, "value")?)
            };
            let n = d.node(node)?;
            Ok(d.doc.set_attr(n, name, value))
        })
    }
}

/// Sets one CSS property of an element, `width` say, in its `style` attribute, and leaves what else is in there.
/// A null or empty `value` takes the property away. `value` is as CSS writes it: `40%`, or `40% !important`.
/// Fails with [`RUIN_ERROR_FORMAT`] when that isn't one declaration Ruin takes, a misspelled property say, and
/// [`RUIN_ERROR_STATE`] for a node that isn't an element; `ruin_last_error` says why, and the element
/// stays as it was.
///
/// # Safety
///
/// `doc` is null or a live document; `property` and `value` are readable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, optional(value), element(method))]
pub unsafe extern "C" fn ruin_document_set_style(
    doc: *mut RuinDocument,
    node: RuinNode,
    property: RuinStr,
    value: RuinStr,
) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live, and the strings readable.
    unsafe {
        with_change(doc, |d| {
            let property = utf8(property, "property")?;
            let value = if value.ptr.is_null() {
                None
            } else {
                Some(utf8(value, "value")?)
            };
            let n = d.node(node)?;
            Ok(Change::when(d.doc.set_style(n, property, value).result().map_err(
                |e| match e {
                    StyleError::StaleNode => Fail::range(e.to_string()),
                    StyleError::NotAnElement => Fail::new(RUIN_ERROR_STATE, e.to_string()),
                    StyleError::Invalid(why) => Fail::new(RUIN_ERROR_FORMAT, why),
                },
            )?))
        })
    }
}

/// A text field's value, as typed (a textarea's with its line breaks); a range input's number, as text; a checkbox's or radio button's `value` (`on`
/// without one); a select's chosen option's `value` (or its text). Empty for a node that's none of these. Valid until the next call on the document.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(get))]
pub unsafe extern "C" fn ruin_document_value(doc: *mut RuinDocument, node: RuinNode) -> RuinStr {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, RuinStr::EMPTY, |d| {
            let n = d.node(node)?;
            let RuinDocument { doc, out, .. } = d;
            Ok(keep(out, doc.value(n).unwrap_or("")))
        })
    }
}

/// Writes where an element is drawn in the last frame to `out`, in target pixels: its border box, moved by the
/// scroll containers it's in. Fails with [`RUIN_ERROR_RANGE`](crate::ffi::RUIN_ERROR_RANGE) when it isn't
/// drawn.
///
/// # Safety
///
/// `doc` is null or a live document; `out` is null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(get = rect))]
pub unsafe extern "C" fn ruin_document_element_rect(
    doc: *mut RuinDocument,
    node: RuinNode,
    out: *mut RuinRect,
) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live, and `out` null or writable.
    unsafe {
        with_status(doc, |d| {
            let n = d.node(node)?;
            let r = d
                .doc
                .element_rect(n)
                .ok_or_else(|| Fail::range(format!("node {node} isn't drawn")))?;
            let s = d.scale;
            put(
                out,
                RuinRect {
                    x: r.x * s,
                    y: r.y * s,
                    width: r.w * s,
                    height: r.h * s,
                },
            );
            Ok(())
        })
    }
}

/// The text last copied or cut ([`RUIN_OUTCOME_COPIED`], [`RUIN_OUTCOME_CUT`]), for the host's clipboard. Valid
/// until the next call on the document.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_copied(doc: *mut RuinDocument) -> RuinStr {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, RuinStr::EMPTY, |d| {
            let RuinDocument { doc, out, .. } = d;
            Ok(keep(out, doc.copied()))
        })
    }
}

/// Every problem found in the page's markup and CSS so far, as text with source lines and fixes: empty when there
/// are none. Valid until the next call on the document. [`ruin_document_check`](crate::problems::ruin_document_check)
/// gives them one by one, with likely mistakes besides.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_diagnostics(doc: *mut RuinDocument) -> RuinStr {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, RuinStr::EMPTY, |d| {
            let mut all = d.doc.diagnostics();
            if let Some(frame) = d.doc.current() {
                all.extend(frame.diagnostics.iter().cloned());
            }
            let rendered = d.doc.render_diagnostics(&all);
            Ok(keep(&mut d.out, &rendered))
        })
    }
}

/// An image Ruin made: `width` by `height` pixels of straight-alpha RGBA8, rows top to bottom, `len` bytes. Free
/// it with [`ruin_image_free`].
#[repr(C)]
#[derive(Debug)]
pub struct RuinImage {
    pub width: u32,
    pub height: u32,
    pub pixels: *mut u8,
    pub len: usize,
}

/// Draws the last frame with Ruin's CPU reference renderer, at the last update's scale, into a new image at
/// `out`: what every GPU backend is checked against.
///
/// # Safety
///
/// `doc` is null or a live document; `out` is null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, required(out))]
pub unsafe extern "C" fn ruin_document_render_cpu(doc: *mut RuinDocument, out: *mut RuinImage) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live, and `out` null or writable.
    unsafe {
        with_status(doc, |d| {
            if out.is_null() {
                return Err(Fail::null("out"));
            }
            let scale = d.scale;
            let (frame, engine) = d.doc.current_with_engine().ok_or_else(not_updated)?;
            let image = ruin::paint::cpu::render(&frame.display_list.scaled(scale), engine);
            let pixels = Box::into_raw(image.pixels.into_boxed_slice());
            put(
                out,
                RuinImage {
                    width: image.width,
                    height: image.height,
                    pixels: pixels.cast::<u8>(),
                    len: pixels.len(),
                },
            );
            Ok(())
        })
    }
}

/// Draws the last frame over a backdrop, composed before drawing rather than after image export.
/// `background` is straight-alpha RGBA8, red in the low byte. An opaque backdrop preserves additive
/// effect light that cannot be represented by straight-alpha RGBA8 over transparency. Free with ruin_image_free.
///
/// # Safety
/// `doc` is null or live and exclusively used; `out` is null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, required(out))]
pub unsafe extern "C" fn ruin_document_render_cpu_over(
    doc: *mut RuinDocument,
    background: u32,
    out: *mut RuinImage,
) -> RuinStatus {
    // SAFETY: the caller provides a live exclusive document and writable output.
    unsafe {
        with_status(doc, |d| {
            if out.is_null() {
                return Err(Fail::null("out"));
            }
            let scale = d.scale;
            let (frame, engine) = d.doc.current_with_engine().ok_or_else(not_updated)?;
            let mut renderer = ruin::paint::cpu::Renderer::new();
            renderer.set_backdrop(crate::effect_shapes::color(background));
            let image = renderer.render(&frame.display_list.scaled(scale), engine, None);
            let pixels = Box::into_raw(image.pixels.clone().into_boxed_slice());
            put(
                out,
                RuinImage {
                    width: image.width,
                    height: image.height,
                    pixels: pixels.cast::<u8>(),
                    len: pixels.len(),
                },
            );
            Ok(())
        })
    }
}

/// Frees an image's pixels and empties it. Null, or an empty image, does nothing.
///
/// # Safety
///
/// `image` is null or an image from [`ruin_document_render_cpu`] or [`ruin_document_render_cpu_over`], not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_image_free(image: *mut RuinImage) {
    status(|| {
        // SAFETY: the caller promises `image` is null or a live image; `as_mut` turns null into `None`.
        let Some(image) = (unsafe { image.as_mut() }) else {
            return Ok(());
        };
        if !image.pixels.is_null() {
            let slice = std::ptr::slice_from_raw_parts_mut(image.pixels, image.len);
            // SAFETY: the pixels came from `Box::into_raw` of a boxed slice of `len` bytes, freed only here.
            drop(unsafe { Box::from_raw(slice) });
        }
        *image = RuinImage {
            width: 0,
            height: 0,
            pixels: std::ptr::null_mut(),
            len: 0,
        };
        Ok(())
    });
}
