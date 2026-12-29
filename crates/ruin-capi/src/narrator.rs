//! ## A voice of the game's own
//!
//! Where the platform's screen reader can't read the page, on a console, or for players who have none: a narrator follows
//! a page and gives lines of text for the engine's speech to say, as a screen reader would say them.
//!
//! Make one for each user with [`ruin_narrator_new`], call [`ruin_narrator_update`] after each `ruin_document_update`, and
//! hand each line to what speaks. A line whose `interrupts` is true cuts off what's being said; the others wait for it.

use std::ffi::c_char;

use ruin::Narrator;

use crate::access::Strings;
use crate::document::{RuinDocument, RuinNode, handle_of};
use crate::domain::user_of;
use crate::ffi::{Fail, Handle, RuinStatus, RuinStr, free, guard, handle, put, utf8, with, with_status};

/// Follows one user through a page and says what a screen reader would. Make one with [`ruin_narrator_new`], and free it
/// with [`ruin_narrator_free`]. It keeps no page: it may outlive one, and be given another.
#[derive(Default)]
pub struct RuinNarrator {
    narrator: Narrator,
    said: Vec<RuinSpoken>,
    text: String,
    poisoned: bool,
}

impl Handle for RuinNarrator {
    const NAME: &'static str = "narrator";
    fn poisoned(&mut self) -> &mut bool {
        &mut self.poisoned
    }
}

/// A line for a voice to say.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinSpoken {
    /// What it's about: an element, or a run of text.
    pub node: RuinNode,
    /// Whether it cuts off what's being said, as the player has moved on. Otherwise it waits for that to end.
    pub interrupts: bool,
    /// What to say, in words alone.
    pub text: RuinStr,
    /// The language the page says it's in, a tag such as `pt-BR`, to pick a voice by. Empty when it doesn't say.
    pub language: RuinStr,
}

impl RuinNarrator {
    fn give(&mut self, of: impl FnOnce(&mut Narrator) -> &[ruin::Spoken]) -> &[RuinSpoken] {
        let said = of(&mut self.narrator);
        self.said.clear();
        let mut strings = Strings::new(&mut self.text);
        for s in said {
            strings.add(Some(&s.text));
            strings.add(s.language.as_deref());
        }
        let mut strings = strings.done();
        self.said.extend(said.iter().map(|s| RuinSpoken {
            node: handle_of(s.node),
            interrupts: s.interrupts,
            text: strings.next(),
            language: strings.next(),
        }));
        &self.said
    }
}

/// A narrator that has seen no page. Free it with [`ruin_narrator_free`].
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(owned))]
pub extern "C" fn ruin_narrator_new() -> *mut RuinNarrator {
    guard(std::ptr::null_mut(), || Ok(Box::into_raw(Box::default())))
}

/// Frees a narrator. Null does nothing.
///
/// # Safety
///
/// `narrator` is null or a live narrator that isn't used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_narrator_free(narrator: *mut RuinNarrator) {
    // SAFETY: the caller promises it's null, or live and not used again.
    unsafe { free(narrator) }
}

/// Runs `of` on a narrator and a document, and gives the lines.
///
/// # Safety
///
/// `narrator` and `doc` are null or live, and `count` is null or writable.
unsafe fn lines(
    narrator: *mut RuinNarrator,
    doc: *mut RuinDocument,
    user: u32,
    count: *mut usize,
    of: impl for<'a> FnOnce(&'a mut Narrator, &ruin::Document, ruin::User) -> &'a [ruin::Spoken],
) -> *const RuinSpoken {
    // SAFETY: the caller promises each is null or live, that `count` is null or writable, and the two handles are of
    // different types, so neither borrow is the other's.
    unsafe {
        put(count, 0);
        with(narrator, std::ptr::null(), |n| {
            let user = user_of(user)?;
            let doc = handle(doc)?;
            let said = n.give(|n| of(n, &doc.doc, user));
            put(count, said.len());
            Ok(said.as_ptr())
        })
    }
}

/// Takes in `doc` as its last `ruin_document_update` left it for `user` (1 to 8), and gives what there is to say since the
/// last call, in order, and how many lines at `count`. The first time that's the page's title and what has the focus, and
/// so it is when `doc` is another page. The lines are there until the narrator's next call. When nothing changed it costs
/// next to nothing, so it can be called each frame.
///
/// # Safety
///
/// `narrator` is null or a live narrator, `doc` null or a live document; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_narrator_update(
    narrator: *mut RuinNarrator,
    doc: *mut RuinDocument,
    user: u32,
    count: *mut usize,
) -> *const RuinSpoken {
    // SAFETY: the caller promises what `lines` needs.
    unsafe { lines(narrator, doc, user, count, Narrator::update) }
}

/// Says what `user` is on once more, with all it's in, as [`ruin_narrator_update`] gives lines: for a button that asks
/// "where am I?".
///
/// # Safety
///
/// `narrator` is null or a live narrator, `doc` null or a live document; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_narrator_read_focus(
    narrator: *mut RuinNarrator,
    doc: *mut RuinDocument,
    user: u32,
    count: *mut usize,
) -> *const RuinSpoken {
    // SAFETY: the caller promises what `lines` needs.
    unsafe { lines(narrator, doc, user, count, Narrator::read_focus) }
}

/// Says the whole page from its top, a line for each thing on it, as [`ruin_narrator_update`] gives lines: for a button
/// that reads it out.
///
/// # Safety
///
/// `narrator` is null or a live narrator, `doc` null or a live document; `count` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_narrator_read_page(
    narrator: *mut RuinNarrator,
    doc: *mut RuinDocument,
    user: u32,
    count: *mut usize,
) -> *const RuinSpoken {
    // SAFETY: the caller promises what `lines` needs.
    unsafe { lines(narrator, doc, user, count, Narrator::read_page) }
}

/// Forgets the page it follows, so that the next [`ruin_narrator_update`] starts from the title: for a player who turns the
/// voice on again. Its words stay.
///
/// # Safety
///
/// `narrator` is null or a live narrator.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_narrator_restart(narrator: *mut RuinNarrator) -> RuinStatus {
    // SAFETY: the caller promises it's null or live.
    unsafe {
        with_status(narrator, |n| {
            n.narrator.restart();
            Ok(())
        })
    }
}

/// Whether what the pointer is on is said too, for those who see a little and look with the mouse or a finger. It isn't
/// until this says so.
///
/// # Safety
///
/// `narrator` is null or a live narrator.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_narrator_set_follows_pointer(narrator: *mut RuinNarrator, follow: bool) -> RuinStatus {
    // SAFETY: the caller promises it's null or live.
    unsafe {
        with_status(narrator, |n| {
            n.narrator.set_follows_pointer(follow);
            Ok(())
        })
    }
}

/// Says `to` in place of `word`, one of [`ruin_narrator_words`], for a page in another language: "Schaltfläche" for
/// "button". `{1}` and `{2}` in a word are where numbers go. [`RUIN_ERROR_RANGE`](crate::ffi::RUIN_ERROR_RANGE) for a word
/// that isn't one of them.
///
/// # Safety
///
/// `narrator` is null or a live narrator; `word` and `to` point to `word_len` and `to_len` readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_narrator_set_word(
    narrator: *mut RuinNarrator,
    word: *const c_char,
    word_len: usize,
    to: *const c_char,
    to_len: usize,
) -> RuinStatus {
    // SAFETY: the caller promises it's null or live, and that the strings are readable for their lengths.
    unsafe {
        with_status(narrator, |n| {
            let (word, to) = (utf8(word, word_len, "word")?, utf8(to, to_len, "to")?);
            match n.narrator.set_word(word, to) {
                ruin::Change::Failed(_) => Err(Fail::range(format!("a narrator has no word {word:?}"))),
                _ => Ok(()),
            }
        })
    }
}

/// Every word of a narrator's own, in English, a line each: which is also what [`ruin_narrator_set_word`] calls it by.
/// Valid for as long as the library is loaded.
#[unsafe(no_mangle)]
#[cfg_attr(abi, fails(never), returns(forever))]
pub extern "C" fn ruin_narrator_words() -> RuinStr {
    static WORDS: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
        let mut out = Narrator::words().collect::<Vec<_>>().join("\n");
        out.push('\0');
        out
    });
    RuinStr::of_terminated(&WORDS)
}
