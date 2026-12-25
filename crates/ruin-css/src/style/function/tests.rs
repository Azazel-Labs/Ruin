use super::*;
use crate::dom::Atoms;
use crate::style::StyleSheet;
use crate::style::sheet::{Origin, parse_sheet};

fn sheet(css: &str) -> (StyleSheet, Vec<Diagnostic>) {
    let mut atoms = Atoms::default();
    let mut diags = Vec::new();
    let s = parse_sheet(css, SourceId(0), 0, Origin::Author, &mut atoms, &mut diags);
    (s, diags)
}

fn codes(css: &str) -> Vec<&'static str> {
    sheet(css).1.iter().map(|d| d.code).collect()
}

#[test]
fn reads_parameters_types_defaults_and_locals() {
    let (s, d) = sheet(
        "@layer kit { @function --gap(--n <number>, --unit type(<length> | <percentage>): 4px, --rest: {a, b}) returns <length> {
            --twice: calc(var(--n) * 2);
            @media (width > 400px) { result: calc(var(--twice) * var(--unit)); }
            @supports (display: grid) { --x: 1; }
            @supports (display: bogus) { --y: 1; }
        } }
        a { color: red }",
    );
    assert!(d.is_empty(), "{d:?}");
    let f = &s.functions[0];
    assert_eq!(f.signature(), "--gap(--n, --unit, --rest)");
    assert_eq!(f.parameters[0].default, None);
    assert_eq!(f.parameters[1].default.as_deref(), Some("4px"));
    assert_eq!(f.parameters[2].default.as_deref(), Some("a, b"));
    assert_eq!(f.returns.to_string(), "<length>");
    let body: Vec<_> = f.body.iter().map(|l| (l.name.as_deref(), &*l.value, l.media)).collect();
    assert_eq!(
        body,
        [
            (Some("--twice"), "calc(var(--n) * 2)", None),
            (None, "calc(var(--twice) * var(--unit))", Some(0)),
            (Some("--x"), "1", None),
        ]
    );
    assert_eq!(f.layer, Some(0));
    assert_eq!(s.rules.len(), 1);
}

#[test]
fn says_whats_wrong_with_a_rule() {
    for (css, code) in [
        ("@function gap() { result: 1px }", "invalid-function-rule"),
        ("@function --gap { result: 1px }", "invalid-function-rule"),
        ("@function --gap(--a, --a) { result: 1px }", "invalid-function-rule"),
        ("@function --gap(size) { result: 1px }", "invalid-function-rule"),
        (
            "@function --gap(--a <length> | auto) { result: 1px }",
            "invalid-function-rule",
        ),
        (
            "@function --gap(--a <length>: red) { result: 1px }",
            "invalid-function-rule",
        ),
        ("@function --gap() of <length> { result: 1px }", "invalid-function-rule"),
        ("@function --gap();", "invalid-function-rule"),
        ("@function --gap() { }", "no-function-result"),
        ("@function --gap(--a <url>) { result: 1px }", "unchecked-function-type"),
        ("@function --gap() { result: 1px; color: red }", "not-in-function"),
        ("@function --gap() { result: 1px; b { } }", "expected-declaration"),
        (
            "@function --gap() { result: 1px !important; result: 2px }",
            "invalid-value",
        ),
        (
            "@function --gap() { result: 1px; @container (width > 1px) { result: 2px } }",
            "unsupported-in-function",
        ),
    ] {
        assert_eq!(codes(css), [code], "{css}");
    }
}

#[test]
fn checks_how_values_are_written() {
    for css in [
        "a { width: --f() }",
        "a { width: --f(1px, {2px, 3px}) }",
        "a { width: if(style(--a): 1px; else: 2px;) }",
        "a { width: if(media(width > 1px): 1px) }",
        "a { width: inherit(--a, 1px) }",
        "a { --b: if(else: ) }",
    ] {
        assert!(codes(css).is_empty(), "{css}");
    }
    for css in [
        "a { width: --f(1px,) }",
        "a { width: --f({}) }",
        "a { width: --f({1px} 2px) }",
        "a { width: if() }",
        "a { width: if(1px) }",
        "a { width: if(: 1px) }",
        "a { width: inherit(a) }",
        "a { width: inherit() }",
    ] {
        assert_eq!(codes(css), ["invalid-value"], "{css}");
    }
}

#[test]
fn keyframes_and_position_try_say_they_cant_call() {
    let (s, d) =
        sheet("@keyframes k { to { opacity: --f(); --x: if(else: 1) } } @position-try --p { top: inherit(--t) }");
    assert_eq!(d.iter().map(|d| d.code).collect::<Vec<_>>(), ["unsupported-value"; 3]);
    assert!(s.keyframes[0].frames[0].declarations.is_empty());
}
