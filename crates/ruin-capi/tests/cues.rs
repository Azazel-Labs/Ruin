//! An arrow into a `navscope` wall from C: the blocked outcome, its event, its cue and the restart.
#![allow(unsafe_code)]
use ruin_capi::ffi::RUIN_CHANGED;
use ruin_capi::{cues::*, document::*, domain::*, events::*, ffi::*, input::*};

/// Presses and lets go of a key named `name` (its `key` and `code` alike).
unsafe fn press(doc: *mut RuinDocument, name: &std::ffi::CStr) -> RuinResponse {
    // SAFETY: passed on from the caller, with live strings.
    unsafe {
        let r = ruin_document_key(
            doc,
            name.as_ptr(),
            RUIN_NUL,
            name.as_ptr(),
            RUIN_NUL,
            RUIN_PRESS_DOWN,
            0,
        );
        ruin_document_key(doc, name.as_ptr(), RUIN_NUL, name.as_ptr(), RUIN_NUL, RUIN_PRESS_UP, 0);
        r
    }
}

#[test]
fn a_wall_blocks_cues_and_logs_once() {
    // SAFETY: the test owns the document, and every string and output pointer is live.
    unsafe {
        let doc = ruin_document_from_html(
            c"<body style='margin:0'><div navscope><button id=a>A</button></div><button id=b>B</button></body>"
                .as_ptr(),
            RUIN_NUL,
        );
        assert!(!doc.is_null());
        ruin_document_update(doc, 400, 300, 1.0);
        let a = ruin_document_element(doc, c"a".as_ptr(), RUIN_NUL);
        assert_eq!(ruin_document_focus(doc, 1, a), RUIN_CHANGED);
        assert_eq!(ruin_document_set_cues(doc, true), RUIN_CHANGED);
        assert_eq!(ruin_document_set_event_log(doc, true), RUIN_CHANGED);
        let r = press(doc, c"ArrowRight");
        assert_eq!((r.taken, r.outcome, r.node), (true, RUIN_OUTCOME_BLOCKED, a));
        let blocked = (0..ruin_document_event_count(doc))
            .filter_map(|i| {
                let mut e = RuinEvent::default();
                ruin_document_event(doc, i, &mut e).then_some(e)
            })
            .filter(|e| e.kind == RUIN_EVENT_NAV_BLOCKED)
            .map(|e| (e.node, e.key))
            .collect::<Vec<_>>();
        assert_eq!(blocked, [(a, RUIN_NAV_RIGHT)]);
        let mut cue = RuinCue::default();
        assert!(ruin_document_take_cue(doc, &mut cue));
        assert_eq!(
            (cue.node, cue.user, cue.kind, cue.toward),
            (a, 1, RUIN_CUE_BLOCKED, RUIN_NAV_RIGHT)
        );
        assert!(!ruin_document_take_cue(doc, &mut cue));
        assert!(ruin_document_restart_animations(doc, a));
        assert!(!ruin_document_restart_animations(doc, 0));
        ruin_document_free(doc);
    }
}
