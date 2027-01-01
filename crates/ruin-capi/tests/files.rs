//! A page's files handed over from memory: what it names, in what order, and what it says of those it can't have.
#![allow(unsafe_code)]
use ruin_capi::{document::*, ffi::*, files::*};

const AHEM: &[u8] = include_bytes!("../../../conform/fonts/Ahem.ttf");

/// Red and green over blue and white, as examples/c/first.c has it (scripts/first-files.py).
const PICTURE: [[u8; 4]; 4] = [
    [255, 0, 0, 255],
    [0, 255, 0, 255],
    [0, 0, 255, 255],
    [255, 255, 255, 255],
];
const PNG: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 2, 0, 0, 0, 2, 8, 2, 0, 0, 0, 253, 212, 154,
    115, 0, 0, 0, 18, 73, 68, 65, 84, 120, 156, 99, 248, 207, 192, 192, 0, 194, 12, 255, 129, 0, 0, 31, 238, 5, 251,
    11, 217, 104, 139, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

unsafe fn text(s: RuinStr) -> String {
    // SAFETY: the callers pass a view that the document just returned.
    let bytes = unsafe { std::slice::from_raw_parts(s.ptr.cast::<u8>(), s.len) };
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// Every file the page names, given to it from `files` or refused, in the order asked.
unsafe fn give(doc: *mut RuinDocument, files: &[(&str, &[u8])]) -> Vec<(u32, String, RuinStatus)> {
    let mut asked = Vec::new();
    loop {
        let mut name = RuinStr {
            ptr: std::ptr::null(),
            len: 0,
        };
        // SAFETY: the document is live, and the name is used before the next call returns.
        unsafe {
            let kind = ruin_document_wanted_file(doc, &mut name);
            if kind == RUIN_FILE_NONE {
                assert_eq!(name.len, 0);
                return asked;
            }
            let called = text(name);
            let status = match files.iter().find(|(n, _)| *n == called) {
                Some((_, b)) => ruin_document_load_file(doc, kind, name, b.as_ptr(), b.len()),
                None => ruin_document_file_failed(doc, kind, name, RuinStr::of("not packed")),
            };
            asked.push((kind, called, status));
        }
        assert!(asked.len() < 20, "asked again and again: {asked:?}");
    }
}

/// What's written into the page is read without the host, and what that names in turn is asked for.
#[test]
fn a_file_written_into_the_page_is_not_asked_for() {
    // SAFETY: the handle is live and strings are copied before the next call.
    unsafe {
        let doc = ruin_document_from_html(RuinStr::of(
            "<link rel='stylesheet' href='data:text/css,@import%20url(https://x.org/a.css);body%7Bcolor:red%7D'>\
              <body><img src='data:image/png;base64,AAAA'><img src='flag.png'></body>",
        ));
        let asked: Vec<_> = give(doc, &[]).into_iter().map(|(_, name, _)| name).collect();
        assert_eq!(asked, ["https://x.org/a.css", "flag.png"]);
        let found = text(ruin_document_diagnostics(doc));
        assert_eq!(found.matches("missing-image").count(), 2, "{found}");
        ruin_document_free(doc);
    }
}

#[test]
fn a_page_is_given_its_files_from_memory_and_names_those_it_cant_have() {
    // SAFETY: handles are live and strings are copied before the next call.
    unsafe {
        let doc = ruin_document_from_html(RuinStr::of(
            "<link rel='components' href='cards.html'><link rel='components' href='missing.html'>\
              <link rel='stylesheet' href='menu.css'><link rel='stylesheet' href='gone.css'>\
              <body><p>A</p><img src='flag.png'><img src='gone.png'><img src='bad.png'><lottie src='gone.json'></lottie></body>",
        ));
        let css = "@font-face { font-family: Menu; src: url('gone.woff2'), url('menu.ttf') }
            body { margin: 0; display: flex; background: #102030 }
            p, img { width: 20px; height: 20px; margin: 0; flex: none }
            p { font: 20px/1 Menu; color: #ff8000 }";
        let asked = give(
            doc,
            &[
                ("cards.html", b"<template name='x-card'><slot></slot></template>"),
                ("menu.css", css.as_bytes()),
                ("menu.ttf", AHEM),
                ("flag.png", PNG),
                ("bad.png", b"not a picture"),
            ],
        );
        let asked: Vec<_> = asked.iter().map(|(k, n, s)| (*k, &**n, *s)).collect();
        assert_eq!(
            asked,
            [
                (RUIN_FILE_COMPONENTS, "cards.html", RUIN_OK),
                (RUIN_FILE_COMPONENTS, "missing.html", RUIN_OK),
                (RUIN_FILE_STYLESHEET, "menu.css", RUIN_OK),
                (RUIN_FILE_STYLESHEET, "gone.css", RUIN_OK),
                (RUIN_FILE_ANIMATION, "gone.json", RUIN_OK),
                (RUIN_FILE_IMAGE, "flag.png", RUIN_OK),
                (RUIN_FILE_IMAGE, "gone.png", RUIN_OK),
                (RUIN_FILE_IMAGE, "bad.png", RUIN_ERROR_FORMAT),
                (RUIN_FILE_FONT, "gone.woff2", RUIN_OK),
                (RUIN_FILE_FONT, "menu.ttf", RUIN_OK),
            ]
        );
        let found = text(ruin_document_diagnostics(doc));
        for (code, times) in [
            ("missing-components", 1),
            ("missing-stylesheet", 1),
            ("missing-animation", 1),
            ("missing-image", 2),
            ("missing-font", 0),
        ] {
            assert_eq!(found.matches(code).count(), times, "{code}: {found}");
        }

        assert_eq!(ruin_document_update(doc, 100, 20, 1.0), RUIN_DAMAGE_FULL);
        let mut image = std::mem::zeroed::<RuinImage>();
        assert_eq!(ruin_document_render_cpu(doc, &mut image), RUIN_OK);
        let pixels = std::slice::from_raw_parts(image.pixels, image.len).to_vec();
        ruin_image_free(&mut image);
        let at = |x: usize, y: usize| &pixels[(y * 100 + x) * 4..][..4];
        assert_eq!(at(10, 10), [0xff, 0x80, 0, 255], "the letter");
        for (i, (x, y)) in [(20, 0), (39, 0), (20, 19), (39, 19)].into_iter().enumerate() {
            assert_eq!(at(x, y), PICTURE[i], "the picture's corner {i}");
        }
        assert_eq!(at(95, 10), [0x10, 0x20, 0x30, 255], "the background");

        // One that turns up after all is drawn.
        let name = RuinStr::of("gone.png");
        assert_eq!(
            ruin_document_load_file(doc, RUIN_FILE_IMAGE, name, PNG.as_ptr(), PNG.len()),
            RUIN_OK
        );
        assert_eq!(give(doc, &[]), []);
        ruin_document_free(doc);
    }
}

#[test]
fn a_kind_there_isnt_and_null_are_errors() {
    // SAFETY: the document is live; null is what's tested.
    unsafe {
        let doc = ruin_document_from_html(RuinStr::of("<p>x</p>"));
        let name = RuinStr::of("x");
        for kind in [RUIN_FILE_NONE, RUIN_FILE_COMPONENTS + 1, u32::MAX] {
            assert_eq!(
                ruin_document_load_file(doc, kind, name, name.ptr.cast(), 1),
                RUIN_ERROR_RANGE
            );
            assert_eq!(ruin_document_file_failed(doc, kind, name, name), RUIN_ERROR_RANGE);
        }
        assert_eq!(ruin_document_wanted_file(doc, std::ptr::null_mut()), RUIN_FILE_NONE);
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
        let sheet = [0xffu8];
        assert_eq!(
            ruin_document_load_file(doc, RUIN_FILE_STYLESHEET, name, sheet.as_ptr(), 1),
            RUIN_ERROR_FORMAT,
            "not UTF-8"
        );
        ruin_document_free(doc);
    }
}
