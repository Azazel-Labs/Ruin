//! The code editor through C: VS Code's extensions read by the host's callback, and an editor in immediate mode whose
//! text is the host's.
#![cfg(feature = "code-editor")]
#![allow(unsafe_code)]

use std::ffi::c_void;
use std::ptr;

use ruin_capi::{code_editor::*, document::*, ffi::*, immediate::*, input::*, strings::*};

fn text(s: RuinStr) -> String {
    if s.ptr.is_null() {
        return String::new();
    }
    // SAFETY: copies a freshly returned view before its owner is used again.
    String::from_utf8(unsafe { std::slice::from_raw_parts(s.ptr.cast(), s.len) }.to_vec()).unwrap()
}

const PACKAGE: &str = r#"{"contributes": {
    "languages": [{"id": "tiny", "extensions": [".tiny"]}],
    "grammars": [{"language": "tiny", "scopeName": "source.tiny", "path": "./tiny.json"}],
    "themes": [{"id": "Loud", "uiTheme": "vs-dark", "path": "./loud.json"}]}}"#;

/// Reads the extension's files, which are in `data`: a list of names and what's in them.
unsafe extern "C" fn read(path: RuinStr, out: *mut RuinString, data: *mut c_void) -> bool {
    // SAFETY: the tests pass a live list, and the path and string are valid for this call.
    unsafe {
        // As C's own functions read it, up to the NUL byte.
        assert_eq!(std::ffi::CStr::from_ptr(path.ptr).to_bytes().len(), path.len);
        let files = &*data.cast::<Vec<(&str, &str)>>();
        let path = text(path);
        match files.iter().find(|(name, _)| *name == path) {
            Some((_, file)) => {
                ruin_string_set(out, RuinStr::of(file));
                true
            }
            None => false,
        }
    }
}

struct State {
    source: *mut RuinString,
    read_only: bool,
    response: RuinUiResponse,
}

unsafe extern "C" fn build(ui: *mut RuinUi, data: *mut c_void) {
    // SAFETY: the tests pass a live State, and the builder is this frame's.
    unsafe {
        let state = &mut *data.cast::<State>();
        let options = RuinCodeOptions {
            language: RuinStr::of("tiny"),
            theme: RuinStr::of("Loud"),
            read_only: state.read_only,
        };
        state.response = ruin_ui_code_editor(ui, RuinStr::of("Source"), state.source, options);
    }
}

#[test]
fn an_editor_has_the_extensions_languages_and_the_hosts_text() {
    let mut files = vec![
        (
            "./tiny.json",
            r#"{"scopeName": "source.tiny", "patterns": [{"match": "\\blet\\b", "name": "keyword.let"}]}"#,
        ),
        (
            "./loud.json",
            r##"{"colors": {"editor.background": "#102030"}, "tokenColors": [{"scope": "keyword", "settings": {"foreground": "#ff0000"}}]}"##,
        ),
    ];
    let files: *mut c_void = (&raw mut files).cast();
    // SAFETY: every handle lives until the frees below, and the callbacks' data until the calls they're given to return.
    unsafe {
        let extensions = ruin_code_extensions_new();
        assert_eq!(
            ruin_code_extensions_add(extensions, RuinStr::of(PACKAGE), Some(read), files),
            RUIN_OK
        );
        let of = |name| text(ruin_code_extensions_language_of(extensions, RuinStr::of(name)));
        assert_eq!((of("a/b.tiny"), of("b.rs")), ("tiny".to_owned(), String::new()));

        let doc = ruin_document_from_html(RuinStr::of("<body></body>"));
        assert_eq!(ruin_document_set_code_extensions(doc, extensions), RUIN_CHANGED);
        // The document has them now, as they are.
        assert_eq!(
            ruin_code_extensions_add(extensions, RuinStr::of(PACKAGE), Some(read), files),
            RUIN_ERROR_STATE
        );
        ruin_code_extensions_free(extensions);

        let im = ruin_im_new(doc, 0);
        let mut state = State {
            source: ruin_string_new(RuinStr::of("let a")),
            read_only: false,
            response: RuinUiResponse::default(),
        };
        let data: *mut c_void = (&raw mut state).cast();
        let frame = || {
            assert_eq!(ruin_im_frame(im, doc, Some(build), data), RUIN_OK);
            assert_ne!(ruin_document_update(doc, 400, 300, 1.0), RUIN_DAMAGE_ERROR);
        };
        frame();
        let mut image = RuinImage {
            width: 0,
            height: 0,
            pixels: ptr::null_mut(),
            len: 0,
        };
        assert_eq!(ruin_document_render_cpu(doc, &mut image), RUIN_OK);
        let pixels = std::slice::from_raw_parts(image.pixels, image.len).to_vec();
        ruin_image_free(&mut image);
        let drawn = |color: [u8; 3]| pixels.as_chunks::<4>().0.iter().filter(|p| p[..3] == color).count();
        assert!(drawn([0x10, 0x20, 0x30]) > 1000, "the theme's background");
        assert!(
            pixels
                .as_chunks::<4>()
                .0
                .iter()
                .any(|p| p[0] > 200 && p[1] < 60 && p[2] < 60),
            "a word in the grammar's color"
        );

        ruin_document_pointer_down(doc, 200.0, 200.0, 0);
        ruin_document_pointer_up(doc, 200.0, 200.0, 0);
        ruin_document_text(doc, RuinStr::of("("));
        frame();
        assert_eq!(text(ruin_string_get(state.source)), "let a(");
        assert!((*data.cast::<State>()).response.changed);

        // Nothing typed changes one that's read only.
        (*data.cast::<State>()).read_only = true;
        frame();
        ruin_document_text(doc, RuinStr::of("x"));
        frame();
        assert_eq!(text(ruin_string_get(state.source)), "let a(");

        ruin_im_free(im);
        ruin_string_free(state.source);
        ruin_document_free(doc);
    }
}

#[test]
fn a_missing_file_and_a_null_are_said() {
    let mut files: Vec<(&str, &str)> = Vec::new();
    let data: *mut c_void = (&raw mut files).cast();
    // SAFETY: the handles are live or null, and the list outlives the calls.
    unsafe {
        let extensions = ruin_code_extensions_new();
        assert_eq!(
            ruin_code_extensions_add(extensions, RuinStr::of(PACKAGE), Some(read), data),
            RUIN_ERROR_FORMAT
        );
        let why = text(ruin_last_error());
        assert!(why.contains("./tiny.json") && why.contains("./loud.json"), "{why}");
        // What it could read is there.
        let language = ruin_code_extensions_language_of(extensions, RuinStr::of("a.tiny"));
        assert_eq!(text(language), "tiny");
        assert_eq!(
            ruin_code_extensions_add(extensions, RuinStr::of(PACKAGE), None, data),
            RUIN_ERROR_NULL
        );
        assert_eq!(
            ruin_code_extensions_add(ptr::null_mut(), RuinStr::of(PACKAGE), Some(read), data),
            RUIN_ERROR_NULL
        );
        ruin_code_extensions_free(extensions);
        ruin_code_extensions_free(ptr::null_mut());
    }
}
