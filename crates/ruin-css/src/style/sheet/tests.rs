
use super::*;
use crate::style::values::{ColorValue, Length};

fn sheet(css: &str) -> (StyleSheet, Vec<Diagnostic>) {
    let mut atoms = Atoms::default();
    let mut diags = Vec::new();
    let s = parse_sheet(css, SourceId(0), 0, Origin::Author, &mut atoms, &mut diags);
    (s, diags)
}

fn codes(d: &[Diagnostic]) -> Vec<&'static str> {
    d.iter().map(|d| d.code).collect()
}

#[test]
fn parses_rules_and_declarations() {
    let (s, d) = sheet(":root { --accent: #f00 } .a, b > i { color: red; padding: 1px 2px; color: var(--accent) }");
    assert!(d.is_empty(), "{d:?}");
    assert_eq!(s.rules.len(), 2);
    let r = &s.rules[1];
    assert_eq!(r.selectors.len(), 2);
    assert_eq!(r.declarations.len(), 6);
    assert!(matches!(&r.declarations[0].decl, Decl::Color(ColorValue::Color(_))));
    assert!(matches!(&r.declarations[5].decl, Decl::Pending { name: "color", .. }));
    assert!(matches!(&s.rules[0].declarations[0].decl, Decl::Custom(n, v) if &**n == "--accent" && &**v == "#f00"));
}

#[test]
fn keeps_going_past_mistakes() {
    let css = "@media (x) { a { color: red } }\na { colr: red; width: banana; box-decoration-break: clone; color: blue !important }\np || q { color: red }\nb { margin: 0 }";
    let (s, d) = sheet(css);
    assert_eq!(
        codes(&d),
        [
            "unsupported-media-feature",
            "unknown-property",
            "invalid-value",
            "unsupported-property",
            "unsupported-selector"
        ]
    );
    assert_eq!(s.rules.len(), 3);
    assert!(s.rules[0].media.is_some());
    assert_eq!(s.rules[1].declarations.len(), 1);
    assert_eq!(s.rules[2].declarations.len(), 4);
    // The invalid value's span covers the value.
    let inv = &d[2];
    assert_eq!(&css[inv.span.start as usize..inv.span.end as usize], "banana");
}

/// CSS that's right but that Ruin doesn't support yet is a warning, never called unknown or taken for a typo.
#[test]
fn css_ruin_doesnt_support_yet_isnt_unknown() {
    let (s, d) = sheet("a { zoom: 2; shape-rendering: auto; font-language-override: 'SRB'; color: red }");
    assert_eq!(codes(&d), ["unsupported-property"; 3]);
    assert!(d.iter().all(|d| d.severity == crate::dom::Severity::Warning), "{d:?}");
    assert!(
        !d.iter().any(|d| d.help.as_deref().unwrap().contains("did you mean")),
        "{d:?}"
    );
    assert_eq!(s.rules[0].declarations.len(), 1);
    let (_, d) = sheet("a { font-langage-override: normal }");
    assert_eq!(codes(&d), ["unknown-property"]);
    assert!(props::NOT_YET.is_sorted());
}

/// A misspelled keyword is an error naming the one it's close to, and real `display` values Ruin leaves out
/// say what to use.
#[test]
fn misspelled_keywords_get_a_suggestion() {
    for (css, fix) in [
        ("a { display: flexx }", "did you mean `flex`?"),
        ("a { position: absolut }", "did you mean `absolute`?"),
    ] {
        let (_, d) = sheet(css);
        assert_eq!(codes(&d), ["invalid-value"], "{css}");
        assert!(d[0].help.as_deref().unwrap().starts_with(fix), "{css}: {d:?}");
    }
    let (_, d) = sheet("a { width: banana } b { width: 3 } c { display: block none }");
    assert!(
        !d.iter().any(|d| d.help.as_deref().unwrap().contains("did you mean")),
        "{d:?}"
    );
    let (_, d) = sheet("a { display: block ruby } b { display: run-in } c { display: -moz-box }");
    assert_eq!(codes(&d), ["unsupported-value"; 3]);
    assert_eq!(
        d[0].help.as_deref(),
        Some("this display combination is not implemented")
    );
}

#[test]
fn inline_style_spans_point_into_the_page() {
    let mut diags = Vec::new();
    let decls = parse_inline("width: 10px; heigth: 2px", SourceId(0), 100, &mut diags);
    assert_eq!(
        decls[0].decl,
        Decl::Width(crate::style::values::Size::Length(Length::Px(10.0)))
    );
    assert_eq!(diags[0].span, Span::new(113, 119));
}

#[test]
fn position_try_rules_keep_what_they_can_set() {
    let (s, d) = sheet(
        "@position-try --below { top: anchor(bottom); color: red; width: 10px !important; position-area: bottom } \
             @position-try { top: 0 }",
    );
    assert_eq!(
        codes(&d),
        [
            "not-in-position-try",
            "important-position-try",
            "expected-position-try-name"
        ]
    );
    assert_eq!(s.position_tries.len(), 1);
    let r = &s.position_tries[0];
    assert_eq!(r.name, crate::style::anchor::AnchorName::new("--below"));
    assert_eq!(r.declarations.len(), 2);
}
