//! What a handler of several steps does, and how many a component's events come to.
use super::*;
use crate::{Event, EventKind};
use std::time::{Duration, Instant};

/// Presses the `nth` button, and returns what `log` was given.
fn pressed(rows: &str, nth: usize) -> Vec<String> {
    let mut doc = open(&format!(
        "<template name='x-row' state='n: 1'><button on:activated=\"{{{{n = n + 1; emit('go', item.id + n); n = n * 2; emit('go', item.id + n)}}}}\">\
         {{{{item.name}}}}</button></template><main id='main'>{rows}</main>"
    ));
    let mut binds = Bindings::new();
    let item = |id: i32, name: &str| Data::map([("id", id.into()), ("name", name.into())]);
    let items = binds.var(Data::List(vec![item(1, "Lamp"), item(20, "Rope"), item(300, "Map")]));
    let model = Model::new(&binds);
    model.data("items", &items);
    let said = Rc::new(RefCell::new(Vec::new()));
    let (log, whole) = (said.clone(), said.clone());
    model.handler("log", move |id: i32| log.borrow_mut().push(id.to_string()));
    model.handler("whole", move |item: Data| {
        let name = item.at("name").map(|n| n.shown().to_string());
        whole.borrow_mut().push(name.unwrap_or_default());
    });
    model.function("twice", |id: i32| id * 2);
    let of = items.clone();
    model.handler("take", move |id: i32| {
        let mut left = of.with(Data::clone);
        if let Data::List(rows) = &mut left {
            rows.retain(|r| r.at("id") != Some(&id.into()));
        }
        of.set(left);
    });
    bind(&model, &mut binds, &mut doc);
    let root = doc.tree().root();
    let button = (doc.tree().descendants(root))
        .filter(|&n| doc.tag_name(n) == Some("button"))
        .nth(nth)
        .unwrap();
    binds.take_events(&doc, &[Event::new(User::FIRST, button, EventKind::Activated)]);
    binds.flush(&mut doc);
    assert!(model.take_problems().is_empty());
    said.take()
}

#[test]
fn every_step_is_given_the_record_that_was_pressed() {
    for key in ["", " key item.id"] {
        let list = |steps: &str| {
            format!("{{{{for item, i in items{key}}}}}<button on:activated=\"{{{{{steps}}}}}\">x</button>{{{{/for}}}}")
        };
        let steps = list("take(item.id); log(item.id); log(twice(item.id) + i); whole(item)");
        assert_eq!(pressed(&steps, 0), ["1", "2", "Lamp"]);
        assert_eq!(pressed(&steps, 1), ["20", "41", "Rope"]);
        assert_eq!(pressed(&steps, 2), ["300", "602", "Map"]);
        // A component's own values are as the step before left them.
        let rows = format!(
            "{{{{for item in items{key}}}}}<x-row item='{{{{item}}}}' on:go=\"{{{{take(item.id); log($event); whole(item)}}}}\"/>{{{{/for}}}}"
        );
        assert_eq!(pressed(&rows, 2), ["302", "Map", "304", "Map"]);
        assert_eq!(pressed(&rows, 0), ["3", "Lamp", "5", "Lamp"]);
    }
}

/// `depth` components around a button, each passing its event on `times` times.
fn nested(depth: usize, times: usize) -> String {
    let emits = vec!["emit('go')"; times].join("; ");
    let mut html = String::new();
    for i in 0..depth - 1 {
        let next = i + 1;
        html += &format!("<template name='x-{i}'><x-{next} on:go=\"{{{{{emits}}}}}\"/></template>");
    }
    let last = depth - 1;
    html + &format!(
        "<template name='x-{last}'><button on:activated=\"{{{{emit('go')}}}}\">x</button></template>\
         <main><x-0 on:go='{{{{add()}}}}'/><x-0 on:go='{{{{add()}}}}'/></main>"
    )
}

#[test]
fn events_that_many_components_pass_on_are_counted() {
    let bound = |html: &str| {
        let mut doc = open(html);
        let mut binds = Bindings::new();
        let model = Model::new(&binds);
        let count = Rc::new(Cell::new(0));
        let add = count.clone();
        model.handler("add", move || add.set(add.get() + 1));
        let root = doc.tree().root();
        let errors = model.bind(&mut binds, &mut doc, root).errors;
        binds.flush(&mut doc);
        let root = doc.tree().root();
        let button = doc
            .tree()
            .descendants(root)
            .find(|&n| doc.tag_name(n) == Some("button"));
        if let Some(button) = button {
            binds.take_events(&doc, &[Event::new(User::FIRST, button, EventKind::Activated)]);
        }
        (errors, count.get())
    };
    let (errors, count) = bound(&nested(32, 1));
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(count, 1);
    let (errors, count) = bound(&nested(8, 2));
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(count, 128);
    let started = Instant::now();
    let (errors, count) = bound(&nested(32, 2));
    assert!(started.elapsed() < Duration::from_secs(20));
    assert_eq!(count, 0);
    assert!(
        errors[0].message.contains("pass events on more than 16384 times"),
        "{errors:?}"
    );
    assert!(errors[0].message.contains("on:go at "), "{errors:?}");
}
