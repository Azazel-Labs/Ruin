//! ## A host's window
//!
//! Help for a host that has a window of its own. The UI Events name and code of a key from GLFW's, SDL's or Win32's
//! numbers, for [`ruin_document_key`](crate::input::ruin_document_key); and the density of the screen a native window
//! is on, for [`ruin_document_set_screen_density`](crate::density::ruin_document_set_screen_density).
//!
//! A key's name is what it means on a US layout: GLFW and Win32 name keys by where they are, so `;` on a layout
//! that puts another character there comes back as `";"`. Shortcuts care about letters, which come back lower
//! case. What a key types is sent as text, from the system's character events, with
//! [`ruin_document_text`](crate::input::ruin_document_text). Every name is valid for as long as the library
//! is loaded, and NUL-terminated; a code with no name gives an empty string.

use std::ffi::c_void;

use crate::density::{RUIN_DENSITY_MEASURED, RUIN_DENSITY_UNKNOWN};
use crate::ffi::{RuinStr, guard, put};

/// The printable ASCII characters, from space to `~`, each followed by a NUL byte.
const ASCII: &str = match std::str::from_utf8(&ascii()) {
    Ok(s) => s,
    Err(_) => panic!("ASCII is UTF-8"),
};

const fn ascii() -> [u8; 190] {
    let mut out = [0u8; 190];
    let mut i = 0;
    while i < 95 {
        out[i * 2] = b' ' + i as u8;
        i += 1;
    }
    out
}

/// A name with its NUL byte.
fn name(s: &'static str) -> RuinStr {
    RuinStr::of_terminated(s)
}

/// The name of printable ASCII `c`; letters lower case.
fn char_name(c: u8) -> RuinStr {
    let c = c.to_ascii_lowercase();
    if !(b' '..=b'~').contains(&c) {
        return RuinStr::EMPTY;
    }
    let i = usize::from(c - b' ') * 2;
    name(&ASCII[i..i + 2])
}

/// F1 to F24, each followed by a NUL byte.
const F: [&str; 24] = [
    "F1\0", "F2\0", "F3\0", "F4\0", "F5\0", "F6\0", "F7\0", "F8\0", "F9\0", "F10\0", "F11\0", "F12\0", "F13\0",
    "F14\0", "F15\0", "F16\0", "F17\0", "F18\0", "F19\0", "F20\0", "F21\0", "F22\0", "F23\0", "F24\0",
];

fn f_key(n: i32) -> RuinStr {
    usize::try_from(n - 1)
        .ok()
        .and_then(|i| F.get(i))
        .map_or(RuinStr::EMPTY, |s| name(s))
}

/// The UI Events name of GLFW key `key` (`GLFW_KEY_ESCAPE` gives `"Escape"`, `GLFW_KEY_A` gives `"a"`), or an
/// empty string. The keypad's keys name what they type with Num Lock on.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(forever), fails(never))]
pub extern "C" fn ruin_key_name_glfw(key: i32) -> RuinStr {
    guard(RuinStr::EMPTY, || {
        Ok(match key {
            32..=96 => char_name(key as u8),
            256 => name("Escape\0"),
            257 | 335 => name("Enter\0"),
            258 => name("Tab\0"),
            259 => name("Backspace\0"),
            260 => name("Insert\0"),
            261 => name("Delete\0"),
            262 => name("ArrowRight\0"),
            263 => name("ArrowLeft\0"),
            264 => name("ArrowDown\0"),
            265 => name("ArrowUp\0"),
            266 => name("PageUp\0"),
            267 => name("PageDown\0"),
            268 => name("Home\0"),
            269 => name("End\0"),
            280 => name("CapsLock\0"),
            281 => name("ScrollLock\0"),
            282 => name("NumLock\0"),
            283 => name("PrintScreen\0"),
            284 => name("Pause\0"),
            290..=313 => f_key(key - 289),
            320..=329 => char_name(b'0' + (key - 320) as u8),
            330 => char_name(b'.'),
            331 => char_name(b'/'),
            332 => char_name(b'*'),
            333 => char_name(b'-'),
            334 => char_name(b'+'),
            336 => char_name(b'='),
            340 | 344 => name("Shift\0"),
            341 | 345 => name("Control\0"),
            342 | 346 => name("Alt\0"),
            343 | 347 => name("Meta\0"),
            348 => name("ContextMenu\0"),
            _ => RuinStr::EMPTY,
        })
    })
}

/// SDL's keycodes for keys that type no character: the key's scancode with this bit set, in SDL 2 and SDL 3.
const SDL_SCANCODE_MASK: u32 = 1 << 30;

/// The UI Events name of SDL keycode `key` (an `SDL_Keycode`, SDL 2's or SDL 3's: `SDLK_ESCAPE` gives
/// `"Escape"`, `SDLK_A` gives `"a"`), or an empty string. SDL's keycodes follow the layout, so the name does too.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(forever), fails(never))]
pub extern "C" fn ruin_key_name_sdl(key: u32) -> RuinStr {
    guard(RuinStr::EMPTY, || {
        Ok(match key {
            8 => name("Backspace\0"),
            9 => name("Tab\0"),
            13 => name("Enter\0"),
            27 => name("Escape\0"),
            32..=126 => char_name(key as u8),
            127 => name("Delete\0"),
            k if k & SDL_SCANCODE_MASK != 0 => match k & !SDL_SCANCODE_MASK {
                57 => name("CapsLock\0"),
                s @ 58..=69 => f_key(s as i32 - 57),
                70 => name("PrintScreen\0"),
                71 => name("ScrollLock\0"),
                72 => name("Pause\0"),
                73 => name("Insert\0"),
                74 => name("Home\0"),
                75 => name("PageUp\0"),
                77 => name("End\0"),
                78 => name("PageDown\0"),
                79 => name("ArrowRight\0"),
                80 => name("ArrowLeft\0"),
                81 => name("ArrowDown\0"),
                82 => name("ArrowUp\0"),
                83 => name("NumLock\0"),
                84 => char_name(b'/'),
                85 => char_name(b'*'),
                86 => char_name(b'-'),
                87 => char_name(b'+'),
                88 => name("Enter\0"),
                s @ 89..=97 => char_name(b'1' + (s - 89) as u8),
                98 => char_name(b'0'),
                99 => char_name(b'.'),
                101 | 118 => name("ContextMenu\0"),
                103 => char_name(b'='),
                s @ 104..=115 => f_key(s as i32 - 91),
                224 | 228 => name("Control\0"),
                225 | 229 => name("Shift\0"),
                226 | 230 => name("Alt\0"),
                227 | 231 => name("Meta\0"),
                _ => RuinStr::EMPTY,
            },
            _ => RuinStr::EMPTY,
        })
    })
}

/// The UI Events name of Win32 virtual key `vk` (`VK_ESCAPE` gives `"Escape"`, `'A'` gives `"a"`), or an empty
/// string. The punctuation keys (`VK_OEM_1` and the rest) name what they type on a US layout.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(forever), fails(never))]
pub extern "C" fn ruin_key_name_win32(vk: u32) -> RuinStr {
    guard(RuinStr::EMPTY, || {
        Ok(match vk {
            0x08 => name("Backspace\0"),
            0x09 => name("Tab\0"),
            0x0C => name("Clear\0"),
            0x0D => name("Enter\0"),
            0x10 | 0xA0 | 0xA1 => name("Shift\0"),
            0x11 | 0xA2 | 0xA3 => name("Control\0"),
            0x12 | 0xA4 | 0xA5 => name("Alt\0"),
            0x13 => name("Pause\0"),
            0x14 => name("CapsLock\0"),
            0x1B => name("Escape\0"),
            0x20 => char_name(b' '),
            0x21 => name("PageUp\0"),
            0x22 => name("PageDown\0"),
            0x23 => name("End\0"),
            0x24 => name("Home\0"),
            0x25 => name("ArrowLeft\0"),
            0x26 => name("ArrowUp\0"),
            0x27 => name("ArrowRight\0"),
            0x28 => name("ArrowDown\0"),
            0x2C => name("PrintScreen\0"),
            0x2D => name("Insert\0"),
            0x2E => name("Delete\0"),
            0x30..=0x39 | 0x41..=0x5A => char_name(vk as u8),
            0x5B | 0x5C => name("Meta\0"),
            0x5D => name("ContextMenu\0"),
            0x60..=0x69 => char_name(b'0' + (vk - 0x60) as u8),
            0x6A => char_name(b'*'),
            0x6B => char_name(b'+'),
            0x6D => char_name(b'-'),
            0x6E => char_name(b'.'),
            0x6F => char_name(b'/'),
            0x70..=0x87 => f_key(vk as i32 - 0x6F),
            0x90 => name("NumLock\0"),
            0x91 => name("ScrollLock\0"),
            0xBA => char_name(b';'),
            0xBB => char_name(b'='),
            0xBC => char_name(b','),
            0xBD => char_name(b'-'),
            0xBE => char_name(b'.'),
            0xBF => char_name(b'/'),
            0xC0 => char_name(b'`'),
            0xDB => char_name(b'['),
            0xDC => char_name(b'\\'),
            0xDD => char_name(b']'),
            0xDE => char_name(b'\''),
            _ => RuinStr::EMPTY,
        })
    })
}

/// The UI Events code of the key at USB HID usage `usage` of the keyboard page, which is where it is on the keyboard.
fn code_of_usage(usage: u32) -> RuinStr {
    guard(RuinStr::EMPTY, || {
        Ok(name(match usage {
            4 => "KeyA\0",
            5 => "KeyB\0",
            6 => "KeyC\0",
            7 => "KeyD\0",
            8 => "KeyE\0",
            9 => "KeyF\0",
            10 => "KeyG\0",
            11 => "KeyH\0",
            12 => "KeyI\0",
            13 => "KeyJ\0",
            14 => "KeyK\0",
            15 => "KeyL\0",
            16 => "KeyM\0",
            17 => "KeyN\0",
            18 => "KeyO\0",
            19 => "KeyP\0",
            20 => "KeyQ\0",
            21 => "KeyR\0",
            22 => "KeyS\0",
            23 => "KeyT\0",
            24 => "KeyU\0",
            25 => "KeyV\0",
            26 => "KeyW\0",
            27 => "KeyX\0",
            28 => "KeyY\0",
            29 => "KeyZ\0",
            30 => "Digit1\0",
            31 => "Digit2\0",
            32 => "Digit3\0",
            33 => "Digit4\0",
            34 => "Digit5\0",
            35 => "Digit6\0",
            36 => "Digit7\0",
            37 => "Digit8\0",
            38 => "Digit9\0",
            39 => "Digit0\0",
            40 => "Enter\0",
            41 => "Escape\0",
            42 => "Backspace\0",
            43 => "Tab\0",
            44 => "Space\0",
            45 => "Minus\0",
            46 => "Equal\0",
            47 => "BracketLeft\0",
            48 => "BracketRight\0",
            49 | 50 => "Backslash\0",
            51 => "Semicolon\0",
            52 => "Quote\0",
            53 => "Backquote\0",
            54 => "Comma\0",
            55 => "Period\0",
            56 => "Slash\0",
            57 => "CapsLock\0",
            58 => "F1\0",
            59 => "F2\0",
            60 => "F3\0",
            61 => "F4\0",
            62 => "F5\0",
            63 => "F6\0",
            64 => "F7\0",
            65 => "F8\0",
            66 => "F9\0",
            67 => "F10\0",
            68 => "F11\0",
            69 => "F12\0",
            70 => "PrintScreen\0",
            71 => "ScrollLock\0",
            72 => "Pause\0",
            73 => "Insert\0",
            74 => "Home\0",
            75 => "PageUp\0",
            76 => "Delete\0",
            77 => "End\0",
            78 => "PageDown\0",
            79 => "ArrowRight\0",
            80 => "ArrowLeft\0",
            81 => "ArrowDown\0",
            82 => "ArrowUp\0",
            83 => "NumLock\0",
            84 => "NumpadDivide\0",
            85 => "NumpadMultiply\0",
            86 => "NumpadSubtract\0",
            87 => "NumpadAdd\0",
            88 => "NumpadEnter\0",
            89 => "Numpad1\0",
            90 => "Numpad2\0",
            91 => "Numpad3\0",
            92 => "Numpad4\0",
            93 => "Numpad5\0",
            94 => "Numpad6\0",
            95 => "Numpad7\0",
            96 => "Numpad8\0",
            97 => "Numpad9\0",
            98 => "Numpad0\0",
            99 => "NumpadDecimal\0",
            100 => "IntlBackslash\0",
            101 => "ContextMenu\0",
            103 => "NumpadEqual\0",
            104 => "F13\0",
            105 => "F14\0",
            106 => "F15\0",
            107 => "F16\0",
            108 => "F17\0",
            109 => "F18\0",
            110 => "F19\0",
            111 => "F20\0",
            112 => "F21\0",
            113 => "F22\0",
            114 => "F23\0",
            115 => "F24\0",
            133 => "NumpadComma\0",
            135 => "IntlRo\0",
            136 => "KanaMode\0",
            137 => "IntlYen\0",
            138 => "Convert\0",
            139 => "NonConvert\0",
            144 => "Lang1\0",
            145 => "Lang2\0",
            224 => "ControlLeft\0",
            225 => "ShiftLeft\0",
            226 => "AltLeft\0",
            227 => "MetaLeft\0",
            228 => "ControlRight\0",
            229 => "ShiftRight\0",
            230 => "AltRight\0",
            231 => "MetaRight\0",
            _ => return Ok(RuinStr::EMPTY),
        }))
    })
}

/// The UI Events code of GLFW key `key`, which says where the key is whatever the layout (`GLFW_KEY_A` gives `"KeyA"`,
/// `GLFW_KEY_KP_1` gives `"Numpad1"`), or an empty string: [`ruin_document_key`](crate::input::ruin_document_key)'s `code`.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(forever), fails(never))]
pub extern "C" fn ruin_key_code_glfw(key: i32) -> RuinStr {
    code_of_usage(match key {
        49..=57 => (key - 49) as u32 + 30,
        65..=90 => (key - 65) as u32 + 4,
        290..=301 => (key - 290) as u32 + 58,
        302..=313 => (key - 302) as u32 + 104,
        321..=329 => (key - 321) as u32 + 89,
        32 => 44,
        39 => 52,
        44 => 54,
        45 => 45,
        46 => 55,
        47 => 56,
        48 => 39,
        59 => 51,
        61 => 46,
        91 => 47,
        92 => 49,
        93 => 48,
        96 => 53,
        162 => 100,
        256 => 41,
        257 => 40,
        258 => 43,
        259 => 42,
        260 => 73,
        261 => 76,
        262 => 79,
        263 => 80,
        264 => 81,
        265 => 82,
        266 => 75,
        267 => 78,
        268 => 74,
        269 => 77,
        280 => 57,
        281 => 71,
        282 => 83,
        283 => 70,
        284 => 72,
        320 => 98,
        330 => 99,
        331 => 84,
        332 => 85,
        333 => 86,
        334 => 87,
        335 => 88,
        336 => 103,
        340 => 225,
        341 => 224,
        342 => 226,
        343 => 227,
        344 => 229,
        345 => 228,
        346 => 230,
        347 => 231,
        348 => 101,
        _ => 0,
    })
}

/// The UI Events code of SDL scancode `scancode` (an `SDL_Scancode`, SDL 2's or SDL 3's: the event's `scancode`, not its
/// `key`), which says where the key is whatever the layout (`SDL_SCANCODE_A` gives `"KeyA"`), or an empty string:
/// [`ruin_document_key`](crate::input::ruin_document_key)'s `code`. SDL's keycodes follow the layout, so a shortcut such
/// as Ctrl+C needs it where the layout's letters aren't Latin.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(forever), fails(never))]
pub extern "C" fn ruin_key_code_sdl(scancode: u32) -> RuinStr {
    code_of_usage(scancode)
}

/// The UI Events code of the key with Win32 scan code `scan_code`, which says where the key is whatever the layout
/// (0x1E gives `"KeyA"`), or an empty string: [`ruin_document_key`](crate::input::ruin_document_key)'s `code`. From a
/// `WM_KEYDOWN`'s `lParam` it's `(lParam >> 16) & 0x1FF`, whose top bit tells the arrows from the keypad; a scan code
/// written with the prefix 0xE0 (0xE04B) is taken too.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(forever), fails(never))]
pub extern "C" fn ruin_key_code_win32(scan_code: u32) -> RuinStr {
    let key = if scan_code & 0xFF00 == 0xE000 {
        0x100 | (scan_code & 0xFF)
    } else {
        scan_code
    };
    code_of_usage(match key {
        0x02..=0x0A => key - 0x02 + 30,
        0x3B..=0x44 => key - 0x3B + 58,
        0x64..=0x6E => key - 0x64 + 104,
        0x01 => 41,
        0x0B => 39,
        0x0C => 45,
        0x0D => 46,
        0x0E => 42,
        0x0F => 43,
        0x10 => 20,
        0x11 => 26,
        0x12 => 8,
        0x13 => 21,
        0x14 => 23,
        0x15 => 28,
        0x16 => 24,
        0x17 => 12,
        0x18 => 18,
        0x19 => 19,
        0x1A => 47,
        0x1B => 48,
        0x1C => 40,
        0x1D => 224,
        0x1E => 4,
        0x1F => 22,
        0x20 => 7,
        0x21 => 9,
        0x22 => 10,
        0x23 => 11,
        0x24 => 13,
        0x25 => 14,
        0x26 => 15,
        0x27 => 51,
        0x28 => 52,
        0x29 => 53,
        0x2A => 225,
        0x2B => 49,
        0x2C => 29,
        0x2D => 27,
        0x2E => 6,
        0x2F => 25,
        0x30 => 5,
        0x31 => 17,
        0x32 => 16,
        0x33 => 54,
        0x34 => 55,
        0x35 => 56,
        0x36 | 0x136 => 229,
        0x37 => 85,
        0x38 => 226,
        0x39 => 44,
        0x3A => 57,
        0x45 | 0x146 => 72,
        0x46 => 71,
        0x47 => 95,
        0x48 => 96,
        0x49 => 97,
        0x4A => 86,
        0x4B => 92,
        0x4C => 93,
        0x4D => 94,
        0x4E => 87,
        0x4F => 89,
        0x50 => 90,
        0x51 => 91,
        0x52 => 98,
        0x53 => 99,
        0x54 | 0x137 => 70,
        0x56 => 100,
        0x57 => 68,
        0x58 => 69,
        0x59 => 103,
        0x70 => 136,
        0x73 => 135,
        0x76 => 115,
        0x79 => 138,
        0x7B => 139,
        0x7D => 137,
        0x7E => 133,
        0x11C => 88,
        0x11D => 228,
        0x135 => 84,
        0x138 => 230,
        0x145 => 83,
        0x147 => 74,
        0x148 => 82,
        0x149 => 75,
        0x14B => 80,
        0x14D => 79,
        0x14F => 77,
        0x150 => 81,
        0x151 => 78,
        0x152 => 73,
        0x153 => 76,
        0x15B => 227,
        0x15C => 231,
        0x15D => 101,
        _ => 0,
    })
}

/// The density of the screen `window` is on, where the screen can be asked.
#[cfg(feature = "screen")]
fn measured(window: *mut c_void) -> Option<f32> {
    ruin::screen::of_native_window(window).map(|s| s.css_px_per_inch)
}

#[cfg(not(feature = "screen"))]
fn measured(_: *mut c_void) -> Option<f32> {
    None
}

/// The density of the screen native window `window` is mostly on, measured from the screen's report of its size
/// (its EDID), in CSS pixels an inch at the window's scale, with [`RUIN_DENSITY_MEASURED`] in `source` if it isn't
/// null. On Windows `window` is an `HWND`. Where it can't be told (another system, a handle that names no window,
/// a screen that doesn't say its size, a library built without its feature `screen`) it gives 0 and
/// [`RUIN_DENSITY_UNKNOWN`]. Ask again when the window moves to another screen or its scale changes, and pass what it
/// gives to [`ruin_document_set_screen_density`](crate::density::ruin_document_set_screen_density).
///
/// # Safety
///
/// `source` is null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(source = RuinDensitySource), out(source), host(window))]
pub unsafe extern "C" fn ruin_screen_density_for_window(window: *mut c_void, source: *mut u32) -> f32 {
    let density = guard(None, || Ok(measured(window)));
    let (density, from) = match density {
        Some(density) => (density, RUIN_DENSITY_MEASURED),
        None => (0.0, RUIN_DENSITY_UNKNOWN),
    };
    // SAFETY: the caller promises `source` is null or writable.
    unsafe { put(source, from) };
    density
}
