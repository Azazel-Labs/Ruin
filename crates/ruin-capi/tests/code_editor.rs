//! The code editor through C: VS Code's extensions read by the host's callback, and an editor in immediate mode whose
//! text is the host's.
#![cfg(feature = "code-editor")]
#![allow(unsafe_code)]

use std::ffi::c_void;
use std::ptr;

use ruin_capi::{
    code_editor::*, code_suggestions::*, document::*, ffi::*, immediate::*, input::*, markup::*, strings::*, tree::*,
};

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
    suggesting: *const RuinCodeSuggesting,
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
            suggesting: state.suggesting,
            answers: 0,
            no_minimap: state.read_only,
            no_sticky_scroll: state.read_only,
            sticky_lines: 3,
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
            suggesting: ptr::null(),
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

        // Nothing typed changes one that's read only, which this page has nothing around.
        let around = || {
            let node = ruin_document_first_child(doc, (*data.cast::<State>()).response.node);
            ["minimap", "sticky-scroll"].map(|name| text(ruin_document_attr(doc, node, RuinStr::of(name))))
        };
        assert_eq!(around(), ["", "3"]);
        (*data.cast::<State>()).read_only = true;
        frame();
        assert_eq!(around(), ["off", "0"]);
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

/// Everything zero, as C's `{0}` is.
fn named(label: &str) -> RuinSuggestion {
    let none = RuinStr::of("");
    RuinSuggestion {
        label: RuinStr::of(label),
        label_detail: none,
        description: none,
        kind: 0,
        flags: 0,
        detail: none,
        documentation: none,
        text: none,
        sort: none,
        filter: none,
        range: ptr::null(),
        wide_range: ptr::null(),
        commit_characters: none,
        edits: ptr::null(),
        edit_count: 0,
        command: none,
        id: 0,
    }
}

#[test]
fn the_host_suggests_what_it_knows() {
    // SAFETY: every handle lives until the frees below, and what the host gives until each call returns.
    unsafe {
        let doc = ruin_document_from_html(RuinStr::of(
            "<body><code-editor id=code></code-editor><p id=p></p></body>",
        ));
        let node = ruin_document_element(doc, RuinStr::of("code"));
        let mut wanted = std::mem::zeroed::<RuinSuggestionsWanted>();
        let suggesting = RuinCodeSuggesting {
            flags: RUIN_SUGGEST_APP | RUIN_SUGGEST_NO_WORDS,
            characters: RuinStr::of("."),
        };
        assert_eq!(
            ruin_document_set_code_suggesting(doc, node, &raw const suggesting),
            RUIN_CHANGED
        );
        assert_eq!(
            ruin_document_set_code_suggesting(doc, node, &raw const suggesting),
            RUIN_UNCHANGED
        );
        assert_ne!(ruin_document_update(doc, 400, 300, 1.0), RUIN_DAMAGE_ERROR);
        assert!(!ruin_document_take_suggestions_wanted(doc, &raw mut wanted));
        ruin_document_pointer_down(doc, 200.0, 100.0, 0);
        ruin_document_pointer_up(doc, 200.0, 100.0, 0);
        ruin_document_text(doc, RuinStr::of("list"));
        ruin_document_text(doc, RuinStr::of("."));
        assert!(ruin_document_take_suggestions_wanted(doc, &raw mut wanted));
        assert_eq!((wanted.editor, wanted.line, wanted.column), (node, 0, 5));
        assert_eq!(
            (wanted.reason, wanted.character),
            (RUIN_SUGGEST_REASON_CHARACTER, u32::from('.'))
        );
        // It's asked once.
        let id = wanted.id;
        assert!(!ruin_document_take_suggestions_wanted(doc, &raw mut wanted));

        let top = RuinCodeRange {
            line: 0,
            column: 0,
            end_line: 0,
            end_column: 0,
        };
        let edit = RuinCodeEdit {
            range: top,
            text: RuinStr::of("use all;\n"),
        };
        let word = RuinCodeRange {
            line: 0,
            column: 5,
            end_line: 0,
            end_column: 5,
        };
        let all = [
            RuinSuggestion {
                kind: RUIN_SUGGESTION_METHOD,
                ..named("len")
            },
            RuinSuggestion {
                kind: RUIN_SUGGESTION_METHOD,
                flags: RUIN_SUGGESTION_IS_SNIPPET | RUIN_SUGGESTION_PRESELECT,
                text: RuinStr::of("push(${1:value})$0"),
                detail: RuinStr::of("fn push(value)"),
                range: &raw const word,
                edits: &raw const edit,
                edit_count: 1,
                ..named("push")
            },
        ];
        let suggest = |id, all: &[RuinSuggestion]| {
            ruin_document_suggest(doc, node, id, all.as_ptr(), all.len(), RUIN_SUGGESTED_ALL)
        };
        assert_eq!(suggest(id + 1, &all), RUIN_UNCHANGED, "nobody asks that");
        for wrong in [
            RuinSuggestion { kind: 25, ..all[0] },
            RuinSuggestion { flags: 32, ..all[0] },
            RuinSuggestion {
                command: RuinStr::of("nothing.ruin.has"),
                ..all[0]
            },
            RuinSuggestion {
                edits: ptr::null(),
                ..all[1]
            },
        ] {
            assert_eq!(suggest(id, &[wrong]), RUIN_CHANGE_FAILED);
        }
        assert_eq!(suggest(id, &all), RUIN_CHANGED);
        assert_eq!(suggest(id, &all), RUIN_UNCHANGED, "it has its answer");
        ruin_document_key(doc, RuinStr::of("Enter"), RuinStr::EMPTY, RUIN_PRESS_DOWN, 0);
        assert_eq!(text(ruin_document_value(doc, node)), "use all;\nlist.push(value)");

        // What isn't an editor, and settings that don't exist.
        let p = ruin_document_element(doc, RuinStr::of("p"));
        let wrong = RuinCodeSuggesting {
            flags: 16,
            ..suggesting
        };
        for (node, suggesting) in [
            (p, &raw const suggesting),
            (node, &raw const wrong),
            (node, ptr::null()),
        ] {
            assert_eq!(
                ruin_document_set_code_suggesting(doc, node, suggesting),
                RUIN_CHANGE_FAILED
            );
        }
        assert!(!ruin_document_take_suggestions_wanted(doc, ptr::null_mut()));
        ruin_document_free(doc);
    }
}
