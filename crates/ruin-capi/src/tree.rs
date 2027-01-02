//! Building a page without markup, and walking it: elements and text made, moved and removed, templates copied
//! in, and a node's parent, children and tag.
//!
//! Every edit is taken in by the next `ruin_document_update`. A node's handle stays its own until it's removed;
//! a removed node's handle (and its subtree's) then names nothing, and calls given it fail with
//! [`RUIN_ERROR_RANGE`](crate::ffi::RUIN_ERROR_RANGE).

use ruin::dom::NodeKind;
use ruin::{EditError, NodeId};

use crate::document::{RUIN_NO_NODE, RuinDocument, RuinNode, handle_of};
use crate::ffi::{Fail, RUIN_ERROR_STATE, RuinStatus, RuinStr, keep, put, utf8, with, with_status};

/// An attribute for [`ruin_document_create_element`]: its name and value.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinAttr {
    pub name: RuinStr,
    pub value: RuinStr,
}

/// Markup parsed once by [`ruin_document_template`], to copy into the page with
/// [`ruin_document_insert_template`]: 0 for none.
pub type RuinTemplate = u64;

/// No template.
pub const RUIN_NO_TEMPLATE: RuinTemplate = 0;

/// Why an edit was refused, as a failure.
fn refused(e: EditError) -> Fail {
    match e {
        EditError::Stale => Fail::range(e.to_string()),
        _ => Fail::new(RUIN_ERROR_STATE, e.to_string()),
    }
}

impl RuinDocument {
    /// The parent and the child to insert before that `parent` and `before` stand for ([`RUIN_NO_NODE`] for
    /// `before`: after the last child).
    fn place(&self, parent: RuinNode, before: RuinNode) -> Result<(NodeId, Option<NodeId>), Fail> {
        let before = if before == RUIN_NO_NODE {
            None
        } else {
            Some(self.node(before)?)
        };
        Ok((self.node(parent)?, before))
    }

    /// The template `t` stands for.
    fn template_of(&self, t: RuinTemplate) -> Result<ruin::Template, Fail> {
        self.templates
            .iter()
            .copied()
            .find(|x| x.node().to_bits() == t)
            .ok_or_else(|| Fail::range(format!("{t:#x} isn't a template of this document")))
    }

    /// A link `node` has to another, by `step`.
    fn step(&self, node: RuinNode, step: impl Fn(&ruin::dom::Node) -> Option<NodeId>) -> Result<RuinNode, Fail> {
        let n = self.node(node)?;
        Ok(self.doc.tree().get(n).and_then(step).map_or(RUIN_NO_NODE, handle_of))
    }
}

/// The page's `<body>`, where what's built goes, or [`RUIN_NO_NODE`] when it has none.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_body(doc: *mut RuinDocument) -> RuinNode {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, RUIN_NO_NODE, |d| Ok(d.doc.body().map_or(RUIN_NO_NODE, handle_of))) }
}

/// Makes an element `tag` with the `count` attributes at `attrs`, puts it into `parent` before its child `before`
/// ([`RUIN_NO_NODE`]: after its last child), and returns it; [`RUIN_NO_NODE`] when it fails. Nothing is
/// parsed, and what's made is what [`ruin_document_insert_html`] makes of the same element: an `input` is a text
/// field. Names are lowercased. One Ruin doesn't know is in
/// [`ruin_document_diagnostics`](crate::document::ruin_document_diagnostics), as markup's are.
///
/// # Safety
///
/// `doc` is null or a live document; `tag` is readable; `attrs` points to `count` readable
/// attributes (it may be null when `count` is 0), each pointing to readable strings.
#[unsafe(no_mangle)]
#[cfg_attr(abi, optional(before), element(method = add_element))]
pub unsafe extern "C" fn ruin_document_create_element(
    doc: *mut RuinDocument,
    parent: RuinNode,
    before: RuinNode,
    tag: RuinStr,
    attrs: *const RuinAttr,
    count: usize,
) -> RuinNode {
    // SAFETY: the caller promises `doc` is null or live, and the strings and attributes readable.
    unsafe {
        with(doc, RUIN_NO_NODE, |d| {
            let tag = utf8(tag, "tag")?;
            let attrs = if count == 0 {
                &[][..]
            } else if attrs.is_null() {
                return Err(Fail::null("attrs"));
            } else {
                std::slice::from_raw_parts(attrs, count)
            };
            let mut pairs = Vec::with_capacity(attrs.len());
            for a in attrs {
                pairs.push((utf8(a.name, "attribute name")?, utf8(a.value, "attribute value")?));
            }
            let (parent, before) = d.place(parent, before)?;
            let n = d.doc.create_element(parent, before, tag, &pairs).map_err(refused)?;
            Ok(handle_of(n))
        })
    }
}

/// Makes a text node of `text`, puts it into `parent` before its child `before` ([`RUIN_NO_NODE`]: after its last
/// child), and returns it; [`RUIN_NO_NODE`] when it fails.
///
/// # Safety
///
/// `doc` is null or a live document; `text` is readable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, optional(before), element(method = add_text))]
pub unsafe extern "C" fn ruin_document_create_text(
    doc: *mut RuinDocument,
    parent: RuinNode,
    before: RuinNode,
    text: RuinStr,
) -> RuinNode {
    // SAFETY: the caller promises `doc` is null or live, and the string readable.
    unsafe {
        with(doc, RUIN_NO_NODE, |d| {
            let text = utf8(text, "text")?;
            let (parent, before) = d.place(parent, before)?;
            let n = d.doc.create_text(parent, before, text).map_err(refused)?;
            Ok(handle_of(n))
        })
    }
}

/// Parses `html` and puts what it makes into `parent` before its child `before` ([`RUIN_NO_NODE`]: after its last
/// child). Writes how many top-level nodes it made to `count`, and the first `cap` of them, in order, to `out`.
/// Markup errors are reported with the page's diagnostics; a `<style>` or `<link>` in it is reported and not
/// applied (add style sheets with `ruin_document_set_stylesheet`).
///
/// # Safety
///
/// `doc` is null or a live document; `html` is readable; `out` is null or has room for `cap`
/// nodes; `count` is null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, count(out = cap), total(out = count), optional(before), element(method = add_html))]
pub unsafe extern "C" fn ruin_document_insert_html(
    doc: *mut RuinDocument,
    parent: RuinNode,
    before: RuinNode,
    html: RuinStr,
    out: *mut RuinNode,
    cap: usize,
    count: *mut usize,
) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live, the string readable, and `out` and `count` null or
    // writable for as many as they say.
    unsafe {
        with_status(doc, |d| {
            let html = utf8(html, "html")?;
            let (parent, before) = d.place(parent, before)?;
            let made = d.doc.insert_html(parent, before, html).map_err(refused)?;
            if !out.is_null() {
                for (i, &n) in made.iter().take(cap).enumerate() {
                    *out.add(i) = handle_of(n);
                }
            }
            put(count, made.len());
            Ok(())
        })
    }
}

/// Moves `node` and its subtree into `parent` before its child `before` ([`RUIN_NO_NODE`]: after its last
/// child). It keeps its interaction state, and the users' pointers, presses and focus stay on what they were on.
/// Fails with [`RUIN_ERROR_STATE`] for a move under itself, of the document node, or into a text node.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, optional(before), element(method = move_into))]
pub unsafe extern "C" fn ruin_document_move(
    doc: *mut RuinDocument,
    node: RuinNode,
    parent: RuinNode,
    before: RuinNode,
) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_status(doc, |d| {
            let n = d.node(node)?;
            let (parent, before) = d.place(parent, before)?;
            d.doc.move_node(n, parent, before).map_err(refused)
        })
    }
}

/// Removes `node` and its subtree from the page. Their handles name nothing after.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(method))]
pub unsafe extern "C" fn ruin_document_remove(doc: *mut RuinDocument, node: RuinNode) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_status(doc, |d| {
            let n = d.node(node)?;
            d.doc.remove(n).map_err(refused)
        })
    }
}

/// Puts a copy of `node` and its subtree into `parent` before its child `before` ([`RUIN_NO_NODE`]: after its last
/// child), without any user's interaction state, and returns it; [`RUIN_NO_NODE`] when it fails.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, optional(before), element(method = clone_into))]
pub unsafe extern "C" fn ruin_document_insert_clone(
    doc: *mut RuinDocument,
    node: RuinNode,
    parent: RuinNode,
    before: RuinNode,
) -> RuinNode {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, RUIN_NO_NODE, |d| {
            let n = d.node(node)?;
            let (parent, before) = d.place(parent, before)?;
            Ok(handle_of(d.doc.insert_clone(parent, before, n).map_err(refused)?))
        })
    }
}

/// Parses `html`, which makes exactly one element, once, to copy into the page with
/// [`ruin_document_insert_template`] as often as wanted with no parsing. Returns [`RUIN_NO_TEMPLATE`] when it
/// fails ([`RUIN_ERROR_STATE`] unless it makes one element). Free it with [`ruin_document_drop_template`].
///
/// # Safety
///
/// `doc` is null or a live document; `html` is readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_template(doc: *mut RuinDocument, html: RuinStr) -> RuinTemplate {
    // SAFETY: the caller promises `doc` is null or live, and the string readable.
    unsafe {
        with(doc, RUIN_NO_TEMPLATE, |d| {
            let html = utf8(html, "html")?;
            let t = d.doc.template(html).map_err(refused)?;
            d.templates.push(t);
            Ok(t.node().to_bits())
        })
    }
}

/// Puts a copy of template `source` into `parent` before its child `before` ([`RUIN_NO_NODE`]: after its last child),
/// and returns it; [`RUIN_NO_NODE`] when it fails.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, optional(before), element(method = add_template))]
pub unsafe extern "C" fn ruin_document_insert_template(
    doc: *mut RuinDocument,
    source: RuinTemplate,
    parent: RuinNode,
    before: RuinNode,
) -> RuinNode {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, RUIN_NO_NODE, |d| {
            let t = d.template_of(source)?;
            let (parent, before) = d.place(parent, before)?;
            Ok(handle_of(d.doc.insert_template(parent, before, &t).map_err(refused)?))
        })
    }
}

/// Frees template `source`. Copies of it already in the page stay.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_drop_template(doc: *mut RuinDocument, source: RuinTemplate) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_status(doc, |d| {
            let t = d.template_of(source)?;
            d.templates.retain(|&x| x != t);
            d.doc.drop_template(t);
            Ok(())
        })
    }
}

/// Whether `node` is in the document still: false once it has been removed, by whatever did it, and for [`RUIN_NO_NODE`].
/// A removed node's number is never another node's.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(no = "a language's type for an element asks it of itself"))]
pub unsafe extern "C" fn ruin_document_contains(doc: *mut RuinDocument, node: RuinNode) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, false, |d| Ok(d.node(node).is_ok())) }
}

/// The node `node` is in, or [`RUIN_NO_NODE`] for the document node (and when it fails).
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(get))]
pub unsafe extern "C" fn ruin_document_parent(doc: *mut RuinDocument, node: RuinNode) -> RuinNode {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, RUIN_NO_NODE, |d| d.step(node, |n| n.parent())) }
}

/// The first node in `node`, or [`RUIN_NO_NODE`] when it has none.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(get))]
pub unsafe extern "C" fn ruin_document_first_child(doc: *mut RuinDocument, node: RuinNode) -> RuinNode {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, RUIN_NO_NODE, |d| d.step(node, |n| n.first_child())) }
}

/// The node after `node` in its parent, or [`RUIN_NO_NODE`] when it's the last.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(get))]
pub unsafe extern "C" fn ruin_document_next_sibling(doc: *mut RuinDocument, node: RuinNode) -> RuinNode {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, RUIN_NO_NODE, |d| d.step(node, |n| n.next_sibling())) }
}

/// The `id` of `node` or, when it has none, of the nearest element around it that has one; empty when none has. An
/// event's or a response's node is the deepest element there, such as the icon in a button, so this is how a program
/// tells which of its buttons that was. A node that's gone fails with
/// [`RUIN_ERROR_RANGE`](crate::ffi::RUIN_ERROR_RANGE) and gives an empty string. Valid until the next call on the
/// document.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(get))]
pub unsafe extern "C" fn ruin_document_closest_id(doc: *mut RuinDocument, node: RuinNode) -> RuinStr {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, RuinStr::EMPTY, |d| {
            let n = d.node(node)?;
            let RuinDocument { doc, out, .. } = d;
            Ok(keep(out, doc.closest_id(n).unwrap_or("")))
        })
    }
}

/// An element's tag name, lowercase (`div`); empty for a text node or the document node. Valid until the next
/// call on the document.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(get))]
pub unsafe extern "C" fn ruin_document_tag(doc: *mut RuinDocument, node: RuinNode) -> RuinStr {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, RuinStr::EMPTY, |d| {
            let n = d.node(node)?;
            let RuinDocument { doc, out, .. } = d;
            let name = match doc.tree().get(n).map(|x| &x.kind) {
                Some(NodeKind::Element(e)) => doc.atoms().name(e.tag),
                _ => "",
            };
            Ok(keep(out, name))
        })
    }
}
