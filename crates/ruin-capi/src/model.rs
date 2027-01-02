//! Reactive markup values and translations. A model belongs to one document and the thread that creates it.
//! Register values and a translator, bind once, then set values/notify locale changes and flush before updating
//! the document. Free the model when finished. Its last document edits remain. Callbacks are synchronous;
//! do not reenter the model/document, throw exceptions or longjmp through Ruin. Models cannot cross threads.

#![cfg_attr(abi, values(RuinValueKind = RUIN_VALUE_*))]

use crate::document::{RuinDocument, RuinNode};
use crate::ffi::{
    Fail, Handle, RUIN_ERROR_FORMAT, RUIN_ERROR_PANIC, RUIN_ERROR_STATE, RUIN_OK, RuinChange, RuinStatus, RuinStr,
    free, keep, last_failure, utf8, with, with_change, with_status,
};
use crate::model_calls::Held;
use crate::model_edits::{HeldEdit, hear};
use crate::model_messages::HeldMessage;
use crate::model_uses::HeldUse;
use ruin::Change;
use ruin::bind::{Bindings, Data, Model, Value, Var};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;

/// A boolean, a number or text, as `kind` says. Only the field it names is read. Text given is copied;
/// text returned lasts until the next call on the model. All numbers use f64, as markup expressions do.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinModelValue {
    #[cfg_attr(abi, values(RuinValueKind))]
    pub kind: u32,
    pub boolean: bool,
    pub number: f64,
    pub text: RuinStr,
}

pub const RUIN_VALUE_BOOL: u32 = 0;
pub const RUIN_VALUE_NUMBER: u32 = 1;
pub const RUIN_VALUE_TEXT: u32 = 2;
/// A record, as an argument of a function or a handler alone: `text` is the name of its list and `number` its row there,
/// or the record's own name and 0.
pub const RUIN_VALUE_RECORD: u32 = 3;

impl RuinModelValue {
    pub(crate) unsafe fn read(self) -> Result<Value, Fail> {
        match self.kind {
            RUIN_VALUE_BOOL => Ok(Value::Bool(self.boolean)),
            RUIN_VALUE_NUMBER => Ok(Value::Num(self.number)),
            // SAFETY: the input contract supplies readable bytes for the text value.
            RUIN_VALUE_TEXT => Ok(Value::from(unsafe { utf8(self.text, "model value") }?)),
            _ => Err(Fail::range("unknown model value kind")),
        }
    }

    pub(crate) fn from_value(value: &Value, text: RuinStr) -> Self {
        let mut result = Self {
            kind: RUIN_VALUE_TEXT,
            boolean: false,
            number: 0.0,
            text,
        };
        match value {
            Value::Bool(v) => {
                result.kind = RUIN_VALUE_BOOL;
                result.boolean = *v;
            }
            Value::Num(v) => {
                result.kind = RUIN_VALUE_NUMBER;
                result.number = *v;
            }
            Value::Str(_) => {}
        }
        result
    }
}

/// A page-thread model. It owns its values, lists and records, reactive bindings and its translator, not its
/// document. Bind once; use a new model for a new/reloaded document or new markup. Values support text, attribute,
/// class, visibility and field bindings; lists (`ruin_model_set_list`) are what `{{for …}}` copies its element for; and
/// markup calls the host's own functions (`ruin_model_function`) and handlers (`ruin_model_handler`).
#[cfg_attr(abi, thread(owner))]
pub struct RuinModel {
    pub(crate) model: Model,
    pub(crate) binds: Bindings,
    pub(crate) values: HashMap<String, Var<Value>>,
    pub(crate) data: HashMap<String, Var<Data>>,
    pub(crate) functions: HashSet<String>,
    /// The names of the lists and records, for the records themselves to say which they're of: see `model_lists::TAG`.
    pub(crate) lists: Rc<RefCell<Vec<String>>>,
    /// What `ruin_model_find_uses` found last.
    pub(crate) uses: Vec<HeldUse>,
    /// What `ruin_model_find_messages` found last.
    pub(crate) messages: Vec<HeldMessage>,
    /// The handler calls events made and the host hasn't read, and the one it read last.
    pub(crate) calls: Rc<RefCell<VecDeque<Held>>>,
    pub(crate) call: Held,
    /// What the last events wrote and the host hasn't read, and the one it read last.
    pub(crate) edits: VecDeque<HeldEdit>,
    pub(crate) edit: Option<HeldEdit>,
    document: u64,
    pub(crate) bound: bool,
    problems: String,
    pub(crate) out: String,
    pub(crate) translation_error: Rc<RefCell<Option<Fail>>>,
    poisoned: bool,
}

impl Handle for RuinModel {
    const NAME: &'static str = "markup model";
    fn poisoned(&mut self) -> &mut bool {
        &mut self.poisoned
    }
}

/// Creates a model for a document. No markup is changed until bind. Null on failure.
/// # Safety
/// `doc` is null or live and exclusively used. Keep all model calls on this thread.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(owned), free_before(doc))]
pub unsafe extern "C" fn ruin_model_new(doc: *mut RuinDocument) -> *mut RuinModel {
    // SAFETY: the caller provides a live, exclusively used document.
    unsafe {
        with(doc, std::ptr::null_mut(), |d| {
            let binds = Bindings::new();
            Ok(Box::into_raw(Box::new(RuinModel {
                model: Model::new(&binds),
                binds,
                values: HashMap::new(),
                data: HashMap::new(),
                functions: HashSet::new(),
                lists: Rc::default(),
                uses: Vec::new(),
                messages: Vec::new(),
                calls: Rc::default(),
                edits: VecDeque::new(),
                edit: None,
                call: Held::default(),
                document: d.id,
                bound: false,
                problems: String::new(),
                out: String::new(),
                translation_error: Default::default(),
                poisoned: false,
            })))
        })
    }
}

/// Frees the model, bindings and translator. Null does nothing. The document remains alive.
/// # Safety
/// `model` is null or live, on its owning thread, outside any call/callback; never use it again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_model_free(model: *mut RuinModel) {
    // SAFETY: the caller transfers ownership of the live model or null.
    unsafe { free(model) }
}

/// Registers or updates a scalar. Register names before binding; updates rerun only their dependents.
/// Names follow markup identifier syntax. Strings are copied. Fields write strings/bools back to these values.
/// # Safety
/// `model` is null or live and exclusively used on its owning thread. Input strings are readable for their lengths.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_model_set(model: *mut RuinModel, name: RuinStr, value: RuinModelValue) -> RuinChange {
    // SAFETY: the caller provides an exclusive handle and readable input views.
    unsafe {
        with_change(model, |m| {
            let name = model_name(name)?;
            let value = value.read()?;
            if m.data.contains_key(name) {
                return Err(Fail::new(RUIN_ERROR_STATE, format!("`{name}` is a list or a record")));
            }
            if let Some(var) = m.values.get(name) {
                let changed = var.peek() != value;
                var.set(value);
                return Ok(Change::when(changed));
            } else {
                if m.bound {
                    return Err(Fail::new(RUIN_ERROR_STATE, "register names before binding"));
                }
                let var = m.binds.var(value);
                m.model.value(name, &var);
                m.values.insert(name.into(), var);
            }
            Ok(Change::Changed)
        })
    }
}

/// Reads a scalar. Missing names return an error. A string view lasts until the next model call.
/// # Safety
/// `model` is null or live and exclusive on its owning thread; name is readable; `out` is writable or null.
#[unsafe(no_mangle)]
#[cfg_attr(abi, required(out))]
pub unsafe extern "C" fn ruin_model_get(model: *mut RuinModel, name: RuinStr, out: *mut RuinModelValue) -> RuinStatus {
    // SAFETY: the caller supplies an exclusive model, readable name, and writable output.
    unsafe {
        with_status(model, |m| {
            if out.is_null() {
                return Err(Fail::null("model value output"));
            }
            let name = utf8(name, "model name")?;
            let value = m
                .values
                .get(name)
                .ok_or_else(|| Fail::range("unknown model name"))?
                .get();
            let text = match &value {
                Value::Str(s) => keep(&mut m.out, s),
                _ => RuinStr::EMPTY,
            };
            crate::ffi::put(out, RuinModelValue::from_value(&value, text));
            Ok(())
        })
    }
}

/// Binds a subtree once (root 0: whole document). Valid bindings take effect even if other markup has errors.
/// FORMAT means binding diagnostics: read ruin_model_problems; partial bindings remain usable. Other callback
/// errors also leave partial edits. A second bind returns STATE; create a new model for new markup.
/// # Safety
/// Both handles are null or live and exclusive, on the model's owning thread. Translator callbacks obey their contract.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(no = "the model's own"))]
pub unsafe extern "C" fn ruin_model_bind(model: *mut RuinModel, doc: *mut RuinDocument, root: RuinNode) -> RuinStatus {
    // SAFETY: the caller provides exclusive handles and a valid callback contract.
    unsafe {
        on_document(model, doc, |m, d| {
            if m.bound {
                return Err(Fail::new(RUIN_ERROR_STATE, "model already bound"));
            }
            let root = if root == 0 { d.doc.tree().root() } else { d.node(root)? };
            m.bound = true;
            m.model.read_edits(); // From now on it keeps them.
            let bound = m.model.bind(&mut m.binds, &mut d.doc, root);
            m.problems = bound
                .errors
                .iter()
                .map(|e| format!("node {}: {}", e.node.to_bits(), e.message))
                .collect::<Vec<_>>()
                .join("\n");
            if !m.problems.is_empty() {
                return Err(Fail::new(RUIN_ERROR_FORMAT, m.problems.clone()));
            }
            Ok(())
        })
    }
}

/// Applies queued value/locale changes. Call before document update. No work runs when dependencies are unchanged.
/// # Safety
/// Both handles are null or live and exclusive, on the model's owning thread. Translator callbacks obey their contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_model_flush(model: *mut RuinModel, doc: *mut RuinDocument) -> RuinStatus {
    // SAFETY: the caller provides exclusive handles and a valid callback contract.
    unsafe {
        on_document(model, doc, |m, d| {
            m.binds.flush(&mut d.doc);
            Ok(())
        })
    }
}

/// Feeds the current document event log to two-way field bindings, then to the handlers the page's elements name,
/// whose calls `ruin_model_next_call` gives. Call it once a frame, after input and before flush/update (update clears
/// events). `ruin_model_next_edit` says what the fields wrote. Bind turned the event log on if the page has either. Host
/// event processing can read the same log.
/// # Safety
/// Both handles are null or live and exclusive, on the model's owning thread.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_model_take_events(model: *mut RuinModel, doc: *mut RuinDocument) -> RuinStatus {
    // SAFETY: the caller provides exclusive live handles.
    unsafe {
        on_document(model, doc, |m, d| {
            m.binds.take_events(&d.doc, d.doc.events());
            hear(m);
            Ok(())
        })
    }
}

/// Invalidates translations after the host changes locale/resources. Flush before updating the document.
/// # Safety
/// `model` is null or live and exclusive on its owning thread, outside callbacks.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_model_locale_changed(model: *mut RuinModel) -> RuinStatus {
    // SAFETY: the caller provides an exclusive live handle.
    unsafe {
        with_status(model, |m| {
            m.model.locale_changed();
            Ok(())
        })
    }
}

/// Binding diagnostics from the initial bind, valid until the next model call.
/// # Safety
/// `model` is null or live and exclusive on its owning thread, outside callbacks.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_model_problems(model: *mut RuinModel) -> RuinStr {
    // SAFETY: the caller provides an exclusive live handle.
    unsafe { with(model, RuinStr::EMPTY, |m| Ok(keep(&mut m.out, &m.problems))) }
}

/// The name of a field markup can read: `price`, or `value.price` for a field's own.
///
/// # Safety
///
/// `name` is readable for its length, unchanged while the name is used.
pub(crate) unsafe fn field_name<'a>(name: RuinStr) -> Result<&'a str, Fail> {
    // SAFETY: passed on from the caller.
    let name = unsafe { utf8(name, "field name") }?;
    if name.split('.').all(Model::is_name) {
        Ok(name)
    } else {
        Err(Fail::range(
            "field name must be a markup identifier, or several with dots between",
        ))
    }
}

/// A name markup can read.
///
/// # Safety
///
/// `name` is readable for its length, unchanged while the name is used.
pub(crate) unsafe fn model_name<'a>(name: RuinStr) -> Result<&'a str, Fail> {
    // SAFETY: passed on from the caller.
    let name = unsafe { utf8(name, "model name") }?;
    if Model::is_name(name) {
        Ok(name)
    } else {
        Err(Fail::range("model name must be a markup identifier"))
    }
}

/// # Safety
///
/// Both handles are null or live and exclusive, on their owning thread.
pub(crate) unsafe fn on_document(
    model: *mut RuinModel,
    doc: *mut RuinDocument,
    f: impl FnOnce(&mut RuinModel, &mut RuinDocument) -> Result<(), Fail>,
) -> RuinStatus {
    // SAFETY: the caller guarantees exclusive handles on their owning thread.
    unsafe {
        with_status(model, |m| {
            let result = with_status(doc, |d| {
                if m.document != d.id {
                    return Err(Fail::new(RUIN_ERROR_STATE, "model belongs to a different document"));
                }
                m.translation_error.borrow_mut().take();
                let result = f(m, d);
                if let Some(error) = m.translation_error.borrow_mut().take() {
                    if error.status == RUIN_ERROR_PANIC {
                        *d.poisoned() = true;
                    }
                    return Err(error);
                }
                result
            });
            if result == RUIN_ERROR_PANIC {
                m.poisoned = true;
            }
            if result != RUIN_OK {
                return Err(last_failure(result));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod calls_tests;
#[cfg(test)]
mod edits_tests;
#[cfg(test)]
mod lists_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod uses_tests;
