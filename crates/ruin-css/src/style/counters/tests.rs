use super::*;
use crate::style::{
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
        "counter(a,symbols('x'))",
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
        "counter(a,default)",
        "counter(a,symbols())",
    ] {
        assert!(parse("content", &tokenize(css)).is_err(), "{css}");
    }
}

#[test]
fn anonymous_styles_share_strict_syntax_across_all_consumers() {
    use crate::style::lists::Type;
    for css in [
        "symbols('x')",
        "symbols(cyclic 'a' 'b')",
        "symbols(numeric '0' '1')",
        "symbols(alphabetic 'aa' 'bb')",
        "symbols(symbolic '')",
        "symbols(fixed 'a')",
        r"s\79 mbols(CYCLIC '\2605' '')",
    ] {
        let decl = parse("list-style-type", &tokenize(css)).unwrap();
        let Decl::ListStyleType(Type::Counter(style)) = &decl[0] else {
            panic!("{css}")
        };
        assert_eq!(style.suffix(), " ");
        let short = parse("list-style", &tokenize(&format!("inside {css} none"))).unwrap();
        assert_eq!(short[0], decl[0]);
        for content in [format!("counter(n,{css})"), format!("counters(n,'.',{css})")] {
            let c = parse("content", &tokenize(&content)).unwrap();
            let Decl::Content(crate::style::computed::Content::Parts(parts)) = &c[0] else {
                panic!()
            };
            let crate::style::computed::ContentPart::Counter(reference) = &parts[0] else {
                panic!()
            };
            assert_eq!(&reference.style, style);
        }
    }
    for css in [
        "symbols()",
        "symbols(numeric 'a')",
        "symbols(alphabetic '')",
        "symbols(fixed 2 'a')",
        "symbols('a', 'b')",
        "symbols(foo 'a')",
        "symbols(foo)",
        "symbols(cyclic)",
        "symbols(cyclic a)",
        "symbols('a' cyclic)",
        "symbols(none)",
        "symbols(url(a.png))",
        "symbols('a' linear-gradient(red,blue))",
    ] {
        for (property, value) in [
            ("list-style-type", css.to_owned()),
            ("list-style", css.to_owned()),
            ("content", format!("counter(n,{css})")),
            ("content", format!("counters(n,'.',{css})")),
        ] {
            assert!(parse(property, &tokenize(&value)).is_err(), "{property}: {value}");
        }
    }
}

#[test]
fn anonymous_systems_cover_negative_zero_cycles_and_extreme_values() {
    use SymbolsSystem::*;
    for (system, values, expected) in [
        (
            Cyclic,
            vec![i32::MIN, -2, -1, 0, 1, 2, 3, i32::MAX],
            vec!["b", "b", "a", "b", "a", "b", "a", "a"],
        ),
        (Fixed, vec![-1, 0, 1, 2, 3], vec!["-1", "0", "a", "b", "3"]),
        (
            Symbolic,
            vec![-1, 0, 1, 2, 3, 4, 5],
            vec!["-1", "0", "a", "b", "aa", "bb", "aaa"],
        ),
        (
            Alphabetic,
            vec![-1, 0, 1, 2, 3, 4, 5, 6, 7],
            vec!["-1", "0", "a", "b", "aa", "ab", "ba", "bb", "aaa"],
        ),
        (
            Numeric,
            vec![-3, -1, 0, 1, 2, 3, 4],
            vec!["-bb", "-b", "a", "b", "ba", "bb", "baa"],
        ),
    ] {
        let style = Symbols::new(system, Arc::from([Arc::from("a"), Arc::from("b")])).unwrap();
        for (value, expected) in values.into_iter().zip(expected) {
            assert_eq!(style.format(value), expected, "{system:?} {value}");
        }
    }
    let binary = Symbols::new(Numeric, Arc::from([Arc::from("0"), Arc::from("1")])).unwrap();
    assert_eq!(binary.format(i32::MIN), format!("-1{}", "0".repeat(31)));
    assert_eq!(binary.format(i32::MAX), "1".repeat(31));
    let empty = Symbols::new(Symbolic, Arc::from([Arc::from("")])).unwrap();
    assert_eq!(empty.format(i32::MAX), "");
    let stars = Symbols::new(Symbolic, Arc::from([Arc::from("★")])).unwrap();
    assert_eq!(stars.format(256), "★".repeat(256));
    assert_eq!(stars.format(257), "257");
    assert_eq!(stars.format(i32::MAX), i32::MAX.to_string());
    let long = Symbols::new(Cyclic, Arc::from([Arc::from("★".repeat(257))])).unwrap();
    assert_eq!(long.format(1), "1");
    assert!(Symbols::new(Cyclic, Arc::from([])).is_none());
    assert!(Symbols::new(Numeric, Arc::from([Arc::from("x")])).is_none());
}
#[test]
fn representations_cover_boundaries_and_decimal_fallback() {
    for (style, n, want) in [
        (Style::DecimalLeadingZero, -5, "-5"),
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
    crate::style::parse_sheet(
        "@keyframes count {from{counter-reset:n;counter-increment:n;counter-set:n}}",
        crate::dom::SourceId(0),
        0,
        crate::style::Origin::Author,
        &mut crate::dom::Atoms::default(),
        &mut diagnostics,
    );
    assert_eq!(diagnostics.iter().filter(|d| d.code == "not-animated").count(), 3);
}
