//! Text properties: spacing, breaking, overflow, shadows, case, decoration, fitting and clamping.

use super::*;

#[test]
fn letter_spacing_parses() {
    assert_eq!(
        parse_str("letter-spacing", "normal").unwrap(),
        [Decl::LetterSpacing(Length::ZERO)]
    );
    assert_eq!(
        parse_str("letter-spacing", "-0.5px").unwrap(),
        [Decl::LetterSpacing(Length::Px(-0.5))]
    );
    assert_eq!(
        parse_str("letter-spacing", "0.1em").unwrap(),
        [Decl::LetterSpacing(Length::Em(0.1))]
    );
    assert!(matches!(
        parse_str("letter-spacing", "wide"),
        Err(DeclError::Invalid { .. })
    ));
}

#[test]
fn word_breaking_parses() {
    assert_eq!(
        parse_str("overflow-wrap", "anywhere").unwrap(),
        [Decl::OverflowWrap(OverflowWrap::Anywhere)]
    );
    assert_eq!(
        parse_str("word-wrap", "break-word").unwrap(),
        [Decl::OverflowWrap(OverflowWrap::BreakWord)]
    );
    assert_eq!(
        parse_str("word-break", "break-all").unwrap(),
        [Decl::WordBreak(WordBreak::BreakAll)]
    );
    assert_eq!(
        parse_str("word-break", "keep-all").unwrap(),
        [Decl::WordBreak(WordBreak::KeepAll)]
    );
    assert!(matches!(
        parse_str("word-break", "loose"),
        Err(DeclError::Invalid { .. })
    ));
}

#[test]
fn text_overflow_parses() {
    assert_eq!(
        parse_str("text-overflow", "ellipsis").unwrap(),
        [Decl::TextOverflow(TextOverflow::Ellipsis)]
    );
    assert_eq!(
        parse_str("text-overflow", "CLIP").unwrap(),
        [Decl::TextOverflow(TextOverflow::Clip)]
    );
    assert!(matches!(
        parse_str("text-overflow", "fade"),
        Err(DeclError::Invalid { .. })
    ));
    assert!(matches!(
        parse_str("text-overflow", "\"--\""),
        Err(DeclError::UnsupportedValue { .. })
    ));
}

#[test]
fn text_shadow_parses() {
    let v = parse_str("text-shadow", "0 1px 2px rgba(0,0,0,.5), red 1px 1px").unwrap();
    let [Decl::TextShadow(s)] = &v[..] else { panic!("{v:?}") };
    assert_eq!(
        (s.len(), s[0].blur, s[1].color),
        (2, Length::Px(2.0), ColorValue::Color(Color::from_hex(0xff0000)))
    );
    assert_eq!(
        parse_str("text-shadow", "none").unwrap(),
        [Decl::TextShadow(Arc::from([]))]
    );
    for v in ["inset 1px 1px red", "1px 1px 1px 1px", "1px red"] {
        assert!(
            matches!(parse_str("text-shadow", v), Err(DeclError::Invalid { .. })),
            "{v}"
        );
    }
}

#[test]
fn text_transform_parses() {
    assert_eq!(
        parse_str("text-transform", "Uppercase").unwrap(),
        [Decl::TextTransform(TextTransform::Uppercase)]
    );
    assert_eq!(
        parse_str("text-transform", "capitalize").unwrap(),
        [Decl::TextTransform(TextTransform::Capitalize)]
    );
    assert!(matches!(
        parse_str("text-transform", "full-width"),
        Err(DeclError::UnsupportedValue { .. })
    ));
    assert!(matches!(
        parse_str("text-transform", "upper"),
        Err(DeclError::Invalid { .. })
    ));
    // Each word's first letter, after any punctuation, but not a letter after a digit or an apostrophe.
    let case = |t: TextTransform, s: &str| {
        let mut out = String::new();
        let mut in_word = false;
        for c in s.chars() {
            if c.is_whitespace() {
                in_word = false;
                out.push(c);
            } else {
                t.push(c, &mut in_word, &mut out);
            }
        }
        out
    };
    assert_eq!(
        case(TextTransform::Capitalize, "hello (big) world, it's 1st élan"),
        "Hello (Big) World, It's 1st Élan"
    );
    assert_eq!(case(TextTransform::Uppercase, "straße"), "STRASSE");
    assert_eq!(case(TextTransform::Lowercase, "ÉLAN Now"), "élan now");
    assert_eq!(case(TextTransform::None, "As Is"), "As Is");
}

#[test]
fn text_decoration_parses() {
    let lines = |underline, overline, line_through| DecorationLines {
        underline,
        overline,
        line_through,
    };
    let red = ColorValue::Color(Color::from_hex(0xff0000));
    assert_eq!(
        parse_str("text-decoration", "underline").unwrap(),
        [
            Decl::TextDecorationLine(lines(true, false, false)),
            Decl::TextDecorationColor(ColorValue::CurrentColor),
            Decl::TextDecorationStyle(DecorationStyle::Solid),
            Decl::TextDecorationThickness(DecorationThickness::Auto)
        ]
    );
    assert_eq!(
        parse_str("text-decoration", "red wavy overline UNDERLINE").unwrap(),
        [
            Decl::TextDecorationLine(lines(true, true, false)),
            Decl::TextDecorationColor(red),
            Decl::TextDecorationStyle(DecorationStyle::Wavy),
            Decl::TextDecorationThickness(DecorationThickness::Auto)
        ]
    );
    assert_eq!(
        parse_str("text-decoration", "none").unwrap()[0],
        Decl::TextDecorationLine(lines(false, false, false))
    );
    assert_eq!(
        parse_str("text-decoration-line", "line-through").unwrap(),
        [Decl::TextDecorationLine(lines(false, false, true))]
    );
    assert_eq!(
        parse_str("text-decoration-color", "red").unwrap(),
        [Decl::TextDecorationColor(red)]
    );
    for (v, style) in [
        ("solid", DecorationStyle::Solid),
        ("double", DecorationStyle::Double),
        ("Dotted", DecorationStyle::Dotted),
        ("dashed", DecorationStyle::Dashed),
        ("wavy", DecorationStyle::Wavy),
    ] {
        assert_eq!(
            parse_str("text-decoration-style", v).unwrap(),
            [Decl::TextDecorationStyle(style)]
        );
    }
    for (name, value) in [
        ("text-decoration", "underline underline"),
        ("text-decoration", "underline dashed wavy"),
        ("text-decoration", "underline red blue"),
        ("text-decoration", "none underline"),
        ("text-decoration-line", "red"),
        ("text-decoration-style", "thick"),
    ] {
        assert!(
            matches!(parse_str(name, value), Err(DeclError::Invalid { .. })),
            "{name}: {value}"
        );
    }
    assert!(matches!(
        parse_str("text-decoration-line", "blink"),
        Err(DeclError::UnsupportedValue { .. })
    ));
}

#[test]
fn decoration_thickness_parses_and_shorthand_resets_it() {
    for value in [
        "auto",
        "FROM-FONT",
        "0",
        "-2px",
        "10%",
        ".2em",
        "calc(1px + 2%)",
        "thin",
        "medium",
        "thick",
    ] {
        assert!(matches!(
            parse_str("text-decoration-thickness", value).unwrap().as_slice(),
            [Decl::TextDecorationThickness(_)]
        ));
        assert!(
            parse_str("text-decoration", &format!("red {value} underline wavy")).is_ok(),
            "{value}"
        );
    }
    for (name, value) in [
        ("text-decoration-thickness", "2"),
        ("text-decoration-thickness", "2px 3px"),
        ("text-decoration-thickness", "none"),
        ("text-decoration", "underline auto from-font"),
        ("text-decoration", "2px 5%"),
    ] {
        assert!(parse_str(name, value).is_err(), "{name}: {value}");
    }
    let reset = parse_str("text-decoration", "overline").unwrap();
    assert_eq!(
        reset.last(),
        Some(&Decl::TextDecorationThickness(DecorationThickness::Auto))
    );
    assert!(!spec("text-decoration-thickness").unwrap().inherited);
}

#[test]
fn text_fit_parses() {
    use crate::style::computed::{FitLines, FitMode, TextFit};
    let fit = |mode, lines, limit| [Decl::TextFit(TextFit { mode, lines, limit })];
    assert_eq!(
        parse_str("text-fit", "none").unwrap(),
        fit(FitMode::None, FitLines::Consistent, None)
    );
    assert_eq!(
        parse_str("text-fit", "grow").unwrap(),
        fit(FitMode::Grow, FitLines::Consistent, None)
    );
    assert_eq!(
        parse_str("text-fit", "shrink per-line 50%").unwrap(),
        fit(FitMode::Shrink, FitLines::PerLine, Some(0.5))
    );
    assert_eq!(
        parse_str("text-fit", "GROW per-line-all 300%").unwrap(),
        fit(FitMode::Grow, FitLines::PerLineAll, Some(3.0))
    );
    assert_eq!(
        parse_str("text-fit", "shrink box 25%").unwrap(),
        fit(FitMode::Shrink, FitLines::Box, Some(0.25))
    );
    assert_eq!(
        parse_str("text-fit", "grow 150%").unwrap(),
        fit(FitMode::Grow, FitLines::Consistent, Some(1.5))
    );
    for bad in [
        "per-line",
        "50%",
        "grow shrink",
        "grow 10px",
        "grow per-line per-line",
        "box",
        "grow box box",
    ] {
        assert!(parse_str("text-fit", bad).is_err(), "{bad}");
    }
    // A limit that would be none is said so.
    for value in ["grow 50%", "shrink 150%"] {
        assert!(matches!(
            parse_str("text-fit", value),
            Err(DeclError::UnsupportedValue { .. })
        ));
    }
}

#[test]
fn line_clamp_parses() {
    for name in ["line-clamp", "-webkit-line-clamp"] {
        assert_eq!(parse_str(name, "3").unwrap(), [Decl::LineClamp(Some(3))]);
        assert_eq!(parse_str(name, "none").unwrap(), [Decl::LineClamp(None)]);
        for bad in ["0", "-1", "1.5", "2px"] {
            assert!(parse_str(name, bad).is_err(), "{name}: {bad}");
        }
    }
    // The legacy box the prefixed clamp came with says what to use instead.
    assert!(matches!(
        parse_str("display", "-webkit-box"),
        Err(DeclError::UnsupportedValue { .. })
    ));
    assert!(matches!(
        parse_str("-webkit-box-orient", "vertical"),
        Err(DeclError::Unsupported { .. })
    ));
}

#[test]
fn font_variant_numeric_parses() {
    use crate::style::computed::FontVariantNumeric as V;
    let v = |value: &str| match parse_str("font-variant-numeric", value).unwrap().as_slice() {
        [Decl::FontVariantNumeric(v)] => *v,
        other => panic!("{other:?}"),
    };
    assert_eq!(v("normal"), V(0));
    assert_eq!(v("tabular-nums"), V::TABULAR_NUMS);
    assert_eq!(
        v("slashed-zero Oldstyle-Nums tabular-nums ordinal"),
        V(V::SLASHED_ZERO.0 | V::OLDSTYLE_NUMS.0 | V::TABULAR_NUMS.0 | V::ORDINAL.0)
    );
    for bad in [
        "tabular-nums proportional-nums",
        "lining-nums oldstyle-nums",
        "diagonal-fractions stacked-fractions",
        "ordinal ordinal",
        "normal tabular-nums",
        "bold",
    ] {
        assert!(parse_str("font-variant-numeric", bad).is_err(), "{bad}");
    }
}
