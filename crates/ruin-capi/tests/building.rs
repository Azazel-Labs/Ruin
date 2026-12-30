//! The C API's tree building, event log, fonts and typing, called as a C program calls them.

#![allow(unsafe_code)]

use ruin_capi::controls::*;
use ruin_capi::document::*;
use ruin_capi::events::*;
use ruin_capi::ffi::*;
use ruin_capi::ffi::{RUIN_CHANGE_FAILED, RUIN_CHANGED, ruin_last_status};
use ruin_capi::input::*;
use ruin_capi::input_hints::*;
use ruin_capi::markup::*;
use ruin_capi::text::*;
use ruin_capi::tree::*;

/// The bytes of a string Ruin returned.
fn text(s: RuinStr) -> String {
    if s.ptr.is_null() {
        return String::new();
    }
    // SAFETY: Ruin returns `len` readable bytes at `ptr`, valid until the next call on the document, and this
    // copies them at once.
    let bytes = unsafe { std::slice::from_raw_parts(s.ptr.cast::<u8>(), s.len) };
    String::from_utf8(bytes.to_vec()).expect("UTF-8")
}

/// A document made from `html`, updated once at 400 by 240 pixels at `scale`.
fn page(html: &str, scale: f32) -> *mut RuinDocument {
    // SAFETY: the HTML is `len` readable bytes.
    let doc = unsafe { ruin_document_from_html(RuinStr::of(html)) };
    assert!(!doc.is_null(), "{}", text(ruin_last_error()));
    // SAFETY: `doc` is live.
    let damage = unsafe { ruin_document_update(doc, 400, 240, scale) };
    assert_eq!(damage, RUIN_DAMAGE_FULL);
    doc
}

fn attr(name: &str, value: &str) -> RuinAttr {
    RuinAttr {
        name: RuinStr::of(name),
        value: RuinStr::of(value),
    }
}

/// A yes or no question asked of the wrong kind of element: it answers no, and the last error says `why`.
fn refused(answer: bool, why: &str) {
    let said = text(ruin_last_error());
    assert!(!answer && said.ends_with(why), "{answer}, {said:?}");
    assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
}

/// The tags of `node`'s children, `#text` for text.
fn children(doc: *mut RuinDocument, node: RuinNode) -> Vec<String> {
    let mut out = Vec::new();
    // SAFETY: `doc` is live.
    unsafe {
        let mut c = ruin_document_first_child(doc, node);
        while c != RUIN_NO_NODE {
            assert_eq!(ruin_document_parent(doc, c), node);
            let tag = text(ruin_document_tag(doc, c));
            out.push(if tag.is_empty() { "#text".into() } else { tag });
            c = ruin_document_next_sibling(doc, c);
        }
    }
    out
}

#[test]
fn a_page_is_built_moved_and_taken_apart_without_markup() {
    let doc = page("<body style=\"margin: 0\"></body>", 1.0);
    // SAFETY: `doc` is live until freed; strings are NUL-terminated or as long as their lengths say; arrays are as
    // long as their counts.
    unsafe {
        let body = ruin_document_body(doc);
        assert_ne!(body, RUIN_NO_NODE);
        assert_eq!(text(ruin_document_tag(doc, body)), "body");

        let attrs = [
            attr("id", "box"),
            attr("style", "width: 50px; height: 20px; background: red"),
        ];
        let boxed = ruin_document_create_element(doc, body, RUIN_NO_NODE, RuinStr::of("DIV"), attrs.as_ptr(), 2);
        assert_ne!(boxed, RUIN_NO_NODE, "{}", text(ruin_last_error()));
        assert_eq!(ruin_document_element(doc, RuinStr::of("box")), boxed);
        let hi = ruin_document_create_text(doc, boxed, RUIN_NO_NODE, RuinStr::of("hi"));
        assert_ne!(hi, RUIN_NO_NODE);
        let header = ruin_document_create_element(doc, body, boxed, RuinStr::of("h1"), std::ptr::null(), 0);
        assert_eq!(children(doc, body), ["h1", "div"]);
        assert_eq!(children(doc, boxed), ["#text"]);

        let mut made = [RUIN_NO_NODE; 1];
        let mut count = 0;
        let html = "<p>one</p><p>two</p>";
        let status = ruin_document_insert_html(
            doc,
            body,
            RUIN_NO_NODE,
            RuinStr::of(html),
            made.as_mut_ptr(),
            made.len(),
            &mut count,
        );
        assert_eq!(status, RUIN_OK);
        assert_eq!(count, 2, "both counted, one written");
        assert_eq!(text(ruin_document_tag(doc, made[0])), "p");
        assert_eq!(children(doc, body), ["h1", "div", "p", "p"]);

        assert_eq!(ruin_document_move(doc, made[0], body, header), RUIN_OK);
        assert_eq!(children(doc, body), ["p", "h1", "div", "p"]);
        assert_eq!(ruin_document_move(doc, body, boxed, RUIN_NO_NODE), RUIN_ERROR_STATE);
        assert_eq!(ruin_document_move(doc, made[0], hi, RUIN_NO_NODE), RUIN_ERROR_STATE);
        assert_eq!(
            ruin_document_move(doc, made[0], body, hi),
            RUIN_ERROR_STATE,
            "not a child of body"
        );

        let copy = ruin_document_insert_clone(doc, boxed, body, RUIN_NO_NODE);
        assert_ne!(copy, RUIN_NO_NODE);
        assert_eq!(children(doc, copy), ["#text"]);

        let template = ruin_document_template(doc, RuinStr::of("<li class=\"row\">row</li>"));
        assert_ne!(template, RUIN_NO_TEMPLATE, "{}", text(ruin_last_error()));
        let list = ruin_document_create_element(doc, body, RUIN_NO_NODE, RuinStr::of("ul"), std::ptr::null(), 0);
        for _ in 0..3 {
            assert_ne!(
                ruin_document_insert_template(doc, template, list, RUIN_NO_NODE),
                RUIN_NO_NODE
            );
        }
        assert_eq!(children(doc, list), ["li", "li", "li"]);
        assert_eq!(ruin_document_drop_template(doc, template), RUIN_OK);
        assert_eq!(
            ruin_document_insert_template(doc, template, list, RUIN_NO_NODE),
            RUIN_NO_NODE
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(children(doc, list).len(), 3, "copies stay");
        assert_eq!(
            ruin_document_template(doc, RuinStr::of("<b></b><i></i>")),
            RUIN_NO_TEMPLATE
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_STATE);

        assert_ne!(ruin_document_update(doc, 400, 240, 1.0), RUIN_DAMAGE_NONE);
        let mut r = RuinRect::default();
        assert_eq!(ruin_document_element_rect(doc, boxed, &mut r), RUIN_OK);
        assert_eq!((r.width, r.height), (50.0, 20.0));

        // A removed node's handle, and its subtree's, name nothing, even once their places are reused.
        assert_eq!(ruin_document_remove(doc, boxed), RUIN_OK);
        assert_eq!(ruin_document_tag(doc, boxed).len, 0);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(ruin_document_set_text(doc, hi, RuinStr::of("x")), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(ruin_document_remove(doc, boxed), RUIN_ERROR_RANGE);
        let again = ruin_document_create_element(doc, body, RUIN_NO_NODE, RuinStr::of("div"), std::ptr::null(), 0);
        assert_ne!(again, boxed);
        assert_eq!(ruin_document_parent(doc, boxed), RUIN_NO_NODE);
        assert_eq!(ruin_document_parent(doc, again), body);
        assert_eq!(
            ruin_document_create_text(doc, hi, RUIN_NO_NODE, RuinStr::of("x")),
            RUIN_NO_NODE
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_ne!(ruin_document_update(doc, 400, 240, 1.0), RUIN_DAMAGE_NONE);
        ruin_document_free(doc);
    }
}

#[test]
fn the_event_log_reads_what_input_did() {
    let html = r#"<body style="margin: 0">
<button id="go" style="position: absolute; left: 10px; top: 10px; width: 80px; height: 30px">Go</button>
<div id="spin" style="animation: spin 1s 2"></div>
<style>@keyframes spin { to { opacity: 0.5 } }</style>
</body>"#;
    let doc = page(html, 2.0);
    // SAFETY: `doc` is live until freed; strings are NUL-terminated; `out` records are writable.
    unsafe {
        let go = ruin_document_element(doc, RuinStr::of("go"));
        assert_eq!(
            ruin_document_set_event_log(doc, true),
            RUIN_UNCHANGED,
            "on from the start"
        );
        assert_eq!(ruin_document_set_event_log(doc, false), RUIN_CHANGED);
        ruin_document_pointer_down(doc, 100.0, 50.0, RUIN_BUTTON_PRIMARY);
        assert_eq!(ruin_document_event_count(doc), 0, "turned off");
        assert_eq!(ruin_document_set_event_log(doc, true), RUIN_CHANGED);
        ruin_document_set_time(doc, 0.0);
        ruin_document_update(doc, 400, 240, 2.0);
        ruin_document_pointer_up(doc, 100.0, 50.0, RUIN_BUTTON_PRIMARY);
        ruin_document_pointer_down(doc, 100.0, 50.0, RUIN_BUTTON_PRIMARY);
        let mut events = Vec::new();
        for i in 0..ruin_document_event_count(doc) {
            let mut e = RuinEvent::default();
            assert!(ruin_document_event(doc, i, &mut e, size_of::<RuinEvent>()));
            events.push(e);
        }
        assert!(!ruin_document_event(
            doc,
            events.len(),
            &mut RuinEvent::default(),
            size_of::<RuinEvent>()
        ));
        let press = events.iter().find(|e| e.kind == RUIN_EVENT_PRESS).expect("a press");
        assert_eq!(
            (press.x, press.y, press.user),
            (100.0, 50.0, 1),
            "target pixels, user 1"
        );
        let (mut across, mut down) = (-1.0, -1.0);
        assert_eq!(
            ruin_document_fraction_in(doc, go, press.x, press.y, &mut across, &mut down),
            RUIN_OK
        );
        assert_eq!((across, down), (0.5, 0.5), "the middle of the button");
        assert_eq!(
            ruin_document_fraction_in(doc, go, 0.0, 400.0, &mut across, &mut down),
            RUIN_OK
        );
        assert_eq!((across, down), (0.0, 1.0), "held to the box");
        assert!(
            events.iter().any(|e| e.kind == RUIN_EVENT_ACTIVATED && e.node == go),
            "{events:?}"
        );
        assert!(events.iter().any(|e| e.kind == RUIN_EVENT_RELEASE));

        ruin_document_update(doc, 400, 240, 2.0);
        assert_eq!(
            ruin_document_event_count(doc),
            0,
            "each update starts the next frame's list"
        );
        ruin_document_set_time(doc, 1.5);
        ruin_document_update(doc, 400, 240, 2.0);
        let spin = ruin_document_element(doc, RuinStr::of("spin"));
        let mut kinds = Vec::new();
        for i in 0..ruin_document_animation_event_count(doc) {
            let mut e = std::mem::zeroed::<RuinAnimationEvent>();
            assert!(ruin_document_animation_event(doc, i, &mut e));
            assert_eq!(e.node, spin);
            assert_eq!(e.pseudo, RUIN_PSEUDO_NONE);
            let name = std::slice::from_raw_parts(e.name.ptr.cast::<u8>(), e.name.len);
            assert_eq!(name, b"spin");
            assert_eq!(*e.name.ptr.add(e.name.len), 0, "NUL-terminated");
            kinds.push(e.kind);
        }
        assert!(kinds.contains(&RUIN_ANIMATION_ITERATION), "{kinds:?}");
        ruin_document_free(doc);
    }
}

#[test]
fn fonts_typing_and_the_cursor() {
    let html = r#"<body style="margin: 0; font-family: Mine">
<input id="name" style="position: absolute; left: 10px; top: 10px; width: 150px; height: 24px">
<input id="secret" type="password" style="position: absolute; left: 10px; top: 50px; width: 150px; height: 24px">
<a href="x" id="link" style="position: absolute; left: 10px; top: 100px">link</a>
</body>"#;
    let doc = page(html, 2.0);
    let font = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../ruin/fonts/InterVariable.ttf")).expect("font");
    // SAFETY: `doc` is live until freed; strings are NUL-terminated or as long as their lengths say; `out` records
    // are writable.
    unsafe {
        assert_eq!(
            ruin_document_add_font(
                doc,
                RuinStr::of("Mine"),
                font.as_ptr(),
                font.len(),
                100,
                900,
                RUIN_FONT_STYLE_NORMAL
            ),
            RUIN_OK
        );
        let junk = [1u8, 2, 3, 4];
        assert_eq!(
            ruin_document_add_font(
                doc,
                RuinStr::of("Junk"),
                junk.as_ptr(),
                junk.len(),
                400,
                0,
                RUIN_FONT_STYLE_NORMAL
            ),
            RUIN_ERROR_FORMAT
        );
        assert_ne!(ruin_document_set_system_fonts(doc, false), RUIN_CHANGE_FAILED);
        ruin_document_update(doc, 400, 240, 2.0);

        assert!(
            !ruin_document_text_input(doc, &mut RuinTextInput::default()),
            "nothing being edited"
        );
        assert_eq!(text(ruin_document_cursor(doc)), "default");
        ruin_document_pointer_move(doc, 60.0, 40.0);
        assert_eq!(text(ruin_document_cursor(doc)), "text");
        ruin_document_pointer_down(doc, 60.0, 40.0, RUIN_BUTTON_PRIMARY);
        ruin_document_pointer_up(doc, 60.0, 40.0, RUIN_BUTTON_PRIMARY);
        ruin_document_update(doc, 400, 240, 2.0);

        let name = ruin_document_element(doc, RuinStr::of("name"));
        let mut input = RuinTextInput::default();
        assert!(ruin_document_text_input(doc, &mut input));
        assert_eq!(input.field, name);
        assert_eq!(
            input.hints,
            RuinInputHints {
                mode: RUIN_INPUT_MODE_TEXT,
                enter: RUIN_ENTER_KEY_DEFAULT,
                capitalize: RUIN_CAPITALIZE_DEFAULT,
                autocorrect: true,
                multiline: false,
                secret: false,
            }
        );
        let mut hints = RuinInputHints::default();
        assert!(ruin_document_input_hints(doc, 1, &mut hints));
        assert_eq!(hints, input.hints, "the same, for any user");
        assert!(!ruin_document_input_hints(doc, 2, &mut hints), "user 2 edits nothing");
        assert!(!ruin_document_input_hints(doc, 9, &mut hints), "no user 9");

        // On Ruin's own keyboard, there's nothing for the host's to type into.
        assert_eq!(ruin_document_keyboard_mode(doc, 1), RUIN_KEYBOARD_HOST);
        assert_eq!(
            ruin_document_set_keyboard_mode(doc, 1, RUIN_KEYBOARD_ON_SCREEN),
            RUIN_CHANGED
        );
        assert_eq!(ruin_document_keyboard_mode(doc, 1), RUIN_KEYBOARD_ON_SCREEN);
        assert_eq!(
            ruin_document_keyboard_mode(doc, 2),
            RUIN_KEYBOARD_HOST,
            "each user's own"
        );
        assert!(!ruin_document_text_input(doc, &mut input));
        assert_eq!(ruin_document_set_keyboard_mode(doc, 1, 2), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(
            ruin_document_set_keyboard_mode(doc, 9, RUIN_KEYBOARD_HOST),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(
            ruin_document_set_keyboard_mode(doc, 1, RUIN_KEYBOARD_HOST),
            RUIN_CHANGED
        );
        assert!(ruin_document_text_input(doc, &mut input));

        // Hints set without markup are attributes, read back the same; numbers past the last fail.
        let pin = RuinInputHints {
            mode: RUIN_INPUT_MODE_NUMERIC,
            enter: RUIN_ENTER_KEY_NEXT,
            capitalize: RUIN_CAPITALIZE_NONE,
            autocorrect: false,
            multiline: false,
            secret: true,
        };
        let secret = ruin_document_element(doc, RuinStr::of("secret"));
        assert_eq!(ruin_document_set_input_hints(doc, secret, &pin), RUIN_CHANGED);
        assert!(ruin_document_input_hints_of(doc, secret, &mut hints));
        assert_eq!(hints, pin);
        let bad = RuinInputHints { mode: 99, ..pin };
        assert_eq!(ruin_document_set_input_hints(doc, secret, &bad), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        let link = ruin_document_element(doc, RuinStr::of("link"));
        assert!(
            !ruin_document_input_hints_of(doc, link, &mut hints),
            "a link isn't a text field"
        );
        assert_eq!(ruin_document_set_input_hints(doc, link, &pin), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        ruin_document_set_input_hints(
            doc,
            secret,
            &RuinInputHints {
                secret: true,
                mode: RUIN_INPUT_MODE_TEXT,
                ..Default::default()
            },
        );
        assert_eq!((input.rect.x, input.rect.y), (20.0, 20.0), "target pixels");
        assert!(input.caret.height > 0.0);

        let composing = ruin_document_compose(doc, RuinStr::of("ni"), RUIN_NUL, 0);
        assert!(composing.taken);
        assert_eq!(
            text(ruin_document_value(doc, name)),
            "",
            "a composition isn't typed yet"
        );
        ruin_document_compose(doc, RuinStr::of(""), RUIN_NUL, 0);
        ruin_document_text(doc, RuinStr::of("\u{4f60}"));
        assert_eq!(text(ruin_document_value(doc, name)), "\u{4f60}");

        let committed = ruin_document_commit_text(doc, RuinStr::of("from the prompt"), RUIN_SUBMIT_NO);
        assert_eq!((committed.outcome, committed.node), (RUIN_OUTCOME_EDITED, name));
        assert_eq!(text(ruin_document_value(doc, name)), "from the prompt");
        let submitted = ruin_document_commit_text(doc, RuinStr::of("done"), RUIN_SUBMIT_YES);
        assert_eq!(submitted.outcome, RUIN_OUTCOME_SUBMITTED);

        ruin_document_pointer_down(doc, 60.0, 120.0, RUIN_BUTTON_PRIMARY);
        ruin_document_pointer_up(doc, 60.0, 120.0, RUIN_BUTTON_PRIMARY);
        ruin_document_update(doc, 400, 240, 2.0);
        assert!(ruin_document_text_input(doc, &mut input));
        assert!(input.hints.secret && !input.hints.autocorrect);
        ruin_document_free(doc);
    }
}

#[test]
fn generated_animation_events_name_the_owner_and_pseudo_element() {
    let html = r#"<style>
        @keyframes pulse { to { opacity: 0.2 } }
        #p::before, #p::after { content: "X"; animation: pulse 1s linear infinite }
    </style><div id="p"></div>"#;
    // SAFETY: the input and output buffers live through each call; the document is freed once below.
    unsafe {
        let doc = ruin_document_from_html(RuinStr::of(html));
        assert!(!doc.is_null());
        ruin_document_update(doc, 100, 80, 1.0);
        let owner = ruin_document_element(doc, RuinStr::of("p"));
        assert_eq!(ruin_document_animation_event_count(doc), 2);
        let mut pseudos = Vec::new();
        for i in 0..2 {
            let mut event = std::mem::zeroed::<RuinAnimationEvent>();
            assert!(ruin_document_animation_event(doc, i, &mut event));
            assert_eq!(event.node, owner);
            assert_eq!(event.kind, RUIN_ANIMATION_START);
            pseudos.push(event.pseudo);
        }
        pseudos.sort_unstable();
        assert_eq!(pseudos, [RUIN_PSEUDO_BEFORE, RUIN_PSEUDO_AFTER]);
        ruin_document_free(doc);
    }
}

#[test]
fn a_form_says_whether_its_filled_in() {
    let doc = page(
        r#"<body><form id="f"><input id="mail" type="email" required><button id="go">Join</button></form>
        <p id="p">Hello</p></body>"#,
        1.0,
    );
    // SAFETY: `doc` is live, and the strings are nul-terminated.
    unsafe {
        let [f, mail, go, p] = ["f", "mail", "go", "p"].map(|id| ruin_document_element(doc, RuinStr::of(id)));
        assert_eq!(
            [f, mail, go].map(|n| ruin_document_is_valid(doc, n)),
            [false, false, true]
        );
        refused(ruin_document_is_valid(doc, p), "neither a form control nor a form");
        assert_eq!(
            ruin_document_set_value(doc, mail, RuinStr::of("ada@example.com")),
            RUIN_CHANGED
        );
        assert_eq!([f, mail].map(|n| ruin_document_is_valid(doc, n)), [true, true]);
        assert!(!ruin_document_is_valid(std::ptr::null_mut(), f));
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
        ruin_document_free(doc);
    }
}

#[test]
fn checkboxes_radio_buttons_and_sliders() {
    let doc = page(
        r#"<body style="margin: 0"><input id="c" type="checkbox" style="margin: 0; width: 20px; height: 20px">
        <input id="r" type="radio" checked><input id="s" type="range" value="30"><input id="t"></body>"#,
        1.0,
    );
    // SAFETY: `doc` is live, and the strings are nul-terminated.
    unsafe {
        let [c, r, s, t] = ["c", "r", "s", "t"].map(|id| ruin_document_element(doc, RuinStr::of(id)));
        assert!(!ruin_document_checked(doc, c));
        assert!(ruin_document_checked(doc, r));
        refused(ruin_document_checked(doc, s), "neither a checkbox nor a radio button");
        refused(ruin_document_checked(doc, t), "neither a checkbox nor a radio button");
        assert_eq!(text(ruin_document_value(doc, s)), "30");
        assert_eq!(text(ruin_document_value(doc, c)), "on");

        ruin_document_pointer_move(doc, 10.0, 10.0);
        ruin_document_pointer_down(doc, 10.0, 10.0, RUIN_BUTTON_PRIMARY);
        let clicked = ruin_document_pointer_up(doc, 10.0, 10.0, RUIN_BUTTON_PRIMARY);
        assert_eq!((clicked.outcome, clicked.node), (RUIN_OUTCOME_EDITED, c));
        assert!(ruin_document_checked(doc, c));
        assert_eq!(ruin_document_set_checked(doc, c, false), RUIN_CHANGED);
        assert_ne!(ruin_document_set_checked(doc, c, false), RUIN_CHANGED);
        assert_ne!(ruin_document_set_checked(doc, s, true), RUIN_CHANGED);
        assert!(!ruin_document_checked(doc, c));

        // Indeterminate, which a user's toggle ends; and the target.
        assert!(!ruin_document_indeterminate(doc, c));
        refused(ruin_document_indeterminate(doc, r), "not a checkbox");
        assert_eq!(ruin_document_set_indeterminate(doc, c, true), RUIN_CHANGED);
        assert_ne!(ruin_document_set_indeterminate(doc, r, true), RUIN_CHANGED);
        assert!(ruin_document_indeterminate(doc, c));
        ruin_document_pointer_down(doc, 10.0, 10.0, RUIN_BUTTON_PRIMARY);
        ruin_document_pointer_up(doc, 10.0, 10.0, RUIN_BUTTON_PRIMARY);
        assert!(!ruin_document_indeterminate(doc, c));
        assert_eq!(ruin_document_target(doc), RUIN_NO_NODE);
        assert_eq!(ruin_document_set_target(doc, t), RUIN_CHANGED);
        assert_ne!(ruin_document_set_target(doc, t), RUIN_CHANGED);
        assert_eq!(ruin_document_target(doc), t);
        assert_eq!(ruin_document_set_target(doc, RUIN_NO_NODE), RUIN_CHANGED);
        assert_eq!(ruin_document_target(doc), RUIN_NO_NODE);
        ruin_document_free(doc);
    }
}

#[test]
fn selects_choose_options() {
    let doc = page(
        r#"<body style="margin: 0"><select id="s" style="width: 100px"><option id="a" value="a">Apple</option>
        <option id="b">Banana</option></select><p id="p">Text</p></body>"#,
        1.0,
    );
    // SAFETY: `doc` is live, and the strings are nul-terminated.
    unsafe {
        let [s, a, b, p] = ["s", "a", "b", "p"].map(|id| ruin_document_element(doc, RuinStr::of(id)));
        assert_eq!(ruin_document_selected_option(doc, s), a);
        assert_eq!(ruin_document_selected_option(doc, p), RUIN_NO_NODE);
        assert_eq!(text(ruin_document_value(doc, s)), "a");
        assert!(!ruin_document_is_open(doc, s));
        refused(ruin_document_is_open(doc, p), "not a select");

        ruin_document_pointer_move(doc, 10.0, 8.0);
        ruin_document_pointer_down(doc, 10.0, 8.0, RUIN_BUTTON_PRIMARY);
        let clicked = ruin_document_pointer_up(doc, 10.0, 8.0, RUIN_BUTTON_PRIMARY);
        assert_eq!(clicked.outcome, RUIN_OUTCOME_PRESSED);
        assert!(ruin_document_is_open(doc, s));

        assert_eq!(ruin_document_select_option(doc, b), RUIN_CHANGED);
        assert_ne!(ruin_document_select_option(doc, b), RUIN_CHANGED);
        assert_ne!(ruin_document_select_option(doc, p), RUIN_CHANGED, "not an option");
        assert_eq!(
            text(ruin_document_value(doc, s)),
            "Banana",
            "an option with no value is its text"
        );
        ruin_document_free(doc);
    }
}

#[test]
fn multiple_selects_choose_any_number() {
    let doc = page(
        r#"<body><select id="s" multiple><option id="a" selected>Apple</option><option id="b">Banana</option>
        </select><p id="p">Text</p></body>"#,
        1.0,
    );
    // SAFETY: `doc` is live, and the strings are nul-terminated.
    unsafe {
        let [s, a, b, p] = ["s", "a", "b", "p"].map(|id| ruin_document_element(doc, RuinStr::of(id)));
        assert!(ruin_document_option_selected(doc, a));
        assert!(!ruin_document_option_selected(doc, b));
        refused(ruin_document_option_selected(doc, p), "not an option of a select");
        assert_eq!(ruin_document_select_option(doc, b), RUIN_CHANGED);
        assert!(ruin_document_option_selected(doc, a), "multiple keeps the others");
        assert_eq!(ruin_document_set_option_selected(doc, a, false), RUIN_CHANGED);
        assert_ne!(ruin_document_set_option_selected(doc, a, false), RUIN_CHANGED);
        assert_eq!(ruin_document_selected_option(doc, s), b);
        assert!(!ruin_document_is_open(doc, s), "a list box never opens");
        ruin_document_free(doc);
    }
}

#[test]
fn stylesheet_origins_honor_user_overrides_and_validate_before_mutating() {
    let doc = page("<div id='c' style='width:90px !important;height:20px'></div>", 1.0);
    // SAFETY: the document stays live; the strings are NUL-terminated and output is writable.
    unsafe {
        let node = ruin_document_element(doc, RuinStr::of("c"));
        let mut rect = RuinRect::default();
        let name = "preferences";
        let css = "#c {width:40px !important}";
        assert_eq!(
            ruin_document_set_stylesheet_origin(doc, RuinStr::of(name), RuinStr::of(css), RUIN_ORIGIN_USER),
            RUIN_CHANGED
        );
        ruin_document_update(doc, 400, 240, 1.0);
        assert_eq!(ruin_document_element_rect(doc, node, &mut rect), RUIN_OK);
        assert_eq!(rect.width, 40.0);
        assert_eq!(
            ruin_document_set_stylesheet_origin(doc, RuinStr::of(name), RuinStr::of("#c {width:60px !important}"), 99),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        ruin_document_update(doc, 400, 240, 1.0);
        assert_eq!(ruin_document_element_rect(doc, node, &mut rect), RUIN_OK);
        assert_eq!(rect.width, 40.0, "invalid origin did not replace the sheet");
        assert_eq!(
            ruin_document_set_stylesheet(doc, RuinStr::of(name), RuinStr::of(css)),
            RUIN_CHANGED
        );
        ruin_document_update(doc, 400, 240, 1.0);
        assert_eq!(ruin_document_element_rect(doc, node, &mut rect), RUIN_OK);
        assert_eq!(
            rect.width, 90.0,
            "replacing with author origin respects inline importance"
        );
        ruin_document_free(doc);
    }
}

#[test]
fn an_empty_element_takes_text_and_one_of_elements_says_no() {
    let doc = page(
        "<body><p id=empty></p><div id=box><b>1</b></div><img id=pic></body>",
        1.0,
    );
    // SAFETY: `doc` is live until freed once at the end, and strings are NUL-terminated.
    unsafe {
        let find = |id: &str| ruin_document_element(doc, RuinStr::of(id));
        let empty = find("empty");
        let set = |node, t: &str| ruin_document_set_text(doc, node, RuinStr::of(t));
        assert_eq!(set(empty, "12 gold"), RUIN_CHANGED);
        assert_eq!(text(ruin_document_text_content(doc, empty)), "12 gold");
        assert_eq!(set(empty, "13 gold"), RUIN_CHANGED);
        assert_eq!(text(ruin_document_text_content(doc, empty)), "13 gold");
        assert_eq!(set(find("box"), "x"), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert!(text(ruin_last_error()).contains("holds only other elements"));
        assert_eq!(set(find("pic"), "x"), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert!(text(ruin_last_error()).contains("never shows text"));
        ruin_document_free(doc);
    }
}

#[test]
fn the_nearest_id_names_what_was_pressed() {
    let doc = page("<body><button id=buy><b>Buy</b></button><i>x</i></body>", 1.0);
    // SAFETY: `doc` is live until freed once at the end, and strings are NUL-terminated.
    unsafe {
        let id = |node| text(ruin_document_closest_id(doc, node));
        let buy = ruin_document_element(doc, RuinStr::of("buy"));
        let bold = ruin_document_first_child(doc, buy);
        let letters = ruin_document_first_child(doc, bold);
        assert_eq!(
            (id(buy), id(bold), id(letters)),
            ("buy".into(), "buy".into(), "buy".into())
        );
        assert_eq!(id(ruin_document_next_sibling(doc, buy)), "");
        assert_eq!(ruin_document_remove(doc, bold), RUIN_OK);
        assert_eq!(id(bold), "");
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        ruin_document_free(doc);
    }
}
