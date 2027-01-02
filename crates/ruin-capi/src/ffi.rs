//! Errors, strings and handles at the boundary: every entry point runs inside a guard, so a panic comes back as
//! [`RUIN_ERROR_PANIC`] instead of unwinding into C, and its message is kept for [`ruin_last_error`].

use std::cell::RefCell;
use std::ffi::{CStr, c_char};
use std::panic::{AssertUnwindSafe, catch_unwind};

use ruin::{Change, SetError};

/// A status: [`RUIN_OK`], or what went wrong. [`ruin_last_error`] has a message for the last failure.
pub type RuinStatus = u32;

/// It worked.
pub const RUIN_OK: RuinStatus = 0;
/// A handle or pointer that must not be null was null.
pub const RUIN_ERROR_NULL: RuinStatus = 1;
/// A string wasn't UTF-8.
pub const RUIN_ERROR_UTF8: RuinStatus = 2;
/// A file couldn't be read.
pub const RUIN_ERROR_IO: RuinStatus = 3;
/// A number was out of range: an index past the end, an unknown enum value.
pub const RUIN_ERROR_RANGE: RuinStatus = 4;
/// Ruin panicked. The handle it panicked in is unusable from then on (its calls fail with
/// [`RUIN_ERROR_STATE`]): free it and make another.
pub const RUIN_ERROR_PANIC: RuinStatus = 5;
/// The call doesn't fit the handle's state: a core updated from a document that was never updated, or a handle a
/// panic left unusable.
pub const RUIN_ERROR_STATE: RuinStatus = 6;
/// Bytes weren't what they were meant to be: an image file it can't read, or pixels of the wrong size.
pub const RUIN_ERROR_FORMAT: RuinStatus = 7;

/// What a setter did. Every function that sets something answers with one: it changed ([`RUIN_CHANGED`]), it was so
/// already ([`RUIN_UNCHANGED`]), or it couldn't be set ([`RUIN_CHANGE_FAILED`], which is 0), with the reason in
/// [`ruin_last_error`] and [`ruin_last_status`]. So `if (!ruin_document_set_checked(doc, node, true))` is a failure.
pub type RuinChange = u32;

/// It couldn't be set, and is what it was: [`ruin_last_error`] says why.
pub const RUIN_CHANGE_FAILED: RuinChange = 0;
/// It's set, and was something else before.
pub const RUIN_CHANGED: RuinChange = 1;
/// It was set to that already, so nothing changed.
pub const RUIN_UNCHANGED: RuinChange = 2;

/// A string length that means the string ends at its first NUL byte, for C strings.
pub const RUIN_NUL: usize = usize::MAX;

/// Text, in and out: `len` bytes of UTF-8 from `ptr`. `RUIN_STR("score")` makes one of a literal and `ruin_str(text)`
/// one of a C string, and in C++ a function also takes a literal, a `std::string` or a `std::string_view` as it is.
///
/// Text given to a function is the host's, read during the call: Ruin copies what it keeps. It needs no NUL byte after
/// it, and a `len` of [`RUIN_NUL`] says that it ends at its first one. Text that Ruin gives is Ruin's: each function says
/// how long it stays valid. It has a NUL byte after its `len` bytes, except where a callback says otherwise. An empty one
/// may have a null `ptr`. "Readable" text, as the functions here ask for, has `len` bytes that can be read, or a NUL byte
/// somewhere when `len` is [`RUIN_NUL`], or no bytes at all: a null `ptr` and `len` 0.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuinStr {
    pub ptr: *const c_char,
    pub len: usize,
}

impl Default for RuinStr {
    fn default() -> RuinStr {
        RuinStr::EMPTY
    }
}

impl RuinStr {
    pub const EMPTY: RuinStr = RuinStr {
        ptr: std::ptr::null(),
        len: 0,
    };

    /// A view of `s`, without a NUL byte after it.
    pub const fn of(s: &str) -> RuinStr {
        RuinStr {
            ptr: s.as_ptr().cast(),
            len: s.len(),
        }
    }

    /// A view of `s`, which ends with a NUL byte that isn't counted.
    pub(crate) fn of_terminated(s: &str) -> RuinStr {
        debug_assert!(s.ends_with('\0'));
        RuinStr {
            ptr: s.as_ptr().cast(),
            len: s.len().saturating_sub(1),
        }
    }
}

/// What went wrong in a call: its status and a message.
#[derive(Debug)]
pub(crate) struct Fail {
    pub(crate) status: RuinStatus,
    pub(crate) message: String,
}

impl Fail {
    pub(crate) fn new(status: RuinStatus, message: impl Into<String>) -> Fail {
        Fail {
            status,
            message: message.into(),
        }
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn null(what: &str) -> Fail {
        Fail::new(RUIN_ERROR_NULL, format!("{what} is null"))
    }

    #[cold]
    #[inline(never)]
    fn spoiled(what: &str) -> Fail {
        Fail::new(
            RUIN_ERROR_STATE,
            format!("this {what} panicked before: free it and make another"),
        )
    }

    pub(crate) fn range(message: impl Into<String>) -> Fail {
        Fail::new(RUIN_ERROR_RANGE, message)
    }
}

impl From<SetError> for Fail {
    fn from(why: SetError) -> Fail {
        let status = match why {
            SetError::NotTaken => RUIN_ERROR_STATE,
            _ => RUIN_ERROR_RANGE,
        };
        Fail::new(status, why.to_string())
    }
}

thread_local! {
    /// The last failure on this thread: its status, and its message with a NUL byte after it.
    static LAST: RefCell<(RuinStatus, String)> = const { RefCell::new((RUIN_OK, String::new())) };
}

/// Keeps `fail` as this thread's last failure, and returns its status. This and what else a call does when it fails is out
/// of line, as each of the library's functions would have a copy of it.
#[cold]
#[inline(never)]
fn remember(fail: Fail) -> RuinStatus {
    LAST.with(|last| {
        let mut last = last.borrow_mut();
        last.0 = fail.status;
        last.1.clear();
        last.1.push_str(&fail.message);
        last.1.push('\0');
    });
    fail.status
}

/// Keeps a panic's message as this thread's last failure, and returns [`RUIN_ERROR_PANIC`].
#[cold]
#[inline(never)]
fn remember_panic(payload: Box<dyn std::any::Any + Send>) -> RuinStatus {
    let what = payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("a panic");
    remember(Fail::new(RUIN_ERROR_PANIC, format!("Ruin panicked: {what}")))
}

/// Runs `f`, catching a panic. A failure or a panic becomes the thread's last failure, and its status the error.
pub(crate) fn run<T>(f: impl FnOnce() -> Result<T, Fail>) -> Result<T, RuinStatus> {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(v)) => Ok(v),
        Ok(Err(e)) => Err(remember(e)),
        Err(payload) => Err(remember_panic(payload)),
    }
}

/// Propagates a nested boundary failure without losing its diagnostic.
pub(crate) fn last_failure(status: RuinStatus) -> Fail {
    LAST.with(|last| Fail::new(status, last.borrow().1.trim_end_matches('\0')))
}

/// Runs `f`, catching a panic: what it returns, or `fail` after a failure or a panic.
pub(crate) fn guard<T>(fail: T, f: impl FnOnce() -> Result<T, Fail>) -> T {
    run(f).unwrap_or(fail)
}

/// [`guard`] for a call that returns a status.
pub(crate) fn status(f: impl FnOnce() -> Result<(), Fail>) -> RuinStatus {
    run(f).err().unwrap_or(RUIN_OK)
}

/// A handle whose calls a panic makes fail from then on.
pub(crate) trait Handle {
    /// What it's called in messages.
    const NAME: &'static str;
    /// Whether a panic left it unusable.
    fn poisoned(&mut self) -> &mut bool;
}

/// The handle `h` points to, unless it's null or a panic left it unusable.
///
/// # Safety
///
/// `h` is null or points to a live handle that nothing else uses while the borrow lasts.
pub(crate) unsafe fn handle<'a, H: Handle>(h: *mut H) -> Result<&'a mut H, Fail> {
    // SAFETY: the caller promises `h` is null or a live handle used by nothing else while the borrow lasts, so a
    // unique borrow is sound; `as_mut` turns null into `None`.
    let Some(handle) = (unsafe { h.as_mut() }) else {
        return Err(Fail::null(H::NAME));
    };
    if *handle.poisoned() {
        return Err(Fail::spoiled(H::NAME));
    }
    Ok(handle)
}

/// Runs `f` on the handle `h` points to, catching a panic, which leaves the handle unusable.
///
/// # Safety
///
/// `h` is null or points to a live handle that nothing else uses during the call.
unsafe fn run_with<H: Handle, T>(h: *mut H, f: impl FnOnce(&mut H) -> Result<T, Fail>) -> Result<T, RuinStatus> {
    // SAFETY: passed on from the caller, who promises what `handle` needs for the length of the call.
    let handle = unsafe { handle(h) }.map_err(remember)?;
    match catch_unwind(AssertUnwindSafe(|| f(&mut *handle))) {
        Ok(Ok(v)) => Ok(v),
        Ok(Err(e)) => Err(remember(e)),
        Err(payload) => {
            *handle.poisoned() = true;
            Err(remember_panic(payload))
        }
    }
}

/// Runs `f` on the handle `h` points to: what it returns, or `fail` after a failure, a panic (which leaves the
/// handle unusable), or a null or unusable handle.
///
/// # Safety
///
/// `h` is null or points to a live handle that nothing else uses during the call.
pub(crate) unsafe fn with<H: Handle, T>(h: *mut H, fail: T, f: impl FnOnce(&mut H) -> Result<T, Fail>) -> T {
    // SAFETY: passed on from the caller, who promises what `run_with` needs.
    unsafe { run_with(h, f) }.unwrap_or(fail)
}

/// [`with`] for a call that returns a status.
///
/// # Safety
///
/// As [`with`].
pub(crate) unsafe fn with_status<H: Handle>(h: *mut H, f: impl FnOnce(&mut H) -> Result<(), Fail>) -> RuinStatus {
    // SAFETY: passed on from the caller, who promises what `run_with` needs.
    unsafe { run_with(h, f) }.err().unwrap_or(RUIN_OK)
}

/// [`with`] for a call that sets something, which says what it did.
///
/// # Safety
///
/// As [`with`].
pub(crate) unsafe fn with_change<H: Handle>(h: *mut H, f: impl FnOnce(&mut H) -> Result<Change, Fail>) -> RuinChange {
    // SAFETY: passed on from the caller, who promises what `run_with` needs.
    let changed = unsafe { run_with(h, |h| f(h)?.result().map_err(Fail::from)) };
    match changed {
        Ok(true) => RUIN_CHANGED,
        Ok(false) => RUIN_UNCHANGED,
        Err(_) => RUIN_CHANGE_FAILED,
    }
}

/// Which of two constants, 0 and 1, `value` is: whether it's the second. `what` names their type for the error.
pub(crate) fn second(value: u32, what: &str) -> Result<bool, Fail> {
    match value {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(Fail::range(format!("{value} isn't a {what}"))),
    }
}

/// Frees a handle made with `Box::into_raw`, catching a panic in its drop. Null does nothing.
///
/// # Safety
///
/// `h` is null or a handle from `Box::into_raw` that nothing uses again.
pub(crate) unsafe fn free<H>(h: *mut H) {
    if h.is_null() {
        return;
    }
    let dropped = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: the caller promises `h` came from `Box::into_raw` and isn't used again, so it's owned here.
        drop(unsafe { Box::from_raw(h) });
    }));
    if let Err(payload) = dropped {
        remember_panic(payload);
    }
}

/// The text of a [`RuinStr`], up to its first NUL byte when its length is [`RUIN_NUL`]. A null `ptr` is the empty
/// string when `len` is 0 or [`RUIN_NUL`]. `what` names it in an error.
///
/// # Safety
///
/// `text` is readable, and its bytes stay unchanged while the string is used.
pub(crate) unsafe fn utf8<'a>(text: RuinStr, what: &str) -> Result<&'a str, Fail> {
    let RuinStr { ptr, len } = text;
    if ptr.is_null() {
        return if len == 0 || len == RUIN_NUL {
            Ok("")
        } else {
            Err(Fail::null(what))
        };
    }
    let bytes = if len == RUIN_NUL {
        // SAFETY: the caller promises a NUL-terminated string at `ptr` for RUIN_NUL.
        unsafe { CStr::from_ptr(ptr) }.to_bytes()
    } else {
        // SAFETY: the caller promises `len` readable bytes at `ptr`, unchanged while used.
        unsafe { std::slice::from_raw_parts(ptr.cast::<u8>(), len) }
    };
    std::str::from_utf8(bytes).map_err(|e| Fail::new(RUIN_ERROR_UTF8, format!("{what} isn't UTF-8: {e}")))
}

/// The text of a C string, empty for null.
///
/// # Safety
///
/// `ptr` is null or a NUL-terminated string that stays unchanged while it's used.
pub(crate) unsafe fn c_str<'a>(ptr: *const c_char, what: &str) -> Result<&'a str, Fail> {
    // SAFETY: as the caller promises.
    unsafe { utf8(RuinStr { ptr, len: RUIN_NUL }, what) }
}

/// Refuses a number that's infinite or isn't one.
pub(crate) fn finite(value: f32) -> Result<(), Fail> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(Fail::range("a UI number must be finite"))
    }
}

/// The text of a [`RuinStr`] that's borrowed for a call.
///
/// # Safety
///
/// It's readable, and stays unchanged while the text is used.
pub(crate) unsafe fn string<'a>(value: RuinStr) -> Result<&'a str, Fail> {
    // SAFETY: callers promise readable string arguments for the duration of the call.
    unsafe { utf8(value, "UI text") }
}

/// `count` items that are borrowed for a call; null is fine for none.
///
/// # Safety
///
/// `items` is null or points to `count` initialized, aligned items that stay unchanged while the slice is used.
pub(crate) unsafe fn slice<'a, T>(items: *const T, count: usize) -> Result<&'a [T], Fail> {
    if count == 0 {
        return Ok(&[]);
    }
    if items.is_null() {
        return Err(Fail::null("items"));
    }
    if count > isize::MAX as usize / size_of::<T>().max(1) {
        return Err(Fail::range("too many items"));
    }
    // SAFETY: the caller promises count initialized, aligned items; byte size was checked above.
    Ok(unsafe { std::slice::from_raw_parts(items, count) })
}

/// Writes `value` to `out`, unless `out` is null.
///
/// # Safety
///
/// `out` is null or points to a writable `T`.
pub(crate) unsafe fn put<T>(out: *mut T, value: T) {
    // SAFETY: the caller promises `out` is null or writable; `as_mut` turns null into `None`.
    if let Some(out) = unsafe { out.as_mut() } {
        *out = value;
    }
}

/// A Rust string copied into `buffer` with a NUL byte after it, as a [`RuinStr`] valid until `buffer` changes.
pub(crate) fn keep(buffer: &mut String, s: &str) -> RuinStr {
    buffer.clear();
    buffer.push_str(s);
    buffer.push('\0');
    RuinStr::of_terminated(buffer)
}

/// The version of the C API this library has: [`RUIN_ABI_VERSION`](crate::RUIN_ABI_VERSION) when it was built.
/// A program compares it with the `RUIN_ABI_VERSION` of the header it was compiled with, and stops when they
/// differ.
#[unsafe(no_mangle)]
#[cfg_attr(abi, fails(never))]
pub extern "C" fn ruin_abi_version() -> u32 {
    crate::RUIN_ABI_VERSION
}

/// Ruin's version, such as `0.60.0`. Valid for as long as the library is loaded.
#[unsafe(no_mangle)]
#[cfg_attr(abi, fails(never), returns(forever))]
pub extern "C" fn ruin_version() -> RuinStr {
    const VERSION: &str = concat!(env!("CARGO_PKG_VERSION"), "\0");
    RuinStr::of_terminated(VERSION)
}

/// What this library was built as: `ruin-build`, then words such as `version=0.220.0`, `target=windows-x86_64`,
/// `panic=unwind` and one `feature=threads` for each of its features, a space between each. It's in the library's file as
/// it is here, so a tool can read it from one that this computer can't run. Valid for as long as the library is loaded.
#[unsafe(no_mangle)]
#[cfg_attr(abi, fails(never), returns(forever))]
pub extern "C" fn ruin_build() -> RuinStr {
    macro_rules! feature {
        ($name:tt) => {
            if cfg!(feature = $name) {
                concat!(" feature=", $name)
            } else {
                ""
            }
        };
    }
    /// The words, one after the other.
    const WORDS: &[&str] = &[
        "ruin-build version=",
        env!("CARGO_PKG_VERSION"),
        " target=",
        std::env::consts::OS,
        "-",
        std::env::consts::ARCH,
        if cfg!(panic = "unwind") {
            " panic=unwind"
        } else {
            " panic=abort"
        },
        feature!("bind"),
        feature!("browser"),
        feature!("code-editor"),
        feature!("components"),
        feature!("emoji"),
        feature!("gpu"),
        feature!("im"),
        feature!("inspector"),
        feature!("jpeg"),
        feature!("lottie"),
        feature!("math"),
        feature!("screen"),
        feature!("settings"),
        feature!("threads"),
        feature!("tracy"),
        feature!("tracy-lan"),
        feature!("views3d"),
        feature!("word-breaks"),
        "\0",
    ];
    const LEN: usize = {
        let (mut len, mut i) = (0, 0);
        while i < WORDS.len() {
            len += WORDS[i].len();
            i += 1;
        }
        len
    };
    const JOINED: [u8; LEN] = {
        let (mut joined, mut at, mut i) = ([0; LEN], 0, 0);
        while i < WORDS.len() {
            let mut k = 0;
            while k < WORDS[i].len() {
                joined[at] = WORDS[i].as_bytes()[k];
                at += 1;
                k += 1;
            }
            i += 1;
        }
        joined
    };
    static BUILD: [u8; LEN] = JOINED;
    std::str::from_utf8(&BUILD).map_or(RuinStr::EMPTY, RuinStr::of_terminated)
}

/// The message of the last call on this thread that failed (empty if none has). Valid until the next call that
/// fails on this thread.
#[unsafe(no_mangle)]
#[cfg_attr(abi, fails(never), returns(until_next_failure))]
pub extern "C" fn ruin_last_error() -> RuinStr {
    LAST.with(|last| {
        let last = last.borrow();
        if last.1.is_empty() {
            RuinStr::EMPTY
        } else {
            RuinStr::of_terminated(&last.1)
        }
    })
}

/// The status of the last call on this thread that failed ([`RUIN_OK`] if none has): for calls that return a
/// handle or a value rather than a status.
#[unsafe(no_mangle)]
#[cfg_attr(abi, fails(never))]
pub extern "C" fn ruin_last_status() -> RuinStatus {
    LAST.with(|last| last.borrow().0)
}

/// Forgets the last failure on this thread, so [`ruin_last_status`] is [`RUIN_OK`] until a call fails. For telling a
/// failure from an answer that looks like one: call this, then what may fail, and when that gives `false`, 0 or an empty
/// string, ask [`ruin_last_status`] which it was.
#[unsafe(no_mangle)]
pub extern "C" fn ruin_clear_last_error() {
    LAST.with(|last| {
        let mut last = last.borrow_mut();
        last.0 = RUIN_OK;
        last.1.clear();
    });
}
