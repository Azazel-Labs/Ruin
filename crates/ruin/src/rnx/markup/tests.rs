use super::*;
use crate::rnx::types::Type;

fn compiled(text: &str) -> (String, Found) {
    let mut found = Found::default();
    let c = compile("a.rnx", text, &mut found).unwrap_or_else(|m| panic!("{}: {m:?}", &text[m.span.clone()]));
    (c.code, found)
}

#[track_caller]
fn becomes(text: &str, code: &str) {
    let words = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    assert_eq!(words(&compiled(text).0), words(code), "{text}");
}

#[track_caller]
fn is_wrong(text: &str, at: &str, message: &str) {
    let mistake = compile("a.rnx", text, &mut Found::default()).unwrap_err();
    assert_eq!(&text[mistake.span.clone()], at, "{mistake:?}");
    let said = format!("{} {}", mistake.message, mistake.help.unwrap_or_default());
    assert!(said.contains(message), "{said}");
}

#[test]
fn elements_become_calls() {
    becomes("<br>", "::ruin::element(0, [], [])");
    becomes(
        "<p id=\"a\" lang={l}>Hi, {n}!</p>",
        "::ruin::element(0, [{l}, ], [\"Hi, \", {n}, \"!\", ])",
    );
    becomes("<><i/>a</>", "::ruin::list([::ruin::element(0, [], []), \"a\", ])");
    becomes(
        "<p>&lt;b&gt; \"Café\" — 5€</p>",
        "::ruin::element(0, [], [\"<b> \\\"Café\\\" — 5€\", ])",
    );
    let (_, found) = compiled("fn A() {\n  é(<b class=\"x\" key={k} title={t}/>)\n}");
    let site = &found.sites[0];
    assert_eq!(
        (site.line, site.column, &*site.function, site.key),
        (2, 5, "A", Some(0))
    );
    assert_eq!(site.fixed[..], [("class".into(), "x".into())]);
    assert_eq!(
        site.given[..],
        [("key".into(), Given::Code), ("title".into(), Given::Code)]
    );
}

#[test]
fn components_are_told_what_they_re_given() {
    becomes(
        "<Boat name=\"Tern\" of={b} new/>",
        r#"::ruin::component(0, Boat, ["Tern", {b}, true, ], [])"#,
    );
    becomes(
        "<a::Boat key={1}>x</a::Boat>",
        r#"::ruin::component(0, a::Boat, [{1}, ], ["x", ])"#,
    );
    becomes(
        "<Provide theme={t}>x</Provide>",
        r#"::ruin::component(0, (), [{t}, ], ["x", ])"#,
    );
}

#[test]
fn a_spread_keeps_its_place_among_the_attributes() {
    let (code, found) = compiled("<p id=\"a\" {..more} lang=\"en\"/>");
    assert_eq!(code, "::ruin::element(0, [\"a\", {more}, \"en\", ], [])");
    let kinds = found.sites[0].given.iter().map(|g| g.1).collect::<Vec<_>>();
    assert_eq!(kinds, [Given::Text, Given::Spread, Given::Text]);
    assert!(found.sites[0].fixed.is_empty());
    becomes("<A {...more}/>", "::ruin::component(0, A, [{more}, ], [])");
    is_wrong("<p {more}/>", "{", "`more={more}`");
}

#[test]
fn a_comment_can_be_among_the_attributes() {
    let expected = r#"::ruin::component(0, A, ["a", {b}, ], [])"#;
    becomes("<A // it's <one>\n  a=\"a\" /* c=\"c\" */ b={b} // > {\n/>", expected);
    is_wrong("<p id=\"a\" /* b>", "/*", "never closed");
    is_wrong("<p {/* b */}>", "{", "needs no braces");
}

#[test]
fn a_component_names_its_props_where_its_arguments_are() {
    becomes(
        "fn A({ name: String, big = f(1, 2), note?, children, ..rest }) { name }",
        "fn A(__props){ let __props = ::ruin::props(0, __props); let name = __props[\"name\"]; \
         let big = match __props.get(\"big\") { Some(given) => given, None => {f(1, 2)} }; \
         let note = __props[\"note\"]; let children = __props[\"children\"]; let rest = __props[\"..\"]; name }",
    );
    let (_, found) = compiled("fn A({ name: String, big = 1, of?: Vec<game::Boat>, }) {}");
    let signature = &found.signatures[0];
    assert_eq!((&*signature.function, signature.rest), ("A", false));
    let props = signature.props.iter().map(|p| (&*p.name, p.needed, p.of.clone()));
    assert_eq!(
        props.collect::<Vec<_>>(),
        [
            ("name", Needed::Yes, Type::Text),
            ("big", Needed::Default, Type::Any),
            ("of", Needed::Optional, Type::List(Box::new(Type::Named("Boat".into())))),
        ]
    );
    // One that takes what it's given whole is as it's written.
    becomes("fn A(p) { p }", "fn A(p) { p }");
    is_wrong("fn A({ a: string }) {}", "string", "`String`");
    is_wrong("fn A({ a: Option<i64> }) {}", "Option<i64>", "`name?: i64`");
    is_wrong("fn A({ a, a }) {}", "a", "already");
    is_wrong("fn A({ ..a, b }) {}", "..a", "the last");
    is_wrong("fn A({ a }, b) {}", "b", "all it's given");
}

#[test]
fn a_hook_is_known_by_its_name() {
    becomes(
        "fn A() { let open = use_state(false); use_effect(|| 1, []); use_effect(|| 2); let r = use_ref(); }",
        "fn A() { let open = ::ruin::use_state(\"A.open\", false); ::ruin::use_effect(\"A#1\", || 1, []); \
         ::ruin::use_effect(\"A#2\", || 2); let r = ::ruin::use_ref(\"A.r\", ); }",
    );
    // What ends the line before is a comment's.
    becomes("// Of it.\nuse_state(1)", "// Of it. ::ruin::use_state(\"#1\", 1)");
    for code in [
        "a.use_state(1)",
        "a. /* of it */ use_state(1)",
        "my::use_state(1)",
        "fn use_state(a) {}",
        "let use_state = 1;",
    ] {
        becomes(code, code);
    }
}

#[test]
fn a_loop_is_the_list_of_what_it_made() {
    becomes(
        "<p>{for x in xs { x }}</p>",
        "::ruin::element(0, [], [{ let made = []; for x in xs { made.push({ x }); } made }, ])",
    );
}

#[test]
fn an_if_without_an_else_has_one() {
    becomes("if a { b }", "if a { b } else {}");
    becomes(
        "if a { b } else if let Some(c) = d { e }",
        "if a { b } else if let Some(c) = d { e } else {}",
    );
    becomes("if a { b } // not c\n else { c }", "if a { b } // not c\n else { c }");
    becomes(
        "if f(#{a: 1}) { if b { c } }",
        "if f(#{a: 1}) { if b { c } else {} } else {}",
    );
    becomes(
        "match a { b if c => { d } _ => { e } }",
        "match a { b if c => { d } _ => { e } }",
    );
}

#[test]
fn an_if_let_reads_its_value_before_it_names_what_is_in_it() {
    becomes(
        "if let Some(a) = a.b { a }",
        "{ let __of = ( a.b ); if let Some(a) = __of { a } else {}}",
    );
    becomes(
        "if x { 1 } else if let Some(a) = a { 2 } else if let Some(b) = b { 3 } else { 4 } + 5",
        "if x { 1 } else { let __of = ( a ); if let Some(a) = __of { 2 } else { let __of = ( b ); if let Some(b) = __of { 3 } \
         else { 4 }}} + 5",
    );
    becomes(
        "if let Some(a) = b(\"a\") { a }",
        "{ let __of = ( b(\"a\") ); if let Some(a) = __of { a } else {}}",
    );
    becomes("if let Some(a) = b { a }", "if let Some(a) = b { a } else {}");
}

#[test]
fn a_question_mark_after_a_value_is_no_ternary() {
    is_wrong("let a = b ? 1 : 2;", "?", "if a { b } else { c }");
    is_wrong("<p>{a ? <i/> : ()}</p>", "?", "if a { b } else { c }");
    for code in ["let a = b()?;", "f(a?, b)", "a?.b", "a? < b"] {
        becomes(code, code);
    }
}

#[test]
fn less_than_is_no_element() {
    for code in [
        "a <b && c> d",
        "v.collect::<Vec>()",
        "a() <b",
        "\"<b>\" // <i>\n",
        "`<b>${a <b}`",
        "'<'",
    ] {
        becomes(code, code);
    }
    becomes("return <i/>", "return ::ruin::element(0, [], [])");
    becomes("let a = 1;\n<i/>", "let a = 1;\n::ruin::element(0, [], [])");
}

#[test]
fn text_is_as_jsx_has_it() {
    use super::text::said;
    assert_eq!(said("\n   one\n   two \n"), "one two");
    assert_eq!(said(" a "), " a ");
    assert_eq!(said("\n  "), "");
}

#[test]
fn a_style_keeps_its_place() {
    let text = "fn a() {}\n<style>\n  p { color: red }\n</style>\n";
    let c = compile("a.rnx", text, &mut Found::default()).unwrap();
    assert_eq!(c.css.find("p {"), text.find("p {"));
    assert_eq!(c.css.trim(), "p { color: red }");
    assert!(!c.code.contains("red"));
}

#[test]
fn a_style_in_a_component_is_for_what_is_written_in_it() {
    let text = "<style>a {}</style>\nfn a() {\n  <style>b {}</style>\n  <p>x<style>c {}</style> y</p>\n}\n\
                fn b() { <i/> }\nfn c() { <b/> <style>\n d {} </style> }";
    let mut found = Found::default();
    let c = compile("a.rnx", text, &mut found).unwrap();
    assert_eq!(c.css.trim(), "a {}");
    let [(a, in_a), (third, in_c)] = &c.styles[..] else {
        panic!("{:?}", c.styles)
    };
    assert_eq!((&**a, &**third), ("a.rnx:a", "a.rnx:c"));
    for (css, rule) in [(in_a, "b {}"), (in_a, "c {}"), (in_c, "d {}")] {
        assert_eq!(css.find(rule), text.find(rule));
    }
    assert_eq!(in_a.split_whitespace().collect::<String>(), "b{}c{}");
    let of: Vec<_> = found.sites.iter().map(|s| (&*s.tag, s.styled_by.as_deref())).collect();
    assert_eq!(of, [("p", Some("a.rnx:a")), ("i", None), ("b", Some("a.rnx:c"))]);
    assert!(!c.code.contains("{}"), "{}", c.code);
    assert!(c.code.contains(r#"["x", " y", ]"#), "{}", c.code);
    let wrong = compile("a.rnx", "fn a() { <style media='print'>a {}</style> }", &mut found).unwrap_err();
    assert_eq!(wrong.span, 9..15);
    assert!(wrong.help.unwrap().contains("for this component"));
}

#[test]
fn code_is_traced_to_the_file() {
    let text = "fn a({ x = four }) {\n  <p title={uno} {..five}>x {for t in list { <b>{two}</b> }}</p>;\n  \
                let s = use_state(six); three\n}";
    let c = compile("a.rnx", text, &mut Found::default()).unwrap();
    for word in ["uno", "list", "two", "three", "four", "five", "six"] {
        let at = c.code.find(word).unwrap();
        assert_eq!(&text[c.place(at..at + word.len())], word);
    }
}
