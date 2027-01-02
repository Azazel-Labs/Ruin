//! What a host knows about the text in a code editor, through C: problems, and the answers to what the editor asks.
#![cfg(feature = "code-editor")]
#![allow(unsafe_code)]

use std::ffi::c_void;
use std::ptr;

use ruin_capi::{
    code_answers::*, code_editor::*, code_suggestions::*, document::*, ffi::*, immediate::*, input::*, markup::*,
    strings::*,
};

fn text(s: RuinStr) -> String {
    if s.ptr.is_null() {
        return String::new();
    }
    // SAFETY: copies a freshly returned view before its owner is used again.
    String::from_utf8(unsafe { std::slice::from_raw_parts(s.ptr.cast(), s.len) }.to_vec()).unwrap()
}

/// From byte `from` to `to` of a line.
fn range(line: usize, from: usize, to: usize) -> RuinCodeRange {
    RuinCodeRange {
        line,
        column: from,
        end_line: line,
        end_column: to,
    }
}

const NONE: RuinStr = RuinStr::EMPTY;

/// A page with an editor that has the focus, its cursor in the first line's `count`.
unsafe fn page() -> (*mut RuinDocument, RuinNode) {
    // SAFETY: the document lives until the test frees it.
    unsafe {
        let doc = ruin_document_from_html(RuinStr::of(
            "<body><code-editor id=code>count = 1;\nprint(count);</code-editor><p id=p></p></body>",
        ));
        let node = ruin_document_element(doc, RuinStr::of("code"));
        update(doc);
        ruin_document_pointer_down(doc, 200.0, 100.0, 0);
        ruin_document_pointer_up(doc, 200.0, 100.0, 0);
        assert_eq!(ruin_document_show_code_place(doc, node, range(0, 2, 2)), RUIN_OK);
        (doc, node)
    }
}

unsafe fn update(doc: *mut RuinDocument) {
    // SAFETY: the tests pass a live document.
    assert_ne!(unsafe { ruin_document_update(doc, 400, 300, 1.0) }, RUIN_DAMAGE_ERROR);
}

unsafe fn key(doc: *mut RuinDocument, key: &str) {
    // SAFETY: the tests pass a live document.
    unsafe { ruin_document_key(doc, RuinStr::of(key), NONE, RUIN_PRESS_DOWN, 0) };
}

/// What's asked now, and its text.
unsafe fn asked(doc: *mut RuinDocument) -> Option<(RuinCodeQuestion, String)> {
    // SAFETY: the tests pass a live document, and the text is copied before its next call.
    unsafe {
        let mut question = std::mem::zeroed::<RuinCodeQuestion>();
        ruin_document_take_code_question(doc, &raw mut question).then(|| (question, text(question.text)))
    }
}

/// Whether the editor, with the boxes over its text, says something.
unsafe fn says(doc: *mut RuinDocument, what: &str) -> bool {
    // SAFETY: the tests pass a live document, and the text is copied.
    unsafe {
        update(doc);
        let node = ruin_document_element(doc, RuinStr::of("code"));
        text(ruin_document_text_content(doc, node)).contains(what)
    }
}

#[test]
fn problems_are_what_the_host_says() {
    // SAFETY: every handle lives until the frees below, and what the host gives until each call returns.
    unsafe {
        let (doc, node) = page();
        let wrong = RuinCodeProblem {
            range: range(0, 0, 5),
            severity: RUIN_CODE_ERROR,
            flags: RUIN_CODE_PROBLEM_UNNECESSARY,
            message: RuinStr::of("there is no count"),
            source: RuinStr::of("rustc"),
            code: RuinStr::of("E0425"),
        };
        let set = |node, all: &[RuinCodeProblem]| ruin_document_set_code_problems(doc, node, all.as_ptr(), all.len());
        assert_eq!(set(node, &[wrong]), RUIN_CHANGED);
        assert_eq!(set(node, &[wrong]), RUIN_UNCHANGED);
        update(doc);
        key(doc, "F8");
        assert!(says(doc, "there is no count") && says(doc, "E0425"));
        for bad in [
            RuinCodeProblem { severity: 4, ..wrong },
            RuinCodeProblem { flags: 4, ..wrong },
        ] {
            assert_eq!(set(node, &[bad]), RUIN_CHANGE_FAILED);
        }
        let p = ruin_document_element(doc, RuinStr::of("p"));
        assert_eq!(set(p, &[wrong]), RUIN_CHANGE_FAILED);
        assert_eq!(set(node, &[]), RUIN_CHANGED);
        ruin_document_free(doc);
    }
}

#[test]
fn the_host_answers_what_is_asked() {
    // SAFETY: every handle lives until the frees below, and what the host gives until each call returns.
    unsafe {
        let (doc, node) = page();
        key(doc, "F12");
        assert!(asked(doc).is_none(), "the host didn't say that it answers");
        let all = RUIN_CODE_ANSWERS_HOVERS
            | RUIN_CODE_ANSWERS_DEFINITIONS
            | RUIN_CODE_ANSWERS_RENAMES
            | RUIN_CODE_ANSWERS_RENAME_PLACES;
        assert_eq!(ruin_document_set_code_answers(doc, node, all), RUIN_CHANGED);
        assert_eq!(ruin_document_set_code_answers(doc, node, all), RUIN_UNCHANGED);
        assert_eq!(ruin_document_set_code_answers(doc, node, 32), RUIN_CHANGE_FAILED);

        // Where it's defined: in this text, and then in another file, which is the host's to open.
        key(doc, "F12");
        let (question, _) = asked(doc).unwrap();
        assert!(asked(doc).is_none(), "it's asked once");
        assert_eq!((question.editor, question.ask), (node, RUIN_CODE_ASK_DEFINITION));
        assert_eq!((question.line, question.column), (0, 2));
        let here = RuinCodeTarget {
            file: NONE,
            range: range(1, 6, 11),
        };
        let define = |id, target: &RuinCodeTarget| ruin_document_answer_code_definition(doc, node, id, target, 1);
        assert_eq!(define(question.id + 1, &here), RUIN_UNCHANGED, "nobody asks that");
        assert_eq!(define(question.id, &here), RUIN_CHANGED);
        key(doc, "F12");
        let (question, _) = asked(doc).unwrap();
        assert_eq!((question.line, question.column), (1, 6), "the cursor went there");
        let there = RuinCodeTarget {
            file: RuinStr::of("b.rs"),
            range: range(7, 3, 9),
        };
        assert_eq!(define(question.id, &there), RUIN_CHANGED);
        let (question, file) = asked(doc).unwrap();
        assert_eq!((question.ask, file.as_str()), (RUIN_CODE_ASK_OPEN, "b.rs"));
        assert_eq!((question.range.line, question.range.column), (7, 3));
        assert_eq!((question.range.end_line, question.range.end_column), (7, 9));

        // Another name: which text has it, what it's to be, and what changes for that.
        key(doc, "F2");
        let (question, _) = asked(doc).unwrap();
        assert_eq!(question.ask, RUIN_CODE_ASK_RENAME_PLACE);
        let place = |id, range, text, refused| {
            ruin_document_answer_code_rename_place(doc, node, id, range, RuinStr::of(text), RuinStr::of(refused))
        };
        assert_eq!(
            place(question.id, ptr::null(), "name", ""),
            RUIN_CHANGE_FAILED,
            "of what?"
        );
        let name = range(1, 6, 11);
        assert_eq!(place(question.id, &raw const name, "name", ""), RUIN_CHANGED);
        update(doc);
        // The field's text is selected, so this takes its place.
        ruin_document_text(doc, RuinStr::of("total"));
        update(doc);
        key(doc, "Enter");
        let (question, to) = asked(doc).unwrap();
        assert_eq!((question.ask, to.as_str()), (RUIN_CODE_ASK_RENAME, "total"));
        let edit = |range| RuinCodeEdit {
            range,
            text: RuinStr::of("total"),
        };
        let edits = [edit(range(0, 0, 5)), edit(range(1, 6, 11))];
        let rename = |id, edits: &[RuinCodeEdit], refused| {
            ruin_document_answer_code_rename(doc, node, id, edits.as_ptr(), edits.len(), RuinStr::of(refused))
        };
        assert_eq!(rename(question.id, &edits, ""), RUIN_CHANGED);
        assert_eq!(text(ruin_document_value(doc, node)), "total = 1;\nprint(total);");
        assert_eq!(rename(question.id, &edits, ""), RUIN_UNCHANGED, "it has its answer");

        // It can't have another.
        key(doc, "F2");
        let (question, _) = asked(doc).unwrap();
        assert_eq!(place(question.id, ptr::null(), "", "That's a keyword."), RUIN_CHANGED);
        assert!(says(doc, "a keyword."));
        assert_eq!(
            ruin_document_show_code_notice(doc, node, RuinStr::of("Still loading")),
            RUIN_OK
        );
        assert!(says(doc, "Still loading") && !says(doc, "a keyword."));
        ruin_document_free(doc);
    }
}

#[test]
fn the_host_says_what_is_under_the_mouse() {
    // SAFETY: every handle lives until the frees below, and what the host gives until each call returns.
    unsafe {
        let (doc, node) = page();
        ruin_document_set_code_answers(doc, node, RUIN_CODE_ANSWERS_HOVERS);
        // Ctrl+K Ctrl+I asks at the cursor.
        for letter in ["k", "i"] {
            ruin_document_key(doc, RuinStr::of(letter), NONE, RUIN_PRESS_DOWN, RUIN_MOD_CTRL);
        }
        update(doc);
        let (question, _) = asked(doc).expect("what's at the cursor");
        assert_eq!(
            (question.ask, question.line, question.column),
            (RUIN_CODE_ASK_HOVER, 0, 2)
        );
        let part = |kind, text| RuinCodeHoverPart {
            kind,
            text: RuinStr::of(text),
            language: RuinStr::of("rust"),
        };
        let parts = [
            part(RUIN_CODE_HOVER_CODE, "counted: i32"),
            part(RUIN_CODE_HOVER_TEXT, "How many there are."),
            part(RUIN_CODE_HOVER_MARKDOWN, "See **this**."),
        ];
        let about = range(0, 0, 5);
        let say = |parts: &[RuinCodeHoverPart]| {
            ruin_document_answer_code_hover(doc, node, question.id, parts.as_ptr(), parts.len(), &raw const about)
        };
        assert_eq!(say(&[part(3, "")]), RUIN_CHANGE_FAILED);
        assert_eq!(say(&parts), RUIN_CHANGED);
        assert!(says(doc, "counted") && says(doc, "How many there are.") && says(doc, "See this."));
        ruin_document_free(doc);
    }
}

#[test]
fn the_host_says_more_about_a_suggestion_later() {
    // SAFETY: every handle lives until the frees below, and what the host gives until each call returns.
    unsafe {
        let (doc, node) = page();
        let run = |name| ruin_document_run_code_command(doc, node, RuinStr::of(name));
        assert_eq!(run("nothing.ruin.has"), RUIN_ERROR_RANGE);
        ruin_document_set_code_answers(doc, node, RUIN_CODE_ANSWERS_SUGGESTION_DETAILS);
        let settings = RuinCodeSuggesting {
            flags: RUIN_SUGGEST_APP,
            characters: NONE,
        };
        ruin_document_set_code_suggesting(doc, node, &raw const settings);
        assert_eq!(run("cursorEnd"), RUIN_OK);
        assert_eq!(run("editor.action.insertLineAfter"), RUIN_OK);
        assert_eq!(run("editor.action.triggerSuggest"), RUIN_OK);
        let mut wanted = std::mem::zeroed::<RuinSuggestionsWanted>();
        assert!(ruin_document_take_suggestions_wanted(doc, &mut wanted));
        let mut push = std::mem::zeroed::<RuinSuggestion>();
        (push.label, push.id) = (RuinStr::of("push"), 7);
        for string in [
            &mut push.label_detail,
            &mut push.description,
            &mut push.detail,
            &mut push.documentation,
            &mut push.text,
            &mut push.sort,
            &mut push.filter,
            &mut push.commit_characters,
            &mut push.command,
        ] {
            *string = NONE;
        }
        ruin_document_suggest(doc, node, wanted.id, &raw const push, 1, RUIN_SUGGESTED_ALL);
        let (question, _) = asked(doc).expect("the chosen one");
        assert_eq!((question.ask, question.suggestion), (RUIN_CODE_ASK_SUGGESTION, 7));
        assert_eq!(run("acceptSelectedSuggestion"), RUIN_OK);
        // It's in the text by the time the host knows what else it needs.
        let edit = RuinCodeEdit {
            range: range(0, 0, 0),
            text: RuinStr::of("use it;\n"),
        };
        let more = RuinSuggestion {
            documentation: RuinStr::of("Puts one *in*."),
            flags: RUIN_SUGGESTION_MARKDOWN,
            edits: &raw const edit,
            edit_count: 1,
            ..push
        };
        let say = |id| ruin_document_answer_code_suggestion(doc, node, id, &raw const more);
        assert_eq!(say(question.id + 1), RUIN_UNCHANGED);
        assert_eq!(say(question.id), RUIN_CHANGED);
        let now = text(ruin_document_value(doc, node));
        assert!(now.starts_with("use it;\ncount") && now.contains("\npush\n"), "{now:?}");
        assert_eq!(say(question.id), RUIN_UNCHANGED, "it has its answer");
        ruin_document_free(doc);
    }
}

struct State {
    source: *mut RuinString,
    response: RuinUiResponse,
}

unsafe extern "C" fn build(ui: *mut RuinUi, data: *mut c_void) {
    // SAFETY: the test passes a live State, and the builder is this frame's.
    unsafe {
        let state = &mut *data.cast::<State>();
        let options = RuinCodeOptions {
            language: NONE,
            theme: NONE,
            read_only: false,
            suggesting: ptr::null(),
            answers: RUIN_CODE_ANSWERS_DEFINITIONS,
            no_minimap: false,
            no_sticky_scroll: false,
            sticky_lines: 0,
        };
        state.response = ruin_ui_code_editor(ui, RuinStr::of("Source"), state.source, options);
    }
}

#[test]
fn immediate_modes_response_stands_for_its_editor() {
    // SAFETY: every handle lives until the frees below, and the callback's data until the calls it's given to return.
    unsafe {
        let doc = ruin_document_from_html(RuinStr::of("<body></body>"));
        let im = ruin_im_new(doc, 0);
        let mut state = State {
            source: ruin_string_new(RuinStr::of("count = 1;")),
            response: RuinUiResponse::default(),
        };
        assert_eq!(ruin_im_frame(im, doc, Some(build), (&raw mut state).cast()), RUIN_OK);
        update(doc);
        let node = state.response.node;
        let answers = |flags| ruin_document_set_code_answers(doc, node, flags);
        assert_eq!(
            answers(RUIN_CODE_ANSWERS_DEFINITIONS),
            RUIN_UNCHANGED,
            "the options said so"
        );
        assert_eq!(answers(0), RUIN_CHANGED);
        ruin_string_free(state.source);
        ruin_im_free(im);
        ruin_document_free(doc);
    }
}
