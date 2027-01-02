use super::*;
use crate::style::props::{Decl, DeclError, parse};
use crate::style::token::tokenize;
#[test]
fn parses_pairs_escapes_keywords_and_rejects_incomplete_lists() {
    let parsed = parse("quotes", &tokenize(r#""\ab" "\bb" "[" "]" "#)).unwrap();
    let [Decl::Quotes(q)] = parsed.as_slice() else {
        panic!("quotes")
    };
    assert_eq!(q.mark("en", 0, false), "«");
    assert_eq!(q.mark("en", 0, true), "»");
    assert_eq!(q.mark("en", 55, false), "[");
    assert!(parse("quotes", &tokenize(r#""" """#)).is_ok());
    for value in ["", "one", "auto none", "'one'", "'a' 'b' 'c'", "'a', 'b'"] {
        assert!(parse("quotes", &tokenize(value)).is_err(), "{value}");
    }
    assert!(matches!(
        parse("quotes", &tokenize("match-parent")),
        Err(DeclError::UnsupportedValue { .. })
    ));
    for value in [
        "OPEN-QUOTE close-quote no-open-quote no-close-quote",
        r#"\6f pen-quote 'x' attr(title) close-quote"#,
    ] {
        assert!(parse("content", &tokenize(value)).is_ok(), "{value}");
    }
    assert!(matches!(
        parse("content", &tokenize("unknown-quote")),
        Err(DeclError::Invalid { .. })
    ));
}
#[test]
fn pinned_locale_data_and_registry_aliases_resolve_marks() {
    let q = Quotes::Auto;
    for (lang, open, close, inner) in [
        ("en", "“", "”", "‘"),
        ("de", "„", "“", "‚"),
        ("ja", "「", "」", "『"),
        ("en-GB", "“", "”", "‘"),
    ] {
        assert_eq!(q.mark(lang, 0, false), open, "{lang}");
        assert_eq!(q.mark(lang, 0, true), close);
        assert_eq!(q.mark(lang, 1, false), inner);
        assert_eq!(q.mark(lang, 20, false), inner);
    }
    assert_eq!(automatic("iw"), automatic("he"));
    assert_eq!(automatic("zh-yue-Hant-HK"), automatic("yue-Hant-HK"));
    assert_eq!(automatic("DE-de-u-ca-gregory"), automatic("de-DE"));
    assert_eq!(automatic("unknown"), automatic("en"));
    assert_eq!(automatic(""), automatic("en"));
}

#[test]
fn unsupported_quote_animation_is_diagnosed() {
    let mut diagnostics = Vec::new();
    crate::style::parse_sheet(
        "@keyframes quotes {from{quotes:none;content:open-quote}to{quotes:auto}}",
        crate::dom::SourceId(0),
        0,
        crate::style::Origin::Author,
        &mut crate::dom::Atoms::default(),
        &mut diagnostics,
    );
    assert_eq!(diagnostics.iter().filter(|d| d.code == "not-animated").count(), 3);
}
