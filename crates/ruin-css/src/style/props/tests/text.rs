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

fn clamped(n: Option<u16>, auto: bool, end: BlockEllipsis, after: Continue) -> Vec<Decl> {
    vec![
        Decl::Clamp(ClampDecl::MaxLines(n, auto)),
        Decl::Spacing(Spacing::BlockEllipsis(end)),
        Decl::Clamp(ClampDecl::Continue(after)),
    ]
}

#[test]
fn line_clamp_parses() {
    use BlockEllipsis::{Ellipsis, No, Text};
    use Continue::{Collapse, Legacy, Normal};
    let etc = || Text(" etc. ".into());
    for (value, want) in [
        ("none", clamped(None, false, No, Normal)),
        ("6", clamped(Some(6), false, Ellipsis, Collapse)),
        ("auto", clamped(None, true, Ellipsis, Collapse)),
        ("ellipsis", clamped(None, false, Ellipsis, Collapse)),
        ("' etc. '", clamped(None, false, etc(), Collapse)),
        ("no-ellipsis 10", clamped(Some(10), false, No, Collapse)),
        ("' etc. ' 12 auto", clamped(Some(12), true, etc(), Collapse)),
        ("ellipsis auto 3", clamped(Some(3), true, Ellipsis, Collapse)),
        ("1 -webkit-legacy", clamped(Some(1), false, Ellipsis, Legacy)),
        ("no-ellipsis -webkit-legacy", clamped(None, false, No, Legacy)),
    ] {
        assert_eq!(parse_str("line-clamp", value).unwrap(), want, "{value}");
    }
    for bad in [
        "0",
        "-5",
        "1.5",
        "2px",
        "none 2",
        "3 none",
        "-webkit-legacy",
        "0 -webkit-legacy",
        "-webkit-legacy 1",
        "1 2",
        "ellipsis 'x'",
    ] {
        assert!(parse_str("line-clamp", bad).is_err(), "{bad}");
    }
}

#[test]
fn the_prefixed_clamp_parses() {
    let parse = |v| parse_str("-webkit-line-clamp", v);
    assert_eq!(
        parse("3").unwrap(),
        clamped(Some(3), false, BlockEllipsis::Ellipsis, Continue::Legacy)
    );
    assert_eq!(
        parse("none").unwrap(),
        clamped(None, false, BlockEllipsis::No, Continue::Normal)
    );
    for bad in [
        "auto",
        "0",
        "-5",
        "none '~'",
        "1 no-ellipsis",
        "1 '~'",
        "1 -webkit-legacy",
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
    // The legacy box it came with.
    let clamp = |d| [Decl::Clamp(d)];
    for (name, value, want) in [
        ("display", "-webkit-box", ClampDecl::LegacyBox(false)),
        ("display", "-webkit-inline-box", ClampDecl::LegacyBox(true)),
        ("-webkit-box-orient", "vertical", ClampDecl::LegacyOrient(true)),
        ("-webkit-box-orient", "inline-axis", ClampDecl::LegacyOrient(false)),
    ] {
        assert_eq!(parse_str(name, value).unwrap(), clamp(want), "{name}: {value}");
    }
}

#[test]
fn line_clamps_longhands_parse() {
    let one = |name, value| parse_str(name, value).unwrap().remove(0);
    assert_eq!(one("max-lines", "auto"), Decl::Clamp(ClampDecl::MaxLines(None, true)));
    assert_eq!(
        one("max-lines", "auto 8"),
        Decl::Clamp(ClampDecl::MaxLines(Some(8), true))
    );
    assert_eq!(
        one("continue", "collapse"),
        Decl::Clamp(ClampDecl::Continue(Continue::Collapse))
    );
    assert_eq!(
        one("block-ellipsis", "'a\\a b'"),
        Decl::Spacing(Spacing::BlockEllipsis(BlockEllipsis::Text("a b".into())))
    );
    for (name, bad) in [
        ("max-lines", "none"),
        ("max-lines", "auto auto"),
        ("max-lines", "3 4"),
        ("block-ellipsis", "none"),
        ("block-ellipsis", "'a' 'b'"),
        ("block-ellipsis", "'a' no-ellipsis"),
        ("continue", "auto"),
        ("continue", "normal collapse"),
    ] {
        assert!(parse_str(name, bad).is_err(), "{name}: {bad}");
    }
    assert!(matches!(
        parse_str("continue", "discard"),
        Err(DeclError::UnsupportedValue { .. })
    ));
}

/// The legacy box is a block where it's clamped, and a flex container where it isn't.
#[test]
fn a_legacy_box_is_a_block_where_its_clamped() {
    let shown = |css: &[(&str, &str)]| {
        let parent = ComputedStyle::initial();
        let mut s = ComputedStyle::inherit(&parent);
        for (name, value) in css {
            for d in parse_str(name, value).unwrap() {
                apply(&mut s, &d, &parent, Root::default(), (800.0, 600.0));
            }
        }
        s.finish_legacy_box();
        (s.display, s.flex_direction, s.line_clamp.to().and_then(|c| c.lines))
    };
    let (row, column) = (FlexDirection::Row, FlexDirection::Column);
    let clamp = ("-webkit-line-clamp", "3");
    let upright = ("-webkit-box-orient", "vertical");
    let boxed = ("display", "-webkit-box");
    assert_eq!(shown(&[boxed, upright, clamp]), (Display::FlowRoot, row, Some(3)));
    let inline = ("display", "-webkit-inline-box");
    assert_eq!(shown(&[clamp, upright, inline]), (Display::InlineBlock, row, Some(3)));
    assert_eq!(shown(&[boxed, clamp]), (Display::Flex, row, None));
    assert_eq!(shown(&[boxed, upright]), (Display::Flex, column, None));
    let back = ("flex-direction", "row-reverse");
    assert_eq!(shown(&[back, boxed]), (Display::Flex, FlexDirection::RowReverse, None));
    assert_eq!(
        shown(&[boxed, back, upright]),
        (Display::Flex, FlexDirection::ColumnReverse, None)
    );
    // Another display takes its place, and there it clamps without it.
    let block = ("display", "block");
    assert_eq!(shown(&[boxed, clamp, block]), (Display::Block, row, Some(3)));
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
