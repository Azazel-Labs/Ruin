//! What's typed and picked in a control goes to what it shows: a field, or an item of a list and its fields.
use super::*;
use crate::Change;
use crate::bind::{ToValue, Var};
use crate::document::{Input, KeyEvent};

/// Puts `text` in place of what's in the field `id`, as someone typing does.
pub(super) fn retype(doc: &mut Document, binds: &mut Bindings, id: &str, text: &str) {
    doc.update(viewport());
    let field = doc.element_by_id(id).unwrap_or_else(|| panic!("no {id}"));
    doc.focus(User::FIRST, Some(field), FocusFrom::Script);
    let mut all = KeyEvent::down("a", "KeyA");
    all.mods.ctrl = true;
    doc.input(User::FIRST, Input::Key(all));
    doc.input(User::FIRST, Input::Text(text));
    binds.take_events(doc, doc.events());
    binds.flush(doc);
}

/// Presses the check box or radio button `id`.
fn check(doc: &mut Document, binds: &mut Bindings, id: &str) {
    doc.update(viewport());
    doc.focus(User::FIRST, doc.element_by_id(id), FocusFrom::Script);
    doc.input(User::FIRST, Input::Key(KeyEvent::down(" ", "Space")));
    doc.input(User::FIRST, Input::Key(KeyEvent::up(" ", "Space")));
    binds.take_events(doc, doc.events());
    binds.flush(doc);
}

fn stack(name: &str, count: f64) -> Data {
    Data::map([
        ("name", Data::from(name)),
        ("count", Data::Num(count)),
        ("on", Data::Bool(false)),
    ])
}

/// A page over `items`, and what was wrong with it.
fn page(markup: &str, items: Data) -> (Document, Bindings, Model, Var<Data>) {
    let mut doc = open(markup);
    doc.set_event_log(true);
    let mut binds = Bindings::new();
    let items = binds.var(items);
    let model = Model::new(&binds);
    model.data("items", &items);
    bind(&model, &mut binds, &mut doc);
    (doc, binds, model, items)
}

fn at(items: &Var<Data>, path: &str) -> String {
    items.peek().at(path).map(|d| d.shown().to_string()).unwrap_or_default()
}

fn words(doc: &mut Document, id: &str) -> String {
    let node = doc.element_by_id(id).unwrap();
    doc.text_content(node)
}

#[test]
fn a_field_of_a_lists_item_is_written() {
    for key in ["", " key item.name"] {
        let (mut doc, mut binds, model, items) = page(
            &format!(
                "{{{{for item, i in items{key}}}}}<p id='p{{{{i}}}}'>{{{{item.name}}}} {{{{item.count}}}} {{{{item.on}}}}</p>\
                 <input id='c{{{{i}}}}' value='{{{{item.count}}}}'><input id='o{{{{i}}}}' type=checkbox checked='{{{{item.on}}}}'>{{{{/for}}}}"
            ),
            Data::List(vec![stack("Rope", 1.0), stack("Lamp", 2.0)]),
        );
        retype(&mut doc, &mut binds, "c1", "7");
        assert_eq!(
            (at(&items, "0.count"), at(&items, "1.count")),
            ("1".into(), "7".into()),
            "{key}"
        );
        assert!(
            matches!(items.peek().at("1.count"), Some(Data::Num(_))),
            "it's still a number"
        );
        assert_eq!(words(&mut doc, "p1"), "Lamp 7 false", "{key}");
        // What isn't a number leaves it.
        retype(&mut doc, &mut binds, "c1", "x");
        assert_eq!(at(&items, "1.count"), "7", "{key}");
        check(&mut doc, &mut binds, "o0");
        assert_eq!(
            (at(&items, "0.on"), at(&items, "1.on")),
            ("true".into(), "false".into()),
            "{key}"
        );
        assert_eq!(words(&mut doc, "p0"), "Rope 1 true", "{key}");
        assert!(model.take_problems().is_empty());
    }
}

/// Two items that are the same are still two.
/// The number is what has been typed of it so far, and the field keeps every character.
#[test]
fn a_number_stays_as_its_typed() {
    let (mut doc, mut binds, _model, items) = page(
        "{{for item in items}}<input id=\"{{item.name}}\" value=\"{{item.count}}\">{{/for}}",
        Data::List(vec![stack("lamp", 2.0), stack("map", 1.0)]),
    );
    for (typed, count) in [
        ("1.", "1"),
        ("1.50", "1.5"),
        ("-", "1.5"),
        ("", "1.5"),
        ("-3", "-3"),
        ("-3.0", "-3"),
    ] {
        retype(&mut doc, &mut binds, "lamp", typed);
        let lamp = doc.element_by_id("lamp").unwrap();
        assert_eq!((doc.value(lamp), at(&items, "0.count").as_str()), (Some(typed), count));
    }
    // What the program makes of it is shown.
    items.update(|d| _ = d.at_mut("0").unwrap().set("count", Data::Num(8.0)));
    binds.flush(&mut doc);
    let lamp = doc.element_by_id("lamp").unwrap();
    assert_eq!(doc.value(lamp), Some("8"));
}

#[test]
fn an_item_that_is_a_value_is_written_and_so_is_its_twin_by_itself() {
    let (mut doc, mut binds, model, items) = page(
        "{{for item, i in items}}<input id='c{{i}}' value='{{item}}'>{{/for}}",
        Data::List(vec!["a".into(), "a".into(), "a".into()]),
    );
    retype(&mut doc, &mut binds, "c1", "b");
    retype(&mut doc, &mut binds, "c1", "bc");
    assert_eq!(items.peek(), Data::List(vec!["a".into(), "bc".into(), "a".into()]));
    assert!(model.take_problems().is_empty());
}

#[test]
fn a_list_in_a_list_is_written_where_it_is() {
    let bag = |name: &str, of: Vec<Data>| Data::map([("name", Data::from(name)), ("of", Data::List(of))]);
    let (mut doc, mut binds, model, items) = page(
        "{{for bag, b in items}}{{for item, i in bag.of}}<input id='c{{b}}{{i}}' value='{{item.count}}'>\
         <input id='n{{b}}{{i}}' value='{{bag.name}}'>{{/for}}{{/for}}",
        Data::List(vec![
            bag("one", vec![stack("Rope", 1.0)]),
            bag("two", vec![stack("Lamp", 2.0), stack("Oil", 3.0)]),
        ]),
    );
    retype(&mut doc, &mut binds, "c11", "9");
    assert_eq!(at(&items, "1.of.1.count"), "9");
    retype(&mut doc, &mut binds, "n11", "big");
    assert_eq!(
        (at(&items, "1.name"), at(&items, "0.name")),
        ("big".into(), "one".into())
    );
    assert_eq!(doc.value(doc.element_by_id("n10").unwrap()), Some("big"));
    assert!(model.take_problems().is_empty());
}

#[test]
fn a_field_of_a_record_is_written_and_one_it_lacked_is_added() {
    let (mut doc, mut binds, model, items) = page(
        "<input id=a value='{{items.sound.volume}}'><input id=b value='{{items.note ?? \"\"}}'><p id=p>{{items.sound.volume}}</p>",
        Data::map([("sound", Data::map([("volume", Data::Num(5.0))]))]),
    );
    retype(&mut doc, &mut binds, "a", "8");
    assert_eq!(at(&items, "sound.volume"), "8");
    assert_eq!(words(&mut doc, "p"), "8");
    assert!(model.take_problems().is_empty());
}

/// Picking one of a group writes what the others show too.
#[test]
fn radio_buttons_of_a_list_write_their_own_items() {
    let (mut doc, mut binds, _, items) = page(
        "{{for item, i in items}}<input id='r{{i}}' type=radio name=g checked='{{item.on}}'>{{/for}}",
        Data::List(vec![stack("Rope", 1.0), stack("Lamp", 2.0)]),
    );
    check(&mut doc, &mut binds, "r0");
    assert_eq!(
        (at(&items, "0.on"), at(&items, "1.on")),
        ("true".into(), "false".into())
    );
    check(&mut doc, &mut binds, "r1");
    assert_eq!(
        (at(&items, "0.on"), at(&items, "1.on")),
        ("false".into(), "true".into())
    );
}

/// A handler for what's done to the control says what happens to it, as it did before items were written.
#[test]
fn a_handler_that_hears_the_control_writes_it_itself() {
    for markup in [
        "{{for item, i in items}}<input id='c{{i}}' value='{{item.count}}' on:edited='{{heard(i)}}'>{{/for}}",
        "<div on:edited='{{heard(1)}}'>{{for item, i in items}}<input id='c{{i}}' value='{{item.count}}'>{{/for}}</div>",
    ] {
        let mut doc = open(markup);
        doc.set_event_log(true);
        let mut binds = Bindings::new();
        let items = binds.var(Data::List(vec![stack("Rope", 1.0), stack("Lamp", 2.0)]));
        let model = Model::new(&binds);
        let heard = Rc::new(Cell::new(0));
        let count = heard.clone();
        model.data("items", &items);
        model.handler("heard", move |_: f64| count.set(count.get() + 1));
        bind(&model, &mut binds, &mut doc);
        retype(&mut doc, &mut binds, "c1", "7");
        assert!(heard.get() > 0, "{markup}");
        assert_eq!(at(&items, "1.count"), "2", "{markup}");
    }
}

/// A row that's picked by a press, or a field that Enter submits, is typed in all the same: only `on:edited` takes that over.
#[test]
fn a_handler_for_a_press_leaves_what_is_typed_to_the_page() {
    for markup in [
        "{{for item, i in items}}<div on:activated='{{heard(i)}}'><input id='c{{i}}' value='{{item.count}}'></div>{{/for}}",
        "{{for item, i in items}}<input id='c{{i}}' value='{{item.count}}' on:activated='{{heard(i)}}'>{{/for}}",
        "{{for item, i in items}}<input id='c{{i}}' value='{{item.count}}' on:submitted='{{heard(i)}}'>{{/for}}",
        "<form on:submitted='{{heard(1)}}'>{{for item, i in items}}<input id='c{{i}}' value='{{item.count}}'>{{/for}}</form>",
    ] {
        let mut doc = open(markup);
        doc.set_event_log(true);
        let mut binds = Bindings::new();
        let items = binds.var(Data::List(vec![stack("Rope", 1.0), stack("Lamp", 2.0)]));
        let model = Model::new(&binds);
        model.data("items", &items);
        model.handler("heard", |_: f64| {});
        bind(&model, &mut binds, &mut doc);
        retype(&mut doc, &mut binds, "c1", "7");
        assert_eq!(
            (at(&items, "0.count"), at(&items, "1.count")),
            ("1".into(), "7".into()),
            "{markup}"
        );
    }
}

/// A press of a check box is an edit of it, so a handler for presses around it takes nothing over.
#[test]
fn a_check_box_in_a_row_that_is_pressed_is_written_once() {
    for around in ["div", "label"] {
        let mut doc = open(&format!(
            "{{{{for item in items key item.name}}}}<{around} on:activated='{{{{pick(item)}}}}'>\
             <input id='{{{{item.name}}}}' type=checkbox checked='{{{{item.on}}}}'></{around}>{{{{/for}}}}"
        ));
        doc.set_event_log(true);
        let mut binds = Bindings::new();
        let items = binds.var(Data::List(vec![stack("Rope", 1.0), stack("Lamp", 2.0)]));
        let model = Model::new(&binds);
        model.data("items", &items).handler("pick", |_: Data| {});
        bind(&model, &mut binds, &mut doc);
        check(&mut doc, &mut binds, "Lamp");
        assert_eq!(
            (at(&items, "0.on"), at(&items, "1.on")),
            ("false".into(), "true".into())
        );
        check(&mut doc, &mut binds, "Lamp");
        assert_eq!(at(&items, "1.on"), "false");
    }
}

/// A component's control writes its caller's item through `bind:`, and the component's own list by itself.
#[test]
fn a_component_writes_an_item_of_its_callers_list() {
    let (mut doc, mut binds, model, items) = page(
        "<template name='x-count'><input id='{{field}}' value='{{value}}'></template>\
         {{for item, i in items}}<x-count field='c{{i}}' bind:value='{{item.count}}'/>{{/for}}",
        Data::List(vec![stack("Rope", 1.0), stack("Lamp", 2.0)]),
    );
    retype(&mut doc, &mut binds, "c1", "7");
    assert_eq!((at(&items, "0.count"), at(&items, "1.count")), ("1".into(), "7".into()));
    assert!(model.take_problems().is_empty());
    let mut doc = open(
        "<template name='x-count'><input value='{{value}}'></template>\
         {{for item, i in items}}<x-count bind:value='{{i}}'/>{{/for}}",
    );
    let binds = &mut Bindings::new();
    let model = Model::new(binds);
    model.data("items", &items);
    let root = doc.tree().root();
    model.bind(binds, &mut doc, root);
    let told = model.take_problems();
    assert!(told[0].message.contains("it's the number of the row"), "{told:?}");
}

#[test]
fn a_components_own_list_is_written() {
    let mut doc = open(
        "<template name='x-tags' state='tags: [{name: \"a\"}, {name: \"b\"}]'>{{for tag, i in tags}}<input id='t{{i}}' value='{{tag.name}}'>{{/for}}\
         <p id=p>{{for tag in tags}}{{tag.name}},{{/for}}</p></template><x-tags/>",
    );
    doc.set_event_log(true);
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    bind(&model, &mut binds, &mut doc);
    retype(&mut doc, &mut binds, "t1", "z");
    assert_eq!(words(&mut doc, "p"), "a,z,");
    assert!(model.take_problems().is_empty());
}

struct Stack {
    count: i32,
}

impl Record for Stack {
    fn field(&self, name: &str) -> Option<Value> {
        (name == "count").then(|| self.count.to_value())
    }
    fn take(&mut self, name: Option<&str>, value: &Value) -> Change {
        match name {
            Some("count") => self.count.take(None, value),
            _ => Change::Failed(ruin_css::SetError::NotTaken),
        }
    }
}

/// One whose type doesn't say how a control writes it.
struct Fixed(i32);

impl Record for Fixed {
    fn field(&self, name: &str) -> Option<Value> {
        (name == "count").then(|| self.0.to_value())
    }
}

#[test]
fn a_programs_own_records_say_how_theyre_written() {
    let mut doc = open(
        "{{for item, i in stacks}}<input id='c{{i}}' value='{{item.count}}'>{{/for}}\
         {{for item in fixed}}<input id='f' value='{{item.count}}'>{{/for}}\
         {{for n, i in numbers}}<input id='n{{i}}' value='{{n}}'>{{/for}}",
    );
    doc.set_event_log(true);
    let mut binds = Bindings::new();
    let stacks = binds.var(vec![Stack { count: 1 }, Stack { count: 2 }]);
    let (fixed, numbers) = (binds.var(vec![Fixed(3)]), binds.var(vec![4, 5]));
    let model = Model::new(&binds);
    model
        .list("stacks", &stacks)
        .list("fixed", &fixed)
        .list("numbers", &numbers);
    bind(&model, &mut binds, &mut doc);
    retype(&mut doc, &mut binds, "c1", "7");
    assert_eq!(stacks.with(|s| (s[0].count, s[1].count)), (1, 7));
    retype(&mut doc, &mut binds, "n0", "8");
    assert_eq!(numbers.peek(), [8, 5]);
    assert!(model.take_problems().is_empty());
    retype(&mut doc, &mut binds, "f", "9");
    assert_eq!(fixed.with(|f| f[0].0), 3);
    let told = model.take_problems();
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(
        told[0].message.ends_with(
            "`{{item.count}}`: what's typed or picked here can't be written back: write `Record::take` for what's in \
         `fixed`, or take it with `on:edited`"
        ),
        "{told:?}"
    );
}
