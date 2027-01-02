//! What was typed in a page's controls, from C.

use super::tests::{number, text, view};
use super::*;
use crate::ffi::RUIN_CHANGED;
use crate::model_calls::*;
use crate::model_edits::*;
use crate::model_lists::ruin_model_set_list;
use ruin::document::{Document, FocusFrom, Input, KeyEvent, User, Viewport};

fn said(s: RuinStr) -> String {
    // SAFETY: a view a call here was just given.
    unsafe { utf8(s, "text") }.unwrap().to_owned()
}

fn type_in(doc: &mut Document, id: &str, text: &str) {
    let field = doc.element_by_id(id).unwrap();
    doc.focus(User::FIRST, Some(field), FocusFrom::Keyboard);
    let mut all = KeyEvent::down("a", "KeyA");
    all.mods.ctrl = true;
    doc.input(User::FIRST, Input::Key(all));
    doc.input(User::FIRST, Input::Text(text));
}

#[test]
fn what_was_typed_says_where_it_goes() {
    let html = "<input id=name value='{{name}}'>\
                {{for i in bag key i.id}}<input id='{{i.id}}' value='{{i.count}}'>{{/for}}\
                {{for n in notes}}<input id=note value='{{n}}'>{{/for}}";
    let mut doc = RuinDocument::new(Document::from_html("bag.html", html));
    // SAFETY: the handles are live and used one call at a time, and the strings and arrays outlive their calls.
    unsafe {
        let d = &raw mut doc;
        let m = ruin_model_new(d);
        ruin_model_set(m, view("name"), text("Ada"));
        let fields = [view("id"), view("count")];
        let rows = [text("lamp"), number(1.0), text("rope"), number(3.0)];
        assert_eq!(
            ruin_model_set_list(m, view("bag"), fields.as_ptr(), 2, rows.as_ptr(), 2),
            RUIN_CHANGED
        );
        let note = [text("Closed")];
        assert_eq!(
            ruin_model_set_list(m, view("notes"), std::ptr::null(), 0, note.as_ptr(), 1),
            RUIN_CHANGED
        );
        assert_eq!(ruin_model_bind(m, d, 0), RUIN_OK, "{}", said(ruin_model_problems(m)));
        (*d).doc.update(Viewport {
            width: 400.0,
            height: 300.0,
            auto_height: false,
        });
        let (mut at, mut value) = (std::mem::zeroed::<RuinOrigin>(), std::mem::zeroed::<RuinModelValue>());
        assert!(!ruin_model_next_edit(m, &mut at, &mut value));

        type_in(&mut (*d).doc, "name", "Eve");
        type_in(&mut (*d).doc, "rope", "12");
        type_in(&mut (*d).doc, "note", "Open");
        assert_eq!(ruin_model_take_events(m, d), RUIN_OK);
        let mut field = view("");
        let mut all = Vec::new();
        while ruin_model_next_edit(m, &mut at, &mut value) {
            let value = match value.kind {
                RUIN_VALUE_TEXT => format!("{:?}", said(value.text)),
                _ => value.number.to_string(),
            };
            let key = ruin_model_edit_key(m, 0, &mut field).then(|| said(field));
            assert!(!ruin_model_edit_key(m, 1, &mut field));
            all.push((at.part, said(at.name), at.row, said(at.field), key, value));
        }
        let edit = |part, name: &str, row, field: &str, key: Option<&str>, value: &str| {
            (
                part,
                name.to_owned(),
                row,
                field.to_owned(),
                key.map(str::to_owned),
                value.to_owned(),
            )
        };
        assert_eq!(
            all,
            [
                edit(RUIN_PART_VALUE, "name", 0, "", None, "\"Eve\""),
                edit(RUIN_PART_FIELD, "bag", 1, "count", Some("id"), "12"),
                edit(RUIN_PART_ITEM, "notes", 0, "", None, "\"Open\""),
            ]
        );
        assert!(!ruin_model_edit_key(m, 0, &mut field));

        // Those that nobody reads make way for the next.
        type_in(&mut (*d).doc, "name", "Bo");
        assert_eq!(ruin_model_take_events(m, d), RUIN_OK);
        assert_eq!(ruin_model_take_events(m, d), RUIN_OK);
        assert!(!ruin_model_next_edit(m, &mut at, &mut value));
        ruin_model_free(m);
    }
}
