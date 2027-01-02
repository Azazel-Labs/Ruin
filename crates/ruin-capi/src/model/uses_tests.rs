//! A page's names, found before it's bound, and the records its handlers are given.

use super::tests::{content, number, text, view};
use super::*;
use crate::ffi::{RUIN_CHANGED, RUIN_ERROR_NULL};
use crate::model_calls::*;
use crate::model_lists::*;
use crate::model_messages::*;
use crate::model_uses::*;
use ruin::document::{Input, Key, User};
use ruin::{Document, Viewport};
use std::ffi::{CStr, c_void};

fn said(s: RuinStr) -> String {
    // SAFETY: the strings read here end with a NUL byte, and are read at once.
    unsafe { CStr::from_ptr(s.ptr) }.to_str().unwrap().to_owned()
}

/// `{{of(record)}}`: which record it's given.
unsafe extern "C" fn of(call: *const RuinCall, answer: *mut RuinAnswer, _: *mut c_void) {
    // SAFETY: Ruin gives a call with an argument, and an answer that lives as long as the callback.
    unsafe {
        let arg = *(*call).args;
        assert_eq!(arg.kind, RUIN_VALUE_RECORD);
        let which = format!("{} {}", said(arg.text), arg.number);
        ruin_answer_text(answer, RuinStr::of(&which));
    }
}

#[test]
fn a_pages_names_are_found_and_its_records_say_which_they_are() {
    // SAFETY: all handles and views stay live on this thread, and each pointer is used exclusively.
    unsafe {
        let mut d = RuinDocument::new(Document::from_html(
            "shop.html",
            "<p id=gold>{{gold}} {{hero.name}} {{of(hero)}}</p><ul id=shop>{{for item in shop}}<li>\
             <button on:activated='{{buy(item, 2)}}'>{{item.name}}, {{of(item)}};</button></li>{{/for}}</ul>",
        ));
        let d = &raw mut d;
        let m = ruin_model_new(d);
        let mut count = 0;
        assert_eq!(ruin_model_find_uses(m, d, 0, &mut count), RUIN_OK);
        let mut found = Vec::new();
        let mut u = std::mem::zeroed::<RuinUse>();
        while ruin_model_use_at(m, found.len(), &mut u) {
            found.push((u.kind, said(u.name), said(u.field), u.arg_count));
            assert!(said(u.place).starts_with("shop.html:1:"), "{}", said(u.place));
        }
        assert_eq!(found.len(), count);
        let has = |kind, name: &str, field: &str, args| {
            let at = found.iter().position(|f| *f == (kind, name.into(), field.into(), args));
            assert!(at.is_some(), "{kind} {name} {field} {args} isn't in {found:?}");
        };
        has(RUIN_USE_VALUE, "gold", "", 0);
        has(RUIN_USE_FIELD, "hero", "name", 0);
        has(RUIN_USE_FUNCTION, "of", "", 1);
        has(RUIN_USE_LIST, "shop", "", 0);
        has(RUIN_USE_ITEM, "shop", "", 0);
        has(RUIN_USE_ITEM_FIELD, "shop", "name", 0);
        has(RUIN_USE_HANDLER, "buy", "", 2);

        let name = [view("name")];
        ruin_model_set(m, view("gold"), number(40.0));
        ruin_model_set_record(m, view("hero"), name.as_ptr(), [text("Ada")].as_ptr(), 1);
        let rows = [text("Lamp"), text("Rope")];
        ruin_model_set_list(m, view("shop"), name.as_ptr(), 1, rows.as_ptr(), 2);
        assert_eq!(
            ruin_model_function(m, view("of"), 1, Some(of), std::ptr::null_mut()),
            RUIN_OK
        );
        assert_eq!(ruin_model_handler(m, view("buy"), 2), RUIN_OK);
        assert_eq!(ruin_model_bind(m, d, 0), RUIN_OK, "{}", said(ruin_model_problems(m)));
        assert_eq!(content(&*d, "gold"), "40 Ada hero 0");
        assert_eq!(content(&*d, "shop"), "Lamp, shop 0;Rope, shop 1;");

        // One value of a row leaves the row what it was.
        ruin_model_set_list_value(m, view("shop"), 1, view("name"), text("Map"));
        assert_eq!(ruin_model_flush(m, d), RUIN_OK);
        assert_eq!(content(&*d, "shop"), "Lamp, shop 0;Map, shop 1;");

        (*d).doc.update(Viewport {
            width: 400.0,
            height: 300.0,
            auto_height: false,
        });
        for key in [Key::Tab, Key::Tab, Key::Enter] {
            for down in [true, false] {
                let shift = false;
                (*d).doc.input(User::FIRST, Input::Nav { key, down, shift });
            }
        }
        assert_eq!(ruin_model_take_events(m, d), RUIN_OK);
        let mut call = std::mem::zeroed::<RuinCall>();
        assert!(ruin_model_next_call(m, &mut call));
        let item = *call.args;
        assert_eq!(
            (item.kind, said(item.text), item.number),
            (RUIN_VALUE_RECORD, "shop".into(), 1.0)
        );
        assert_eq!((*call.args.add(1)).number, 2.0);
        let mut from = std::mem::zeroed::<RuinOrigin>();
        assert!(ruin_model_call_origin(m, 0, &mut from));
        assert_eq!(
            (from.part, said(from.name), from.row, said(from.field)),
            (RUIN_PART_ITEM, "shop".into(), 1, String::new())
        );
        assert!(!ruin_model_call_origin(m, 1, &mut from));
        assert!(!ruin_model_call_origin(m, 2, &mut from));
        assert!(!ruin_model_call_key(m, 0, 0, &mut from.field));
        ruin_model_free(m);
    }
}

/// A field of a field is one of the row's, with its dots.
#[test]
fn a_call_says_which_row_and_field_its_arguments_are_from() {
    // SAFETY: every pointer is to something that lives until the end of the block, and every string is a literal.
    unsafe {
        let mut d = RuinDocument::new(Document::from_html(
            "prices.html",
            r#"<p id="all">{{for e, i in prices}}<span>{{i}} {{e.key}} {{e.value.price}};</span>{{/for}}</p>
            {{for e, i in prices key e.key + e.value.price}}<div><button on:activated="{{buy(i, e.value.price, gold)}}">Buy</button></div>{{/for}}"#,
        ));
        let d = &raw mut d;
        let m = ruin_model_new(d);
        ruin_model_set(m, view("gold"), number(40.0));
        let fields = [view("key"), view("value.price")];
        let cells = [text("Lamp"), number(12.0), text("Rope"), number(3.0)];
        assert_eq!(
            ruin_model_set_list(m, view("prices"), fields.as_ptr(), 2, cells.as_ptr(), 2),
            RUIN_CHANGED
        );
        assert_eq!(ruin_model_handler(m, view("buy"), 3), RUIN_OK);
        assert_eq!(ruin_model_bind(m, d, 0), RUIN_OK, "{}", said(ruin_model_problems(m)));
        ruin_model_set_list_value(m, view("prices"), 1, view("value.price"), number(2.0));
        assert_eq!(ruin_model_flush(m, d), RUIN_OK);
        assert_eq!(content(&*d, "all"), "0 Lamp 12;1 Rope 2;");

        (*d).doc.update(Viewport {
            width: 400.0,
            height: 300.0,
            auto_height: false,
        });
        for key in [Key::Tab, Key::Tab, Key::Enter] {
            for down in [true, false] {
                let shift = false;
                (*d).doc.input(User::FIRST, Input::Nav { key, down, shift });
            }
        }
        assert_eq!(ruin_model_take_events(m, d), RUIN_OK);
        let mut call = std::mem::zeroed::<RuinCall>();
        assert!(ruin_model_next_call(m, &mut call));
        assert_eq!([0, 1, 2].map(|i| (*call.args.add(i)).number), [1.0, 2.0, 40.0]);
        let of = |arg| {
            let mut from = std::mem::zeroed::<RuinOrigin>();
            assert!(ruin_model_call_origin(m, arg, &mut from));
            (from.part, said(from.name), from.row, said(from.field))
        };
        assert_eq!(of(0), (RUIN_PART_ROW, "prices".into(), 1, String::new()));
        assert_eq!(of(1), (RUIN_PART_FIELD, "prices".into(), 1, "value.price".into()));
        assert_eq!(of(2), (RUIN_PART_VALUE, "gold".into(), 0, String::new()));
        let key = |arg, i| {
            let mut field = view("");
            ruin_model_call_key(m, arg, i, &mut field).then(|| said(field))
        };
        for arg in [0, 1] {
            let fields = [0, 1, 2].map(|i| key(arg, i));
            assert_eq!(fields, [Some("key".into()), Some("value.price".into()), None]);
        }
        assert_eq!((key(2, 0), key(3, 0)), (None, None));
        ruin_model_free(m);
    }
}

/// The page still shows what the list had when it was drawn, and a press on it is for the record that was pressed.
#[test]
fn a_press_in_a_list_with_keys_follows_its_record() {
    // SAFETY: every pointer is to something that lives until the end of the block, and every string is a literal.
    unsafe {
        let mut d = RuinDocument::new(Document::from_html(
            "party.html",
            r#"{{for e, i in party key e.id}}<div><button on:activated="{{pick(i, e.id, e)}}">Pick</button></div>{{/for}}"#,
        ));
        let d = &raw mut d;
        let m = ruin_model_new(d);
        let set = |ids: &[f64]| {
            let cells: Vec<_> = ids.iter().map(|&id| number(id)).collect();
            ruin_model_set_list(m, view("party"), &view("id"), 1, cells.as_ptr(), ids.len())
        };
        let page = Viewport {
            width: 400.0,
            height: 300.0,
            auto_height: false,
        };
        let press = |ids: &[f64]| {
            for down in [true, false] {
                let (key, shift) = (Key::Enter, false);
                (*d).doc.input(User::FIRST, Input::Nav { key, down, shift });
            }
            set(ids);
            assert_eq!(ruin_model_take_events(m, d), RUIN_OK);
            let mut call = std::mem::zeroed::<RuinCall>();
            let called = ruin_model_next_call(m, &mut call).then(|| {
                let rows = [0, 1, 2].map(|arg| {
                    let mut from = std::mem::zeroed::<RuinOrigin>();
                    assert!(ruin_model_call_origin(m, arg, &mut from));
                    from.row
                });
                let args = [0, 1, 2].map(|i| (*call.args.add(i)).number);
                assert_eq!(ruin_model_flush(m, d), RUIN_OK);
                (args, rows)
            });
            assert!(!ruin_model_next_call(m, &mut call));
            // The page forgets the press, as it does each frame.
            (*d).doc.update(page);
            called
        };
        set(&[6.0, 7.0, 8.0, 9.0]);
        assert_eq!(ruin_model_handler(m, view("pick"), 3), RUIN_OK);
        assert_eq!(ruin_model_bind(m, d, 0), RUIN_OK, "{}", said(ruin_model_problems(m)));
        (*d).doc.update(page);
        for key in [Key::Tab, Key::Tab] {
            for down in [true, false] {
                let shift = false;
                (*d).doc.input(User::FIRST, Input::Nav { key, down, shift });
            }
        }
        assert_eq!(press(&[7.0, 8.0, 9.0]), Some(([0.0, 7.0, 0.0], [1; 3])), "it moved up");
        assert_eq!(
            press(&[5.0, 6.0, 8.0, 7.0]),
            Some(([3.0, 7.0, 3.0], [0; 3])),
            "it moved down"
        );
        assert_eq!(press(&[6.0, 8.0, 9.0]), None, "it's gone");
        assert_eq!(press(&[]), None, "all are gone");
        ruin_model_free(m);
    }
}

#[test]
fn a_pages_messages_are_found() {
    // SAFETY: all handles and views stay live on this thread, and each pointer is used exclusively.
    unsafe {
        let mut d = RuinDocument::new(Document::from_html(
            "shop.html",
            "<h1>{{t('hold', 'Hold {used} of {size}', used: used, size: size)}}</h1>\
             <input title=\"{{t_attr('find', 'title', 'Find')}}\">\
             <p>{{t('bare')}}</p><p>{{t('coins', '{count} coin', plural: '{count} coins', count: 2)}}</p>",
        ));
        let d = &raw mut d;
        let m = ruin_model_new(d);
        let mut count = 0;
        assert_eq!(ruin_model_find_messages(m, d, 0, &mut count), RUIN_OK);
        assert_eq!(count, 4);
        let mut found = std::mem::zeroed::<RuinMessage>();
        assert!(ruin_model_message_at(m, 0, &mut found));
        assert_eq!(
            (said(found.key), said(found.source)),
            ("hold".into(), "Hold {used} of {size}".into())
        );
        assert_eq!(
            (said(found.args), said(found.place)),
            ("used,size".into(), "shop.html:1:5".into())
        );
        assert!(found.attribute.ptr.is_null());
        assert!(ruin_model_message_at(m, 1, &mut found));
        assert_eq!(
            (said(found.attribute), said(found.source)),
            ("title".into(), "Find".into())
        );
        assert!(ruin_model_message_at(m, 2, &mut found));
        assert!(found.source.ptr.is_null() && found.plural.ptr.is_null() && said(found.args).is_empty());
        assert!(ruin_model_message_at(m, 3, &mut found));
        assert_eq!(
            (said(found.source), said(found.plural), said(found.args)),
            ("{count} coin".into(), "{count} coins".into(), "count".into())
        );
        assert!(!ruin_model_message_at(m, 4, &mut found));
        assert_eq!(ruin_model_find_messages(m, d, 0, std::ptr::null_mut()), RUIN_ERROR_NULL);
        ruin_model_free(m);
    }
}
