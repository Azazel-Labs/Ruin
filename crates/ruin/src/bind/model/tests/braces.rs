//! Values with braces of their own: objects, `json(...)`, and text between `{{raw}}` and `{{/raw}}`, and single braces, which are text.
use super::*;
use crate::bind::model::markup;

/// What `ruin check` says of single braces on a page.
fn leftovers(page: &str) -> Vec<String> {
    let mut doc = Document::from_html("page.html", page);
    let found = doc.lints().into_iter().filter(|d| d.code == "single-braces");
    found
        .map(|d| page[d.span.start as usize..d.span.end as usize].to_string())
        .collect()
}

#[test]
fn a_check_warns_of_single_braces_that_were_meant_to_be_two() {
    let page = r#"<p title="{gold}">{{gold}} {gold} {gold > 3 ? 'rich' : ''}, then {gold}</p>
        {{for item in shop.items}}<b title="{item.name}">{for i in shop.items}{ if item.sold }x{/if}</b>{{/for}}
        <button on:activated="{buy({a: 1})}" class:low="{unheard}">x</button>"#;
    let meant = [
        "{gold}",
        "{gold}",
        "{gold > 3 ? 'rich' : ''}",
        "{gold}",
        "{item.name}",
        "{for i in shop.items}",
        "{ if item.sold }",
        "{buy({a: 1})}",
        "{unheard}",
    ];
    assert_eq!(leftovers(page), meant);
    // What a component is given and has of its own is known too.
    let component = r#"<template name="x-sign" state="open: false"><i>{open} {title} {other}</i></template>
        <x-sign title="Inn"></x-sign>"#;
    assert_eq!(leftovers(component), ["{open}", "{title}"]);
}

#[test]
fn a_check_leaves_a_pages_own_braces_alone() {
    let page = r#"<style>p { color: red }</style><script>if (gold) { gold }</script><script>{gold}</script>
        <p data-options='{"gold": 3, "deep": {"a": [1]}}' onclick="{gold}" title="{0} {} { } {">{{gold}} {0} {1} { alone</p>
        <pre>fn main() { print("{gold}") }</pre><code>{gold}</code>
        <p>{name} {gold, silver} {gold: 3} {'gold'} {{raw}}{gold}{{/raw}} {{json({a: gold})}} {/if} {else} {for gold}</p>"#;
    assert_eq!(leftovers(page), Vec::<String>::new());
}

/// Each is looked at once, however many there are: this took the square of their number.
#[test]
fn a_check_of_many_lone_braces_takes_no_longer_than_of_other_text() {
    for many in ["{ ", "{{raw}}"] {
        let page = format!("<p>{{{{gold}}}} {{gold}} {} {{gold}}</p>", many.repeat(200_000));
        assert_eq!(leftovers(&page), ["{gold}", "{gold}"], "{many}");
    }
}

#[test]
fn objects_and_lists_are_written_as_json() {
    for (src, json) in [
        ("json({speed: 3, loop: true})", r#"{"speed":3,"loop":true}"#),
        (
            r#"json({"name": item.name, 'no-such': null, "deep": {"at": [1, -2.5, score / 100,],},})"#,
            r#"{"name":"Ada","no-such":null,"deep":{"at":[1,-2.5,2.5]}}"#,
        ),
        ("json({})", "{}"),
        ("json([])", "[]"),
        ("json('{{a}}')", r#""{{a}}""#),
        ("json(missing)", "null"),
        ("json(1 / 0)", "null"),
        ("json(score > 1 ? {a: 1} : [2])", r#"{"a":1}"#),
        ("json(missing ?? null ?? {a: 1})", r#"{"a":1}"#),
    ] {
        assert_eq!(eval(src), json, "{src}");
    }
    assert_eq!(eval("json('a\n\\\t')"), r#""a\n\\\t""#);
    // As a list and a record of the app's are where their value is wanted.
    assert_eq!(eval("[4, 5] + 1"), "3");
    assert_eq!(eval("{a: 0} ? 'yes' : 'no'"), "yes");
    assert_eq!(eval("null ?? 5"), "5");
    assert_eq!(eval("nullable ?? 5"), "5");
    for (bad, why) in [
        ("json({a})", "`:` and a value after `a`"),
        ("json({a: 1, a: 2})", "`a` is twice"),
        ("json({a: 1 b: 2})", "`,` or `}`"),
        ("json({a: 1)", "`,` or `}`"),
        ("json([1 2])", "`,` or `]`"),
        ("json([1, 2)", "`,` or `]`"),
        ("json({,})", "a name or a value"),
        ("json(1, 2)", "takes 1 argument"),
    ] {
        let message = parse(bad).expect_err(bad).message;
        assert!(message.contains(why), "{bad}: {message}");
    }
    let deep = |n: usize| parse(&format!("json({}{})", "[".repeat(n), "]".repeat(n)));
    assert!(deep(63).is_ok());
    assert!(deep(64).unwrap_err().message.contains("64 levels deep"));
    assert!(deep(100_000).is_err());
}

#[test]
fn an_attribute_follows_the_values_in_its_json() {
    let mut doc = open(
        r#"<p id="a" data-options="{{json({speed: speed, deep: {shop: shop}})}}" title="at {{json([speed])}}!"></p>
           <p id="b">{{if speed > 3}}{{has({min: speed})}}{{else}}{{json({slow: speed})}}{{/if}}</p>"#,
    );
    let mut binds = Bindings::new();
    let speed = binds.var(3u32);
    let shop = binds.var(Data::List(vec![Data::map([("name", "Lamp \"A\"".into())])]));
    let model = Model::new(&binds);
    model.value("speed", &speed).data("shop", &shop);
    model.function("has", |d: Data| d.get("min") == Some(&Data::Num(4.0)));
    bind(&model, &mut binds, &mut doc);
    let [a, b] = ["a", "b"].map(|id| doc.element_by_id(id).unwrap());
    let lamp = r#"[{"name":"Lamp \"A\""}]"#;
    let options = |speed: u32, shop: &str| format!(r#"{{"speed":{speed},"deep":{{"shop":{shop}}}}}"#);
    assert_eq!(doc.attr(a, "data-options"), Some(options(3, lamp).as_str()));
    assert_eq!(doc.attr(a, "title"), Some("at [3]!"));
    assert_eq!(doc.text_content(b), r#"{"slow":3}"#);
    speed.set(4);
    binds.flush(&mut doc);
    assert_eq!(doc.attr(a, "data-options"), Some(options(4, lamp).as_str()));
    assert_eq!(doc.attr(a, "title"), Some("at [4]!"));
    assert_eq!(doc.text_content(b), "true");
    shop.set(Data::List(vec![]));
    binds.flush(&mut doc);
    assert_eq!(doc.attr(a, "data-options"), Some(options(4, "[]").as_str()));
}

#[test]
fn a_component_takes_an_object() {
    let mut doc = open(
        r#"<template name="x-card"><b>{{who.name}}{{who.at.x}}{{if who.none}}!{{/if}}{{json(who.at)}}</b></template>
           <template name="x-none"><i>{{who.name}}</i></template>
           <x-card id="a" who="{{ {name: name, at: {x: 1}, none: null} }}"></x-card><x-none id="b" who="{{null}}"></x-none>"#,
    );
    let mut binds = Bindings::new();
    let name = binds.var("Ada".to_owned());
    let model = Model::new(&binds);
    model.value("name", &name);
    bind(&model, &mut binds, &mut doc);
    let text = |doc: &Document, id| doc.text_content(doc.element_by_id(id).unwrap());
    assert_eq!(text(&doc, "a"), r#"Ada1{"x":1}"#);
    assert_eq!(text(&doc, "b"), "");
    name.set("Mira".into());
    binds.flush(&mut doc);
    assert_eq!(text(&doc, "a"), r#"Mira1{"x":1}"#);

    let html = r#"<template name="x-card"><b>{{who.age}}</b></template><x-card who="{{ {name: 'Ada'} }}"></x-card>"#;
    let mut doc = open(html);
    let mut binds = Bindings::new();
    let root = doc.tree().root();
    let errors = Model::new(&binds).bind(&mut binds, &mut doc, root).errors;
    assert!(errors[0].message.contains("`who` has no field `age`"), "{errors:?}");
}

#[test]
fn whats_raw_stays_as_it_is() {
    let mut doc = open(
        r#"<template name="x-code"><pre>{{text}}</pre></template>
           <p id="a" title='{{raw}}{"speed": {{"x": 1}}{{/raw}}' lang="{{gold}}{{raw}}{{gold}}{{/raw}}">{{raw}}fn main() { run('{{{{x}}}}'); }{{/raw}} costs {{gold}}, {{raw}}{{if}}{{/raw}}{{raw}}{{/raw}}.</p>
           <div id="b">{{for n in gold_bars}}{{raw}}{{n}}{{/raw}}={{n}} {{/for}}</div>
           <x-code id="c" text="{{raw}}{{a}}{{/raw}}{{gold}}"></x-code><b id="d">{{raw}}</b>"#,
    );
    let mut binds = Bindings::new();
    let gold = binds.var(5u32);
    let model = Model::new(&binds);
    // A value may have that name: alone it's no block.
    model
        .value("gold", &gold)
        .value("raw", &binds.var(7u32))
        .list("gold_bars", &binds.var(vec![1u32, 2]));
    bind(&model, &mut binds, &mut doc);
    let text = |doc: &Document, id| doc.text_content(doc.element_by_id(id).unwrap());
    let a = doc.element_by_id("a").unwrap();
    assert_eq!(doc.attr(a, "title"), Some(r#"{"speed": {{"x": 1}}"#));
    assert_eq!(doc.attr(a, "lang"), Some("5{{gold}}"));
    assert_eq!(text(&doc, "a"), "fn main() { run('{{{{x}}}}'); } costs 5, {{if}}.");
    assert_eq!(text(&doc, "b"), "{{n}}=1 {{n}}=2 ");
    assert_eq!(text(&doc, "c"), "{{a}}5");
    assert_eq!(text(&doc, "d"), "7");
    gold.set(6);
    binds.flush(&mut doc);
    assert_eq!(text(&doc, "a"), "fn main() { run('{{{{x}}}}'); } costs 6, {{if}}.");
    assert_eq!(text(&doc, "c"), "{{a}}6");
}

/// Each is looked at once, however many there are: this took the square of their number.
#[test]
fn many_lone_raws_take_no_longer_than_other_values() {
    let many = "{{raw}}".repeat(100_000);
    let found = markup::fields(&many)
        .map(|f| f.unwrap().body)
        .filter(|b| *b == "raw")
        .count();
    assert_eq!(found, 100_000);
    let mut doc = open(&format!("<p id='a' title='{many}'>{many}</p>"));
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    model.value("raw", &binds.var(7u32));
    bind(&model, &mut binds, &mut doc);
    assert_eq!(doc.text_content(doc.element_by_id("a").unwrap()).len(), 100_000);
}

/// An input made from an input, and so on down, is one expression in the end.
#[test]
fn inputs_of_inputs_have_a_limit() {
    let more = " + 1".repeat(250);
    for (levels, fine) in [(2, true), (30, false)] {
        let mut html = String::from("<template name='x-0'><b>{{t}}</b></template>");
        for i in 1..levels {
            html += &format!(
                "<template name='x-{i}'><x-{} t='{{{{t{more}}}}}'></x-{}></template>",
                i - 1,
                i - 1
            );
        }
        let mut doc = open(&format!("{html}<x-{0} t='{{{{a}}}}'></x-{0}>", levels - 1));
        let mut binds = Bindings::new();
        let model = Model::new(&binds);
        model.value("a", &binds.var(1u32));
        let root = doc.tree().root();
        let errors = model.bind(&mut binds, &mut doc, root).errors;
        assert_eq!(errors.is_empty(), fine, "{levels}: {errors:?}");
    }
}

/// However long or deep what's written is, it's worked out or it's an error.
#[test]
fn expressions_have_limits() {
    let n = 200_000;
    let of = |open: &str, close: &str, n: usize| parse(&format!("{}1{}", open.repeat(n), close.repeat(n)));
    for (open, close) in [
        ("(", ")"),
        ("!", ""),
        ("-", ""),
        ("[", "]"),
        ("{a: ", "}"),
        ("round(", ")"),
        ("t(", ")"),
        ("1 ? ", " : 1"),
    ] {
        let message = of(open, close, n).expect_err(open).message;
        assert!(message.contains("levels deep"), "{open}: {message}");
        assert!(of(open, close, 63).is_ok(), "{open}");
    }
    for more in ["+ 1", "?? 1", "&& 1", "== 1"] {
        let message = of("", more, n).expect_err(more).message;
        assert!(message.contains("more than 256 operators"), "{more}: {message}");
        expr::eval(&of("", more, 256).unwrap(), &Names);
    }
    // Choices in a row are a list, as they're written.
    let choices = |n: usize| {
        let all: String = (0..n).map(|i| format!("gold == {i} ? 'n{i}' : ")).collect();
        parse(&format!("{all}'none'"))
    };
    let last = choices(256).unwrap();
    assert_eq!(expr::eval(&last, &Names).to_string(), "none");
    let Expr::If(_, first, rest) = last else { panic!() };
    assert!(matches!(&*first, Expr::Lit(v) if v.to_string() == "n0"));
    assert!(matches!(&*rest, Expr::If(_, second, _) if matches!(&**second, Expr::Lit(v) if v.to_string() == "n1")));
    assert!(choices(257).is_err());
    assert!(
        of("1 ? 1 : ", "", n)
            .unwrap_err()
            .message
            .contains("more than 256 choices")
    );
    // An attribute of a component is joined as `+` joins.
    let (one, many) = ("{{a}}", "{{a}}".repeat(100_000));
    for (value, fine) in [(one.repeat(200), true), (many, false)] {
        let mut doc = open(&format!(
            "<template name='x-a'><b>{{{{t}}}}</b></template><x-a t='{value}'></x-a>"
        ));
        let mut binds = Bindings::new();
        let model = Model::new(&binds);
        model.value("a", &binds.var(1u32));
        let root = doc.tree().root();
        assert_eq!(model.bind(&mut binds, &mut doc, root).errors.is_empty(), fine);
    }
}

#[test]
fn lone_raws_and_unclosed_braces_say_what_to_write() {
    for (html, why) in [
        ("<p>{{raw}}{<b>a</b>}{{/raw}}</p>", "in the same text"),
        ("<p>{{raw}} a</p>", "in the same text"),
        ("<p>a {{/raw}}</p>", "in the same text"),
        ("<p>a {{ b</p>", "write `{{'{{'}}` to show two braces"),
    ] {
        let mut doc = open(html);
        let mut binds = Bindings::new();
        let root = doc.tree().root();
        let errors = Model::new(&binds).bind(&mut binds, &mut doc, root).errors;
        assert!(errors.iter().any(|e| e.message.contains(why)), "{html}: {errors:#?}");
    }
    // What it says to write is right.
    let mut doc = open(r#"<p id="a">a {{'{{'}} b {{'}}'}}</p>"#);
    let mut binds = Bindings::new();
    bind(&Model::new(&binds), &mut binds, &mut doc);
    assert_eq!(doc.text_content(doc.element_by_id("a").unwrap()), "a {{ b }}");
}

#[test]
fn single_braces_are_text() {
    for text in [
        "{gold}",
        "{0} of {1}",
        r#"{"deep": {"loop": {"a": 1}}}"#,
        "fn main() { if gold { run({a: 1}); } }",
        "a { b",
        "}} a }",
        "{ {gold} }",
    ] {
        let mut doc = open(&format!("<p id='a' title='{text}'>{text}</p>"));
        let mut binds = Bindings::new();
        let model = Model::new(&binds);
        model.value("gold", &binds.var(5u32));
        bind(&model, &mut binds, &mut doc);
        let a = doc.element_by_id("a").unwrap();
        assert_eq!(doc.attr(a, "title"), Some(text));
        assert_eq!(doc.text_content(a), text);
    }
}

/// The closing braces are those after the object's own, with a space before them or not.
#[test]
fn an_object_may_end_right_before_the_closing_braces() {
    for (html, shown) in [
        ("{{json({a: {b: 1}})}}", r#"{"a":{"b":1}}"#),
        ("{{json({a: {b: 1}})}}}", r#"{"a":{"b":1}}}"#),
        ("{{ {a: 1} ? 'yes' : 'no' }}", "yes"),
        ("{{ gold > 9 ? 1 : {a: {b: 1}}}}", "true"),
        ("{{json({a: '}}'})}}{{'}'}}", r#"{"a":"}}"}}"#),
        ("{{'{'}}{{gold}}}", "{5}"),
        ("{{gold}}}", "5}"),
    ] {
        let mut doc = open(&format!("<p id='a'>{html}</p>"));
        let mut binds = Bindings::new();
        let model = Model::new(&binds);
        model.value("gold", &binds.var(5u32));
        bind(&model, &mut binds, &mut doc);
        assert_eq!(doc.text_content(doc.element_by_id("a").unwrap()), shown, "{html}");
    }
}
