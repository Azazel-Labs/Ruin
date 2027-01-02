//! The messages a page asks its translator for, for a tool that gathers what there is to translate: each with the
//! page's own words for it and where it's asked for. A game that only shows the page needs none of this.
//!
//! ```c
//! size_t count = 0;
//! ruin_model_find_messages(model, doc, 0, &count);
//! RuinMessage message;
//! for (size_t i = 0; ruin_model_message_at(model, i, &message); i++) gather(message);
//! ```

use crate::document::{RuinDocument, RuinNode};
use crate::ffi::{Fail, RuinStatus, RuinStr, put, with};
use crate::model::{RuinModel, on_document};
use ruin::bind::{Message, Model};

/// A message the page asks for, once for each place it's asked for in. The strings end with a NUL byte.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinMessage {
    pub key: RuinStr,
    /// The message's attribute, as `RuinTranslation` has it. A null pointer means the message's value.
    #[cfg_attr(abi, optional)]
    pub attribute: RuinStr,
    /// The page's own words for it, on one line, with an argument's name in braces where its value goes: `Hold {used} of
    /// {size}`. A null pointer where the page has none.
    #[cfg_attr(abi, optional)]
    pub source: RuinStr,
    /// Those for every `count` but one, for a message that counts. A null pointer where the page has no others.
    #[cfg_attr(abi, optional)]
    pub plural: RuinStr,
    /// The names of its arguments, with a comma after each but the last: `used,size`.
    pub args: RuinStr,
    /// Where it is: `hud.html:12:5`, or empty for markup made as the program runs.
    pub place: RuinStr,
    /// The element or the text that asks for it.
    pub node: RuinNode,
}

/// A message whose strings the model keeps.
pub(crate) struct HeldMessage {
    key: String,
    attribute: Option<String>,
    source: Option<String>,
    plural: Option<String>,
    args: String,
    place: String,
    node: RuinNode,
}

impl HeldMessage {
    fn of(m: Message) -> HeldMessage {
        HeldMessage {
            key: m.key + "\0",
            attribute: m.attribute.map(|a| a + "\0"),
            source: m.source.map(|s| s + "\0"),
            plural: m.plural.map(|s| s + "\0"),
            args: m.args.join(",") + "\0",
            place: m.place + "\0",
            node: m.node.to_bits(),
        }
    }
}

/// Finds every message the markup of `root` (0: the whole document) and what's in it asks a translator for, in the page's
/// order, and writes how many there are to `count`: `ruin_model_message_at` gives each. Ask before `ruin_model_bind`,
/// which takes the bindings out of the page. A message whose key is worked out as the page runs, `t(kind)`, isn't
/// among them, and markup that can't be read is left to bind to tell of.
/// # Safety
/// Both handles are null or live and exclusive, on the model's owning thread. `count` is null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, out(count), element(no = "the model's own"))]
pub unsafe extern "C" fn ruin_model_find_messages(
    model: *mut RuinModel,
    doc: *mut RuinDocument,
    root: RuinNode,
    count: *mut usize,
) -> RuinStatus {
    // SAFETY: the caller provides exclusive handles and a writable output.
    unsafe {
        on_document(model, doc, |m, d| {
            if count.is_null() {
                return Err(Fail::null("message count output"));
            }
            let root = if root == 0 { d.doc.tree().root() } else { d.node(root)? };
            m.messages = Model::messages(&d.doc, root).into_iter().map(HeldMessage::of).collect();
            put(count, m.messages.len());
            Ok(())
        })
    }
}

/// Message `index` of those `ruin_model_find_messages` found, or false past the last. What `message` points to lasts until
/// the next `ruin_model_find_messages`, or the model is freed.
/// # Safety
/// `model` is null or live and exclusive on its owning thread; `message` is null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, out(message))]
pub unsafe extern "C" fn ruin_model_message_at(model: *mut RuinModel, index: usize, message: *mut RuinMessage) -> bool {
    // SAFETY: the caller provides an exclusive handle and a writable output.
    unsafe {
        with(model, false, |m| {
            let Some(held) = m.messages.get(index) else {
                return Ok(false);
            };
            let optional = |s: &Option<String>| s.as_deref().map_or(RuinStr::EMPTY, RuinStr::of_terminated);
            let found = RuinMessage {
                key: RuinStr::of_terminated(&held.key),
                attribute: optional(&held.attribute),
                source: optional(&held.source),
                plural: optional(&held.plural),
                args: RuinStr::of_terminated(&held.args),
                place: RuinStr::of_terminated(&held.place),
                node: held.node,
            };
            put(message, found);
            Ok(true)
        })
    }
}
