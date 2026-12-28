//! The C API's help for a host's window (key names, wheel lines, the screen's density) and the canvas place's
//! target, called as a C program calls them.

#![cfg(feature = "gpu")]
#![allow(unsafe_code)]

use ruin_capi::density::*;
use ruin_capi::document::*;
use ruin_capi::ffi::*;
use ruin_capi::input::*;
use ruin_capi::records::*;
use ruin_capi::render::*;
use ruin_capi::window::*;

/// The bytes of a string Ruin returned, checking the NUL byte after them.
fn text(s: RuinStr) -> String {
    if s.ptr.is_null() {
        assert_eq!(s.len, 0);
        return String::new();
    }
    // SAFETY: Ruin returns `len` readable bytes at `ptr` and a NUL byte after them, valid while the library is
    // loaded.
    let bytes = unsafe { std::slice::from_raw_parts(s.ptr.cast::<u8>(), s.len + 1) };
    assert_eq!(bytes[s.len], 0, "a NUL byte follows");
    String::from_utf8(bytes[..s.len].to_vec()).expect("UTF-8")
}

/// A document made from `html`, updated once at 400 by 240 pixels, scale 1.
fn page(html: &str) -> *mut RuinDocument {
    // SAFETY: the HTML is `len` readable bytes.
    let doc = unsafe { ruin_document_from_html(html.as_ptr().cast(), html.len()) };
    assert!(!doc.is_null(), "{}", text(ruin_last_error()));
    // SAFETY: `doc` is live.
    assert_eq!(unsafe { ruin_document_update(doc, 400, 240, 1.0) }, RUIN_DAMAGE_FULL);
    doc
}

#[test]
fn keys_have_their_codes_by_place() {
    let glfw = |k| text(ruin_key_code_glfw(k));
    let sdl = |k| text(ruin_key_code_sdl(k));
    let win32 = |k| text(ruin_key_code_win32(k));
    // One key by each library's number for it: GLFW_KEY_*, SDL_SCANCODE_*, and the scan code with its extended bit.
    for (code, g, s, w) in [
        ("KeyA", 65, 4, 0x1E),
        ("KeyC", 67, 6, 0x2E),
        ("KeyP", 80, 19, 0x19),
        ("KeyZ", 90, 29, 0x2C),
        ("Digit1", 49, 30, 0x02),
        ("Digit9", 57, 38, 0x0A),
        ("Digit0", 48, 39, 0x0B),
        ("Enter", 257, 40, 0x1C),
        ("Escape", 256, 41, 0x01),
        ("Backspace", 259, 42, 0x0E),
        ("Tab", 258, 43, 0x0F),
        ("Space", 32, 44, 0x39),
        ("Minus", 45, 45, 0x0C),
        ("Backslash", 92, 49, 0x2B),
        ("Backquote", 96, 53, 0x29),
        ("Slash", 47, 56, 0x35),
        ("CapsLock", 280, 57, 0x3A),
        ("F1", 290, 58, 0x3B),
        ("F10", 299, 67, 0x44),
        ("F11", 300, 68, 0x57),
        ("F12", 301, 69, 0x58),
        ("F13", 302, 104, 0x64),
        ("F24", 313, 115, 0x76),
        ("PrintScreen", 283, 70, 0x137),
        ("Pause", 284, 72, 0x45),
        ("Insert", 260, 73, 0x152),
        ("Delete", 261, 76, 0x153),
        ("Home", 268, 74, 0x147),
        ("End", 269, 77, 0x14F),
        ("PageUp", 266, 75, 0x149),
        ("PageDown", 267, 78, 0x151),
        ("ArrowRight", 262, 79, 0x14D),
        ("ArrowLeft", 263, 80, 0x14B),
        ("ArrowDown", 264, 81, 0x150),
        ("ArrowUp", 265, 82, 0x148),
        ("NumLock", 282, 83, 0x145),
        ("NumpadDivide", 331, 84, 0x135),
        ("NumpadEnter", 335, 88, 0x11C),
        ("Numpad1", 321, 89, 0x4F),
        ("Numpad9", 329, 97, 0x49),
        ("Numpad0", 320, 98, 0x52),
        ("NumpadDecimal", 330, 99, 0x53),
        ("IntlBackslash", 162, 100, 0x56),
        ("ContextMenu", 348, 101, 0x15D),
        ("ControlLeft", 341, 224, 0x1D),
        ("ShiftLeft", 340, 225, 0x2A),
        ("AltLeft", 342, 226, 0x38),
        ("MetaLeft", 343, 227, 0x15B),
        ("ControlRight", 345, 228, 0x11D),
        ("ShiftRight", 344, 229, 0x36),
        ("AltRight", 346, 230, 0x138),
        ("MetaRight", 347, 231, 0x15C),
    ] {
        assert_eq!((glfw(g), sdl(s), win32(w)), (code.into(), code.into(), code.into()));
    }
    assert_eq!(
        win32(0xE04B),
        "ArrowLeft",
        "with the prefix a scan code is often written with"
    );
    for none in [
        glfw(-1),
        glfw(0),
        glfw(314),
        sdl(0),
        sdl(999),
        win32(0),
        win32(0x1FF),
        win32(0xE000),
    ] {
        assert_eq!(none, "");
    }
}

#[test]
fn keys_have_their_ui_events_names() {
    let glfw = |k| text(ruin_key_name_glfw(k));
    assert_eq!(glfw(256), "Escape");
    assert_eq!(glfw(257), "Enter");
    assert_eq!(glfw(335), "Enter");
    assert_eq!(glfw(65), "a");
    assert_eq!(glfw(90), "z");
    assert_eq!(glfw(48), "0");
    assert_eq!(glfw(32), " ");
    assert_eq!(glfw(59), ";");
    assert_eq!(glfw(263), "ArrowLeft");
    assert_eq!(glfw(290), "F1");
    assert_eq!(glfw(299), "F10");
    assert_eq!(glfw(348), "ContextMenu");
    assert_eq!(glfw(313), "F24");
    assert_eq!(glfw(314), "");
    assert_eq!(glfw(325), "5");
    assert_eq!(glfw(341), "Control");
    assert_eq!(glfw(-1), "");

    let sdl = |k| text(ruin_key_name_sdl(k));
    const MASK: u32 = 1 << 30;
    assert_eq!(sdl(27), "Escape");
    assert_eq!(sdl(13), "Enter");
    assert_eq!(sdl(u32::from(b'a')), "a");
    assert_eq!(sdl(u32::from(b'A')), "a");
    assert_eq!(sdl(127), "Delete");
    assert_eq!(sdl(MASK | 80), "ArrowLeft");
    assert_eq!(sdl(MASK | 58), "F1");
    assert_eq!(sdl(MASK | 67), "F10");
    assert_eq!(sdl(MASK | 101), "ContextMenu");
    assert_eq!(sdl(MASK | 69), "F12");
    assert_eq!(sdl(MASK | 104), "F13");
    assert_eq!(sdl(MASK | 89), "1");
    assert_eq!(sdl(MASK | 98), "0");
    assert_eq!(sdl(MASK | 224), "Control");
    assert_eq!(sdl(MASK | 999), "");
    assert_eq!(sdl(0x1F600), "");

    let win32 = |k| text(ruin_key_name_win32(k));
    assert_eq!(win32(0x1B), "Escape");
    assert_eq!(win32(0x41), "a");
    assert_eq!(win32(0x31), "1");
    assert_eq!(win32(0x25), "ArrowLeft");
    assert_eq!(win32(0x70), "F1");
    assert_eq!(win32(0x79), "F10");
    assert_eq!(win32(0x5D), "ContextMenu");
    assert_eq!(win32(0x87), "F24");
    assert_eq!(win32(0x61), "1");
    assert_eq!(win32(0xBA), ";");
    assert_eq!(win32(0xDE), "'");
    assert_eq!(win32(0xA3), "Control");
    assert_eq!(win32(0xFF), "");
}

#[test]
fn a_wheel_line_scrolls_as_far_as_a_browser_notch() {
    const TALL: &str = r#"<!doctype html><html><head><style>
body { margin: 0; }
#list { width: 300px; height: 200px; overflow: auto; }
#mark { margin-top: 300px; height: 20px; background: #345; }
#rest { height: 2000px; }
</style></head><body><div id="list"><div id="mark"></div><div id="rest"></div></div></body></html>"#;
    let top = |doc| {
        let mut r = RuinRect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        };
        // SAFETY: `doc` is live and `r` writable.
        unsafe {
            let node = ruin_document_element(doc, c"mark".as_ptr(), RUIN_NUL);
            assert_eq!(ruin_document_element_rect(doc, node, &mut r), RUIN_OK);
        }
        r.y
    };
    let (lines, pixels) = (page(TALL), page(TALL));
    // SAFETY: the documents are live until freed.
    unsafe {
        let before = top(lines);
        ruin_document_pointer_move(lines, 100.0, 100.0);
        ruin_document_pointer_move(pixels, 100.0, 100.0);
        assert!(ruin_document_wheel_lines(lines, 0.0, 2.0).taken);
        assert!(ruin_document_wheel(pixels, 0.0, 2.0 * RUIN_WHEEL_LINE).taken);
        ruin_document_update(lines, 400, 240, 1.0);
        ruin_document_update(pixels, 400, 240, 1.0);
        assert_eq!(top(lines), top(pixels));
        assert_eq!(before - top(lines), 2.0 * RUIN_WHEEL_LINE);
        ruin_document_free(lines);
        ruin_document_free(pixels);
    }
}

#[test]
fn a_window_that_isnt_one_has_no_density() {
    let mut source = RUIN_DENSITY_MEASURED;
    // SAFETY: `source` is writable, and a null window names none.
    let density = unsafe { ruin_screen_density_for_window(std::ptr::null_mut(), &mut source) };
    assert_eq!((density, source), (0.0, RUIN_DENSITY_UNKNOWN));
    // SAFETY: a null `source` is allowed.
    let density = unsafe { ruin_screen_density_for_window(std::ptr::null_mut(), std::ptr::null_mut()) };
    assert_eq!(density, 0.0);
}

#[test]
fn a_canvas_place_names_its_target() {
    const CANVASES: &str = r#"<!doctype html><html><head><style>
body { margin: 0; background: #222; }
canvas { position: absolute; width: 80px; height: 60px; }
#flat { left: 10px; top: 10px; }
#round { left: 120px; top: 10px; border-radius: 12px; }
</style></head><body><canvas id="flat"></canvas><canvas id="round"></canvas></body></html>"#;
    let doc = page(CANVASES);
    // SAFETY: the handles are live until freed.
    unsafe {
        let core = ruin_core_new(4096);
        assert_eq!(ruin_core_update(core, doc), RUIN_OK);
        let mut targets = Vec::new();
        for p in 0..ruin_core_pass_count(core) {
            let mut pass = std::mem::zeroed::<RuinPass>();
            assert_eq!(ruin_core_pass(core, p, &mut pass), RUIN_OK);
            let mut count = 0;
            let items = ruin_core_pass_items(core, p, &mut count);
            for i in 0..count {
                let item = *items.add(i);
                if item.kind != RUIN_ITEM_HOST {
                    continue;
                }
                let mut place = std::mem::zeroed::<RuinHostPlace>();
                assert_eq!(ruin_core_host_place(core, p, item.index, &mut place), RUIN_OK);
                assert_eq!(place.visible, 1);
                assert_eq!(place.target, pass.target, "the canvas draws in its pass's target");
                targets.push(place.target);
            }
        }
        targets.sort();
        assert_eq!(targets.len(), 2, "both canvases are drawn");
        assert_eq!(targets[0], 0, "the square canvas draws in the backend's own target");
        assert!(targets[1] > 0, "the rounded canvas draws in a texture of its own");
        ruin_core_free(core);
        ruin_document_free(doc);
    }
}
