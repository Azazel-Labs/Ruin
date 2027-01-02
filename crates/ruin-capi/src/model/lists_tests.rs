//! Lists and records given from C.

use super::tests::{content, number, text, view};
use super::*;
use crate::ffi::{RUIN_CHANGE_FAILED, RUIN_CHANGED, RuinStr, ruin_last_status};
use crate::ffi::{RUIN_ERROR_NULL, RUIN_ERROR_RANGE};
use crate::model_lists::*;
use ruin::{Document, Viewport};

fn boolean(on: bool) -> RuinModelValue {
    RuinModelValue {
        kind: RUIN_VALUE_BOOL,
        boolean: on,
        ..number(0.0)
    }
}

/// The page's live frame is the one drawn from nothing.
fn assert_fresh(d: &mut RuinDocument) {
    let viewport = Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    };
    d.doc.update(viewport);
    let live = d.doc.current().unwrap().display_list.clone();
    assert_eq!(live, d.doc.frame(viewport).display_list);
}

#[test]
fn a_list_of_records_fills_data_for_and_follows_changes() {
    // SAFETY: all handles and views stay live on this thread, and each pointer is used exclusively.
    unsafe {
        let mut d = RuinDocument::new(Document::from_html(
            "tasks",
            "<ul id=list>{{for task, i in tasks}}<li class:done='{{task.done}}'>{{i + 1}}. {{task.title}};</li>{{/for}}\
             </ul><p id=count>{{tasks}} for {{hero.name}}</p><p id=tags>{{for t in tags}}<b>{{t}},</b>{{/for}}</p>",
        ));
        let m = ruin_model_new(&mut d);
        let fields = [view("title"), view("done")];
        let set = |rows: &[(&str, bool)]| {
            let values: Vec<_> = rows.iter().flat_map(|&(t, d)| [text(t), boolean(d)]).collect();
            ruin_model_set_list(m, view("tasks"), fields.as_ptr(), 2, values.as_ptr(), rows.len())
        };
        assert_eq!(set(&[("Wash", false), ("Cook", true)]), RUIN_CHANGED);
        let hero = [text("Ada")];
        assert_eq!(
            ruin_model_set_record(m, view("hero"), [view("name")].as_ptr(), hero.as_ptr(), 1),
            RUIN_CHANGED
        );
        let tags = [text("a"), number(2.0)];
        assert_eq!(
            ruin_model_set_list(m, view("tags"), std::ptr::null(), 0, tags.as_ptr(), 2),
            RUIN_CHANGED
        );
        assert_eq!(ruin_model_bind(m, &mut d, 0), RUIN_OK);
        assert_eq!(content(&d, "list"), "1. Wash;2. Cook;");
        assert_eq!(content(&d, "count"), "2 for Ada");
        assert_eq!(content(&d, "tags"), "a,2,");
        assert_fresh(&mut d);

        assert_eq!(set(&[("Wash", true), ("Cook", true), ("Eat", false)]), RUIN_CHANGED);
        assert_eq!(
            ruin_model_set_list_value(m, view("tags"), 0, RuinStr::EMPTY, text("z")),
            RUIN_CHANGED
        );
        assert_eq!(ruin_model_flush(m, &mut d), RUIN_OK);
        assert_eq!(content(&d, "list"), "1. Wash;2. Cook;3. Eat;");
        assert_eq!(content(&d, "tags"), "z,2,");
        assert_fresh(&mut d);

        assert_eq!(
            ruin_model_set_list_value(m, view("tasks"), 2, view("title"), text("Rest")),
            RUIN_CHANGED
        );
        assert_eq!(ruin_model_flush(m, &mut d), RUIN_OK);
        assert_eq!(content(&d, "list"), "1. Wash;2. Cook;3. Rest;");
        let mut out = number(0.0);
        assert_eq!(
            ruin_model_get_list_value(m, view("tasks"), 2, view("title"), &mut out),
            RUIN_OK
        );
        assert_eq!(utf8(out.text, "title").unwrap(), "Rest");
        assert_eq!(ruin_model_list_len(m, view("tasks")), 3);

        assert_eq!(set(&[]), RUIN_CHANGED);
        assert_eq!(ruin_model_flush(m, &mut d), RUIN_OK);
        assert_eq!(content(&d, "list"), "");
        assert_eq!(content(&d, "count"), "0 for Ada");
        assert_fresh(&mut d);
        ruin_model_free(m);
    }
}

#[test]
fn what_a_list_cant_take_is_an_error_and_changes_nothing() {
    // SAFETY: handles and views are live and exclusively used on this thread.
    unsafe {
        let mut d = RuinDocument::new(Document::from_html("p", "{{for x in xs}}<p id=p>{{x.a}}</p>{{/for}}"));
        let m = ruin_model_new(&mut d);
        let (a, twice) = ([view("a")], [view("a"), view("a")]);
        let values = [number(1.0), number(2.0)];
        let null = std::ptr::null_mut::<RuinModel>();
        let (xs, v) = (view("xs"), values.as_ptr());
        assert_eq!(ruin_model_set_list(null, xs, a.as_ptr(), 1, v, 2), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
        assert_eq!(
            ruin_model_set_list(m, xs, a.as_ptr(), 1, std::ptr::null(), 2),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
        assert_eq!(ruin_model_set_list(m, xs, twice.as_ptr(), 2, v, 1), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(
            ruin_model_set_list(m, xs, a.as_ptr(), 1, v, usize::MAX),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(
            ruin_model_set_list(m, view("no-name"), a.as_ptr(), 1, v, 2),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(ruin_model_set(m, view("n"), number(1.0)), RUIN_CHANGED);
        assert_eq!(
            ruin_model_set_list(m, view("n"), a.as_ptr(), 1, v, 2),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_STATE);
        assert_eq!(ruin_model_set_list(m, xs, a.as_ptr(), 1, v, 2), RUIN_CHANGED);
        assert_eq!(ruin_model_set(m, xs, number(1.0)), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_STATE);
        assert_eq!(ruin_model_set_record(m, xs, a.as_ptr(), v, 1), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_STATE);
        let one = number(1.0);
        assert_eq!(ruin_model_set_list_value(m, xs, 2, a[0], one), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(ruin_model_set_list_value(m, xs, 0, view("b"), one), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(
            ruin_model_set_list_value(m, xs, 0, RuinStr::EMPTY, one),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(ruin_model_bind(m, &mut d, 0), RUIN_OK);
        assert_eq!(
            ruin_model_set_list(m, view("late"), a.as_ptr(), 1, v, 2),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_STATE);
        ruin_model_free(m);
    }
}
