use super::*;

#[test]
fn feature_settings_validate_tags_values_and_canonicalize() {
    assert_eq!(
        parse_str("font-feature-settings", "normal").unwrap(),
        [Decl::FontFeatureSettings(None)]
    );
    let parsed = parse_str(
        "font-feature-settings",
        r#""ss01", 'liga' off, "cv05" 2, "ss01" 0, "KERN" on"#,
    )
    .unwrap();
    assert_eq!(
        parsed,
        [Decl::FontFeatureSettings(Some(Arc::from([
            (*b"KERN", 1),
            (*b"cv05", 2),
            (*b"liga", 0),
            (*b"ss01", 0),
        ])))]
    );
    assert_eq!(
        parse_str("font-feature-settings", r#""\73 s01" ON"#).unwrap(),
        [Decl::FontFeatureSettings(Some(Arc::from([(*b"ss01", 1)])))]
    );
    for valid in [r#"" ![]" 0"#, r#""cv05" +2"#, r#""kern" calc(1 + 1)"#] {
        assert!(parse_str("font-feature-settings", valid).is_ok(), "{valid}");
    }
    for invalid in [
        "",
        "ss01",
        "normal, 'liga'",
        "'abc'",
        "'abcde'",
        "'éabc'",
        "'a\\a bc'",
        "'liga' -1",
        "'liga' 1.5",
        "'liga' 1.0",
        "'liga' 1e0",
        "'liga' yes",
        "'liga',",
        "'liga' 'kern'",
        ", 'liga'",
    ] {
        assert!(
            matches!(
                parse_str("font-feature-settings", invalid),
                Err(DeclError::Invalid { .. })
            ),
            "{invalid}"
        );
    }
}

#[test]
fn kerning_and_each_variant_parse_their_own_grammar() {
    for (value, expected) in [
        ("auto", FontKerning::Auto),
        ("normal", FontKerning::Normal),
        ("none", FontKerning::None),
    ] {
        assert_eq!(parse_str("font-kerning", value).unwrap(), [Decl::FontKerning(expected)]);
    }
    for (name, valid, invalid) in [
        ("font-kerning", "none", "normal none"),
        (
            "font-variant-ligatures",
            "no-common-ligatures discretionary-ligatures historical-ligatures no-contextual",
            "common-ligatures no-common-ligatures",
        ),
        ("font-variant-caps", "all-small-caps", "small-caps petite-caps"),
        ("font-variant-position", "super", "sub super"),
        ("font-variant-east-asian", "jis04 full-width ruby", "jis78 traditional"),
        (
            "font-variant-alternates",
            "historical-forms",
            "historical-forms historical-forms",
        ),
    ] {
        assert!(parse_str(name, valid).is_ok(), "{name}");
        assert!(parse_str(name, "normal").is_ok(), "{name}");
        for bad in [invalid, "unknown", "normal normal", "normal sub", ""] {
            assert!(
                matches!(parse_str(name, bad), Err(DeclError::Invalid { .. })),
                "{name}: {bad}"
            );
        }
        for wide in ["inherit", "initial", "unset", "revert", "revert-layer"] {
            assert!(parse_str(name, wide).is_ok());
        }
    }
    assert_eq!(
        parse_str("font-variant-ligatures", "none").unwrap(),
        [Decl::FontVariantLigatures(FontVariantLigatures::NONE)]
    );
    for bad in ["full-width proportional-width", "ruby ruby", "normal ruby"] {
        assert!(parse_str("font-variant-east-asian", bad).is_err());
    }
    for &(keyword, value, _) in FontVariantCaps::KEYWORDS {
        assert_eq!(
            parse_str("font-variant-caps", keyword).unwrap(),
            [Decl::FontVariantCaps(value)]
        );
    }
}

#[test]
fn font_variant_and_font_shorthands_expand_and_reset() {
    let normal = parse_str("font-variant", "normal").unwrap();
    assert_eq!(normal.len(), 7);
    let none = parse_str("font-variant", "none").unwrap();
    assert_eq!(none[0], Decl::FontVariantLigatures(FontVariantLigatures::NONE));
    assert_eq!(&none[1..], &normal[1..]);
    let mixed = parse_str(
        "font-variant",
        "ruby super historical-forms all-small-caps text tabular-nums no-contextual",
    )
    .unwrap();
    assert_eq!(
        mixed,
        [
            Decl::FontVariantLigatures(FontVariantLigatures::NO_CONTEXTUAL),
            Decl::FontVariantCaps(FontVariantCaps::ALL_SMALL),
            Decl::FontVariantPosition(FontVariantPosition::SUPER),
            Decl::FontVariantNumeric(FontVariantNumeric::TABULAR_NUMS),
            Decl::FontVariantEastAsian(FontVariantEastAsian::RUBY),
            alternates(true, &[]),
            Decl::FontControl(FontControl::Emoji(FontVariantEmoji::Text)),
        ]
    );
    for bad in [
        "text emoji",
        "none small-caps",
        "normal ruby",
        "small-caps all-small-caps",
        "sub super",
        "ordinal ordinal",
        "jis78 jis83",
    ] {
        assert!(parse_str("font-variant", bad).is_err(), "{bad}");
    }
    let font = parse_str("font", "small-caps bold 16px serif").unwrap();
    assert!(font.contains(&Decl::FontVariantCaps(FontVariantCaps::SMALL)));
    assert!(font.contains(&Decl::FontFeatureSettings(None)));
    assert!(font.contains(&Decl::FontKerning(FontKerning::Auto)));
    for reset in normal.iter().filter(|d| !matches!(d, Decl::FontVariantCaps(_))) {
        assert!(font.contains(reset));
    }
    assert!(parse_str("font", "small-caps small-caps 16px serif").is_err());
    assert_eq!(parse_str("font-variant", "inherit").unwrap().len(), 7);
    assert_eq!(parse_str("font", "inherit").unwrap().len(), 19);
}

fn alternates(historical: bool, named: &[(AlternateKind, &str)]) -> Decl {
    Decl::FontControl(FontControl::Alternates(FontAlternates {
        historical,
        named: named.iter().map(|&(k, n)| (k, n.into())).collect(),
        values: Arc::from([]),
    }))
}

#[test]
fn named_alternates_are_read_in_one_order() {
    use AlternateKind as K;
    for name in ["font-variant-alternates", "font-variant"] {
        for (value, expected) in [
            ("stylistic(a)", alternates(false, &[(K::Stylistic, "a")])),
            (
                "annotation(n) historical-forms styleset(b, A)",
                alternates(true, &[(K::Styleset, "b"), (K::Styleset, "A"), (K::Annotation, "n")]),
            ),
            (
                "swash(s) character-variant(c, d) ornaments(o)",
                alternates(
                    false,
                    &[
                        (K::CharacterVariant, "c"),
                        (K::CharacterVariant, "d"),
                        (K::Swash, "s"),
                        (K::Ornaments, "o"),
                    ],
                ),
            ),
        ] {
            assert!(parse_str(name, value).unwrap().contains(&expected), "{name}: {value}");
        }
        for bad in [
            "stylistic(a, b)",
            "stylistic()",
            "swash(a) swash(b)",
            "styleset(a,)",
            "styleset(inherit)",
            "fancy(a)",
            "swash(1)",
            "normal swash(a)",
        ] {
            assert!(parse_str(name, bad).is_err(), "{name}: {bad}");
        }
    }
}

#[test]
fn invalid_settings_have_spanned_diagnostics() {
    let css = "font-feature-settings:'bad';font-variant-alternates:stylistic(1)";
    let mut diagnostics = Vec::new();
    assert!(crate::style::parse_inline(css, crate::dom::SourceId(0), 0, &mut diagnostics).is_empty());
    assert_eq!(diagnostics.len(), 2);
    for diagnostic in diagnostics {
        assert_eq!(diagnostic.severity, crate::dom::Severity::Error);
        assert!(!diagnostic.code.is_empty());
        assert!(diagnostic.span.end > diagnostic.span.start);
    }
}
