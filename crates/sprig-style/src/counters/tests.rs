use super::*;
use crate::{
    props::{Decl, parse},
    token::tokenize,
};
#[test]
fn integer_syntax_preserves_precision_clamps_and_rounds_math() {
    for (css, expected) in [
        ("A 16777217", 16777217),
        ("A 2147483647", i32::MAX),
        ("A 9999999999999999999999", i32::MAX),
        ("A -2147483648", i32::MIN),
        ("A -9999999999999999999999", i32::MIN),
        ("A calc(1.5)", 2),
        ("A calc(-1.5)", -1),
    ] {
        let d = parse("counter-reset", &tokenize(css)).unwrap();
        let Decl::CounterReset(ops) = &d[0] else { panic!() };
        assert_eq!(&*ops[0].name, "A");
        assert_eq!(ops[0].start.value(), Some(expected), "{css}");
    }
    for css in [
        "A 1.0",
        "A 1e2",
        "A 2px",
        "A 20%",
        "none A",
        "A, B",
        "default",
        "reversed()",
        "reversed(A B)",
        "inherit A",
        "",
    ] {
        assert!(parse("counter-reset", &tokenize(css)).is_err(), "{css}");
    }
    let d = parse("counter-reset", &tokenize(r"reversed(Ch\61 pter) reversed(other) 4")).unwrap();
    let Decl::CounterReset(ops) = &d[0] else { panic!() };
    assert_eq!(&*ops[0].name, "Chapter");
    assert_eq!(ops[0].start.value(), None);
    assert!(matches!(ops[0].start, Start::Reversed(_)));
    assert_eq!(ops[1].start.value(), Some(4));
}
#[test]
fn counter_function_syntax_is_strict() {
    for css in [
        "counter(Chapter)",
        "counters(Chapter, '.')",
        "counter(a, upper-roman)",
        r"counters(\41, '\2e ', lower-alpha)",
        "counter(a,none)",
    ] {
        assert!(parse("content", &tokenize(css)).is_ok(), "{css}");
    }
    for css in [
        "counter()",
        "counter(none)",
        "counters(a)",
        "counters(a,b)",
        "counter(a,)",
        "counters(a,'.',)",
        "counter(a,b,c)",
        "counter(a,custom)",
        "counter(a,symbols('x'))",
    ] {
        assert!(parse("content", &tokenize(css)).is_err(), "{css}");
    }
}
#[test]
fn representations_cover_boundaries_and_decimal_fallback() {
    for (style, n, want) in [
        (Style::DecimalLeadingZero, -5, "-05"),
        (Style::DecimalLeadingZero, 0, "00"),
        (Style::LowerAlpha, 26, "z"),
        (Style::LowerAlpha, 27, "aa"),
        (Style::UpperAlpha, 703, "AAA"),
        (Style::LowerGreek, 24, "ω"),
        (Style::LowerGreek, 25, "αα"),
        (Style::UpperRoman, 1999, "MCMXCIX"),
        (Style::LowerRoman, 3999, "mmmcmxcix"),
        (Style::LowerRoman, 4000, "4000"),
        (Style::LowerAlpha, 0, "0"),
        (Style::UpperRoman, -1, "-1"),
        (Style::Square, -1, "▪"),
        (Style::None, 44, ""),
    ] {
        assert_eq!(style.format(n), want);
    }
    assert_eq!(Style::Decimal.format(i32::MIN), "-2147483648");
}

#[test]
fn counter_animation_reports_the_current_limit() {
    let mut diagnostics = Vec::new();
    crate::parse_sheet(
        "@keyframes count {from{counter-reset:n;counter-increment:n;counter-set:n}}",
        sprig_dom::SourceId(0),
        0,
        crate::Origin::Author,
        &mut sprig_dom::Atoms::default(),
        &mut diagnostics,
    );
    assert_eq!(diagnostics.iter().filter(|d| d.code == "not-animated").count(), 3);
}
