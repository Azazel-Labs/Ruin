#![allow(unsafe_code)]
use sprig_capi::{document::*, ffi::*, inspector::*};

#[test]
fn inspector_is_an_explicit_build_and_document_capability() {
    // SAFETY: this test owns the document and releases it once.
    unsafe {
        let doc = sprig_document_from_html(c"<body>Hello</body>".as_ptr(), SPRIG_NUL);
        assert_eq!(sprig_inspector_available(), cfg!(feature = "inspector"));
        assert!(sprig_document_inspector(doc).is_null());
        assert_eq!(
            sprig_document_enable_inspector(doc, true),
            if cfg!(feature = "inspector") {
                SPRIG_OK
            } else {
                SPRIG_ERROR_STATE
            }
        );
        assert!(sprig_document_inspector(doc).is_null(), "enabling is lazy");
        assert_eq!(sprig_document_enable_inspector(doc, false), SPRIG_OK);
        sprig_document_free(doc);
    }
}

#[cfg(feature = "inspector")]
mod enabled {
    use super::*;
    use sprig_capi::{domain::*, events::*, input::*, markup::*, render::*, text::*, tree::*};
    use std::ffi::CStr;

    unsafe fn key(doc: *mut SprigDocument, name: &CStr, down: bool, repeat: bool, mods: u32) -> SprigResponse {
        // SAFETY: callers own doc and name is a live NUL-terminated string.
        unsafe { sprig_document_key(doc, name.as_ptr(), SPRIG_NUL, c"".as_ptr(), 0, down, repeat, mods) }
    }

    unsafe fn pick_rect(overlay: *mut SprigDocument) -> SprigRect {
        // SAFETY: the caller provides a live borrowed overlay.
        unsafe { button_rect(overlay, "Pick") }
    }

    unsafe fn button_rect(overlay: *mut SprigDocument, label: &str) -> SprigRect {
        // SAFETY: only reads a live borrowed overlay; returned strings are read before the next call.
        unsafe {
            let mut stack = vec![sprig_document_body(overlay)];
            while let Some(n) = stack.pop() {
                let tag = sprig_document_tag(overlay, n);
                let is_button = std::slice::from_raw_parts(tag.ptr.cast::<u8>(), tag.len) == b"button";
                if is_button {
                    let text = sprig_document_text_content(overlay, n);
                    if std::str::from_utf8(std::slice::from_raw_parts(text.ptr.cast::<u8>(), text.len))
                        .unwrap()
                        .contains(label)
                    {
                        let mut rect = SprigRect::default();
                        assert_eq!(sprig_document_element_rect(overlay, n, &mut rect), SPRIG_OK);
                        return rect;
                    }
                }
                let mut child = sprig_document_first_child(overlay, n);
                while child != SPRIG_NO_NODE {
                    stack.push(child);
                    child = sprig_document_next_sibling(overlay, child);
                }
            }
            panic!("the inspector has a {label} button");
        }
    }

    #[test]
    fn motion_panel_samples_clock_only_frames_through_owner_input() {
        // SAFETY: the test owns doc. Overlay handles are read-only and expire before owner mutation.
        unsafe {
            let doc = sprig_document_from_html(
                c"<style>body{margin:0}#target{width:100px;height:32px;animation:fade 2s linear both}@keyframes fade{from{opacity:.2}to{opacity:1}}</style><button id=target>Target</button>".as_ptr(), SPRIG_NUL);
            sprig_document_update(doc, 800, 2400, 1.0);
            sprig_document_enable_inspector(doc, true);
            key(doc, c"w", true, false, SPRIG_MOD_CTRL | SPRIG_MOD_SHIFT);
            key(doc, c"w", false, false, 0);
            sprig_document_update(doc, 800, 2400, 1.0);
            // It opens picking.
            sprig_document_pointer_down(doc, 10.0, 10.0, SPRIG_BUTTON_PRIMARY);
            sprig_document_pointer_up(doc, 10.0, 10.0, SPRIG_BUTTON_PRIMARY);
            sprig_document_update(doc, 800, 2400, 1.0);
            assert_eq!(
                sprig_document_inspected_node(doc),
                sprig_document_element(doc, c"target".as_ptr(), SPRIG_NUL)
            );
            let rect = button_rect(sprig_document_inspector(doc), "Motion");
            assert!(rect.y >= 0.0 && rect.y + rect.height <= 2400.0);
            sprig_document_pointer_down(doc, rect.x + 4.0, rect.y + 4.0, SPRIG_BUTTON_PRIMARY);
            sprig_document_pointer_up(doc, rect.x + 4.0, rect.y + 4.0, SPRIG_BUTTON_PRIMARY);
            sprig_document_update(doc, 800, 2400, 1.0);
            for (time, expected) in [(0.0, "sample Opacity(0.2)"), (1.0, "sample Opacity(0.6)")] {
                sprig_document_set_time(doc, time);
                sprig_document_update(doc, 800, 2400, 1.0);
                let overlay = sprig_document_inspector(doc);
                let text = sprig_document_text_content(overlay, sprig_document_body(overlay));
                let text = std::str::from_utf8(std::slice::from_raw_parts(text.ptr.cast::<u8>(), text.len)).unwrap();
                assert!(text.contains("Animation fade"), "{text}");
                assert!(text.contains(expected), "{text}");
                assert_eq!(sprig_document_diagnostics(overlay).len, 0);
            }
            sprig_document_free(doc);
        }
    }

    #[test]
    fn overlay_picking_updates_resize_and_reopen_use_the_normal_c_renderer() {
        // SAFETY: handles are exclusive; overlay borrows end before owner input/update/free.
        unsafe {
            let doc = sprig_document_from_html(
                c"<body style='margin:0'><button id='target' style='width:100px;height:32px'>Target</button></body>"
                    .as_ptr(),
                SPRIG_NUL,
            );
            let target = sprig_document_element(doc, c"target".as_ptr(), SPRIG_NUL);
            let site = sprig_capi::site::SprigSite {
                file: c"game/hud.c".as_ptr(),
                line: 7,
                column: 3,
                function: std::ptr::null(),
            };
            assert_eq!(sprig_capi::site::sprig_document_set_site(doc, target, site), SPRIG_OK);
            sprig_document_update(doc, 800, 600, 1.0);
            assert!(sprig_document_focus(doc, 2, target));
            sprig_document_set_event_log(doc, true);
            assert_eq!(sprig_document_enable_inspector(doc, true), SPRIG_OK);
            let mods = SPRIG_MOD_CTRL | SPRIG_MOD_SHIFT;
            assert!(key(doc, c"w", true, false, mods).taken);
            assert!(key(doc, c"w", true, true, mods).taken);
            assert!(key(doc, c"w", false, false, 0).taken);
            assert_eq!(sprig_document_focused(doc, 2), target, "other users keep their focus");
            sprig_document_update(doc, 800, 600, 1.0);
            let overlay = sprig_document_inspector(doc);
            assert!(!overlay.is_null());
            assert_eq!(sprig_document_diagnostics(overlay).len, 0);
            assert_eq!(sprig_document_first_child(doc, sprig_document_body(doc)), target);
            assert_eq!(sprig_document_next_sibling(doc, target), SPRIG_NO_NODE);
            let core = sprig_core_new(1024);
            assert_eq!(sprig_core_update(core, overlay), SPRIG_OK);
            assert!(sprig_core_instance_count(core) > 0);
            // It opens picking: Pick turns it off and on again.
            for _ in 0..2 {
                let rect = pick_rect(sprig_document_inspector(doc));
                assert!(sprig_document_pointer_down(doc, rect.x + 4.0, rect.y + 4.0, SPRIG_BUTTON_PRIMARY).taken);
                let result = sprig_document_pointer_up(doc, rect.x + 4.0, rect.y + 4.0, SPRIG_BUTTON_PRIMARY);
                assert!(result.taken);
                assert_eq!(result.node, SPRIG_NO_NODE, "overlay outcomes never name page nodes");
                sprig_document_update(doc, 800, 600, 1.0);
            }
            assert!(sprig_document_pointer_down(doc, 10.0, 10.0, SPRIG_BUTTON_PRIMARY).taken);
            assert!(sprig_document_pointer_up(doc, 10.0, 10.0, SPRIG_BUTTON_PRIMARY).taken);
            assert_eq!(sprig_document_event_count(doc), 0, "picking never clicks the target");
            sprig_document_update(doc, 800, 600, 1.0);
            assert_eq!(sprig_document_inspected_node(doc), target);
            // A click on where the code built it hands the host the line to open, once.
            let (mut line, mut column) = (9, 9);
            assert_eq!(sprig_document_inspector_take_source(doc, &mut line, &mut column).len, 0);
            assert_eq!((line, column), (0, 0));
            let rect = button_rect(sprig_document_inspector(doc), "Built at game/hud.c:7:3");
            assert!(sprig_document_pointer_down(doc, rect.x + 4.0, rect.y + 4.0, SPRIG_BUTTON_PRIMARY).taken);
            assert!(sprig_document_pointer_up(doc, rect.x + 4.0, rect.y + 4.0, SPRIG_BUTTON_PRIMARY).taken);
            sprig_document_update(doc, 800, 600, 1.0);
            let file = sprig_document_inspector_take_source(doc, &mut line, &mut column);
            assert_eq!(
                std::slice::from_raw_parts(file.ptr.cast::<u8>(), file.len),
                b"game/hud.c"
            );
            assert_eq!((line, column), (7, 3));
            assert_eq!(sprig_document_inspector_take_source(doc, &mut line, &mut column).len, 0);
            sprig_document_remove(doc, target);
            sprig_document_update(doc, 500, 400, 2.0);
            assert_eq!(sprig_document_inspected_node(doc), SPRIG_NO_NODE);
            let overlay = sprig_document_inspector(doc);
            assert_eq!(sprig_core_update(core, overlay), SPRIG_OK);
            let mut image = SprigImage {
                width: 0,
                height: 0,
                pixels: std::ptr::null_mut(),
                len: 0,
            };
            assert_eq!(sprig_document_render_cpu(overlay, &mut image), SPRIG_OK);
            assert_eq!((image.width, image.height), (500, 400));
            sprig_image_free(&mut image);
            assert!(key(doc, c"Escape", true, false, 0).taken);
            assert!(sprig_document_inspector(doc).is_null());
            assert!(key(doc, c"Escape", true, true, 0).taken);
            assert!(key(doc, c"Escape", false, false, 0).taken);
            key(doc, c"w", true, false, mods);
            key(doc, c"w", false, false, 0);
            sprig_document_update(doc, 800, 600, 1.0);
            assert_eq!(sprig_core_update(core, sprig_document_inspector(doc)), SPRIG_OK);
            assert_eq!(sprig_document_inspected_node(doc), SPRIG_NO_NODE);
            sprig_core_free(core);
            sprig_document_free(doc);
        }
    }

    #[test]
    fn closing_during_a_panel_press_swallows_release_and_other_users_do_not_toggle() {
        // SAFETY: this test exclusively owns doc; it never retains an overlay pointer.
        unsafe {
            let doc = sprig_document_from_html(
                c"<body><button style='width:800px;height:500px'>Page</button></body>".as_ptr(),
                SPRIG_NUL,
            );
            sprig_document_enable_inspector(doc, true);
            let mods = SPRIG_MOD_CTRL | SPRIG_MOD_SHIFT;
            sprig_document_set_input_user(doc, 2);
            key(doc, c"w", true, false, mods);
            assert!(sprig_document_inspector(doc).is_null());
            sprig_document_set_input_user(doc, 1);
            key(doc, c"w", true, false, mods);
            key(doc, c"w", false, false, 0);
            assert!(sprig_document_pointer_down(doc, 10.0, 20.0, SPRIG_BUTTON_PRIMARY).taken);
            sprig_document_update(doc, 800, 600, 1.0);
            assert!(
                sprig_document_pointer_up(doc, 10.0, 20.0, SPRIG_BUTTON_PRIMARY).taken,
                "a gesture begun before the overlay's first frame cannot leak to the page"
            );
            assert!(sprig_document_pointer_down(doc, 780.0, 200.0, SPRIG_BUTTON_PRIMARY).taken);
            // It opens picking: the first Escape stops that, the second closes it.
            for _ in 0..2 {
                key(doc, c"Escape", true, false, 0);
                key(doc, c"Escape", false, false, 0);
            }
            assert!(sprig_document_inspector(doc).is_null());
            assert!(sprig_document_pointer_move(doc, 10.0, 20.0).taken);
            let result = sprig_document_pointer_up(doc, 10.0, 20.0, SPRIG_BUTTON_PRIMARY);
            assert!(result.taken && result.outcome == SPRIG_OUTCOME_IGNORED);
            sprig_document_blur(doc);
            key(doc, c"w", true, false, mods);
            assert!(!sprig_document_inspector(doc).is_null());
            sprig_document_enable_inspector(doc, false);
            assert!(sprig_document_inspector(doc).is_null());
            sprig_document_free(doc);
        }
    }

    #[test]
    fn inspector_keyboard_capture_keeps_system_text_commits_out_of_the_page() {
        // SAFETY: all handles/strings are live; output strings are read before another call.
        unsafe {
            let doc = sprig_document_from_html(c"<body><input id='field' value='seed'></body>".as_ptr(), SPRIG_NUL);
            sprig_document_update(doc, 800, 600, 1.0);
            let field = sprig_document_element(doc, c"field".as_ptr(), SPRIG_NUL);
            assert!(sprig_document_focus(doc, 1, field));
            sprig_document_enable_inspector(doc, true);
            key(doc, c"w", true, false, SPRIG_MOD_CTRL | SPRIG_MOD_SHIFT);
            key(doc, c"w", false, false, 0);
            assert_eq!(
                sprig_document_focused(doc, 1),
                field,
                "inspection preserves the page's logical focus"
            );
            // Even if application code changes focus behind the open panel, pending
            // OS text/composition callbacks must follow the inspector's keyboard owner.
            assert!(sprig_document_focus(doc, 1, SPRIG_NO_NODE));
            assert!(sprig_document_focus(doc, 1, field));
            assert!(!sprig_document_text_input(doc, std::ptr::null_mut()));
            assert!(sprig_document_text(doc, c"leak".as_ptr(), SPRIG_NUL).taken);
            assert!(sprig_document_commit_text(doc, c"leak".as_ptr(), SPRIG_NUL, true).taken);
            let value = sprig_document_value(doc, field);
            assert_eq!(std::slice::from_raw_parts(value.ptr.cast::<u8>(), value.len), b"seed");
            sprig_document_set_input_user(doc, 2);
            assert!(sprig_document_focus(doc, 2, field));
            sprig_document_commit_text(doc, c"user2".as_ptr(), SPRIG_NUL, false);
            let value = sprig_document_value(doc, field);
            assert_eq!(std::slice::from_raw_parts(value.ptr.cast::<u8>(), value.len), b"user2");
            sprig_document_free(doc);
        }
    }

    #[test]
    fn opening_mid_gesture_does_not_turn_a_second_button_into_a_pick() {
        // SAFETY: the test owns doc and does not retain borrowed overlay handles.
        unsafe {
            let doc = sprig_document_from_html(
                c"<body style='margin:0'><button style='width:100px;height:40px'>Target</button></body>".as_ptr(),
                SPRIG_NUL,
            );
            sprig_document_update(doc, 800, 600, 1.0);
            sprig_document_enable_inspector(doc, true);
            sprig_document_pointer_down(doc, 10.0, 10.0, SPRIG_BUTTON_SECONDARY);
            key(doc, c"w", true, false, SPRIG_MOD_CTRL | SPRIG_MOD_SHIFT);
            key(doc, c"w", false, false, 0);
            sprig_document_update(doc, 800, 600, 1.0);
            assert!(sprig_document_pointer_down(doc, 10.0, 10.0, SPRIG_BUTTON_PRIMARY).taken);
            assert_eq!(sprig_document_inspected_node(doc), SPRIG_NO_NODE);
            assert!(sprig_document_pointer_up(doc, 10.0, 10.0, SPRIG_BUTTON_SECONDARY).taken);
            assert!(sprig_document_pointer_up(doc, 10.0, 10.0, SPRIG_BUTTON_PRIMARY).taken);
            sprig_document_free(doc);
        }
    }
    #[test]
    fn event_history_survives_updates_without_enabling_the_application_log() {
        // SAFETY: the test owns doc; overlay text is copied before the next owner update.
        unsafe {
            let doc = sprig_document_from_html(
                c"<body><button id=target navkeys=app>Target</button></body>".as_ptr(),
                SPRIG_NUL,
            );
            sprig_document_update(doc, 800, 600, 1.0);
            sprig_document_enable_inspector(doc, true);
            key(doc, c"w", true, false, SPRIG_MOD_CTRL | SPRIG_MOD_SHIFT);
            key(doc, c"w", false, false, 0);
            sprig_document_update(doc, 800, 600, 1.0);
            let target = sprig_document_element(doc, c"target".as_ptr(), SPRIG_NUL);
            sprig_document_set_input_user(doc, 2);
            sprig_document_focus(doc, 2, target);
            key(doc, c"ArrowDown", true, false, 0);
            assert_eq!(sprig_document_event_count(doc), 0);
            for _ in 0..2 {
                sprig_document_update(doc, 800, 600, 1.0);
                let overlay = sprig_document_inspector(doc);
                let content = sprig_document_text_content(overlay, sprig_document_body(overlay));
                let text = String::from_utf8_lossy(std::slice::from_raw_parts(content.ptr.cast::<u8>(), content.len));
                assert_eq!(text.matches("user 2 Key").count(), 1, "{text}");
                assert!(text.contains("button#target"));
                assert_eq!(sprig_document_event_count(doc), 0);
            }
            sprig_document_set_event_log(doc, true);
            sprig_document_enable_inspector(doc, false);
            key(doc, c"ArrowDown", true, false, 0);
            assert!(sprig_document_event_count(doc) > 0);
            sprig_document_free(doc);
        }
    }
}
