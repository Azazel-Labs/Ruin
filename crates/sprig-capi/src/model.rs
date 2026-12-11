//! Reactive markup values and translations. A model belongs to one document and the thread that creates it.
//! Register values and a translator, bind once, then set values/notify locale changes and flush before updating
//! the document. Free the model when finished. Its last document edits remain. Callbacks are synchronous;
//! do not reenter the model/document, throw exceptions or longjmp through Sprig. Models cannot cross threads.

use crate::document::{SprigDocument, SprigNode};
use crate::ffi::{
    Fail, Handle, SPRIG_ERROR_FORMAT, SPRIG_ERROR_PANIC, SPRIG_ERROR_STATE, SPRIG_OK, SprigStatus, SprigStr, free,
    keep, last_failure, utf8, with, with_status,
};
use sprig::bind::{Bindings, Model, Value, Var};
use std::collections::HashMap;

/// Boolean, number or string, selected by `kind`. Only the selected field is read. Input strings are copied;
/// returned strings last until the next call on the model. All numbers use f64, as markup expressions do.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SprigModelValue {
    pub kind: u32,
    pub boolean: bool,
    pub number: f64,
    pub text: SprigStr,
}

pub const SPRIG_VALUE_BOOL: u32 = 0;
pub const SPRIG_VALUE_NUMBER: u32 = 1;
pub const SPRIG_VALUE_STRING: u32 = 2;

impl SprigModelValue {
    pub(crate) unsafe fn read(self) -> Result<Value, Fail> {
        match self.kind {
            SPRIG_VALUE_BOOL => Ok(Value::Bool(self.boolean)),
            SPRIG_VALUE_NUMBER => Ok(Value::Num(self.number)),
            // SAFETY: the input contract supplies readable bytes for the string value.
            SPRIG_VALUE_STRING => Ok(Value::from(unsafe {
                utf8(self.text.ptr, self.text.len, "model value")
            }?)),
            _ => Err(Fail::range("unknown model value kind")),
        }
    }

    pub(crate) fn from_value(value: &Value, text: SprigStr) -> Self {
        let mut result = Self {
            kind: SPRIG_VALUE_STRING,
            boolean: false,
            number: 0.0,
            text,
        };
        match value {
            Value::Bool(v) => {
                result.kind = SPRIG_VALUE_BOOL;
                result.boolean = *v;
            }
            Value::Num(v) => {
                result.kind = SPRIG_VALUE_NUMBER;
                result.number = *v;
            }
            Value::Str(_) => {}
        }
        result
    }
}

/// A page-thread model. It owns scalar values, reactive bindings and its translator, not its document.
/// Bind once; use a new model for a new/reloaded document or new markup. Scalars support text, attribute,
/// class, visibility and field bindings. Rust record/list registration is not exposed through this handle.
pub struct SprigModel {
    pub(crate) model: Model,
    binds: Bindings,
    values: HashMap<String, Var<Value>>,
    document: u64,
    bound: bool,
    problems: String,
    out: String,
    pub(crate) translation_error: std::rc::Rc<std::cell::RefCell<Option<Fail>>>,
    poisoned: bool,
}

impl Handle for SprigModel {
    const NAME: &'static str = "markup model";
    fn poisoned(&mut self) -> &mut bool {
        &mut self.poisoned
    }
}

/// Creates a model for a document. No markup is changed until bind. Null on failure.
/// # Safety
/// `doc` is null or live and exclusively used. Keep all model calls on this thread.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_model_new(doc: *mut SprigDocument) -> *mut SprigModel {
    // SAFETY: the caller provides a live, exclusively used document.
    unsafe {
        with(doc, std::ptr::null_mut(), |d| {
            let binds = Bindings::new();
            Ok(Box::into_raw(Box::new(SprigModel {
                model: Model::new(&binds),
                binds,
                values: HashMap::new(),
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
pub unsafe extern "C" fn sprig_model_free(model: *mut SprigModel) {
    // SAFETY: the caller transfers ownership of the live model or null.
    unsafe { free(model) }
}

/// Registers or updates a scalar. Register names before binding; updates rerun only their dependents.
/// Names follow markup identifier syntax. Strings are copied. Fields write strings/bools back to these values.
/// # Safety
/// `model` is null or live and exclusively used on its owning thread. Input strings are readable for their lengths.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_model_set(
    model: *mut SprigModel,
    name: SprigStr,
    value: SprigModelValue,
) -> SprigStatus {
    // SAFETY: the caller provides an exclusive handle and readable input views.
    unsafe {
        with_status(model, |m| {
            let name = utf8(name.ptr, name.len, "model name")?;
            if name.is_empty()
                || name.starts_with(|c: char| c.is_ascii_digit())
                || !name.chars().all(|c| c.is_alphanumeric() || c == '_')
                || matches!(name, "true" | "false")
            {
                return Err(Fail::range("model name must be a markup identifier"));
            }
            let value = value.read()?;
            if let Some(var) = m.values.get(name) {
                var.set(value);
            } else {
                if m.bound {
                    return Err(Fail::new(SPRIG_ERROR_STATE, "register names before binding"));
                }
                let var = m.binds.var(value);
                m.model.value(name, &var);
                m.values.insert(name.into(), var);
            }
            Ok(())
        })
    }
}

/// Reads a scalar. Missing names return an error. A string view lasts until the next model call.
/// # Safety
/// `model` is null or live and exclusive on its owning thread; name is readable; `out` is writable or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_model_get(
    model: *mut SprigModel,
    name: SprigStr,
    out: *mut SprigModelValue,
) -> SprigStatus {
    // SAFETY: the caller supplies an exclusive model, readable name, and writable output.
    unsafe {
        with_status(model, |m| {
            if out.is_null() {
                return Err(Fail::null("model value output"));
            }
            let name = utf8(name.ptr, name.len, "model name")?;
            let value = m
                .values
                .get(name)
                .ok_or_else(|| Fail::range("unknown model name"))?
                .get();
            let text = match &value {
                Value::Str(s) => keep(&mut m.out, s),
                _ => SprigStr::EMPTY,
            };
            crate::ffi::put(out, SprigModelValue::from_value(&value, text));
            Ok(())
        })
    }
}

/// Binds a subtree once (root 0: whole document). Valid bindings take effect even if other markup has errors.
/// FORMAT means binding diagnostics: read sprig_model_problems; partial bindings remain usable. Other callback
/// errors also leave partial edits. A second bind returns STATE; create a new model for new markup.
/// # Safety
/// Both handles are null or live and exclusive, on the model's owning thread. Translator callbacks obey their contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_model_bind(
    model: *mut SprigModel,
    doc: *mut SprigDocument,
    root: SprigNode,
) -> SprigStatus {
    // SAFETY: the caller provides exclusive handles and a valid callback contract.
    unsafe {
        on_document(model, doc, |m, d| {
            if m.bound {
                return Err(Fail::new(SPRIG_ERROR_STATE, "model already bound"));
            }
            let root = if root == 0 { d.doc.tree().root() } else { d.node(root)? };
            m.bound = true;
            let bound = m.model.bind(&mut m.binds, &mut d.doc, root);
            m.problems = bound
                .errors
                .iter()
                .map(|e| format!("node {}: {}", e.node.to_bits(), e.message))
                .collect::<Vec<_>>()
                .join("\n");
            if !m.problems.is_empty() {
                return Err(Fail::new(SPRIG_ERROR_FORMAT, m.problems.clone()));
            }
            Ok(())
        })
    }
}

/// Applies queued value/locale changes. Call before document update. No work runs when dependencies are unchanged.
/// # Safety
/// Both handles are null or live and exclusive, on the model's owning thread. Translator callbacks obey their contract.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_model_flush(model: *mut SprigModel, doc: *mut SprigDocument) -> SprigStatus {
    // SAFETY: the caller provides exclusive handles and a valid callback contract.
    unsafe {
        on_document(model, doc, |m, d| {
            m.binds.flush(&mut d.doc);
            Ok(())
        })
    }
}

/// Feeds the current document event log to two-way field bindings. Enable the document event log, call after
/// input and before flush/update (update clears events). Host event processing can read the same log.
/// # Safety
/// Both handles are null or live and exclusive, on the model's owning thread.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_model_take_events(model: *mut SprigModel, doc: *mut SprigDocument) -> SprigStatus {
    // SAFETY: the caller provides exclusive live handles.
    unsafe {
        on_document(model, doc, |m, d| {
            m.binds.take_events(&d.doc, d.doc.events());
            Ok(())
        })
    }
}

/// Invalidates translations after the host changes locale/resources. Flush before updating the document.
/// # Safety
/// `model` is null or live and exclusive on its owning thread, outside callbacks.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_model_locale_changed(model: *mut SprigModel) -> SprigStatus {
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
pub unsafe extern "C" fn sprig_model_problems(model: *mut SprigModel) -> SprigStr {
    // SAFETY: the caller provides an exclusive live handle.
    unsafe { with(model, SprigStr::EMPTY, |m| Ok(keep(&mut m.out, &m.problems))) }
}

unsafe fn on_document(
    model: *mut SprigModel,
    doc: *mut SprigDocument,
    f: impl FnOnce(&mut SprigModel, &mut SprigDocument) -> Result<(), Fail>,
) -> SprigStatus {
    // SAFETY: the caller guarantees exclusive handles on their owning thread.
    unsafe {
        with_status(model, |m| {
            let result = with_status(doc, |d| {
                if m.document != d.id {
                    return Err(Fail::new(SPRIG_ERROR_STATE, "model belongs to a different document"));
                }
                m.translation_error.borrow_mut().take();
                let result = f(m, d);
                if let Some(error) = m.translation_error.borrow_mut().take() {
                    if error.status == SPRIG_ERROR_PANIC {
                        *d.poisoned() = true;
                    }
                    return Err(error);
                }
                result
            });
            if result == SPRIG_ERROR_PANIC {
                m.poisoned = true;
            }
            if result != SPRIG_OK {
                return Err(last_failure(result));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests;
