//! Functions and handlers markup calls, from C.

use super::tests::{content, number, text, view};
use super::*;
use crate::ffi::RUIN_CHANGED;
use crate::ffi::{RUIN_ERROR_NULL, RUIN_ERROR_RANGE, RUIN_ERROR_UTF8, RuinStr};
use crate::model_calls::*;
use crate::model_lists::ruin_model_set_list;
use ruin::document::{Document, FocusFrom, Input, Key, User, Viewport};
use std::ffi::c_void;

struct Shop {
    calls: Vec<String>,
    sign: &'static str,
}

fn said(s: RuinStr) -> String {
    // SAFETY: a view a call here was just given.
    unsafe { utf8(s, "text") }.unwrap().to_owned()
}

unsafe extern "C" fn money(call: *const RuinCall, answer: *mut RuinAnswer, data: *mut c_void) {
    // SAFETY: the test names this function with a live Shop, and the call and the answer live for the callback.
    unsafe {
        let (call, shop) = (&*call, &mut *data.cast::<Shop>());
        assert_eq!((said(call.name).as_str(), call.arg_count), ("money", 1));
        let arg = *call.args;
        shop.calls.push(match arg.kind {
            RUIN_VALUE_STRING => said(arg.text),
            _ => arg.number.to_string(),
        });
        match arg.number {
            _ if arg.kind == RUIN_VALUE_STRING => {
                assert_eq!(ruin_answer_fail(answer, RuinStr::of("not a number")), RUIN_OK)
            }
            n if n < 0.0 => {
                assert_eq!(ruin_answer_set(answer, number(1.0)), RUIN_CHANGED);
                assert_eq!(
                    ruin_answer_text(
                        answer,
                        RuinStr {
                            ptr: [255u8].as_ptr().cast(),
                            len: 1
                        }
                    ),
                    RUIN_ERROR_UTF8
                );
            }
            0.0 => {}
            n => {
                let s = format!("{n}{}", shop.sign);
                assert_eq!(ruin_answer_text(answer, RuinStr::of(&s)), RUIN_OK);
            }
        }
    }
}

#[test]
fn markup_calls_the_hosts_functions_and_handlers() {
    let html = "<p id=gold>{{money(gold)}}</p><p id=name>{{money(name)}}</p>\
                <ul id=shop><li data-for='i in shop'>{{money(i.price)}}<button id=buy data-on-activated='buy(i.name, 2)'>\
                </button></li></ul>";
    let mut doc = RuinDocument::new(Document::from_html("hud.html", html));
    let mut shop = Shop {
        calls: Vec::new(),
        sign: "g",
    };
    // SAFETY: the handles are live and used one call at a time, the strings and arrays outlive their calls, and `shop`
    // outlives the model.
    unsafe {
        let d = &raw mut doc;
        let m = ruin_model_new(d);
        let data = (&raw mut shop).cast::<c_void>();
        ruin_model_set(m, view("gold"), number(30.0));
        ruin_model_set(m, view("name"), text("Ada"));
        let set = |rows: &[RuinModelValue]| {
            let fields = [view("name"), view("price")];
            ruin_model_set_list(m, view("shop"), fields.as_ptr(), 2, rows.as_ptr(), rows.len() / 2)
        };
        assert_eq!(
            set(&[text("Lamp"), number(12.0), text("Rope"), number(3.0)]),
            RUIN_CHANGED
        );

        assert_eq!(
            ruin_model_function(m, view("round"), 1, Some(money), data),
            RUIN_ERROR_RANGE
        );
        assert_eq!(ruin_model_function(m, view("money"), 1, None, data), RUIN_ERROR_NULL);
        assert_eq!(ruin_model_function(m, view("money"), 1, Some(money), data), RUIN_OK);
        assert_eq!(ruin_model_handler(m, view("buy"), 2), RUIN_OK);
        assert_eq!(ruin_model_bind(m, d, 0), RUIN_OK);
        assert_eq!(
            ruin_model_function(m, view("late"), 1, Some(money), data),
            RUIN_ERROR_STATE
        );
        assert_eq!(ruin_model_function_changed(m, view("late")), RUIN_ERROR_RANGE);
        assert_eq!(ruin_model_handler(m, view("late"), 1), RUIN_ERROR_STATE);
        assert_eq!((content(&*d, "gold"), content(&*d, "name")), ("30g".into(), "".into()));
        assert_eq!(content(&*d, "shop"), "12g3g");
        shop.calls.sort();
        assert_eq!(std::mem::take(&mut shop.calls), ["12", "3", "30", "Ada"]);
        let problem = "hud.html:1:42: `money` failed: not a number";
        assert_eq!(said(ruin_model_take_problems(m)), problem);
        assert_eq!(said(ruin_model_take_problems(m)), "");

        // Only what changed is asked again, until the host says that the function goes by something else.
        set(&[text("Lamp"), number(12.0), text("Rope"), number(4.0)]);
        assert_eq!(ruin_model_flush(m, d), RUIN_OK);
        assert_eq!(std::mem::take(&mut shop.calls), ["4"]);
        shop.sign = "s";
        assert_eq!(ruin_model_function_changed(m, view("money")), RUIN_OK);
        assert_eq!(ruin_model_flush(m, d), RUIN_OK);
        assert_eq!(
            (content(&*d, "gold"), content(&*d, "shop")),
            ("30s".into(), "12s4s".into())
        );

        // No answer, and one that isn't text, are failures.
        for (gold, why) in [(0.0, "it gave no answer"), (-1.0, "UTF-8")] {
            ruin_model_set(m, view("gold"), number(gold));
            assert_eq!(ruin_model_flush(m, d), RUIN_OK);
            assert_eq!(content(&*d, "gold"), "");
            let problems = said(ruin_model_take_problems(m));
            assert!(problems.contains(why), "{problems}");
        }

        // The event's call, read after: the model can be changed while it is.
        let page = Viewport {
            width: 400.0,
            height: 300.0,
            auto_height: false,
        };
        (*d).doc.update(page);
        let button = (*d).doc.element_by_id("buy").unwrap();
        (*d).doc.focus(User::FIRST, Some(button), FocusFrom::Keyboard);
        for down in [true, false] {
            let key = Input::Nav {
                key: Key::Enter,
                down,
                shift: false,
            };
            (*d).doc.input(User::FIRST, key);
        }
        assert_eq!(ruin_model_take_events(m, d), RUIN_OK);
        let mut call = std::mem::zeroed::<RuinCall>();
        assert!(ruin_model_next_call(m, &mut call));
        assert_eq!(ruin_model_set(m, view("gold"), number(5.0)), RUIN_CHANGED);
        assert_eq!((said(call.name), call.arg_count), ("buy".into(), 2));
        assert_eq!(said((*call.args).text), "Lamp");
        assert_eq!((*call.args.add(1)).number, 2.0);
        assert!(!ruin_model_next_call(m, &mut call));
        assert_eq!(ruin_model_flush(m, d), RUIN_OK);
        assert_eq!(content(&*d, "gold"), "5s");
        ruin_model_free(m);
    }
}
