//! A voice of the game's own through the C API: a narrator that follows a page and gives lines to say.
#![allow(unsafe_code)]
use std::ffi::CStr;

use ruin_capi::{document::*, domain::*, ffi::*, narrator::*, words::*};

fn text(s: RuinStr) -> String {
    // SAFETY: a view of the narrator's is NUL-terminated and lives till the next call on it.
    unsafe { CStr::from_ptr(s.ptr) }.to_str().unwrap().to_owned()
}

/// The lines at `said`, each with its language, and `!` before one that interrupts.
unsafe fn lines(said: *const RuinSpoken, count: usize) -> Vec<String> {
    assert!(!said.is_null());
    // SAFETY: the narrator gave as many as it says.
    let said = unsafe { std::slice::from_raw_parts(said, count) };
    said.iter()
        .map(|s| {
            let now = if s.interrupts { "!" } else { "" };
            format!("{now}{} ({})", text(s.text), text(s.language))
        })
        .collect()
}

#[test]
fn a_narrator_gives_lines_for_a_voice_to_say() {
    // SAFETY: the test owns the document and the narrator, and reads what they lend before the next call.
    unsafe {
        let html = "<html lang=en><title>Settings</title><button id=play>Play</button>
            <input type=checkbox aria-label=Subtitles><p>Ready.</p></html>";
        let doc = ruin_document_from_html(RuinStr::of(html));
        let narrator = ruin_narrator_new();
        let mut count = 99;
        let next = |count: &mut usize| {
            ruin_document_update(doc, 400, 300, 1.0);
            lines(ruin_narrator_update(narrator, doc, 1, count), *count)
        };
        assert_eq!(next(&mut count), ["!Settings (en)"]);
        assert_eq!(next(&mut count), [""; 0]);
        let play = ruin_document_element(doc, RuinStr::of("play"));
        assert_eq!(ruin_document_focus(doc, 1, play), RUIN_CHANGED);
        assert_eq!(next(&mut count), ["!Play, button (en)"]);

        // The page's words are the narrator's, until it's given its own.
        let say = |word, to| ruin_document_set_word(doc, RuinStr::of(word), RuinStr::of(to));
        assert_eq!(say("button", "Taste"), RUIN_CHANGED);
        assert_eq!(say("button", "Taste"), RUIN_UNCHANGED);
        let here = ruin_narrator_read_focus(narrator, doc, 1, &mut count);
        assert_eq!(lines(here, count), ["!Play, Taste (en)"]);
        assert_eq!(say("buton", "Taste"), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert!(text(ruin_document_words()).lines().any(|w| w == "Close"));

        // The page is in another language, and then in its own again.
        for (language, says) in [("pt_BR", "!Play, Taste (pt-BR)"), ("", "!Play, Taste (en)")] {
            assert_eq!(ruin_document_set_language(doc, RuinStr::of(language)), RUIN_CHANGED);
            assert_eq!(ruin_document_set_language(doc, RuinStr::of(language)), RUIN_UNCHANGED);
            ruin_document_update(doc, 400, 300, 1.0);
            let here = ruin_narrator_read_focus(narrator, doc, 1, &mut count);
            assert_eq!(lines(here, count), [says]);
        }
        let wrong = ruin_document_set_language(doc, RuinStr::of("no language"));
        assert_eq!((wrong, ruin_last_status()), (RUIN_CHANGE_FAILED, RUIN_ERROR_RANGE));

        // Another language's words, once it's asked where the user is.
        let set = |word, to| ruin_narrator_set_word(narrator, RuinStr::of(word), RuinStr::of(to));
        assert_eq!(set("button", "Schaltfläche"), RUIN_CHANGED);
        assert_eq!(set("button", "Schaltfläche"), RUIN_UNCHANGED);
        let here = ruin_narrator_read_focus(narrator, doc, 1, &mut count);
        assert_eq!(lines(here, count), ["!Play, Schaltfläche (en)"]);
        assert_eq!(set("buton", "Schaltfläche"), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert!(text(ruin_narrator_words()).lines().any(|w| w == "button"));

        let page = ruin_narrator_read_page(narrator, doc, 1, &mut count);
        assert_eq!(
            lines(page, count),
            [
                "!Settings (en)",
                "Play, Schaltfläche (en)",
                "Subtitles, check box, not checked (en)",
                "Ready. (en)"
            ]
        );

        // Turned on again, it starts from the title.
        assert_eq!(ruin_narrator_restart(narrator), RUIN_OK);
        assert_eq!(next(&mut count), ["!Settings (en)", "Play, Schaltfläche (en)"]);

        // What's wrong is a status, not a crash.
        assert!(ruin_narrator_update(narrator, doc, 9, &mut count).is_null());
        assert_eq!((count, ruin_last_status()), (0, RUIN_ERROR_RANGE));
        assert!(ruin_narrator_update(std::ptr::null_mut(), doc, 1, &mut count).is_null());
        assert!(ruin_narrator_update(narrator, std::ptr::null_mut(), 1, &mut count).is_null());
        assert_eq!(ruin_narrator_set_follows_pointer(narrator, true), RUIN_CHANGED);
        assert_eq!(ruin_narrator_set_follows_pointer(narrator, true), RUIN_UNCHANGED);
        // It keeps no page, so it outlives one.
        ruin_document_free(doc);
        ruin_narrator_free(narrator);
        ruin_narrator_free(std::ptr::null_mut());
    }
}
