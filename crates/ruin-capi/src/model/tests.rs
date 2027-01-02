use super::*;
use crate::ffi::{RUIN_CHANGE_FAILED, RUIN_CHANGED, RuinStr, ruin_last_status};
use crate::ffi::{RUIN_ERROR_NULL, RUIN_ERROR_RANGE, RUIN_ERROR_UTF8};
use crate::translation::*;
use ruin::{Document, Viewport};
use std::ffi::c_void;

pub(super) fn view(s: &str) -> RuinStr {
    RuinStr {
        ptr: s.as_ptr().cast(),
        len: s.len(),
    }
}
pub(super) fn number(n: f64) -> RuinModelValue {
    RuinModelValue {
        kind: RUIN_VALUE_NUMBER,
        boolean: false,
        number: n,
        text: RuinStr::EMPTY,
    }
}
pub(super) fn text(s: &str) -> RuinModelValue {
    RuinModelValue {
        kind: RUIN_VALUE_TEXT,
        text: view(s),
        ..number(0.0)
    }
}
pub(super) fn content(d: &RuinDocument, id: &str) -> String {
    d.doc
        .tree()
        .descendants(d.doc.element_by_id(id).unwrap())
        .filter_map(|n| d.doc.tree().node(n).text())
        .collect()
}

#[test]
fn a_frontend_binds_each_host_once_and_keeps_its_handle() {
    let mut d = RuinDocument::new(Document::from_html(
        "library.html",
        "<template name='health-bar'><b>{{hp + 1}}</b><slot></slot></template><body></body>",
    ));
    let parent = d.doc.body().unwrap();
    // SAFETY: exclusive handles on this thread. All views live through their calls.
    unsafe {
        for (id, start) in [("hero", 10.0), ("pet", 5.0)] {
            let host = d
                .doc
                .create_element(parent, None, "health-bar", &[("id", id), ("hp", "{{health}}")])
                .unwrap();
            d.doc.create_text(host, None, "%").unwrap();
            let m = ruin_model_new(&mut d);
            assert_eq!(ruin_model_set(m, view("health"), number(start)), RUIN_CHANGED);
            assert_eq!(ruin_model_bind(m, &mut d, crate::document::handle_of(host)), RUIN_OK);
            assert_eq!(content(&d, id), format!("{}%", start + 1.0));
            assert_eq!(ruin_model_set(m, view("health"), number(start - 1.0)), RUIN_CHANGED);
            assert_eq!(ruin_model_flush(m, &mut d), RUIN_OK);
            assert_eq!(content(&d, id), format!("{start}%"));
            assert_eq!(d.doc.element_by_id(id), Some(host));
            ruin_model_free(m);
        }
    }
    assert_eq!(content(&d, "hero"), "10%");
}

struct Locale {
    french: bool,
    calls: usize,
    bad: std::cell::Cell<bool>,
}
unsafe extern "C" fn translate(
    request: *const RuinTranslation,
    output: *mut RuinTranslationOutput,
    data: *mut c_void,
) -> bool {
    // SAFETY: the test installs this callback with a live Locale; requests/output live for the callback.
    unsafe {
        let state = &mut *data.cast::<Locale>();
        state.calls += 1;
        if state.bad.get() {
            assert_eq!(
                ruin_translation_write(
                    output,
                    RuinStr {
                        ptr: [255u8].as_ptr().cast(),
                        len: 1
                    }
                ),
                RUIN_ERROR_UTF8
            );
            return false;
        }
        let r = &*request;
        let key = utf8(r.key, "key").unwrap();
        let args = std::slice::from_raw_parts(r.args, r.arg_count);
        let message = match key {
            "items" => {
                assert_eq!(utf8(args[0].name, "name").unwrap(), "count");
                assert_eq!(args[0].value.kind, RUIN_VALUE_NUMBER);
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
                assert_eq!(utf8(r.attribute, "attribute").unwrap(), "placeholder");
                if state.french {
                    "Choisir".into()
                } else {
                    "Choose".into()
                }
            }
            "literal" => "{0} {x} <b>text</b> \u{2068}אבג\u{2069}".into(),
            "empty" => return true,
            "own" if state.french => {
                let source = ruin_translation_source(output);
                let source = utf8(source, "source").unwrap();
                source
                    .replace("Hold", "Cale")
                    .replace("{count}", &args[0].value.number.to_string())
            }
            "coins" => {
                let both = [ruin_translation_source(output), ruin_translation_plural(output)];
                both.map(|s| utf8(s, "words").unwrap()).join(" / ")
            }
            _ => {
                assert!(ruin_translation_plural(output).ptr.is_null());
                assert_eq!(ruin_translation_source(output).ptr.is_null(), key == "missing");
                assert_eq!(ruin_translation_write(output, RuinStr::of("discard")), RUIN_OK);
                return false;
            }
        };
        // Host temporary storage is copied, and splitting writes does not alter the result.
        let split = message.char_indices().nth(1).map_or(message.len(), |(i, _)| i);
        assert_eq!(ruin_translation_write(output, RuinStr::of(&message[..split])), RUIN_OK);
        assert_eq!(ruin_translation_write(output, RuinStr::of(&message[split..])), RUIN_OK);
        true
    }
}

#[test]
fn c_model_formats_typed_messages_and_updates_live_text_and_attributes() {
    // SAFETY: all handles/views/callback data remain live on this thread, and each pointer is used exclusively.
    unsafe {
        let mut d = RuinDocument::new(Document::from_html(
            "i18n",
            r#"<p id="items">{{t('items',count: count)}}</p>
            <input id="field" placeholder="{{t_attr('input','placeholder')}}">
            <p id="literal">{{t('literal')}}</p><p id="empty">{{t('empty')}}</p><p id="missing">{{t('missing')}}</p>
            <p id="own">{{t('own', 'Hold {count}', count: count)}}</p>
            <p id="coins">{{t('coins', '{count} coin', plural: '{count} coins', count: count)}}</p>"#,
        ));
        let m = ruin_model_new(&mut d);
        let mut locale = Locale {
            french: false,
            calls: 0,
            bad: std::cell::Cell::new(false),
        };
        assert_eq!(ruin_model_set(m, view("count"), number(1.0)), RUIN_CHANGED);
        assert_eq!(
            ruin_model_set_translator(m, Some(translate), (&mut locale as *mut Locale).cast()),
            RUIN_CHANGED
        );
        assert_eq!(ruin_model_bind(m, &mut d, 0), RUIN_OK);
        let viewport = Viewport {
            width: 400.0,
            height: 300.0,
            auto_height: false,
        };
        for (count, french, want) in [(1.0, false, "1 item"), (2.0, false, "2 items"), (2.0, true, "2 objets")] {
            locale.french = french;
            assert_ne!(ruin_model_set(m, view("count"), number(count)), RUIN_CHANGE_FAILED);
            assert_eq!(ruin_model_locale_changed(m), RUIN_OK);
            assert_eq!(ruin_model_flush(m, &mut d), RUIN_OK);
            assert_eq!(content(&d, "items"), want);
            assert_eq!(content(&d, "empty"), "");
            assert_eq!(content(&d, "missing"), "missing");
            let own = if french { "Cale" } else { "Hold" };
            assert_eq!(content(&d, "own"), format!("{own} {count}"));
            assert_eq!(content(&d, "coins"), "{count} coin / {count} coins");
            assert_eq!(content(&d, "literal"), "{0} {x} <b>text</b> \u{2068}אבג\u{2069}");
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
            assert_eq!(ruin_model_flush(m, &mut d), RUIN_OK);
            assert_eq!(calls, locale.calls);
        }
        assert_eq!(ruin_model_bind(m, &mut d, 0), RUIN_ERROR_STATE);
        let mut other = RuinDocument::new(Document::from_html("other", "<p/>"));
        assert_eq!(ruin_model_flush(m, &mut other), RUIN_ERROR_STATE);
        locale.bad.set(true);
        ruin_model_locale_changed(m);
        assert_eq!(ruin_model_flush(m, &mut d), RUIN_ERROR_UTF8);
        locale.bad.set(false);
        ruin_model_locale_changed(m);
        assert_eq!(ruin_model_flush(m, &mut d), RUIN_OK);
        assert_eq!(ruin_model_set_translator(m, None, std::ptr::null_mut()), RUIN_CHANGED);
        assert_eq!(ruin_model_flush(m, &mut d), RUIN_OK);
        assert_eq!(content(&d, "items"), "items");
        assert_eq!(content(&d, "own"), "Hold 2");
        ruin_model_free(m);
    }
}

#[test]
fn c_model_reports_bad_values_and_binding_errors_without_hiding_valid_bindings() {
    // SAFETY: handles and views are live and exclusively used on this thread.
    unsafe {
        let mut d = RuinDocument::new(Document::from_html(
            "model",
            "<p>{{unknown}}</p><p id='ok'>{{value}}</p><p>{{t('x', value)}}</p>",
        ));
        let m = ruin_model_new(&mut d);
        assert_eq!(ruin_model_set(m, view("value"), text("before")), RUIN_CHANGED);
        assert_eq!(ruin_model_set(m, view("9bad"), number(0.0)), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(
            ruin_model_set(
                m,
                view("value"),
                RuinModelValue {
                    kind: 999,
                    ..number(0.0)
                }
            ),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(ruin_model_bind(m, &mut d, 0), RUIN_ERROR_FORMAT);
        let problems = ruin_model_problems(m);
        assert!(
            utf8(problems, "problems")
                .unwrap()
                .contains("named translation arguments")
        );
        assert_eq!(content(&d, "ok"), "before");
        assert_eq!(ruin_model_set(m, view("value"), text("after")), RUIN_CHANGED);
        assert_eq!(ruin_model_set(m, view("new_name"), number(1.0)), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_STATE);
        assert_eq!(ruin_model_flush(m, &mut d), RUIN_OK);
        assert_eq!(content(&d, "ok"), "after");
        let mut value = number(0.0);
        assert_eq!(ruin_model_get(m, view("value"), &mut value), RUIN_OK);
        assert_eq!(value.kind, RUIN_VALUE_TEXT);
        assert_eq!(utf8(value.text, "value").unwrap(), "after");
        assert_eq!(ruin_model_get(m, view("absent"), &mut value), RUIN_ERROR_RANGE);
        assert_eq!(ruin_model_get(m, view("value"), std::ptr::null_mut()), RUIN_ERROR_NULL);
        assert_eq!(ruin_model_locale_changed(std::ptr::null_mut()), RUIN_ERROR_NULL);
        ruin_model_free(m);
    }
}
