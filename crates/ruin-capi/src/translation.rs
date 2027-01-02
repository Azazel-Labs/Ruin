//! Host-owned message formatting for reactive markup. Strings passed into the callback are length-delimited
//! UTF-8 views, not necessarily NUL terminated, borrowed only until it returns. Numeric arguments remain f64.
//! Do not reenter the model or document from the callback. Write only through the supplied output handle;
//! temporary host strings are copied by ruin_translation_write before that call returns.

use crate::ffi::{
    Fail, Handle, RUIN_ERROR_PANIC, RuinChange, RuinStatus, RuinStr, utf8, with, with_change, with_status,
};
use crate::model::{RuinModel, RuinModelValue};
use ruin::Change;
use ruin::bind::Value;
use std::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinTranslationArg {
    pub name: RuinStr,
    pub value: RuinModelValue,
}

/// Borrowed request. A null attribute pointer means the message value; otherwise format that attribute.
/// `args` has `arg_count` entries with unique names, in markup order; none of its views may be retained.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinTranslation {
    pub key: RuinStr,
    #[cfg_attr(abi, optional)]
    pub attribute: RuinStr,
    pub args: *const RuinTranslationArg,
    pub arg_count: usize,
}

/// Borrowed formatter output, valid only during its callback. Never retain or free it.
#[cfg_attr(abi, scoped)]
pub struct RuinTranslationOutput {
    text: String,
    /// The page's own words for what's asked for, which live as long as the request.
    source: RuinStr,
    plural: RuinStr,
    error: Option<Fail>,
    poisoned: bool,
}

impl Handle for RuinTranslationOutput {
    const NAME: &'static str = "translation output";
    fn poisoned(&mut self) -> &mut bool {
        &mut self.poisoned
    }
}

/// True means found, including an intentionally empty result; false means missing and discards any output.
/// Missing messages display the page's own words for them, or `key` or `key.attribute` where it has none. Format errors and
/// locale fallback are the host's policy.
/// No HTML parsing, brace interpolation or direction-mark stripping follows this callback. Do not throw or longjmp.
#[cfg_attr(abi, called(later))]
pub type RuinTranslate = Option<
    unsafe extern "C" fn(
        request: *const RuinTranslation,
        output: *mut RuinTranslationOutput,
        data: *mut c_void,
    ) -> bool,
>;

/// Installs a translator; null removes it. Flush applies the new translator to existing translations.
/// `data` stays host-owned and must remain valid until replaced or the model is freed.
/// # Safety
/// `model` is null or live and exclusive on its owning thread. The callback and data obey the documented
/// lifetimes and borrowing contract for every later bind/flush call, until replacement/free.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_model_set_translator(
    model: *mut RuinModel,
    translate: RuinTranslate,
    data: *mut c_void,
) -> RuinChange {
    // SAFETY: the caller provides a live exclusive model and a callback valid until replacement/free.
    unsafe {
        with_change(model, |m| {
            let error = m.translation_error.clone();
            m.model.translate(move |r| {
                let translate = translate?;
                if error.borrow().is_some() {
                    return None;
                }
                let args: Vec<_> = r
                    .args
                    .iter()
                    .map(|a| RuinTranslationArg {
                        name: view(a.name),
                        value: RuinModelValue::from_value(
                            &a.value,
                            match &a.value {
                                Value::Str(s) => view(s),
                                _ => RuinStr::EMPTY,
                            },
                        ),
                    })
                    .collect();
                let request = RuinTranslation {
                    key: view(r.key),
                    attribute: r.attribute.map_or(RuinStr::EMPTY, view),
                    args: args.as_ptr(),
                    arg_count: args.len(),
                };
                let mut output = RuinTranslationOutput {
                    text: String::new(),
                    source: r.source.map_or(RuinStr::EMPTY, view),
                    plural: r.plural.map_or(RuinStr::EMPTY, view),
                    error: None,
                    poisoned: false,
                };
                // The callback's views/output live on this stack and are valid for exactly this synchronous call.
                let found = translate(&request, &mut output, data);
                if output.poisoned {
                    output.error = Some(Fail::new(RUIN_ERROR_PANIC, "translation output panicked"));
                }
                if let Some(failure) = output.error {
                    *error.borrow_mut() = Some(failure);
                    return None;
                }
                found.then_some(output.text)
            });
            Ok(Change::Changed)
        })
    }
}

/// The page's own words for the message the callback is asked for, in the language the page is written in, with an
/// argument's name in braces where its value goes: `Hold {used} of {size}`. It's for a host whose translations are
/// found by the text they're of. A null pointer when the page has none, as in `t('hold')`. Valid only during the callback,
/// and not NUL terminated.
/// # Safety
/// `output` is null or the active callback's output, exclusively used on that thread.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(optional))]
pub unsafe extern "C" fn ruin_translation_source(output: *mut RuinTranslationOutput) -> RuinStr {
    // SAFETY: the caller provides the active output handle.
    unsafe { with(output, RuinStr::EMPTY, |o| Ok(o.source)) }
}

/// The page's own words for every `count` but one, as in `t('coins', '{count} coin', plural: '{count} coins', count: gold)`,
/// for a host that finds a plural by both, as gettext does. `ruin_translation_source` has those for one. A null pointer when
/// the page has no others. Valid only during the callback, and not NUL terminated.
/// # Safety
/// `output` is null or the active callback's output, exclusively used on that thread.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(optional))]
pub unsafe extern "C" fn ruin_translation_plural(output: *mut RuinTranslationOutput) -> RuinStr {
    // SAFETY: the caller provides the active output handle.
    unsafe { with(output, RuinStr::EMPTY, |o| Ok(o.plural)) }
}

/// Appends UTF-8 to the current translation, copying immediately. Multiple writes concatenate; no writes
/// plus a true callback result is an empty translation. Invalid UTF-8 written to this output makes bind/flush return its error,
/// even if the callback ignores the status or returns false. Partial document edits can remain after an error.
/// # Safety
/// `output` is null or the active callback's output, exclusively used on that thread. `text` is readable;
/// only this function may use the output handle during the callback.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_translation_write(output: *mut RuinTranslationOutput, text: RuinStr) -> RuinStatus {
    // SAFETY: the caller provides the active output handle and readable input bytes.
    unsafe {
        with_status(output, |o| {
            if let Some(e) = &o.error {
                return Err(Fail::new(e.status, e.message.clone()));
            }
            match utf8(text, "translation") {
                Ok(text) => {
                    o.text.push_str(text);
                    Ok(())
                }
                Err(e) => {
                    o.error = Some(Fail::new(e.status, e.message.clone()));
                    Err(e)
                }
            }
        })
    }
}

fn view(text: &str) -> RuinStr {
    RuinStr {
        ptr: text.as_ptr().cast(),
        len: text.len(),
    }
}
