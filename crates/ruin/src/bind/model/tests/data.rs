//! Values whose shape is known only as the program runs, and names given after the page is bound.

use super::*;

fn shop(rows: &[(&str, f64)]) -> Data {
    let row = |&(name, price): &(&str, f64)| Data::map([("name", name.into()), ("price", price.into())]);
    Data::List(rows.iter().map(row).collect())
}

#[test]
fn data_is_a_value_a_record_or_a_list() {
    let mut doc = open(
        "<p>{{gold}} {{hero.name}} {{shop}}</p><ul>{{for item, i in shop}}<li class:low='{{item.price < 5}}'>\
         {{i + 1}}. {{item.name}}: {{item.price * 2}}</li>{{/for}}</ul>{{for tag in tags}}<p>{{tag}}</p>{{/for}}",
    );
    let mut binds = Bindings::new();
    let gold = binds.var(Data::from(3));
    let hero = binds.var(Data::map([("name", "Ada".into())]));
    let items = binds.var(shop(&[("Lamp", 12.0), ("Rope", 3.0)]));
    let tags = binds.var(Data::List(vec!["new".into(), true.into(), 7.into()]));
    let model = Model::new(&binds);
    model
        .data("gold", &gold)
        .data("hero", &hero)
        .data("shop", &items)
        .data("tags", &tags);
    bind(&model, &mut binds, &mut doc);
    assert_fresh(
        &mut doc,
        "<p>3 Ada 2</p><ul><li>1. Lamp: 24</li><li class=low>2. Rope: 6</li></ul><p>new</p><p>true</p><p>7</p>",
    );

    gold.set(4.into());
    hero.update(|h| h.set("name", "Bo".into()));
    items.set(shop(&[("Rope", 9.0)]));
    tags.set(Data::Null);
    binds.flush(&mut doc);
    assert_fresh(&mut doc, "<p>4 Bo 1</p><ul><li>1. Rope: 18</li></ul>");

    items.set(shop(&[("Rope", 9.0)]));
    assert_eq!(binds.flush(&mut doc), 0, "the same list again changes nothing");
}

#[test]
fn a_control_writes_data_and_keeps_its_kind() {
    let mut doc = open("<input id=name value='{{name}}'><input id=level type=range value='{{level}}'>");
    doc.set_event_log(true);
    let mut binds = Bindings::new();
    let (name, level) = (binds.var(Data::from("Ada")), binds.var(Data::from(30)));
    let model = Model::new(&binds);
    model.data("name", &name).data("level", &level);
    bind(&model, &mut binds, &mut doc);
    doc.update(viewport());

    let field = doc.element_by_id("name").unwrap();
    doc.focus(User::FIRST, Some(field), FocusFrom::Script);
    doc.input(User::FIRST, Input::Text("!"));
    binds.take_events(&doc, doc.events());
    assert_eq!(name.peek(), Data::from("Ada!"));

    doc.update(viewport());
    let slider = doc.element_by_id("level").unwrap();
    doc.focus(User::FIRST, Some(slider), FocusFrom::Script);
    let right = Input::Nav {
        key: Key::Right,
        down: true,
        shift: false,
    };
    doc.input(User::FIRST, right);
    binds.take_events(&doc, doc.events());
    assert_eq!(level.peek(), Data::from(31), "a slider writes a number to a number");
}

#[test]
fn a_kind_of_data_markup_cant_use_is_reported() {
    let mut doc = open("<p>{{gold.coins}}</p><p>{{shop.name}}</p>{{for x in gold}}<p></p>{{/for}}<p>{{gold}}</p>");
    let mut binds = Bindings::new();
    let (gold, items) = (binds.var(Data::from(3)), binds.var(shop(&[])));
    let model = Model::new(&binds);
    model.data("gold", &gold).data("shop", &items);
    let root = doc.tree().root();
    let errors = model.bind(&mut binds, &mut doc, root).errors;
    let messages: Vec<&str> = errors.iter().map(|e| e.message.as_str()).collect();
    assert_eq!(messages.len(), 3, "{messages:#?}");
    assert!(messages[0].starts_with("model.html:1:"), "{}", messages[0]);
    assert!(messages[0].contains("no fields"));
    assert!(messages[1].contains("is a list"));
    assert!(messages[2].contains("isn't a list"));
}

#[test]
fn names_given_after_the_page_is_bound_show_when_they_come() {
    let mut doc = open("<p id=m>{{message}}</p><ul>{{for x in xs}}<li>{{x}}</li>{{/for}}</ul>");
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    model.set_accepts_late_names(true);
    bind(&model, &mut binds, &mut doc);
    assert_fresh(&mut doc, "<p id=m></p><ul></ul>");
    let problems = model.take_problems();
    let messages: Vec<&str> = problems.iter().map(|e| e.message.as_str()).collect();
    assert_eq!(messages.len(), 2, "{messages:#?}");
    assert!(messages.iter().any(|m| m.contains("`message`")));
    assert!(messages.iter().all(|m| m.starts_with("model.html:1:")), "{messages:#?}");
    assert!(messages.iter().any(|m| m.contains("`xs`")));
    assert!(model.is_read("message") && model.is_read("xs") && !model.is_read("x"));

    let (message, xs) = (
        binds.var(Data::from("Hi")),
        binds.var(Data::List(vec![1.into(), 2.into()])),
    );
    model.data("message", &message).data("xs", &xs);
    binds.flush(&mut doc);
    assert_fresh(&mut doc, "<p id=m>Hi</p><ul><li>1</li><li>2</li></ul>");
    message.set("Bye".into());
    assert_eq!(binds.flush(&mut doc), 1, "it's bound as any other name");
    assert_eq!(model.take_problems(), []);
}
