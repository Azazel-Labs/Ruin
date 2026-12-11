use super::*;
use crate::ffi::{SPRIG_ERROR_NULL, SPRIG_ERROR_RANGE, SPRIG_ERROR_UTF8};
use crate::translation::*;
use sprig::{Document, Viewport};
use std::ffi::c_void;

fn view(s: &str) -> SprigStr {
    SprigStr {
        ptr: s.as_ptr().cast(),
        len: s.len(),
    }
}
fn number(n: f64) -> SprigModelValue {
    SprigModelValue {
        kind: SPRIG_VALUE_NUMBER,
        boolean: false,
        number: n,
        text: SprigStr::EMPTY,
    }
}
fn text(s: &str) -> SprigModelValue {
    SprigModelValue {
        kind: SPRIG_VALUE_STRING,
        text: view(s),
        ..number(0.0)
    }
}
fn content(d: &SprigDocument, id: &str) -> String {
    d.doc
        .tree()
        .descendants(d.doc.element_by_id(id).unwrap())
        .filter_map(|n| d.doc.tree().node(n).text())
        .collect()
}

struct Locale {
    french: bool,
    calls: usize,
    bad: std::cell::Cell<bool>,
}
unsafe extern "C" fn translate(
    request: *const SprigTranslation,
    output: *mut SprigTranslationOutput,
    data: *mut c_void,
) -> bool {
    // SAFETY: the test installs this callback with a live Locale; requests/output live for the callback.
    unsafe {
        let state = &mut *data.cast::<Locale>();
        state.calls += 1;
        if state.bad.get() {
            assert_eq!(
                sprig_translation_write(output, [255u8].as_ptr().cast(), 1),
                SPRIG_ERROR_UTF8
            );
            return false;
        }
        let r = &*request;
        let key = utf8(r.key.ptr, r.key.len, "key").unwrap();
        let args = std::slice::from_raw_parts(r.args, r.arg_count);
        let message = match key {
            "items" => {
                assert_eq!(utf8(args[0].name.ptr, args[0].name.len, "name").unwrap(), "count");
                assert_eq!(args[0].value.kind, SPRIG_VALUE_NUMBER);
                let count = args[0].value.number;
                let word = if state.french {
                    "objets"
                } else if count == 1.0 {
                    "item"
                } else {
                    "items"
                };
                format!("{count} {word}")
            }
            "input" => {
                assert_eq!(
                    utf8(r.attribute.ptr, r.attribute.len, "attribute").unwrap(),
                    "placeholder"
                );
                if state.french {
                    "Choisir".into()
                } else {
                    "Choose".into()
                }
            }
            "literal" => "{0} {{x}} <b>text</b> \u{2068}אבג\u{2069}".into(),
            "empty" => return true,
            _ => {
                assert_eq!(sprig_translation_write(output, c"discard".as_ptr(), 7), SPRIG_OK);
                return false;
            }
        };
        // Host temporary storage is copied, and splitting writes does not alter the result.
        let split = message.char_indices().nth(1).map_or(message.len(), |(i, _)| i);
        assert_eq!(
            sprig_translation_write(output, message[..split].as_ptr().cast(), split),
            SPRIG_OK
        );
        assert_eq!(
            sprig_translation_write(output, message[split..].as_ptr().cast(), message.len() - split),
            SPRIG_OK
        );
        true
    }
}

#[test]
fn c_model_formats_typed_messages_and_updates_live_text_and_attributes() {
    // SAFETY: all handles/views/callback data remain live on this thread, and each pointer is used exclusively.
    unsafe {
        let mut d = SprigDocument::new(Document::from_html(
            "i18n",
            r#"<p id="items">{{t('items',count: count)}}</p>
            <input id="field" data-attr-placeholder="t_attr('input','placeholder')">
            <p id="literal" data-t="literal"></p><p id="empty" data-t="empty">old</p><p id="missing" data-t="missing"></p>"#,
        ));
        let m = sprig_model_new(&mut d);
        let mut locale = Locale {
            french: false,
            calls: 0,
            bad: std::cell::Cell::new(false),
        };
        assert_eq!(sprig_model_set(m, view("count"), number(1.0)), SPRIG_OK);
        assert_eq!(
            sprig_model_set_translator(m, Some(translate), (&mut locale as *mut Locale).cast()),
            SPRIG_OK
        );
        assert_eq!(sprig_model_bind(m, &mut d, 0), SPRIG_OK);
        let viewport = Viewport {
            width: 400.0,
            height: 300.0,
            auto_height: false,
        };
        for (count, french, want) in [(1.0, false, "1 item"), (2.0, false, "2 items"), (2.0, true, "2 objets")] {
            locale.french = french;
            assert_eq!(sprig_model_set(m, view("count"), number(count)), SPRIG_OK);
            assert_eq!(sprig_model_locale_changed(m), SPRIG_OK);
            assert_eq!(sprig_model_flush(m, &mut d), SPRIG_OK);
            assert_eq!(content(&d, "items"), want);
            assert_eq!(content(&d, "empty"), "");
            assert_eq!(content(&d, "missing"), "missing");
            assert_eq!(content(&d, "literal"), "{0} {{x}} <b>text</b> \u{2068}אבג\u{2069}");
            let field = d.doc.tree().element(d.doc.element_by_id("field").unwrap()).unwrap();
            assert_eq!(
                field
                    .attr(d.doc.atoms().get("placeholder").unwrap())
                    .unwrap()
                    .value
                    .as_str(),
                if french { "Choisir" } else { "Choose" }
            );
            d.doc.update(viewport);
            let live = d.doc.current().unwrap().display_list.clone();
            assert_eq!(live, d.doc.frame(viewport).display_list);
            let calls = locale.calls;
            assert_eq!(sprig_model_flush(m, &mut d), SPRIG_OK);
            assert_eq!(calls, locale.calls);
        }
        assert_eq!(sprig_model_bind(m, &mut d, 0), SPRIG_ERROR_STATE);
        let mut other = SprigDocument::new(Document::from_html("other", "<p/>"));
        assert_eq!(sprig_model_flush(m, &mut other), SPRIG_ERROR_STATE);
        locale.bad.set(true);
        sprig_model_locale_changed(m);
        assert_eq!(sprig_model_flush(m, &mut d), SPRIG_ERROR_UTF8);
        locale.bad.set(false);
        sprig_model_locale_changed(m);
        assert_eq!(sprig_model_flush(m, &mut d), SPRIG_OK);
        assert_eq!(sprig_model_set_translator(m, None, std::ptr::null_mut()), SPRIG_OK);
        assert_eq!(sprig_model_flush(m, &mut d), SPRIG_OK);
        assert_eq!(content(&d, "items"), "items");
        sprig_model_free(m);
    }
}

#[test]
fn c_model_reports_bad_values_and_binding_errors_without_hiding_valid_bindings() {
    // SAFETY: handles and views are live and exclusively used on this thread.
    unsafe {
        let mut d = SprigDocument::new(Document::from_html(
            "model",
            "<p>{{unknown}}</p><p id='ok'>{{value}}</p><p>{{t('x', value)}}</p>",
        ));
        let m = sprig_model_new(&mut d);
        assert_eq!(sprig_model_set(m, view("value"), text("before")), SPRIG_OK);
        assert_eq!(sprig_model_set(m, view("9bad"), number(0.0)), SPRIG_ERROR_RANGE);
        assert_eq!(
            sprig_model_set(
                m,
                view("value"),
                SprigModelValue {
                    kind: 999,
                    ..number(0.0)
                }
            ),
            SPRIG_ERROR_RANGE
        );
        assert_eq!(sprig_model_bind(m, &mut d, 0), SPRIG_ERROR_FORMAT);
        let problems = sprig_model_problems(m);
        assert!(
            utf8(problems.ptr, problems.len, "problems")
                .unwrap()
                .contains("named translation arguments")
        );
        assert_eq!(content(&d, "ok"), "before");
        assert_eq!(sprig_model_set(m, view("value"), text("after")), SPRIG_OK);
        assert_eq!(sprig_model_set(m, view("new_name"), number(1.0)), SPRIG_ERROR_STATE);
        assert_eq!(sprig_model_flush(m, &mut d), SPRIG_OK);
        assert_eq!(content(&d, "ok"), "after");
        let mut value = number(0.0);
        assert_eq!(sprig_model_get(m, view("value"), &mut value), SPRIG_OK);
        assert_eq!(value.kind, SPRIG_VALUE_STRING);
        assert_eq!(utf8(value.text.ptr, value.text.len, "value").unwrap(), "after");
        assert_eq!(sprig_model_get(m, view("absent"), &mut value), SPRIG_ERROR_RANGE);
        assert_eq!(
            sprig_model_get(m, view("value"), std::ptr::null_mut()),
            SPRIG_ERROR_NULL
        );
        assert_eq!(sprig_model_locale_changed(std::ptr::null_mut()), SPRIG_ERROR_NULL);
        sprig_model_free(m);
    }
}
