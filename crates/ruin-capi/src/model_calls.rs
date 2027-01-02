//! Functions and handlers of the host's that markup calls by name.
//!
//! A function works out what to show: `{{money(gold)}}` calls `money` with the value of `gold` and shows its answer.
//! Name it with `ruin_model_function` before `ruin_model_bind`. It's called during bind and flush, and again only when
//! an argument differs or `ruin_model_function_changed` says to.
//!
//! A handler is called by an event: `<button on:activated="{{buy(item.id)}}">`. Name it with `ruin_model_handler`,
//! then after `ruin_model_take_events` ask `ruin_model_next_call` for the calls the frame's events made, and do what
//! each says. No callback is running then, so anything can be called, `ruin_model_set` included.
//!
//! An argument is a boolean, a number or a string. A list is how many records it has, and a record (`buy(item)`) is
//! `RUIN_VALUE_RECORD`: the name of its list, and its row there as the page has it. `ruin_model_call_origin` says which of
//! the model's values any argument of a handler is from.

use ruin::Change;
use std::ffi::c_void;

use crate::ffi::{
    Fail, Handle, RUIN_ERROR_PANIC, RUIN_ERROR_STATE, RuinChange, RuinStatus, RuinStr, keep, put, utf8, with,
    with_change, with_status,
};
use crate::model::{RUIN_VALUE_RECORD, RuinModel, RuinModelValue};
use crate::model_lists::tagged;
use ruin::bind::{Data, Model, Origin, Part, Record as _, Value};

/// A call of a function or a handler: its name, and the values of its `arg_count` arguments, as many as it was named
/// with. The strings end with a NUL byte.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinCall {
    pub name: RuinStr,
    pub args: *const RuinModelValue,
    pub arg_count: usize,
}

/// Where a function puts its answer. It's valid only during its callback: never keep or free it.
#[cfg_attr(abi, scoped)]
pub struct RuinAnswer {
    result: Result<Value, String>,
    poisoned: bool,
}

impl Handle for RuinAnswer {
    const NAME: &'static str = "answer";
    fn poisoned(&mut self) -> &mut bool {
        &mut self.poisoned
    }
}

/// A function markup calls. It gives its answer with `ruin_answer_set`, `ruin_answer_text` or `ruin_answer_fail`; one
/// that gives none has failed. `call` and what it points to are borrowed until the callback returns. It works an answer
/// out and changes nothing: do not call the model or the document from it, throw, or longjmp out of it.
#[cfg_attr(abi, called(later))]
pub type RuinFunction = Option<unsafe extern "C" fn(call: *const RuinCall, answer: *mut RuinAnswer, data: *mut c_void)>;

/// The row's number: `row` in `{{for item, row in items}}`.
pub const RUIN_PART_ROW: u32 = 1;
/// The row itself: `item`.
pub const RUIN_PART_ITEM: u32 = 2;
/// A field of the row: `item.price`.
pub const RUIN_PART_FIELD: u32 = 3;
/// The value itself, outside any list: `gold`, or `enemy.name`.
pub const RUIN_PART_VALUE: u32 = 4;

/// Which of the model's values an argument of a handler is from, or where what was typed goes (`ruin_model_next_edit`): the
/// value's `name`, for a list its `row` as the page has it, and for a field its name, `price` or `value.price`, which is
/// empty otherwise. `part`, one of `RUIN_PART_*`, is what the argument is of it. The strings end with a NUL byte.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinOrigin {
    pub part: u32,
    pub name: RuinStr,
    pub row: usize,
    pub field: RuinStr,
}

impl HeldOrigin {
    pub(crate) fn origin(&self) -> RuinOrigin {
        RuinOrigin {
            part: self.part,
            name: RuinStr::of_terminated(&self.name),
            row: self.row,
            field: RuinStr::of_terminated(&self.field),
        }
    }

    pub(crate) fn key(&self, i: usize) -> Option<RuinStr> {
        self.key.get(i).map(|f| RuinStr::of_terminated(f))
    }
}

/// A call's name and arguments, held where a `RuinCall` points.
#[derive(Default)]
pub(crate) struct Held {
    name: String,
    texts: Vec<String>,
    args: Vec<RuinModelValue>,
    origins: Vec<Option<HeldOrigin>>,
}

/// An argument's origin, held where a `RuinOrigin` points.
pub(crate) struct HeldOrigin {
    part: u32,
    name: String,
    row: usize,
    field: String,
    key: Vec<String>,
}

impl HeldOrigin {
    pub(crate) fn of(o: &Origin) -> HeldOrigin {
        let (part, field) = match &o.part {
            Part::Row => (RUIN_PART_ROW, ""),
            Part::Item => (RUIN_PART_ITEM, ""),
            Part::Field(f) => (RUIN_PART_FIELD, &**f),
            Part::Value(f) => (RUIN_PART_VALUE, &**f),
            // No value of C's has a list in something else.
            Part::Inner(i) => (RUIN_PART_VALUE, &*i.path),
        };
        HeldOrigin {
            part,
            name: format!("{}\0", o.name),
            row: o.row,
            field: format!("{field}\0"),
            key: o.key.iter().map(|f| format!("{f}\0")).collect(),
        }
    }
}

impl Held {
    /// `lists` are the names records are of.
    fn of(name: &str, args: &[Data], lists: &[String]) -> Held {
        let mut held = Held {
            name: format!("{name}\0"),
            ..Held::default()
        };
        for a in args {
            if let Some((list, row)) = tagged(a, lists) {
                held.texts.push(format!("{list}\0"));
                held.args.push(RuinModelValue {
                    kind: RUIN_VALUE_RECORD,
                    boolean: false,
                    number: row,
                    text: held.texts.last().map_or(RuinStr::EMPTY, |s| RuinStr::of_terminated(s)),
                });
                continue;
            }
            let v = &a.value();
            let mut text = RuinStr::EMPTY;
            if let Value::Str(s) = v {
                // A String's bytes stay where they are when the vector it's in grows.
                held.texts.push(format!("{s}\0"));
                text = held.texts.last().map_or(RuinStr::EMPTY, |s| RuinStr::of_terminated(s));
            }
            held.args.push(RuinModelValue::from_value(v, text));
        }
        held
    }

    fn call(&self) -> RuinCall {
        RuinCall {
            name: RuinStr::of_terminated(&self.name),
            args: self.args.as_ptr(),
            arg_count: self.args.len(),
        }
    }
}

/// Names a function that takes `arg_count` arguments, or replaces the one that has the name and takes as many. For one
/// with optional arguments, name it once for each number that it can be given. `t`, `t_attr`, `fixed` and `round` are
/// Ruin's own, and `RUIN_ERROR_RANGE` here. `data` is given to each call: it stays the host's, and must be valid until
/// the function is replaced or the model is freed.
/// # Safety
/// `model` is null or live and exclusively used on its owning thread, and `name` is readable for its length. The
/// callback and `data` can be used by every later bind and flush, until they're replaced or the model is freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_model_function(
    model: *mut RuinModel,
    name: RuinStr,
    arg_count: usize,
    function: RuinFunction,
    data: *mut c_void,
) -> RuinStatus {
    // SAFETY: the caller provides an exclusive handle and a readable name.
    unsafe {
        with_status(model, |m| {
            let name = call_name(name)?;
            let function = function.ok_or_else(|| Fail::null("function"))?;
            let new = m.functions.insert(name.to_owned());
            if new && m.bound {
                m.functions.remove(name);
                return Err(Fail::new(RUIN_ERROR_STATE, "register names before binding"));
            }
            let called = name.to_owned();
            let (error, lists) = (m.translation_error.clone(), m.lists.clone());
            m.model.add_function(name, arg_count, move |args| {
                let held = Held::of(&called, args, &lists.borrow());
                let call = held.call();
                let mut answer = RuinAnswer {
                    result: Err("it gave no answer".into()),
                    poisoned: false,
                };
                // The call and the answer live on this stack for exactly this synchronous callback, which the caller of
                // this function promises to be callable with `data` until it's replaced.
                function(&call, &mut answer, data);
                if answer.poisoned {
                    *error.borrow_mut() = Some(Fail::new(RUIN_ERROR_PANIC, "an answer panicked"));
                }
                answer.result
            });
            Ok(())
        })
    }
}

/// Calls function `name` again wherever markup does, at the next flush: for one that goes by more than its arguments.
/// # Safety
/// `model` is null or live and exclusive on its owning thread, outside callbacks. `name` is readable for its length.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_model_function_changed(model: *mut RuinModel, name: RuinStr) -> RuinStatus {
    // SAFETY: the caller provides an exclusive handle and a readable name.
    unsafe {
        with_status(model, |m| {
            let name = call_name(name)?;
            if !m.functions.contains(name) {
                return Err(Fail::range(format!("the model has no function named `{name}`")));
            }
            m.model.function_changed(name);
            Ok(())
        })
    }
}

/// Answers a call with a value: `ruin_answer_set(answer, ruin_value_number(3))`. A string is copied. The last answer
/// given counts.
/// # Safety
/// `answer` is null or the running callback's. A string in `value` is readable for its length.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_answer_set(answer: *mut RuinAnswer, value: RuinModelValue) -> RuinChange {
    // SAFETY: the caller provides the running callback's answer and a readable value.
    unsafe {
        with_change(answer, |a| {
            // A bad value is a failure of the function's, and not the answer before it.
            let value = value.read().inspect_err(|e| a.result = Err(e.message.clone()))?;
            Ok(Change::set(&mut a.result, Ok(value)))
        })
    }
}

/// Answers a call with text, copied.
/// # Safety
/// `answer` is null or the running callback's. `text` is readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_answer_text(answer: *mut RuinAnswer, text: RuinStr) -> RuinStatus {
    // SAFETY: the caller provides the running callback's answer and readable bytes.
    unsafe {
        with_status(answer, |a| {
            let text = utf8(text, "answer").inspect_err(|e| a.result = Err(e.message.clone()))?;
            a.result = Ok(text.into());
            Ok(())
        })
    }
}

/// Says that a call can't be answered, and why: the page shows nothing for it, and the message is in
/// `ruin_model_take_problems` with the call's place in the page.
/// # Safety
/// `answer` is null or the running callback's. `message` is readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_answer_fail(answer: *mut RuinAnswer, message: RuinStr) -> RuinStatus {
    // SAFETY: the caller provides the running callback's answer and readable bytes.
    unsafe {
        with_status(answer, |a| {
            a.result = Err(utf8(message, "message")?.to_owned());
            Ok(())
        })
    }
}

/// Names a handler that takes `arg_count` arguments, for `on:activated="{{name(...)}}"` and the other events. A name can
/// have one for each number of arguments. Their calls are read with `ruin_model_next_call`, and `arg_count` in the call says
/// which it is.
/// # Safety
/// `model` is null or live and exclusively used on its owning thread, and `name` is readable for its length.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_model_handler(model: *mut RuinModel, name: RuinStr, arg_count: usize) -> RuinStatus {
    // SAFETY: the caller provides an exclusive handle and a readable name.
    unsafe {
        with_status(model, |m| {
            let name = call_name(name)?;
            if m.bound {
                return Err(Fail::new(RUIN_ERROR_STATE, "register names before binding"));
            }
            let (called, calls, lists) = (name.to_owned(), m.calls.clone(), m.lists.clone());
            let origins = m.model.origins();
            m.model.add_handler(name, arg_count, move |args| {
                let mut held = Held::of(&called, args, &lists.borrow());
                held.origins = origins
                    .borrow()
                    .iter()
                    .map(|o| o.as_ref().map(HeldOrigin::of))
                    .collect();
                calls.borrow_mut().push_back(held);
                Ok(())
            });
            Ok(())
        })
    }
}

/// The next handler call that events made, oldest first, or false when there are no more. Ask after
/// `ruin_model_take_events`, until it says false:
///
/// ```c
/// RuinCall call;
/// while (ruin_model_next_call(model, &call)) {
///     if (ruin_str_is(call.name, "buy")) buy(game, (int)call.args[0].number);
/// }
/// ```
///
/// `call` and what it points to last until this is called again, or the model is freed.
/// # Safety
/// `model` is null or live and exclusive on its owning thread; `call` is null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, out(call))]
pub unsafe extern "C" fn ruin_model_next_call(model: *mut RuinModel, call: *mut RuinCall) -> bool {
    // SAFETY: the caller provides an exclusive handle and a writable output.
    unsafe {
        with(model, false, |m| {
            let next = m.calls.borrow_mut().pop_front();
            let Some(next) = next else { return Ok(false) };
            m.call = next;
            put(call, m.call.call());
            Ok(true)
        })
    }
}

/// Which of the model's values argument `arg` of the call that `ruin_model_next_call` gave last is from. False for one
/// that's worked out, `gold + 1`, or written in the markup. The program may have changed its list since the page was drawn, so
/// a row is that of what was pressed as the page has it: look for it before using it, by its key if the list has one
/// (`ruin_model_call_key`).
///
/// `origin`'s strings last until `ruin_model_next_call` is called again, or the model is freed.
/// # Safety
/// `model` is null or live and exclusive on its owning thread; `origin` is null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, out(origin))]
pub unsafe extern "C" fn ruin_model_call_origin(model: *mut RuinModel, arg: usize, origin: *mut RuinOrigin) -> bool {
    // SAFETY: the caller provides an exclusive handle and a writable output.
    unsafe {
        with(model, false, |m| {
            let Some(Some(o)) = m.call.origins.get(arg) else {
                return Ok(false);
            };
            put(origin, o.origin());
            Ok(true)
        })
    }
}

/// Field `i` of those that say which item an argument is from: what the `data-key` of its list reads, `id` for
/// `data-key="item.id"`, and empty for the item itself. The item that was pressed is the one with the same in all of them,
/// whatever else about it has changed, and gone when there's none. `arg` is as for `ruin_model_call_origin`. False past the
/// last, which is at once in a list without a `data-key`:
///
/// ```c
/// RuinStr field;
/// for (size_t i = 0; ruin_model_call_key(model, arg, i, &field); i++) add_field(key, field);
/// ```
///
/// `field` lasts until `ruin_model_next_call` is called again, or the model is freed.
/// # Safety
/// `model` is null or live and exclusive on its owning thread; `field` is null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, out(field))]
pub unsafe extern "C" fn ruin_model_call_key(model: *mut RuinModel, arg: usize, i: usize, field: *mut RuinStr) -> bool {
    // SAFETY: the caller provides an exclusive handle and a writable output.
    unsafe {
        with(model, false, |m| {
            let origin = m.call.origins.get(arg).and_then(Option::as_ref);
            let Some(name) = origin.and_then(|o| o.key(i)) else {
                return Ok(false);
            };
            put(field, name);
            Ok(true)
        })
    }
}

/// What went wrong while the page's bindings ran since this was last asked, a line for each: a function that failed, or a
/// handler. Each line starts with the place in the page. Empty when nothing did, and valid until the next model call.
/// What's wrong with the markup itself is in `ruin_model_problems`, from bind.
/// # Safety
/// `model` is null or live and exclusive on its owning thread, outside callbacks.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_model_take_problems(model: *mut RuinModel) -> RuinStr {
    // SAFETY: the caller provides an exclusive live handle.
    unsafe {
        with(model, RuinStr::EMPTY, |m| {
            let problems: Vec<String> = m.model.take_problems().into_iter().map(|p| p.message).collect();
            Ok(keep(&mut m.out, &problems.join("\n")))
        })
    }
}

/// A name a function or a handler can have.
///
/// # Safety
///
/// `name` is readable for its length, unchanged while the name is used.
unsafe fn call_name<'a>(name: RuinStr) -> Result<&'a str, Fail> {
    // SAFETY: passed on from the caller.
    let name = unsafe { utf8(name, "function name") }?;
    if Model::is_function_name(name) {
        Ok(name)
    } else {
        Err(Fail::range(format!(
            "`{name}` can't name a function: it's one of Ruin's own, or isn't a markup identifier"
        )))
    }
}
