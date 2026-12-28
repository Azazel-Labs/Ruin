#![cfg(feature = "gpu")]
#![allow(unsafe_code)]
use ruin_capi::ffi::{RUIN_CHANGE_FAILED, RUIN_CHANGED, ruin_last_status};
use ruin_capi::{document::*, ffi::*, input::*, markup::*, perf::*, render::*, tree::*};

/// The center of the overlay's element `id`, in target pixels.
unsafe fn center(overlay: *mut RuinDocument, id: &std::ffi::CStr) -> (f32, f32) {
    // SAFETY: only reads a live borrowed overlay.
    unsafe {
        let node = ruin_document_element(overlay, id.as_ptr(), RUIN_NUL);
        let mut rect = RuinRect::default();
        assert_eq!(ruin_document_element_rect(overlay, node, &mut rect), RUIN_OK);
        (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0)
    }
}

unsafe fn text(doc: *mut RuinDocument) -> String {
    // SAFETY: reads a live document's string before the next call on it.
    unsafe {
        let s = ruin_document_text_content(doc, ruin_document_body(doc));
        std::str::from_utf8(std::slice::from_raw_parts(s.ptr.cast::<u8>(), s.len))
            .unwrap()
            .to_owned()
    }
}

#[test]
fn a_shown_perf_overlay_records_frames_draws_on_a_core_and_saves_them() {
    // SAFETY: the test owns doc and core; overlay borrows end before the owner's next change.
    unsafe {
        let doc = ruin_document_from_html(
            c"<body style='margin:0'><button id='b' style='width:100px;height:40px'>Go</button></body>".as_ptr(),
            RUIN_NUL,
        );
        ruin_document_update(doc, 800, 600, 2.0);
        assert!(!ruin_document_perf_overlay_shown(doc));
        assert!(
            ruin_document_perf_overlay(doc).is_null(),
            "hidden, there's nothing to draw"
        );
        assert_eq!(ruin_document_show_perf_overlay(doc, true), RUIN_OK);
        assert!(ruin_document_perf_overlay_shown(doc));
        let (page_core, overlay_core) = (ruin_core_new(1024), ruin_core_new(1024));
        let mut first = std::ptr::null_mut();
        for i in 0..20 {
            ruin_document_set_time(doc, f64::from(i) / 60.0);
            ruin_document_update(doc, 800, 600, 2.0);
            assert_eq!(ruin_core_update(page_core, doc), RUIN_OK);
            let overlay = ruin_document_perf_overlay(doc);
            assert!(!overlay.is_null());
            if i == 0 {
                first = overlay;
            }
            assert_eq!(overlay, first, "the same document while it stays shown");
            assert_eq!(ruin_core_update(overlay_core, overlay), RUIN_OK);
            assert_eq!(ruin_document_diagnostics(overlay).len, 0);
        }
        let overlay = ruin_document_perf_overlay(doc);
        assert!(text(overlay).contains("fps"), "{}", text(overlay));
        // Its Freeze button takes the click; the page doesn't hear it.
        let (x, y) = center(overlay, c"freeze");
        assert!(ruin_document_pointer_down(doc, x, y, RUIN_BUTTON_PRIMARY).taken);
        assert!(ruin_document_pointer_up(doc, x, y, RUIN_BUTTON_PRIMARY).taken);
        ruin_document_update(doc, 800, 600, 2.0);
        let overlay = ruin_document_perf_overlay(doc);
        assert!(text(overlay).contains("Frozen"), "{}", text(overlay));
        // Past it, the page has the pointer: the overlay stays frozen.
        ruin_document_pointer_down(doc, 700.0, 500.0, RUIN_BUTTON_PRIMARY);
        ruin_document_pointer_up(doc, 700.0, 500.0, RUIN_BUTTON_PRIMARY);
        ruin_document_update(doc, 800, 600, 2.0);
        let overlay = ruin_document_perf_overlay(doc);
        assert!(text(overlay).contains("Frozen"), "{}", text(overlay));
        let dir = std::env::temp_dir().join(format!("ruin-capi-perf-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("frames.ruincap");
        let p = path.to_str().unwrap();
        assert_eq!(
            ruin_document_save_perf_overlay(doc, p.as_ptr().cast(), p.len()),
            RUIN_OK
        );
        let recording = ruin::render::Recording::load(&std::fs::read(&path).unwrap()).unwrap();
        assert!(recording.frames.len() >= 20, "{} frames", recording.frames.len());
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(ruin_document_show_perf_overlay(doc, false), RUIN_OK);
        assert!(ruin_document_perf_overlay(doc).is_null());
        ruin_core_free(overlay_core);
        ruin_core_free(page_core);
        ruin_document_free(doc);
    }
}

#[test]
fn its_key_shows_and_hides_it_and_a_bad_key_or_budget_is_an_error() {
    // SAFETY: the test owns doc.
    unsafe {
        let doc = ruin_document_from_html(c"<body>Hi</body>".as_ptr(), RUIN_NUL);
        ruin_document_update(doc, 400, 300, 1.0);
        assert_eq!(
            ruin_document_set_perf_overlay_key(doc, c"Ctrl+Hyper+P".as_ptr(), RUIN_NUL),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_FORMAT);
        assert_eq!(ruin_document_set_perf_overlay_budget(doc, 0.0), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(ruin_document_set_perf_overlay_budget(doc, 1.0 / 120.0), RUIN_CHANGED);
        assert_eq!(
            ruin_document_set_perf_overlay_key(doc, c"F3".as_ptr(), RUIN_NUL),
            RUIN_CHANGED
        );
        let key = |down| {
            ruin_document_key(
                doc,
                c"F3".as_ptr(),
                RUIN_NUL,
                c"F3".as_ptr(),
                RUIN_NUL,
                if down { RUIN_PRESS_DOWN } else { RUIN_PRESS_UP },
                0,
            )
        };
        assert!(key(true).taken && key(false).taken);
        assert!(ruin_document_perf_overlay_shown(doc));
        ruin_document_update(doc, 400, 300, 1.0);
        assert!(!ruin_document_perf_overlay(doc).is_null());
        assert!(key(true).taken && key(false).taken);
        assert!(!ruin_document_perf_overlay_shown(doc));
        // Taken away, the key reaches the page again.
        assert_eq!(
            ruin_document_set_perf_overlay_key(doc, std::ptr::null(), 0),
            RUIN_CHANGED
        );
        key(true);
        assert!(!ruin_document_perf_overlay_shown(doc));
        ruin_document_free(doc);
    }
}
