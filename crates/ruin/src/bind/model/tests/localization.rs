use super::*;
use crate::bind::Var;
use std::cell::{Cell, RefCell};

fn content(doc: &Document, id: &str) -> String {
    doc.tree()
        .descendants(doc.element_by_id(id).unwrap())
        .filter_map(|n| doc.tree().node(n).text())
        .collect()
}

#[test]
fn requests_keep_types_attributes_empty_results_and_opaque_text() {
    let mut doc = open(
        r#"<p id="items">{{t('items', count: count, enabled: enabled, 'user-name': name)}}</p>
        <input id="field" placeholder="{{t_attr('input', 'placeholder', count: count)}}">
        <p id="literal">{{t('literal')}}</p><p id="empty">{{t('empty')}}</p>
        <p id="missing">{{t('missing')}}</p><p id="missing_attr">{{t_attr('input','absent')}}</p>"#,
    );
    let mut binds = Bindings::new();
    let count = binds.var(1u32);
    let enabled = binds.var(true);
    let name = binds.var("אבג".to_string());
    let locale = Rc::new(Cell::new(false));
    let calls = Rc::new(Cell::new(0));
    let model = Model::new(&binds);
    model
        .value("count", &count)
        .value("enabled", &enabled)
        .value("name", &name);
    let (lang, invoked) = (locale.clone(), calls.clone());
    model.translate(move |r| {
        invoked.set(invoked.get() + 1);
        Some(match (r.key, r.attribute) {
            ("items", None) => {
                let Some(Value::Num(n)) = r.arg("count") else {
                    panic!("numeric count")
                };
                assert_eq!(r.arg("enabled"), Some(&Value::Bool(true)));
                assert!(matches!(r.arg("user-name"), Some(Value::Str(_))));
                let label = match (lang.get(), *n == 1.0) {
                    (false, true) => "item",
                    (false, false) => "items",
                    (true, true) => "élément",
                    (true, false) => "éléments",
                };
                format!("{n} {label}: \u{2068}{}\u{2069}", r.arg("user-name").unwrap())
            }
            ("input", Some("placeholder")) => format!(
                "{} {}",
                if lang.get() { "Choisir" } else { "Choose" },
                r.arg("count").unwrap()
            ),
            ("literal", None) => "{0} {{name}} <b>literal</b> & \u{2068}אבג\u{2069}".into(),
            ("empty", None) => String::new(),
            _ => return None,
        })
    });
    bind(&model, &mut binds, &mut doc);
    for (n, french) in [(1, false), (2, false), (2, true), (100, true)] {
        count.set(n);
        locale.set(french);
        model.locale_changed();
        binds.flush(&mut doc);
        let label = if french {
            "éléments"
        } else if n == 1 {
            "item"
        } else {
            "items"
        };
        assert_eq!(content(&doc, "items"), format!("{n} {label}: \u{2068}אבג\u{2069}"));
        assert_eq!(
            content(&doc, "literal"),
            "{0} {{name}} <b>literal</b> & \u{2068}אבג\u{2069}"
        );
        assert_eq!(content(&doc, "empty"), "");
        assert_eq!(content(&doc, "missing"), "missing");
        assert_eq!(content(&doc, "missing_attr"), "input.absent");
        let field = doc.tree().element(doc.element_by_id("field").unwrap()).unwrap();
        assert_eq!(
            field
                .attr(doc.atoms().get("placeholder").unwrap())
                .unwrap()
                .value
                .as_str(),
            format!("{} {n}", if french { "Choisir" } else { "Choose" })
        );
        doc.update(viewport());
        let live = doc.current().unwrap().display_list.clone();
        assert_eq!(live, doc.frame(viewport()).display_list);
        let before = calls.get();
        assert_eq!(binds.flush(&mut doc), 0);
        assert_eq!(calls.get(), before, "idle bindings must not format again");
    }
    name.set("a considerably longer translated user name".repeat(8));
    binds.flush(&mut doc);
    doc.update(viewport());
    let live = doc.current().unwrap().display_list.clone();
    assert_eq!(live, doc.frame(viewport()).display_list);
}

#[test]
fn dynamic_keys_attributes_and_list_arguments_are_tracked() {
    let mut doc = open(
        r#"<p id="dynamic">{{t_attr(key, attribute, count: number + 1)}}</p>
        <ul>{{for item in items}}<li>{{t('row', value: item)}}</li>{{/for}}</ul>"#,
    );
    let mut binds = Bindings::new();
    let (key, attr, number, items) = (
        binds.var("first".to_owned()),
        binds.var("label".to_owned()),
        binds.var(2u32),
        binds.var(vec![1u32, 2]),
    );
    let model = Model::new(&binds);
    model
        .value("key", &key)
        .value("attribute", &attr)
        .value("number", &number)
        .list("items", &items);
    model.translate(|r| Some(format!("{}={}", r.fallback(), r.args[0].value)));
    bind(&model, &mut binds, &mut doc);
    assert_fresh(&mut doc, "<p>first.label=3</p><ul><li>row=1</li><li>row=2</li></ul>");
    key.set("second".into());
    attr.set("title".into());
    number.set(5);
    items.set(vec![3, 4, 5]);
    binds.flush(&mut doc);
    assert_fresh(
        &mut doc,
        "<p>second.title=6</p><ul><li>row=3</li><li>row=4</li><li>row=5</li></ul>",
    );
}

#[test]
fn translation_argument_errors_are_reported_when_binding() {
    for bad in [
        "t()",
        "t('x', count)",
        "t('x', 1)",
        "t('x', n: 1, n: 2)",
        "t('x', '': 1)",
        "t_attr('x')",
        "t('x',)",
    ] {
        let mut doc = open(&format!("<p>{{{{{bad}}}}}</p>"));
        let mut binds = Bindings::new();
        let model = Model::new(&binds);
        let root = doc.tree().root();
        assert!(!model.bind(&mut binds, &mut doc, root).errors.is_empty(), "{bad}");
    }
    assert_eq!(eval("t('points', count: score > 1 ? 3 : 4)"), "3 points");
    assert!(parse("t('x', value: missing)").is_ok());
    let e = parse("t_attr(key, attr, value: missing)").unwrap();
    let mut names = Vec::new();
    expr::walk(&e, &mut |e| {
        if let Expr::Name(n, f) = e {
            names.push((&**n, f.as_deref()));
        }
    });
    assert_eq!(names, [("key", None), ("attr", None), ("missing", None)]);
}

#[test]
fn replacing_translator_refreshes_only_translations_and_none_is_missing() {
    let mut doc = open("<p id='a'>{{t('hello')}}</p><p id='b'>{{value}}</p>");
    let mut binds = Bindings::new();
    let value = binds.var("untouched");
    let model = Model::new(&binds);
    model.value("value", &value);
    bind(&model, &mut binds, &mut doc);
    assert_eq!(content(&doc, "a"), "hello");
    let seen = Rc::new(RefCell::new(Vec::new()));
    let record = seen.clone();
    model.translate(move |r| {
        record.borrow_mut().push(r.key.to_string());
        Some(String::new())
    });
    assert_eq!(binds.flush(&mut doc), 1);
    assert_eq!(content(&doc, "a"), "");
    assert_eq!(seen.borrow().as_slice(), ["hello"]);
    model.translate(|_| None);
    assert_eq!(binds.flush(&mut doc), 1);
    assert_eq!(content(&doc, "a"), "hello");
    assert_eq!(content(&doc, "b"), "untouched");
}

struct Ship {
    size: u32,
}

impl Record for Ship {
    fn field(&self, name: &str) -> Option<Value> {
        (name == "size").then(|| Value::Num(self.size.into()))
    }
}

/// A page with its own words, whose translator has only what `has` says for the key.
fn own_words(has: impl Fn(&Translation<'_>) -> Option<String> + 'static) -> (Document, Bindings, Model, Var<u32>) {
    let mut doc = open(
        r#"<h1 id="hold">{{t('hold', 'Hold {used} of {size}', used: used, size: ship.size)}}</h1>
        <button id="play"><i></i> {{t('play', 'Play')}}</button>
        <p id="gold">{{t('gold', '{coins} coins, {coins} {odd}', coins: used + 1)}}</p>
        <input id="find" placeholder="{{t('find', 'Find')}}">
        <input id="named" placeholder="{{t_attr('named', 'placeholder', 'Your name')}}">
        <ul>{{for item in items}}<li class="row">{{t('row', 'Row {item}', item: item)}}</li>{{/for}}</ul>"#,
    );
    let mut binds = Bindings::new();
    let used = binds.var(1u32);
    let ship = binds.var(Ship { size: 9 });
    let items = binds.var(vec![1u32, 2]);
    let model = Model::new(&binds);
    model.value("used", &used).record("ship", &ship).list("items", &items);
    model.translate(move |r| has(&r));
    bind(&model, &mut binds, &mut doc);
    (doc, binds, model, used)
}

fn placeholder(doc: &Document, id: &str) -> String {
    let field = doc.tree().element(doc.element_by_id(id).unwrap()).unwrap();
    let name = doc.atoms().get("placeholder").unwrap();
    field.attr(name).unwrap().value.to_string()
}

#[test]
fn what_has_no_translation_shows_the_pages_own_words() {
    let french = Rc::new(Cell::new(false));
    let on = french.clone();
    let (mut doc, mut binds, model, used) = own_words(move |r| match r.key {
        "hold" if on.get() => Some(format!("Cale : {} sur {}", r.arg("used")?, r.arg("size")?)),
        "play" if on.get() => Some("Jouer".into()),
        "row" if on.get() => Some(format!("Rang {}", r.arg("item")?)),
        _ => None,
    });
    let hold = |doc: &Document| content(doc, "hold");
    for _ in 0..2 {
        assert_eq!(hold(&doc), "Hold 1 of 9");
        assert_eq!(content(&doc, "play"), " Play");
        assert_eq!(content(&doc, "gold"), "2 coins, 2 {odd}");
        assert_eq!(
            (placeholder(&doc, "find"), placeholder(&doc, "named")),
            ("Find".into(), "Your name".into())
        );
        used.set(5);
        french.set(true);
        model.locale_changed();
        binds.flush(&mut doc);
        assert_eq!(hold(&doc), "Cale : 5 sur 9");
        assert_eq!(content(&doc, "play"), " Jouer");
        assert_eq!(content(&doc, "gold"), "6 coins, 6 {odd}", "nobody has it in French");
        doc.update(viewport());
        assert_eq!(
            doc.current().unwrap().display_list.clone(),
            doc.frame(viewport()).display_list
        );
        used.set(1);
        french.set(false);
        model.locale_changed();
        binds.flush(&mut doc);
    }
}

#[test]
fn a_translator_gets_the_pages_own_words() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let record = seen.clone();
    own_words(move |r| {
        record
            .borrow_mut()
            .push((r.key.to_owned(), r.source.map(str::to_owned)));
        None
    });
    let seen = seen.borrow();
    let source = |key: &str| seen.iter().find(|s| s.0 == key).unwrap().1.as_deref();
    assert_eq!(source("hold"), Some("Hold {used} of {size}"));
    assert_eq!(source("play"), Some("Play"));
    assert_eq!(source("gold"), Some("{coins} coins, {coins} {odd}"));
    assert_eq!(source("find"), Some("Find"));
    assert_eq!(source("named"), Some("Your name"));
    assert_eq!(source("row"), Some("Row {item}"));
}

#[test]
fn a_count_picks_between_the_pages_own_words() {
    let mut doc = open("<p id=\"n\">{{t('coins', '{count} coin', plural: '{count} coins', count: used)}}</p>");
    let root = doc.tree().root();
    let message = &Model::messages(&doc, root)[0];
    assert_eq!(message.source.as_deref(), Some("{count} coin"));
    assert_eq!(message.plural.as_deref(), Some("{count} coins"));
    assert_eq!(message.args, ["count"]);

    let mut binds = Bindings::new();
    let used = binds.var(1u32);
    let model = Model::new(&binds);
    model.value("used", &used);
    model.translate(|r| {
        assert_eq!((r.args.len(), r.plural), (1, Some("{count} coins")));
        None
    });
    assert!(model.bind(&mut binds, &mut doc, root).errors.is_empty());
    for (count, said) in [(1, "1 coin"), (2, "2 coins"), (0, "0 coins"), (1, "1 coin")] {
        used.set(count);
        binds.flush(&mut doc);
        assert_eq!(content(&doc, "n"), said);
    }
}

#[test]
fn a_page_lists_its_messages() {
    let doc = open(
        r#"<h1>{{t('hold', 'Hold {used}', used: used)}}</h1><p>{{t('bare')}}</p><p>{{t(kind)}}{{loud ? t('a', 'A') : t('b')}}</p>
        <ul>{{for item in items}}<li title="{{t_attr('row', 'title', 'T', n: item)}}">{{t('row', 'Row')}}</li>{{/for}}</ul>
        <button on:activated="{{said = t('hello', 'Hello'); say(t('bye'))}}">{{oops</button>
        {{if t('sure') == 'yes'}}{{let word = t('word', 'Word')}}{{word}}{{else if on}}{{raw}}{{t('raw')}}{{/raw}}{{/if}}
        <template name="the-row" state="label: t('label', 'Label')"><b>{{t('in', 'In it')}}</b></template>"#,
    );
    let messages = Model::messages(&doc, doc.tree().root());
    let seen: Vec<_> = messages
        .iter()
        .map(|m| {
            (
                m.key.as_str(),
                m.attribute.as_deref(),
                m.source.as_deref(),
                m.args.join(","),
            )
        })
        .collect();
    assert_eq!(
        seen,
        [
            ("hold", None, Some("Hold {used}"), "used".into()),
            ("bare", None, None, String::new()),
            ("a", None, Some("A"), String::new()),
            ("b", None, None, String::new()),
            ("row", Some("title"), Some("T"), "n".into()),
            ("row", None, Some("Row"), String::new()),
            ("hello", None, Some("Hello"), String::new()),
            ("bye", None, None, String::new()),
            ("sure", None, None, String::new()),
            ("word", None, Some("Word"), String::new()),
            ("label", None, Some("Label"), String::new()),
            ("in", None, Some("In it"), String::new()),
        ]
    );
    assert!(messages[0].place.starts_with("model.html:1:"), "{}", messages[0].place);
    assert!(messages[4].place.starts_with("model.html:2:"), "{}", messages[4].place);
}

/// A control keeps what it shows as text of its own, which isn't the page's.
#[test]
fn a_controls_words_are_asked_for_once() {
    let doc = Document::from_html(
        "form.html",
        "<input placeholder=\"{{t('find', 'Find')}}\">\n<select><option>{{t('low', 'Low')}}<option>{{t('high', 'High')}}</select>\
         <textarea placeholder=\"{{t('note', 'Note')}}\"></textarea><input type=submit value=\"{{t('go', 'Go')}}\">",
    );
    let messages = Model::messages(&doc, doc.tree().root());
    let seen: Vec<_> = messages.iter().map(|m| (&*m.key, m.place.split(':').nth(1))).collect();
    assert_eq!(
        seen,
        [
            ("find", Some("1")),
            ("low", Some("2")),
            ("high", Some("2")),
            ("note", Some("2")),
            ("go", Some("2"))
        ]
    );
}

#[test]
fn words_out_of_place_are_an_error() {
    for (bad, why) in [
        ("<p>{{t('x', 'one', 'two')}}</p>", "`name: expression`"),
        ("<p>{{t('x', n: 1, 'late')}}</p>", "`name: expression`"),
        (
            "<p>{{t('x', '{n} one', plural: '{n} ones', n: 1)}}</p>",
            "`count: expression`",
        ),
        ("<p>{{t('x', '{count} one', plural: used, count: 1)}}</p>", "in quotes"),
    ] {
        let mut doc = open(bad);
        let mut binds = Bindings::new();
        let model = Model::new(&binds);
        model.set_accepts_late_names(true);
        let root = doc.tree().root();
        let errors = model.bind(&mut binds, &mut doc, root).errors;
        assert_eq!(errors.len(), 1, "{bad}: {errors:?}");
        assert!(errors[0].message.contains(why), "{}", errors[0].message);
    }
}
