//! Functions of the app's own in expressions, and handlers named by `data-on-EVENT`.

use super::*;
use crate::Submit;

/// What was called, in order.
type Log = Rc<RefCell<Vec<String>>>;

fn taken(log: &Log) -> Vec<String> {
    log.take()
}

fn item(name: &str, price: f64) -> Data {
    Data::map([("name", name.into()), ("price", price.into())])
}

/// Presses the element with this `id`.
fn press(doc: &mut Document, id: &str) {
    let node = doc.element_by_id(id);
    doc.focus(User::FIRST, node, FocusFrom::Keyboard);
    for down in [true, false] {
        let key = Input::Nav {
            key: Key::Enter,
            down,
            shift: false,
        };
        doc.input(User::FIRST, key);
    }
    // No focus ring: the frames are compared with a page nobody pressed.
    doc.focus(User::FIRST, None, FocusFrom::Script);
}

/// Presses the element with this `id`, and gives the page's bindings the events.
pub(super) fn activate(doc: &mut Document, binds: &mut Bindings, id: &str) {
    doc.update(viewport());
    press(doc, id);
    binds.take_events(doc, doc.events());
    binds.flush(doc);
}

#[test]
fn a_function_is_called_only_when_its_answer_can_differ() {
    let mut doc = open("<p data-class-low='poor(gold)'>{{money(gold)}} {{name}}, {{money(gold * 2)}}</p>");
    let mut binds = Bindings::new();
    let (gold, name, sign) = (binds.var(30u32), binds.var("Ada".to_owned()), binds.var("g".to_owned()));
    let model = Model::new(&binds);
    let log = Log::default();
    let (heard, unit) = (log.clone(), sign.clone());
    model.value("gold", &gold).value("name", &name);
    model.function("money", move |n: u32| {
        heard.borrow_mut().push(format!("money {n}"));
        format!("{n}{}", unit.get())
    });
    model.function("poor", |n: f64| n < 10.0);
    bind(&model, &mut binds, &mut doc);
    assert_fresh(&mut doc, "<p>30g Ada, 60g</p>");
    assert_eq!(taken(&log), ["money 30", "money 60"], "once for each place");

    name.set("Bo".into());
    binds.flush(&mut doc);
    assert_fresh(&mut doc, "<p>30g Bo, 60g</p>");
    assert_eq!(
        taken(&log),
        [""; 0],
        "the text ran again, and its functions had answered this"
    );

    gold.set(5);
    binds.flush(&mut doc);
    assert_fresh(&mut doc, "<p class=low>5g Bo, 10g</p>");
    assert_eq!(taken(&log), ["money 5", "money 10"]);

    // What a function reads of the model's values counts too, and still does after an answer was kept.
    for unit in ["s", "c"] {
        name.update(|n| n.push('!'));
        binds.flush(&mut doc);
        assert_eq!(taken(&log), [""; 0]);
        sign.set(unit.into());
        binds.flush(&mut doc);
        assert_eq!(taken(&log), ["money 5", "money 10"]);
    }
    assert_fresh(&mut doc, "<p class=low>5c Bo!!, 10c</p>");

    model.function_changed("money");
    assert!(binds.is_dirty());
    binds.flush(&mut doc);
    assert_eq!(taken(&log), ["money 5", "money 10"]);

    model.function("money", |n: u32| n + 1);
    binds.flush(&mut doc);
    assert_fresh(&mut doc, "<p class=low>6 Bo!!, 11</p>");
}

#[test]
fn a_list_calls_a_function_for_the_rows_that_changed() {
    let mut doc =
        open("<ul><li data-for='item in shop'>{{item.name}} {{tag(item.price)}}</li></ul><p>{{total(shop)}}</p>");
    let mut binds = Bindings::new();
    let shop = binds.var(Data::List(vec![item("Lamp", 12.0), item("Rope", 3.0)]));
    let model = Model::new(&binds);
    let log = Log::default();
    let heard = log.clone();
    model.data("shop", &shop);
    model.function("tag", move |price: f64| {
        heard.borrow_mut().push(price.to_string());
        if price < 5.0 { "cheap" } else { "dear" }
    });
    // A list or a record that's data is given whole.
    model.function("total", |items: Data| {
        let Data::List(items) = items else { return 0.0 };
        let price = |i: &Data| {
            i.get("price")
                .map_or(0.0, |p| if let Data::Num(n) = p { *n } else { 0.0 })
        };
        items.iter().map(price).sum()
    });
    bind(&model, &mut binds, &mut doc);
    assert_fresh(&mut doc, "<ul><li>Lamp dear</li><li>Rope cheap</li></ul><p>15</p>");
    assert_eq!(taken(&log), ["12", "3"]);

    shop.set(Data::List(vec![
        item("Oil", 12.0),
        item("Rope", 4.0),
        item("Map", 40.0),
    ]));
    binds.flush(&mut doc);
    assert_fresh(
        &mut doc,
        "<ul><li>Oil dear</li><li>Rope cheap</li><li>Map dear</li></ul><p>56</p>",
    );
    assert_eq!(taken(&log), ["4", "40"], "the first row's price is what it was");
}

#[test]
fn what_is_wrong_with_a_call_is_a_problem_with_its_place() {
    let mut doc = Document::from_html(
        "hud.html",
        "<p>{{nothing(1)}}</p>\n<p>{{money()}}</p>\n<button data-on-activated='nobody()'></button>\n\
         <button data-on-clicked='buy(1)'></button>\n<button data-on-press='1 + 1'></button>\n\
         <button data-on-press='buy(gold, 2)'></button>\n<p id=ok>{{money(name)}}!</p>",
    );
    let mut binds = Bindings::new();
    let name = binds.var("Ada".to_owned());
    let model = Model::new(&binds);
    model.value("name", &name);
    model.function("money", |n: f64| if n < 0.0 { Err("less than none") } else { Ok(n) });
    model.handler("buy", |_: f64| ());
    let root = doc.tree().root();
    let bound = model.bind(&mut binds, &mut doc, root);
    let errors: Vec<String> = bound.errors.iter().map(|e| e.message.clone()).collect();
    for (error, (place, says)) in errors.iter().zip([
        ("hud.html:1:4: ", "no function `nothing`"),
        ("hud.html:2:4: ", "`money` takes 1 argument, not 0"),
        ("hud.html:3:1: ", "no handler `nobody`"),
        ("hud.html:4:1: ", "no event `clicked`"),
        ("hud.html:5:1: ", "as in `buy(item.id)`"),
        ("hud.html:6:1: ", "`buy` takes 1 argument, not 2"),
    ]) {
        assert!(error.starts_with(place) && error.contains(says), "{error}");
    }
    assert_eq!(errors.len(), 6, "{errors:?}");

    // The page is there with what isn't wrong.
    let shown = |doc: &Document| {
        let p = doc.element_by_id("ok").unwrap();
        doc.tree()
            .descendants(p)
            .filter_map(|n| doc.tree().get(n)?.text())
            .collect::<String>()
    };
    let told = || {
        let problems = model.take_problems();
        problems.into_iter().map(|p| p.message).collect::<Vec<_>>()
    };
    assert_eq!(shown(&doc), "!");
    assert_eq!(
        told(),
        ["hud.html:7:10: `money` failed: argument 1 is the text `Ada`, which isn't a f64"]
    );
    name.set("-1".into());
    binds.flush(&mut doc);
    assert_eq!(told(), ["hud.html:7:10: `money` failed: less than none"]);
    name.set("7".into());
    binds.flush(&mut doc);
    assert_eq!((shown(&doc).as_str(), told().len()), ("7!", 0));
}

#[test]
fn functions_can_come_after_the_page_is_bound() {
    let mut doc = open("<p>{{money(3)}}</p><button id=b data-on-activated='buy(3)'>Buy</button>");
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    model.set_accepts_late_names(true);
    bind(&model, &mut binds, &mut doc);
    let told = || model.take_problems().len();
    assert_eq!(told(), 1, "a function is missed at once");
    activate(&mut doc, &mut binds, "b");
    assert_eq!(told(), 1, "and a handler once it's called");

    let log = Log::default();
    let heard = log.clone();
    model.function_with("money", None, |args| Ok(Value::from(format!("{} given", args.len()))));
    model.handler_with("buy", Some(1), move |args| {
        heard.borrow_mut().push(format!("{args:?}"));
        Ok(())
    });
    binds.flush(&mut doc);
    assert_fresh(&mut doc, "<p>1 given</p><button id=b>Buy</button>");
    activate(&mut doc, &mut binds, "b");
    assert_eq!((taken(&log), told()), (vec!["[Num(3.0)]".into()], 0));

    assert!(Model::is_function_name("buy") && !Model::is_function_name("round") && !Model::is_function_name("a b"));
}

#[test]
fn an_event_calls_the_handler_its_element_names() {
    let html = "<p>{{gold}}</p><div data-on-activated=\"note('list')\"><p data-for='item, i in shop'>{{item.name}}\
                <button id=buy data-on-activated='buy(i, item, item.price * 1)'>Buy</button></p></div>\
                <button id=other>Other</button>";
    let mut doc = open(html);
    let mut binds = Bindings::new();
    let gold = binds.var(50.0);
    let shop = binds.var(Data::List(vec![item("Lamp", 12.0), item("Rope", 3.0)]));
    let model = Model::new(&binds);
    let log = Log::default();
    model.value("gold", &gold).data("shop", &shop);
    let (heard, mine, all) = (log.clone(), gold.clone(), shop.clone());
    model.handler("buy", move |i: usize, item: Data, price: f64| {
        let Some(Data::Str(name)) = item.get("name") else {
            return Err("a nameless thing");
        };
        heard.borrow_mut().push(format!("buy {i} {name}"));
        mine.update(|g| *g -= price);
        all.update(|all| {
            if let Data::List(all) = all {
                all.remove(i);
            }
        });
        Ok(())
    });
    let heard = log.clone();
    model.handler("note", move |what: String| heard.borrow_mut().push(what));
    bind(&model, &mut binds, &mut doc);

    // The rows' buttons have one id: the first is the lamp's.
    activate(&mut doc, &mut binds, "buy");
    assert_eq!(
        taken(&log),
        ["buy 0 Lamp", "list"],
        "the button's own first, then what it's in"
    );
    assert_eq!(
        (gold.get(), shop.with(|s| format!("{s:?}").contains("Lamp"))),
        (38.0, false)
    );
    let button = "<button id=buy>Buy</button>";
    assert_fresh(
        &mut doc,
        &format!("<p>38</p><div><p>Rope{button}</p></div><button id=other>Other</button>"),
    );
    activate(&mut doc, &mut binds, "other");
    assert_eq!(taken(&log), [""; 0]);

    // The row that was the lamp's is the rope's now.
    activate(&mut doc, &mut binds, "buy");
    assert_eq!(taken(&log), ["buy 0 Rope", "list"]);
    assert_eq!(gold.get(), 35.0);
}

#[test]
fn a_handler_has_what_was_typed_before_it() {
    let mut doc = open("<input id=name data-value=name><button id=add data-on-activated='add(name)'>Add</button>");
    let mut binds = Bindings::new();
    let name = binds.var(String::new());
    let model = Model::new(&binds);
    let log = Log::default();
    let (heard, mine) = (log.clone(), name.clone());
    model.value("name", &name);
    model.handler("add", move |what: String| {
        heard.borrow_mut().push(what);
        mine.set(String::new());
    });
    // Binding turned the event log on.
    bind(&model, &mut binds, &mut doc);
    doc.update(viewport());
    let field = doc.element_by_id("name").unwrap();
    doc.focus(User::FIRST, Some(field), FocusFrom::Script);
    doc.input(User::FIRST, Input::Text("Lamp"));
    press(&mut doc, "add");
    binds.take_events(&doc, doc.events());
    binds.flush(&mut doc);
    assert_eq!((taken(&log), doc.value(field)), (vec!["Lamp".into()], Some("")));
}

/// A console has no keys: its own keyboard hands over the whole text, and may submit it.
#[test]
fn what_a_consoles_keyboard_hands_over_is_the_programs() {
    let mut doc = open("<input id=name data-value=name data-on-submitted='add(name)'>");
    let mut binds = Bindings::new();
    let name = binds.var(String::new());
    let model = Model::new(&binds);
    let log = Log::default();
    let heard = log.clone();
    model.value("name", &name);
    model.handler("add", move |what: String| heard.borrow_mut().push(what));
    bind(&model, &mut binds, &mut doc);
    doc.update(viewport());
    let field = doc.element_by_id("name").unwrap();
    doc.focus(User::FIRST, Some(field), FocusFrom::Script);

    doc.commit_text(User::FIRST, "Lamp", Submit::No);
    binds.take_events(&doc, doc.events());
    assert_eq!((name.peek(), taken(&log)), ("Lamp".to_owned(), vec![]));
    binds.flush(&mut doc);
    doc.update(viewport());
    doc.commit_text(User::FIRST, "Rope", Submit::Yes);
    binds.take_events(&doc, doc.events());
    assert_eq!((name.peek(), taken(&log)), ("Rope".to_owned(), vec!["Rope".into()]));
}

#[test]
fn values_named_after_the_page_is_bound_are_found_everywhere() {
    let mut doc = open(
        "<p>{{late}} {{who.name}} {{rows}}</p>\
         <div data-for='late, i in rows'>{{i}} {{late}} {{who.name}}\
         <button data-attr-id=\"'b' + i\" data-on-activated='pick(late, i, who, rows)'>Pick</button></div>",
    );
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    model.set_accepts_late_names(true);
    let log = Log::default();
    let heard = log.clone();
    model.handler_with("pick", None, move |args| {
        heard.borrow_mut().push(format!("{args:?}"));
        Ok(())
    });
    bind(&model, &mut binds, &mut doc);
    let names = format!("{model:?}");
    assert!(
        !names.contains("late") && !model.has("late"),
        "a name that's only read isn't there: {names}"
    );

    let (late, rows) = (binds.var(2), binds.var(Data::List(vec!["a".into(), "b".into()])));
    let who = binds.var(item("Ada", 1.0));
    model.value("late", &late).data("rows", &rows).data("who", &who);
    binds.flush(&mut doc);
    let page = |late: &str| {
        let row = |i: u32, name: &str| format!("<div>{i} {name} Ada<button id=b{i}>Pick</button></div>");
        format!("<p>{late} Ada 2</p>{}{}", row(0, "a"), row(1, "b"))
    };
    // In a list, a row's own name hides the page's.
    assert_fresh(&mut doc, &page("2"));
    activate(&mut doc, &mut binds, "b1");
    let given = format!("{:?}", [Data::from("b"), 1.into(), item("Ada", 1.0), rows.get()]);
    assert_eq!(taken(&log), [given]);

    // The name is another value's from now on.
    let other = binds.var(5);
    model.value("late", &other);
    late.set(3);
    binds.flush(&mut doc);
    assert_fresh(&mut doc, &page("5"));
}
