//! The names a page's markup uses, for a host that finds its values by them, before it binds the page: a class whose
//! `Gold` is the page's `{{gold}}`, say. A host that knows what its page shows needs none of this.
//!
//! ```c
//! size_t count = 0;
//! ruin_model_find_uses(model, doc, 0, &count);
//! RuinUse use;
//! for (size_t i = 0; ruin_model_use_at(model, i, &use); i++) offer(game, use);
//! ruin_model_bind(model, doc, 0);
//! ```

#![cfg_attr(abi, values(RuinUseKind = RUIN_USE_*))]

use crate::document::{RuinDocument, RuinNode};
use crate::ffi::{Fail, RuinStatus, RuinStr, put, with};
use crate::model::{RuinModel, on_document};
use ruin::bind::{Use, Used};

/// A name the page's markup uses, once for each place it's used in. The strings end with a NUL byte.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinUse {
    /// What markup uses the name as.
    #[cfg_attr(abi, values(RuinUseKind))]
    pub kind: u32,
    pub name: RuinStr,
    /// The field, for `RUIN_USE_FIELD` and `RUIN_USE_ITEM_FIELD`, and empty for the others.
    pub field: RuinStr,
    /// Where it is: `hud.html:12:5`, or empty for markup made as the program runs.
    pub place: RuinStr,
    /// The element or the text it's in.
    pub node: RuinNode,
    /// How many arguments a function or a handler is called with.
    pub arg_count: usize,
}

/// `{{gold}}`
pub const RUIN_USE_VALUE: u32 = 0;
/// `{{hero.name}}`: a field of it.
pub const RUIN_USE_FIELD: u32 = 1;
/// `data-value="gold"` or `data-checked="on"`: a control that writes it too.
pub const RUIN_USE_EDITED: u32 = 2;
/// `data-for="item in shop"`
pub const RUIN_USE_LIST: u32 = 3;
/// `{{item}}` or `buy(item)` in such a list: a record of it, whole. The name is the list's.
pub const RUIN_USE_ITEM: u32 = 4;
/// `{{item.price}}` in such a list: a field of its records. The name is the list's.
pub const RUIN_USE_ITEM_FIELD: u32 = 5;
/// `{{money(gold)}}`: a function.
pub const RUIN_USE_FUNCTION: u32 = 6;
/// `data-on-activated="buy(item)"`: a handler.
pub const RUIN_USE_HANDLER: u32 = 7;

/// A use whose strings the model keeps.
pub(crate) struct HeldUse {
    kind: u32,
    name: String,
    field: String,
    place: String,
    node: RuinNode,
    arg_count: usize,
}

impl HeldUse {
    fn of(u: Use) -> HeldUse {
        let mut field = String::new();
        let mut arg_count = 0;
        let kind = match u.what {
            Used::Value => RUIN_USE_VALUE,
            Used::Field(f) => {
                field = f;
                RUIN_USE_FIELD
            }
            Used::Edited => RUIN_USE_EDITED,
            Used::List => RUIN_USE_LIST,
            Used::Item => RUIN_USE_ITEM,
            Used::ItemField(f) => {
                field = f;
                RUIN_USE_ITEM_FIELD
            }
            Used::Function(n) => {
                arg_count = n;
                RUIN_USE_FUNCTION
            }
            Used::Handler(n) => {
                arg_count = n;
                RUIN_USE_HANDLER
            }
        };
        HeldUse {
            kind,
            name: u.name + "\0",
            field: field + "\0",
            place: u.place + "\0",
            node: u.node.to_bits(),
            arg_count,
        }
    }
}

/// Finds every name the markup of `root` (0: the whole document) and what's in it uses, in the page's order, known to
/// the model or not, and writes how many there are to `count`: `ruin_model_use_at` gives each. Ask before
/// `ruin_model_bind`, which wants each name's value. Markup that can't be read is left to bind to tell of.
/// # Safety
/// Both handles are null or live and exclusive, on the model's owning thread. `count` is null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, out(count), element(no = "the model's own"))]
pub unsafe extern "C" fn ruin_model_find_uses(
    model: *mut RuinModel,
    doc: *mut RuinDocument,
    root: RuinNode,
    count: *mut usize,
) -> RuinStatus {
    // SAFETY: the caller provides exclusive handles and a writable output.
    unsafe {
        on_document(model, doc, |m, d| {
            if count.is_null() {
                return Err(Fail::null("use count output"));
            }
            let root = if root == 0 { d.doc.tree().root() } else { d.node(root)? };
            m.uses = m.model.uses(&d.doc, root).into_iter().map(HeldUse::of).collect();
            put(count, m.uses.len());
            Ok(())
        })
    }
}

/// Name `index` of those `ruin_model_find_uses` found, or false past the last. What `use_` points to lasts until the next
/// `ruin_model_find_uses`, or the model is freed.
/// # Safety
/// `model` is null or live and exclusive on its owning thread; `use_` is null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, out(use_))]
pub unsafe extern "C" fn ruin_model_use_at(model: *mut RuinModel, index: usize, use_: *mut RuinUse) -> bool {
    // SAFETY: the caller provides an exclusive handle and a writable output.
    unsafe {
        with(model, false, |m| {
            let Some(u) = m.uses.get(index) else { return Ok(false) };
            let found = RuinUse {
                kind: u.kind,
                name: RuinStr::of_terminated(&u.name),
                field: RuinStr::of_terminated(&u.field),
                place: RuinStr::of_terminated(&u.place),
                node: u.node,
                arg_count: u.arg_count,
            };
            put(use_, found);
            Ok(true)
        })
    }
}
