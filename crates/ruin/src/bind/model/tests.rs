use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::document::{Button, Document, FocusFrom, Input, Key, Pointer, User, Viewport};

use super::expr::{self, Expr};
use super::{Data, Model, Record, Translation, Value};
use crate::bind::Bindings;

fn viewport() -> Viewport {
    Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    }
}

const STYLE: &str = "<style>.low { color: red } .done { text-decoration: line-through }</style>";

/// The live frame is the frame a page built from nothing with `html` draws.
fn assert_fresh(doc: &mut Document, html: &str) {
    doc.update(viewport());
    let live = doc.current().expect("a frame").display_list.clone();
    let fresh = Document::from_html("model.html", &format!("{STYLE}{html}"))
        .frame(viewport())
        .display_list;
    if live != fresh {
        let mut out = String::new();
        dump(doc, doc.tree().root(), &mut out);
        let at = live.cmds.iter().zip(&fresh.cmds).position(|(a, b)| a != b);
        let cmd = |l: &crate::document::DisplayList| at.and_then(|i| l.cmds.get(i)).map(|c| format!("{c:?}"));
        panic!(
            "the live frame isn't the fresh one (command {at:?}: {:?} vs {:?}; {} vs {} commands); the page is
{out}",
            cmd(&live),
            cmd(&fresh),
            live.cmds.len(),
            fresh.cmds.len()
        );
    }
}

fn dump(doc: &Document, node: crate::document::NodeId, out: &mut String) {
    let tree = doc.tree();
    let n = tree.get(node).unwrap();
    if let Some(t) = n.text() {
        out.push_str(t);
        return;
    }
    let tag = n.element().map(|e| doc.atoms().name(e.tag).to_owned());
    if let Some(tag) = &tag {
        out.push('<');
        out.push_str(tag);
        // By name, as a binding adds one after those that were there.
        let mut attrs: Vec<_> = (n.element().unwrap().attrs.iter())
            .map(|a| format!(" {}='{}'", doc.atoms().name(a.name), a.value.as_str()))
            .collect();
        attrs.sort();
        out.push_str(&attrs.concat());
        out.push('>');
    }
    for c in tree.children(node) {
        dump(doc, c, out);
    }
    if let Some(tag) = &tag {
        out.push_str(&format!("</{tag}>"));
    }
}

fn open(html: &str) -> Document {
    Document::from_html("model.html", &format!("{STYLE}{html}"))
}

fn bind(model: &Model, binds: &mut Bindings, doc: &mut Document) {
    let root = doc.tree().root();
    let bound = model.bind(binds, doc, root);
    assert_eq!(bound.errors, vec![], "nothing in the markup is wrong");
}

fn eval(src: &str) -> String {
    let e = parse(src).unwrap_or_else(|e| panic!("`{src}`: {e}"));
    expr::eval(&e, &Names).to_string()
}

fn parse(src: &str) -> Result<Expr, expr::ParseError> {
    expr::parse(src, &Cell::new(0))
}

/// A few names, a translator, and a function that joins its arguments.
struct Names;

impl expr::Names for Names {
    fn value(&self, name: &expr::Name, field: Option<&str>) -> Option<Value> {
        match (&**name, field) {
            ("score", None) => Some(Value::Num(250.0)),
            ("item", Some("name")) => Some(Value::from("Ada")),
            _ => None,
        }
    }

    fn data(&self, name: &expr::Name, field: Option<&str>) -> Data {
        self.value(name, field).map_or(Data::Null, Data::from)
    }

    fn call(&self, name: &str, site: u32, args: Vec<Data>, _: &[Expr]) -> Value {
        let args: Vec<String> = args.iter().map(|a| a.shown().to_string()).collect();
        Value::from(format!("{name}{site}({})", args.join(",")))
    }

    fn translate(&self, request: Translation<'_>) -> String {
        if request.key == "points" {
            format!("{} points", request.arg("count").unwrap())
        } else {
            request.fallback()
        }
    }
}

#[test]
fn expressions_read_names_and_work_out_values() {
    assert_eq!(eval("1 + 2 * 3"), "7");
    assert_eq!(eval("missing ?? other ?? 1 + 2 * 3"), "7");
    assert_eq!(eval("missing ?? false ? 'yes' : 'no'"), "no");
    assert_eq!(eval("false ?? true"), "false");
    assert_eq!(eval("0 ?? 5"), "0");
    assert_eq!(eval("'' ?? 'other'"), "");
    assert_eq!(eval("'??' ?? 'x'"), "??");
    assert!(parse("title ??").is_err());
    assert_eq!(eval("(1 + 2) * 3"), "9");
    assert_eq!(eval("score / 100"), "2.5");
    assert_eq!(eval("'Hi ' + item.name + '!'"), "Hi Ada!");
    assert_eq!(eval("score >= 100 && score < 300"), "true");
    assert_eq!(eval("!(score > 1) || false"), "false");
    assert_eq!(eval("score > 100 ? 'high' : 'low'"), "high");
    assert_eq!(eval("-score % 7"), "-5");
    assert_eq!(eval("fixed(2 / 3, 2)"), "0.67");
    assert_eq!(eval("round(2.5)"), "3");
    assert_eq!(eval("t('points', count: score)"), "250 points");
    assert_eq!(eval("\"a\" == 'a'"), "true");
    assert_eq!(eval("add(1 + 1, item.name) + up(add())"), "add0(2,Ada)up2(add1())");
    assert!(matches!(parse("item.name"), Ok(Expr::Name(n, Some(f))) if &*n == "item" && f == "name"));
    for bad in [
        "1 +", "(1", "'open", "f(1", "f(1 2)", "f(,)", "a ? b", "1 2", "fixed(1)", "round()",
    ] {
        assert!(parse(bad).is_err(), "`{bad}` is refused");
    }
}

/// For a host whose own values say more than a [`Data`] can: whether a number is an int, and which object a record is.
#[test]
fn a_function_can_ask_where_its_arguments_are_from() {
    let mut doc = open(
        "<p>{{see(gold, 2)}}</p>{{for item, row in shop}}<i>{{see(item.price, row + 1)}}{{see(item, row)}}</i>{{/for}}",
    );
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    let item = |price: f64| Data::map([("price", price.into())]);
    model.data("gold", &binds.var(Data::Num(5.0)));
    model.data("shop", &binds.var(Data::List(vec![item(1.0), item(2.0)])));
    let (origins, seen) = (model.origins(), Rc::new(RefCell::new(Vec::new())));
    model.set_function_origins(true);
    let keep = seen.clone();
    model.function_with("see", Some(2), move |_| {
        for o in origins.borrow().iter() {
            let o = o.as_ref().map(|o| format!("{} {} {:?}", o.name, o.row, o.part));
            keep.borrow_mut().push(o.unwrap_or_else(|| "nowhere".into()));
        }
        Ok(Value::from(""))
    });
    bind(&model, &mut binds, &mut doc);
    let mut seen = seen.take();
    seen.sort();
    assert_eq!(
        seen,
        [
            "gold 0 Value(\"\")",
            "nowhere",
            "nowhere",
            "nowhere",
            "shop 0 Field(\"price\")",
            "shop 0 Item",
            "shop 0 Row",
            "shop 1 Field(\"price\")",
            "shop 1 Item",
            "shop 1 Row",
        ]
    );
    assert_eq!(model.origins().borrow().len(), 0, "they're a call's alone");
}

#[test]
fn text_classes_attributes_and_visibility_follow_the_model() {
    let mut doc = open(
        "<p>{{name}}: {{score}} points</p><div class:low='{{health < 20}}' title=\"{{'Health ' + health}}\">\
         bar</div>{{if score >= 100}}<p>High score!</p>{{/if}}",
    );
    let mut binds = Bindings::new();
    let (name, score, health) = (binds.var("Ada".to_owned()), binds.var(0u32), binds.var(100u8));
    let model = Model::new(&binds);
    model
        .value("name", &name)
        .value("score", &score)
        .value("health", &health);
    bind(&model, &mut binds, &mut doc);
    assert_fresh(&mut doc, "<p>Ada: 0 points</p><div title='Health 100'>bar</div>");

    score.set(120);
    health.set(12);
    assert_eq!(binds.flush(&mut doc), 4, "the bindings that read them run");
    assert_fresh(
        &mut doc,
        "<p>Ada: 120 points</p><div class=low title='Health 12'>bar</div><p>High score!</p>",
    );

    assert_eq!(binds.flush(&mut doc), 0, "a clean flush runs nothing");
}

#[test]
fn a_style_follows_its_value() {
    let mut doc = open(
        "<div style='height: 8px' style:width=\"{{health + '%'}}\"></div>\
         <div id=tint style:color=\"{{health < 20 && 'red'}}\" style:--full=\"{{health / 100}}\"></div>\
         <ul>{{for n in rows}}<li style:left=\"{{n * 10 + 'px'}}\">{{n}}</li>{{/for}}</ul>",
    );
    let mut binds = Bindings::new();
    let (health, rows) = (binds.var(100u8), binds.var(vec![1u32, 2]));
    let model = Model::new(&binds);
    model.value("health", &health).list("rows", &rows);
    bind(&model, &mut binds, &mut doc);
    assert_fresh(
        &mut doc,
        "<div style='height: 8px; width: 100%'></div><div id=tint style='--full: 1'></div>\
         <ul><li style='left: 10px'>1</li><li style='left: 20px'>2</li></ul>",
    );

    health.set(10);
    rows.set(vec![3]);
    binds.flush(&mut doc);
    assert_fresh(
        &mut doc,
        "<div style='height: 8px; width: 10%'></div><div id=tint style='color: red; --full: 0.1'></div>\
         <ul><li style='left: 30px'>3</li></ul>",
    );

    health.set(50);
    binds.flush(&mut doc);
    let tint = doc.element_by_id("tint").unwrap();
    assert_eq!(doc.attr(tint, "style"), Some("--full: 0.5"), "false takes it away");
    assert!(model.take_problems().is_empty());
}

/// Numbers go to the style without their text being read, so what's drawn is compared with a fresh page's after each.
#[test]
fn a_styles_numbers_follow_every_frame() {
    let page = |x: f64, tint: &str, class: &str, more: &str| {
        let px = x / 2.0;
        format!(
            "<div id=a{class} style='background: #00f; height: 5px; margin: 1px; width: {x}%{more}'></div>\
             <div style='background: #0f0; height: 5px; translate: {x}px {px}px; opacity: {tint}'></div>"
        )
    };
    let mut doc = open(
        "<div id=a style='background: #00f; height: 5px; margin: 1px' style:width=\"{{x + '%'}}\"></div>\
         <div style='background: #0f0; height: 5px' style:translate=\"{{x + 'px ' + x / 2 + 'px'}}\" style:opacity='{{tint}}'></div>",
    );
    let mut binds = Bindings::new();
    let (x, tint) = (binds.var(10.0f64), binds.var(Data::from(0.5)));
    let model = Model::new(&binds);
    model.value("x", &x).data("tint", &tint);
    bind(&model, &mut binds, &mut doc);
    assert_fresh(&mut doc, &page(10.0, "0.5", "", ""));
    for at in [20.0, 0.25, -4.0, 20.0, 30.5] {
        x.set(at);
        tint.set(Data::from(at / 100.0));
        binds.flush(&mut doc);
        // A width can't be less than nothing: it stays what it was, and says so.
        let width = if at < 0.0 { 0.25 } else { at };
        let page =
            page(at, &(at / 100.0).to_string(), "", "").replace(&format!("width: {at}%"), &format!("width: {width}%"));
        assert_fresh(&mut doc, &page);
        assert_eq!(model.take_problems().len(), usize::from(at < 0.0));
    }

    // Others change the element between two frames.
    let a = doc.element_by_id("a").unwrap();
    doc.set_style(a, "min-height", Some("9px")).unwrap();
    doc.set_class(a, "low", true);
    tint.set(Data::from("inherit"));
    x.set(40.0);
    binds.flush(&mut doc);
    assert_fresh(&mut doc, &page(40.0, "inherit", " class=low", "; min-height: 9px"));
    doc.set_attr(a, "style", Some("background: #00f; height: 5px; margin: 1px"));
    x.set(50.0);
    binds.flush(&mut doc);
    assert_fresh(&mut doc, &page(50.0, "inherit", " class=low", ""));
}

#[test]
fn a_style_that_isnt_one_is_reported() {
    let mut doc =
        open("<p id=p style:widht='{{size}}' style:height='{{size}}'></p><p style:width=\"{{late + '%'}}\"></p>");
    let mut binds = Bindings::new();
    let size = binds.var("4px".to_owned());
    let model = Model::new(&binds);
    model.set_accepts_late_names(true);
    model.value("size", &size);
    let root = doc.tree().root();
    let errors = model.bind(&mut binds, &mut doc, root).errors;
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].message.contains("widht") && errors[0].message.contains("width"),
        "{}",
        errors[0]
    );
    let told: Vec<String> = model.take_problems().iter().map(|p| p.message.clone()).collect();
    assert!(
        told.len() == 1 && told[0].contains("`late`"),
        "a value that's missing says so, and no more: {told:?}"
    );

    size.set("4 px".into());
    binds.flush(&mut doc);
    let told: Vec<String> = model.take_problems().iter().map(|p| p.message.clone()).collect();
    assert!(told.len() == 1 && told[0].contains("style:height"), "{told:?}");
    let p = doc.element_by_id("p").unwrap();
    assert_eq!(doc.attr(p, "style"), Some("height: 4px"), "it stays what it was");
}

#[derive(Clone, PartialEq)]
struct Task {
    title: &'static str,
    done: bool,
}

impl Record for Task {
    fn field(&self, name: &str) -> Option<Value> {
        match name {
            "title" => Some(self.title.into()),
            "done" => Some(self.done.into()),
            _ => None,
        }
    }
}

fn task(title: &'static str, done: bool) -> Task {
    Task { title, done }
}

#[test]
fn lists_copy_their_template_for_each_record() {
    let mut doc = open(
        "<ul><li>first</li>{{for task, i in tasks}}<li class:done='{{task.done}}'>{{i + 1}}. {{task.title}}</li>{{/for}}\
         <li>last</li></ul><p>{{tasks}} tasks</p>",
    );
    let mut binds = Bindings::new();
    let tasks = binds.var(vec![task("Wash", false), task("Cook", true)]);
    let model = Model::new(&binds);
    model.list("tasks", &tasks);
    bind(&model, &mut binds, &mut doc);
    assert_fresh(
        &mut doc,
        "<ul><li>first</li><li>1. Wash</li><li class=done>2. Cook</li><li>last</li></ul><p>2 tasks</p>",
    );

    tasks.update(|t| {
        t[0].done = true;
        t.push(task("Eat", false));
    });
    binds.flush(&mut doc);
    assert_fresh(
        &mut doc,
        "<ul><li>first</li><li class=done>1. Wash</li><li class=done>2. Cook</li><li>3. Eat</li><li>last</li></ul>\
         <p>3 tasks</p>",
    );

    tasks.update(|t| t.truncate(1));
    binds.flush(&mut doc);
    assert_fresh(
        &mut doc,
        "<ul><li>first</li><li class=done>1. Wash</li><li>last</li></ul><p>1 tasks</p>",
    );

    tasks.update(Vec::clear);
    binds.flush(&mut doc);
    assert_fresh(&mut doc, "<ul><li>first</li><li>last</li></ul><p>0 tasks</p>");

    tasks.update(|t| t.push(task("Rest", false)));
    binds.flush(&mut doc);
    assert_fresh(
        &mut doc,
        "<ul><li>first</li><li>1. Rest</li><li>last</li></ul><p>1 tasks</p>",
    );
}

#[test]
fn lists_next_to_each_other_keep_their_order() {
    let mut doc = open("<div>{{for a in xs}}<p>x{{a}}</p>{{/for}}{{for b in ys}}<p>y{{b}}</p>{{/for}}</div>");
    let mut binds = Bindings::new();
    let (xs, ys) = (binds.var(Vec::<u32>::new()), binds.var(vec![1u32]));
    let model = Model::new(&binds);
    model.list("xs", &xs).list("ys", &ys);
    bind(&model, &mut binds, &mut doc);
    assert_fresh(&mut doc, "<div><p>y1</p></div>");

    xs.update(|x| x.push(1));
    binds.flush(&mut doc);
    assert_fresh(&mut doc, "<div><p>x1</p><p>y1</p></div>");

    ys.update(|y| y.push(2));
    xs.update(|x| x.push(2));
    binds.flush(&mut doc);
    assert_fresh(&mut doc, "<div><p>x1</p><p>x2</p><p>y1</p><p>y2</p></div>");

    xs.update(Vec::clear);
    binds.flush(&mut doc);
    ys.update(Vec::clear);
    xs.update(|x| x.push(3));
    binds.flush(&mut doc);
    ys.update(|y| y.push(4));
    binds.flush(&mut doc);
    assert_fresh(&mut doc, "<div><p>x3</p><p>y4</p></div>");
}

/// A control that looks as though it wrote its value says that it doesn't, and one that can't be mistaken says nothing.
#[test]
fn a_control_that_only_shows_says_so() {
    let told = |markup: &str| {
        let mut doc = open(markup);
        let mut binds = Bindings::new();
        let settings = binds.var(Data::map([("volume", Data::Num(5.0)), ("sound", Data::Bool(true))]));
        let shop = binds.var(Data::List(vec![
            Data::map([("count", Data::Num(1.0))]),
            Data::map([("count", Data::Num(2.0))]),
        ]));
        let volume = binds.var(5.0f32);
        let model = Model::new(&binds);
        model
            .data("settings", &settings)
            .data("shop", &shop)
            .value("volume", &volume);
        model.handler("set", |_: f64| ());
        bind(&model, &mut binds, &mut doc);
        let told = model.take_problems();
        told.into_iter().map(|p| p.message).collect::<Vec<_>>()
    };
    let field = told("<input type=range value='{{settings.volume}}'>");
    assert_eq!(field.len(), 1, "{field:?}");
    assert!(
        field[0].contains("only a name by itself is, as `value=\"{{volume}}\"`"),
        "{field:?}"
    );
    let checked = told("<input type=checkbox checked='{{settings.sound}}'>");
    assert!(checked[0].contains("`checked=\"{{sound}}\"`"), "{checked:?}");
    let listed = told("{{for item in shop}}<p><input value='{{item.count}}'></p>{{/for}}");
    assert_eq!(listed.len(), 1, "{listed:?}");
    assert!(listed[0].contains("in a list, a control only shows"), "{listed:?}");
    for quiet in [
        "<input value='{{volume}}'>",
        "<input value='{{settings.volume * 2}}'>",
        "<input value='{{settings.volume}}' readonly>",
        "<progress value=\"{{settings.volume}}\"></progress>",
        "<input value='{{settings.volume}}' on:edited='{{set(1)}}'>",
        "<div on:edited='{{set(1)}}'>{{for item, row in shop}}<p><input value='{{item.count}}'></p>{{/for}}</div>",
        "{{for item, row in shop}}<p><input type=checkbox checked='{{item.count}}' on:activated='{{set(row)}}'></p>{{/for}}",
    ] {
        assert_eq!(told(quiet), Vec::<String>::new(), "{quiet}");
    }
}

#[test]
fn controls_bind_both_ways() {
    let mut doc = open(
        "<input id=name value='{{name}}'><input id=check type=checkbox checked='{{on}}'>\
         <input id=level type=range value='{{level}}'><p>{{name}} {{on}} {{level}}</p>",
    );
    doc.set_event_log(true);
    let mut binds = Bindings::new();
    let (name, on, level) = (binds.var("Ada".to_owned()), binds.var(false), binds.var(30.0f32));
    let model = Model::new(&binds);
    model.value("name", &name).value("on", &on).value("level", &level);
    bind(&model, &mut binds, &mut doc);
    let field = doc.element_by_id("name").unwrap();
    let check = doc.element_by_id("check").unwrap();
    assert_eq!(doc.value(field), Some("Ada"));
    assert_eq!(doc.value(doc.element_by_id("level").unwrap()), Some("30"));
    doc.update(viewport());

    doc.focus(User::FIRST, Some(field), FocusFrom::Script);
    doc.input(User::FIRST, Input::Text("!"));
    binds.take_events(&doc, doc.events());
    assert_eq!(name.peek(), "Ada!");

    doc.update(viewport());
    let r = doc.element_rect(check).unwrap();
    let p = Pointer::mouse(r.x + r.w / 2.0, r.y + r.h / 2.0);
    doc.input(User::FIRST, Input::PointerMove(p));
    doc.input(
        User::FIRST,
        Input::PointerDown {
            pointer: p,
            button: Button::Primary,
        },
    );
    doc.input(
        User::FIRST,
        Input::PointerUp {
            pointer: p,
            button: Button::Primary,
        },
    );
    binds.take_events(&doc, doc.events());
    assert!(on.peek(), "clicking the checkbox checks the value");
    binds.flush(&mut doc);
    assert_eq!(doc.checked(check), Some(true));

    doc.focus(User::FIRST, None, FocusFrom::Script);
    doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(390.0, 290.0)));
    on.set(false);
    level.set(80.0);
    binds.flush(&mut doc);
    assert_eq!(doc.checked(check), Some(false));
    assert_eq!(doc.value(doc.element_by_id("level").unwrap()), Some("80"));
    let mut page = String::new();
    dump(&doc, doc.tree().root(), &mut page);
    assert!(page.ends_with("<p>Ada! false 80</p>"), "{page}");
}

#[test]
fn text_is_translated_and_follows_the_locale() {
    let mut doc = open("<h1>{{t('title')}}</h1><p>{{t('hello', name: name)}}</p><p>{{t('missing')}}</p>");
    let mut binds = Bindings::new();
    let name = binds.var("Ada".to_owned());
    let french = Rc::new(Cell::new(false));
    let model = Model::new(&binds);
    model.value("name", &name);
    let lang = french.clone();
    model.translate(move |request| {
        Some(match (request.key, lang.get()) {
            ("title", false) => "Settings".into(),
            ("title", true) => "Réglages".into(),
            ("hello", false) => format!("Hello, {}!", request.arg("name").unwrap()),
            ("hello", true) => format!("Bonjour, {} !", request.arg("name").unwrap()),
            _ => return None,
        })
    });
    bind(&model, &mut binds, &mut doc);
    assert_fresh(&mut doc, "<h1>Settings</h1><p>Hello, Ada!</p><p>missing</p>");

    french.set(true);
    model.locale_changed();
    binds.flush(&mut doc);
    assert_fresh(&mut doc, "<h1>Réglages</h1><p>Bonjour, Ada !</p><p>missing</p>");
}

#[test]
fn what_cant_be_bound_is_reported_and_the_rest_is_bound() {
    let mut doc = open(
        "<p>{{nobody}}</p>{{if 1 +}}<p></p>{{/if}}<p>{{score.points}}</p>\
         <ul>{{for a in xs}}<li>{{for b in xs}}<b></b>{{/for}}</li>{{/for}}</ul>{{for x in score}}<p></p>{{/for}}<p>{{score}}</p>",
    );
    let mut binds = Bindings::new();
    let (score, xs) = (binds.var(5u32), binds.var(vec![1u32]));
    let model = Model::new(&binds);
    model.value("score", &score).list("xs", &xs);
    let root = doc.tree().root();
    let bound = model.bind(&mut binds, &mut doc, root);
    let messages: Vec<&str> = bound.errors.iter().map(|e| e.message.as_str()).collect();
    assert_eq!(messages.len(), 4, "{messages:#?}");
    assert!(messages[0].contains("no value named `nobody`"));
    assert!(messages[1].contains("{{if 1 +}}"), "{messages:#?}");
    assert!(messages[2].contains("no fields"));
    assert!(messages[3].contains("isn't a list"));
    assert_fresh(
        &mut doc,
        "<p>{{nobody}}</p>{{if 1 +}}<p></p>{{/if}}<p>{{score.points}}</p><ul><li><b></b></li></ul>{{for x in score}}<p></p>{{/for}}<p>5</p>",
    );
}

#[test]
fn a_select_takes_its_options_from_a_list() {
    let mut doc = open(
        "<select id=pick value='{{pick}}'>{{for c in colors}}<option value='{{c}}'>{{c}}</option>{{/for}}</select>",
    );
    let mut binds = Bindings::new();
    let colors = binds.var(vec!["red", "green"]);
    let pick = binds.var("green".to_owned());
    let model = Model::new(&binds);
    model.list("colors", &colors).value("pick", &pick);
    bind(&model, &mut binds, &mut doc);
    doc.update(viewport());
    let select = doc.element_by_id("pick").unwrap();
    assert_eq!(doc.value(select), Some("green"));

    colors.update(|c| c.push("blue"));
    pick.set("blue".to_owned());
    binds.flush(&mut doc);
    doc.update(viewport());
    assert_eq!(doc.value(select), Some("blue"));
}

mod animate;
mod blocks;
mod braces;
mod calls;
mod combinations;
mod components;
mod data;
mod files;
mod keys;
mod library;
mod localization;
mod own;
mod seen;
mod steps;
mod stress;
mod styles;
