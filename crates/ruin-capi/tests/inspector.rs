#![allow(unsafe_code)]
use ruin_capi::{document::*, ffi::*, inspector::*};

#[test]
fn inspector_is_an_explicit_build_and_document_capability() {
    // SAFETY: this test owns the document and releases it once.
    unsafe {
        let doc = ruin_document_from_html(RuinStr::of("<body>Hello</body>"));
        assert_eq!(ruin_inspector_available(), cfg!(feature = "inspector"));
        assert!(ruin_document_inspector(doc).is_null());
        assert_eq!(
            ruin_document_enable_inspector(doc, true),
            if cfg!(feature = "inspector") {
                RUIN_OK
            } else {
                RUIN_ERROR_STATE
            }
        );
        assert!(ruin_document_inspector(doc).is_null(), "enabling is lazy");
        assert_eq!(ruin_document_enable_inspector(doc, false), RUIN_OK);
        ruin_document_free(doc);
    }
}

#[cfg(all(feature = "gpu", feature = "inspector"))]
mod enabled {
    use super::*;
    use ruin_capi::{domain::*, events::*, input::*, markup::*, render::*, text::*, tree::*};

    unsafe fn key(doc: *mut RuinDocument, name: &str, down: bool, repeat: bool, mods: u32) -> RuinResponse {
        // SAFETY: callers own doc and name is a live NUL-terminated string.
        unsafe {
            ruin_document_key(
                doc,
                RuinStr::of(name),
                RuinStr::of(""),
                if !down {
                    RUIN_PRESS_UP
                } else if repeat {
                    RUIN_PRESS_HELD
                } else {
                    RUIN_PRESS_DOWN
                },
                mods,
            )
        }
    }

    unsafe fn pick_rect(overlay: *mut RuinDocument) -> RuinRect {
        // SAFETY: the caller provides a live borrowed overlay.
        unsafe { button_rect(overlay, "Pick") }
    }

    #[track_caller]
    unsafe fn button_rect(overlay: *mut RuinDocument, label: &str) -> RuinRect {
        // SAFETY: the caller provides a live borrowed overlay.
        unsafe { find_button(overlay, label) }.unwrap_or_else(|| panic!("the inspector shows a {label} button"))
    }

    unsafe fn find_button(overlay: *mut RuinDocument, label: &str) -> Option<RuinRect> {
        // SAFETY: only reads a live borrowed overlay; returned strings are read before the next call.
        unsafe {
            let mut stack = vec![ruin_document_body(overlay)];
            while let Some(n) = stack.pop() {
                let tag = ruin_document_tag(overlay, n);
                let is_button = std::slice::from_raw_parts(tag.ptr.cast::<u8>(), tag.len) == b"button";
                if is_button {
                    let text = ruin_document_text_content(overlay, n);
                    let text = std::slice::from_raw_parts(text.ptr.cast::<u8>(), text.len);
                    if std::str::from_utf8(text).unwrap().trim() == label {
                        let mut rect = RuinRect::default();
                        // A button in a view that isn't open has no box, and may share its label with one that has.
                        if ruin_document_element_rect(overlay, n, &mut rect) == RUIN_OK {
                            return Some(rect);
                        }
                    }
                }
                let mut child = ruin_document_first_child(overlay, n);
                while child != RUIN_NO_NODE {
                    stack.push(child);
                    child = ruin_document_next_sibling(overlay, child);
                }
            }
            None
        }
    }

    #[test]
    fn motion_panel_samples_clock_only_frames_through_owner_input() {
        // SAFETY: the test owns doc. Overlay handles are read-only and expire before owner mutation.
        unsafe {
            let doc = ruin_document_from_html(RuinStr::of(
                "<style>body{margin:0}#target{width:100px;height:32px;animation:fade 2s linear both}@keyframes fade{from{opacity:.2}to{opacity:1}}</style><button id=target>Target</button>",
            ));
            ruin_document_update(doc, 800, 2400, 1.0);
            ruin_document_enable_inspector(doc, true);
            key(doc, "w", true, false, RUIN_MOD_CTRL | RUIN_MOD_SHIFT);
            key(doc, "w", false, false, 0);
            ruin_document_update(doc, 800, 2400, 1.0);
            // It opens picking.
            ruin_document_pointer_down(doc, 10.0, 10.0, RUIN_BUTTON_PRIMARY);
            ruin_document_pointer_up(doc, 10.0, 10.0, RUIN_BUTTON_PRIMARY);
            ruin_document_update(doc, 800, 2400, 1.0);
            assert_eq!(
                ruin_document_inspected_node(doc),
                ruin_document_element(doc, RuinStr::of("target"))
            );
            let rect = button_rect(ruin_document_inspector(doc), "Motion");
            assert!(rect.y >= 0.0 && rect.y + rect.height <= 2400.0);
            ruin_document_pointer_down(doc, rect.x + 4.0, rect.y + 4.0, RUIN_BUTTON_PRIMARY);
            ruin_document_pointer_up(doc, rect.x + 4.0, rect.y + 4.0, RUIN_BUTTON_PRIMARY);
            ruin_document_update(doc, 800, 2400, 1.0);
            for (time, expected) in [(0.0, "sample Opacity(0.2)"), (1.0, "sample Opacity(0.6)")] {
                ruin_document_set_time(doc, time);
                ruin_document_update(doc, 800, 2400, 1.0);
                let overlay = ruin_document_inspector(doc);
                let text = ruin_document_text_content(overlay, ruin_document_body(overlay));
                let text = std::str::from_utf8(std::slice::from_raw_parts(text.ptr.cast::<u8>(), text.len)).unwrap();
                assert!(text.contains("Animation fade"), "{text}");
                assert!(text.contains(expected), "{text}");
                assert_eq!(ruin_document_diagnostics(overlay).len, 0);
            }
            ruin_document_free(doc);
        }
    }

    /// Clicks the panel's button that says exactly `label`.
    #[track_caller]
    unsafe fn click(doc: *mut RuinDocument, label: &str) {
        // SAFETY: the caller owns doc; the overlay is read before its next call.
        unsafe {
            let rect = button_rect(ruin_document_inspector(doc), label);
            assert!(rect.width > 0.0 && rect.y >= 0.0, "{label} is on screen: {rect:?}");
            assert!(ruin_document_pointer_down(doc, rect.x + 4.0, rect.y + 4.0, RUIN_BUTTON_PRIMARY).taken);
            assert!(ruin_document_pointer_up(doc, rect.x + 4.0, rect.y + 4.0, RUIN_BUTTON_PRIMARY).taken);
        }
    }

    unsafe fn panel_text(doc: *mut RuinDocument) -> String {
        // SAFETY: the caller owns doc; the text is copied before its next call.
        unsafe {
            let overlay = ruin_document_inspector(doc);
            let text = ruin_document_text_content(overlay, ruin_document_body(overlay));
            String::from_utf8_lossy(std::slice::from_raw_parts(text.ptr.cast::<u8>(), text.len)).into_owned()
        }
    }

    #[test]
    fn it_records_frames_captures_one_and_closes_from_its_own_buttons() {
        // SAFETY: the test owns every handle; overlay handles expire before the next owner call.
        unsafe {
            let doc = ruin_document_from_html(RuinStr::of(
                "<body style='margin:0'><button id=target style='width:100px;height:32px'>Target</button><p id=note>Note</p></body>",
            ));
            let core = ruin_core_new(4096);
            let frame = || {
                ruin_document_update(doc, 800, 2400, 1.0);
                assert_eq!(ruin_core_update(core, doc), RUIN_OK);
            };
            frame();
            assert_eq!(ruin_document_show_inspector(doc, true), RUIN_ERROR_STATE);
            assert_eq!(ruin_document_enable_inspector(doc, true), RUIN_OK);
            // A debug menu opens it, without a keyboard.
            assert_eq!(ruin_document_show_inspector(doc, true), RUIN_OK);
            frame();
            ruin_document_pointer_down(doc, 10.0, 10.0, RUIN_BUTTON_PRIMARY);
            ruin_document_pointer_up(doc, 10.0, 10.0, RUIN_BUTTON_PRIMARY);
            frame();
            click(doc, "Cost");
            frame();
            click(doc, "Record");
            let note = ruin_document_element(doc, RuinStr::of("note"));
            for text in ["One", "Two", "Three", "Four"] {
                ruin_document_set_text(doc, note, RuinStr::of(text));
                frame();
            }
            let text = panel_text(doc);
            assert!(text.contains("frames kept"), "{text}");
            click(doc, "Stop");
            frame();
            click(doc, "Draw");
            frame();
            click(doc, "Capture frame");
            for _ in 0..3 {
                frame();
            }
            let text = panel_text(doc);
            assert!(text.contains(" draws, "), "a capture lists what the frame drew: {text}");
            click(doc, "Close");
            frame();
            assert!(ruin_document_inspector(doc).is_null());
            assert_eq!(ruin_document_show_inspector(doc, false), RUIN_OK);
            ruin_core_free(core);
            ruin_document_free(doc);
        }
    }

    /// Whether the panel has a button that says exactly `label`.
    unsafe fn has_button(doc: *mut RuinDocument, label: &str) -> bool {
        // SAFETY: the caller owns doc; the overlay is read before its next call.
        unsafe { find_button(ruin_document_inspector(doc), label).is_some() }
    }

    #[test]
    fn it_stays_open_over_a_page_that_is_loaded_again() {
        const PAGE: &str = "<style>body{margin:0}button{width:100px;height:32px;color:red}</style>
            <body><div id=menu><button id=play>Play</button></div><button id=note>Note</button></body>";
        const PLAY: &str = "button#play “Play”";
        let mods = RUIN_MOD_CTRL | RUIN_MOD_SHIFT;
        // SAFETY: the test owns every handle; overlay handles expire before the next owner call.
        unsafe {
            let mut doc = ruin_document_from_html(RuinStr::of(PAGE));
            assert_eq!(ruin_document_enable_inspector(doc, true), RUIN_OK);
            ruin_document_update(doc, 900, 2400, 1.0);
            key(doc, "w", true, false, mods);
            ruin_document_update(doc, 900, 2400, 1.0);
            ruin_document_pointer_down(doc, 10.0, 10.0, RUIN_BUTTON_PRIMARY);
            ruin_document_pointer_up(doc, 10.0, 10.0, RUIN_BUTTON_PRIMARY);
            ruin_document_update(doc, 900, 2400, 1.0);
            assert!(has_button(doc, PLAY), "{}", panel_text(doc));
            click(doc, "div#menu");
            ruin_document_update(doc, 900, 2400, 1.0);
            key(doc, "ArrowLeft", true, false, 0);
            key(doc, "ArrowLeft", false, false, 0);
            ruin_document_update(doc, 900, 2400, 1.0);
            assert!(!has_button(doc, PLAY), "the menu's row is folded");
            let core = ruin_core_new(4096);
            assert_eq!(ruin_core_update(core, ruin_document_inspector(doc)), RUIN_OK);

            // Twice, so that what comes along is the new page's.
            for color in ["blue", "green"] {
                let new = ruin_document_from_html(RuinStr::of(&PAGE.replace("red", color)));
                assert_eq!(ruin_document_keep_state_from(new, doc), RUIN_OK);
                assert!(ruin_document_inspector(doc).is_null(), "it went to the new page");
                ruin_document_free(doc);
                doc = new;
                // What a host does with each page it opens.
                assert_eq!(ruin_document_enable_inspector(doc, true), RUIN_OK);
                ruin_document_update(doc, 900, 2400, 1.0);
                assert!(!ruin_document_inspector(doc).is_null(), "{color}: it's still open");
                let menu = ruin_document_element(doc, RuinStr::of("menu"));
                assert_eq!(ruin_document_inspected_node(doc), menu, "{color}: with its pick");
                assert!(
                    has_button(doc, "div#menu") && !has_button(doc, PLAY),
                    "{color}: and its folded row"
                );
                assert_eq!(ruin_core_update(core, ruin_document_inspector(doc)), RUIN_OK);
            }
            assert!(
                key(doc, "w", false, false, 0).taken,
                "the key that opened it is let go of over another page"
            );

            // One that has its own open keeps that, and a page whose inspector is closed leaves another's closed.
            let new = ruin_document_from_html(RuinStr::of(PAGE));
            assert_eq!(ruin_document_enable_inspector(new, true), RUIN_OK);
            assert_eq!(ruin_document_show_inspector(new, true), RUIN_OK);
            let own = ruin_document_inspector(new);
            assert_eq!(ruin_document_keep_state_from(new, doc), RUIN_OK);
            assert_eq!(ruin_document_inspector(new), own);
            assert_eq!(ruin_document_show_inspector(new, false), RUIN_OK);
            ruin_document_free(doc);
            let last = ruin_document_from_html(RuinStr::of(PAGE));
            assert_eq!(ruin_document_keep_state_from(last, new), RUIN_OK);
            assert!(ruin_document_inspector(last).is_null());
            assert_eq!(
                ruin_document_show_inspector(last, true),
                RUIN_OK,
                "it's enabled there too"
            );
            ruin_core_free(core);
            ruin_document_free(new);
            ruin_document_free(last);
        }
    }

    #[test]
    fn overlay_picking_updates_resize_and_reopen_use_the_normal_c_renderer() {
        // SAFETY: handles are exclusive; overlay borrows end before owner input/update/free.
        unsafe {
            let doc = ruin_document_from_html(RuinStr::of(
                "<body style='margin:0'><button id='target' style='width:100px;height:32px'>Target</button></body>",
            ));
            let target = ruin_document_element(doc, RuinStr::of("target"));
            let site = ruin_capi::site::RuinSite {
                file: c"game/hud.c".as_ptr(),
                line: 7,
                column: 3,
                function: std::ptr::null(),
            };
            assert_eq!(ruin_capi::site::ruin_document_set_site(doc, target, site), RUIN_CHANGED);
            ruin_document_update(doc, 800, 600, 1.0);
            assert_eq!(ruin_document_focus(doc, 2, target), RUIN_CHANGED);
            ruin_document_set_event_log(doc, true);
            assert_eq!(ruin_document_enable_inspector(doc, true), RUIN_OK);
            let mods = RUIN_MOD_CTRL | RUIN_MOD_SHIFT;
            assert!(key(doc, "w", true, false, mods).taken);
            assert!(key(doc, "w", true, true, mods).taken);
            assert!(key(doc, "w", false, false, 0).taken);
            assert_eq!(ruin_document_focused(doc, 2), target, "other users keep their focus");
            ruin_document_update(doc, 800, 600, 1.0);
            let overlay = ruin_document_inspector(doc);
            assert!(!overlay.is_null());
            assert_eq!(ruin_document_diagnostics(overlay).len, 0);
            assert_eq!(ruin_document_first_child(doc, ruin_document_body(doc)), target);
            assert_eq!(ruin_document_next_sibling(doc, target), RUIN_NO_NODE);
            let core = ruin_core_new(1024);
            assert_eq!(ruin_core_update(core, overlay), RUIN_OK);
            assert!(ruin_core_instance_count(core) > 0);
            // It opens picking: Pick turns it off and on again.
            for _ in 0..2 {
                let rect = pick_rect(ruin_document_inspector(doc));
                assert!(ruin_document_pointer_down(doc, rect.x + 4.0, rect.y + 4.0, RUIN_BUTTON_PRIMARY).taken);
                let result = ruin_document_pointer_up(doc, rect.x + 4.0, rect.y + 4.0, RUIN_BUTTON_PRIMARY);
                assert!(result.taken);
                assert_eq!(result.node, RUIN_NO_NODE, "overlay outcomes never name page nodes");
                ruin_document_update(doc, 800, 600, 1.0);
            }
            assert!(ruin_document_pointer_down(doc, 10.0, 10.0, RUIN_BUTTON_PRIMARY).taken);
            assert!(ruin_document_pointer_up(doc, 10.0, 10.0, RUIN_BUTTON_PRIMARY).taken);
            assert_eq!(ruin_document_event_count(doc), 0, "picking never clicks the target");
            ruin_document_update(doc, 800, 600, 1.0);
            assert_eq!(ruin_document_inspected_node(doc), target);
            // A click on where the code built it hands the host the line to open, once.
            let (mut line, mut column) = (9, 9);
            assert_eq!(ruin_document_inspector_take_source(doc, &mut line, &mut column).len, 0);
            assert_eq!((line, column), (0, 0));
            let rect = button_rect(ruin_document_inspector(doc), "Built at game/hud.c:7:3");
            assert!(ruin_document_pointer_down(doc, rect.x + 4.0, rect.y + 4.0, RUIN_BUTTON_PRIMARY).taken);
            assert!(ruin_document_pointer_up(doc, rect.x + 4.0, rect.y + 4.0, RUIN_BUTTON_PRIMARY).taken);
            ruin_document_update(doc, 800, 600, 1.0);
            let file = ruin_document_inspector_take_source(doc, &mut line, &mut column);
            assert_eq!(
                std::slice::from_raw_parts(file.ptr.cast::<u8>(), file.len),
                b"game/hud.c"
            );
            assert_eq!((line, column), (7, 3));
            assert_eq!(ruin_document_inspector_take_source(doc, &mut line, &mut column).len, 0);
            ruin_document_remove(doc, target);
            ruin_document_update(doc, 500, 400, 2.0);
            assert_eq!(ruin_document_inspected_node(doc), RUIN_NO_NODE);
            let overlay = ruin_document_inspector(doc);
            assert_eq!(ruin_core_update(core, overlay), RUIN_OK);
            let mut image = RuinImage {
                width: 0,
                height: 0,
                pixels: std::ptr::null_mut(),
                len: 0,
            };
            assert_eq!(ruin_document_render_cpu(overlay, &mut image), RUIN_OK);
            assert_eq!((image.width, image.height), (500, 400));
            ruin_image_free(&mut image);
            assert!(key(doc, "Escape", true, false, 0).taken);
            assert!(ruin_document_inspector(doc).is_null());
            assert!(key(doc, "Escape", true, true, 0).taken);
            assert!(key(doc, "Escape", false, false, 0).taken);
            key(doc, "w", true, false, mods);
            key(doc, "w", false, false, 0);
            ruin_document_update(doc, 800, 600, 1.0);
            assert_eq!(ruin_core_update(core, ruin_document_inspector(doc)), RUIN_OK);
            assert_eq!(ruin_document_inspected_node(doc), RUIN_NO_NODE);
            ruin_core_free(core);
            ruin_document_free(doc);
        }
    }

    #[test]
    fn closing_during_a_panel_press_swallows_release_and_other_users_do_not_toggle() {
        // SAFETY: this test exclusively owns doc; it never retains an overlay pointer.
        unsafe {
            let doc = ruin_document_from_html(RuinStr::of(
                "<body><button style='width:800px;height:500px'>Page</button></body>",
            ));
            ruin_document_enable_inspector(doc, true);
            let mods = RUIN_MOD_CTRL | RUIN_MOD_SHIFT;
            ruin_document_set_input_user(doc, 2);
            key(doc, "w", true, false, mods);
            assert!(ruin_document_inspector(doc).is_null());
            ruin_document_set_input_user(doc, 1);
            key(doc, "w", true, false, mods);
            key(doc, "w", false, false, 0);
            assert!(ruin_document_pointer_down(doc, 10.0, 20.0, RUIN_BUTTON_PRIMARY).taken);
            ruin_document_update(doc, 800, 600, 1.0);
            assert!(
                ruin_document_pointer_up(doc, 10.0, 20.0, RUIN_BUTTON_PRIMARY).taken,
                "a gesture begun before the overlay's first frame cannot leak to the page"
            );
            assert!(ruin_document_pointer_down(doc, 780.0, 200.0, RUIN_BUTTON_PRIMARY).taken);
            // It opens picking: the first Escape stops that, the second closes it.
            for _ in 0..2 {
                key(doc, "Escape", true, false, 0);
                key(doc, "Escape", false, false, 0);
            }
            assert!(ruin_document_inspector(doc).is_null());
            assert!(ruin_document_pointer_move(doc, 10.0, 20.0).taken);
            let result = ruin_document_pointer_up(doc, 10.0, 20.0, RUIN_BUTTON_PRIMARY);
            assert!(result.taken && result.outcome == RUIN_OUTCOME_IGNORED);
            ruin_document_blur(doc);
            key(doc, "w", true, false, mods);
            assert!(!ruin_document_inspector(doc).is_null());
            ruin_document_enable_inspector(doc, false);
            assert!(ruin_document_inspector(doc).is_null());
            ruin_document_free(doc);
        }
    }

    #[test]
    fn inspector_keyboard_capture_keeps_system_text_commits_out_of_the_page() {
        // SAFETY: all handles/strings are live; output strings are read before another call.
        unsafe {
            let doc = ruin_document_from_html(RuinStr::of("<body><input id='field' value='seed'></body>"));
            ruin_document_update(doc, 800, 600, 1.0);
            let field = ruin_document_element(doc, RuinStr::of("field"));
            assert_eq!(ruin_document_focus(doc, 1, field), RUIN_CHANGED);
            ruin_document_enable_inspector(doc, true);
            key(doc, "w", true, false, RUIN_MOD_CTRL | RUIN_MOD_SHIFT);
            key(doc, "w", false, false, 0);
            assert_eq!(
                ruin_document_focused(doc, 1),
                field,
                "inspection preserves the page's logical focus"
            );
            // Even if application code changes focus behind the open panel, pending
            // OS text/composition callbacks must follow the inspector's keyboard owner.
            assert_eq!(ruin_document_focus(doc, 1, RUIN_NO_NODE), RUIN_CHANGED);
            assert_eq!(ruin_document_focus(doc, 1, field), RUIN_CHANGED);
            assert!(!ruin_document_text_input(doc, std::ptr::null_mut()));
            assert!(ruin_document_text(doc, RuinStr::of("leak")).taken);
            assert!(ruin_document_commit_text(doc, RuinStr::of("leak"), RUIN_SUBMIT_YES).taken);
            let value = ruin_document_value(doc, field);
            assert_eq!(std::slice::from_raw_parts(value.ptr.cast::<u8>(), value.len), b"seed");
            ruin_document_set_input_user(doc, 2);
            assert_eq!(ruin_document_focus(doc, 2, field), RUIN_CHANGED);
            ruin_document_commit_text(doc, RuinStr::of("user2"), RUIN_SUBMIT_NO);
            let value = ruin_document_value(doc, field);
            assert_eq!(std::slice::from_raw_parts(value.ptr.cast::<u8>(), value.len), b"user2");
            ruin_document_free(doc);
        }
    }

    #[test]
    fn opening_mid_gesture_does_not_turn_a_second_button_into_a_pick() {
        // SAFETY: the test owns doc and does not retain borrowed overlay handles.
        unsafe {
            let doc = ruin_document_from_html(RuinStr::of(
                "<body style='margin:0'><button style='width:100px;height:40px'>Target</button></body>",
            ));
            ruin_document_update(doc, 800, 600, 1.0);
            ruin_document_enable_inspector(doc, true);
            ruin_document_pointer_down(doc, 10.0, 10.0, RUIN_BUTTON_SECONDARY);
            key(doc, "w", true, false, RUIN_MOD_CTRL | RUIN_MOD_SHIFT);
            key(doc, "w", false, false, 0);
            ruin_document_update(doc, 800, 600, 1.0);
            assert!(ruin_document_pointer_down(doc, 10.0, 10.0, RUIN_BUTTON_PRIMARY).taken);
            assert_eq!(ruin_document_inspected_node(doc), RUIN_NO_NODE);
            assert!(ruin_document_pointer_up(doc, 10.0, 10.0, RUIN_BUTTON_SECONDARY).taken);
            assert!(ruin_document_pointer_up(doc, 10.0, 10.0, RUIN_BUTTON_PRIMARY).taken);
            ruin_document_free(doc);
        }
    }
    #[test]
    fn event_history_survives_updates_without_enabling_the_application_log() {
        // SAFETY: the test owns doc; overlay text is copied before the next owner update.
        unsafe {
            let doc = ruin_document_from_html(RuinStr::of(
                "<body><button id=target navkeys=app>Target</button></body>",
            ));
            ruin_document_set_event_log(doc, false);
            ruin_document_update(doc, 800, 600, 1.0);
            ruin_document_enable_inspector(doc, true);
            key(doc, "w", true, false, RUIN_MOD_CTRL | RUIN_MOD_SHIFT);
            key(doc, "w", false, false, 0);
            ruin_document_update(doc, 800, 600, 1.0);
            let target = ruin_document_element(doc, RuinStr::of("target"));
            ruin_document_set_input_user(doc, 2);
            ruin_document_focus(doc, 2, target);
            key(doc, "ArrowDown", true, false, 0);
            assert_eq!(ruin_document_event_count(doc), 0);
            for _ in 0..2 {
                ruin_document_update(doc, 800, 600, 1.0);
                let overlay = ruin_document_inspector(doc);
                let content = ruin_document_text_content(overlay, ruin_document_body(overlay));
                let text = String::from_utf8_lossy(std::slice::from_raw_parts(content.ptr.cast::<u8>(), content.len));
                // The key itself, and what it does as a navigation key.
                assert_eq!(text.matches("user 2 Keyboard {").count(), 1, "{text}");
                assert_eq!(text.matches("user 2 Key {").count(), 1, "{text}");
                assert!(text.contains("button#target"));
                assert_eq!(ruin_document_event_count(doc), 0);
            }
            ruin_document_set_event_log(doc, true);
            ruin_document_enable_inspector(doc, false);
            key(doc, "ArrowDown", true, false, 0);
            assert!(ruin_document_event_count(doc) > 0);
            ruin_document_free(doc);
        }
    }
}
