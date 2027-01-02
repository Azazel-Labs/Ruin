//! Text spacing, wrapping and hyphenation properties.

use super::*;
use crate::style::computed::{Hyphens, LineBreak, TextAlignLast, TextJustify, TextWrapStyle, WhiteSpaceCollapse};

fn spacing(name: &str, value: &str) -> Spacing {
    match parse_str(name, value).unwrap().as_slice() {
        [Decl::Spacing(s)] => s.clone(),
        other => panic!("{name}: {value} parsed as {other:?}"),
    }
}

#[test]
fn white_space_is_a_shorthand_of_its_collapse_and_wrap_mode() {
    use WhiteSpaceCollapse::*;
    for (value, collapse, wrap) in [
        ("normal", Collapse, true),
        ("nowrap", Collapse, false),
        ("pre", Preserve, false),
        ("pre-wrap", Preserve, true),
        ("pre-line", PreserveBreaks, true),
        ("break-spaces", BreakSpaces, true),
        ("preserve nowrap", Preserve, false),
        ("nowrap discard", Discard, false),
        ("preserve-spaces", PreserveSpaces, true),
    ] {
        assert_eq!(
            parse_str("white-space", value).unwrap(),
            [Decl::WhiteSpaceCollapse(collapse), Decl::TextWrapMode(wrap)],
            "{value}"
        );
    }
    assert_eq!(
        parse_str("white-space-collapse", "preserve-breaks").unwrap(),
        [Decl::WhiteSpaceCollapse(PreserveBreaks)]
    );
    assert_eq!(
        parse_str("text-wrap-mode", "nowrap").unwrap(),
        [Decl::TextWrapMode(false)]
    );
    for bad in ["pre pre", "wrap nowrap", "loose"] {
        assert!(parse_str("white-space", bad).is_err(), "{bad}");
    }
}

#[test]
fn text_wrap_sets_its_mode_and_style() {
    assert_eq!(
        parse_str("text-wrap", "balance").unwrap(),
        [
            Decl::TextWrapMode(true),
            Decl::Spacing(Spacing::WrapStyle(TextWrapStyle::Balance))
        ]
    );
    assert_eq!(
        parse_str("text-wrap", "nowrap").unwrap(),
        [
            Decl::TextWrapMode(false),
            Decl::Spacing(Spacing::WrapStyle(TextWrapStyle::Auto))
        ]
    );
    assert_eq!(
        spacing("text-wrap-style", "pretty"),
        Spacing::WrapStyle(TextWrapStyle::Pretty)
    );
    assert!(parse_str("text-wrap", "balance pretty").is_err());
}

#[test]
fn spacing_lengths_parse() {
    assert_eq!(spacing("word-spacing", "normal"), Spacing::WordSpacing(Length::ZERO));
    assert_eq!(spacing("word-spacing", "-2px"), Spacing::WordSpacing(Length::Px(-2.0)));
    assert_eq!(spacing("tab-size", "4"), Spacing::TabSize(TabSizeValue::Spaces(4.0)));
    assert_eq!(
        spacing("tab-size", "2em"),
        Spacing::TabSize(TabSizeValue::Length(Length::Em(2.0)))
    );
    assert!(parse_str("tab-size", "-1").is_err());
    assert_eq!(
        spacing("text-indent", "2em"),
        Spacing::TextIndent(Length::Em(2.0), false)
    );
    assert_eq!(
        spacing("text-indent", "each-line -10px"),
        Spacing::TextIndent(Length::Px(-10.0), true)
    );
    assert_eq!(
        spacing("text-indent", "5% each-line"),
        Spacing::TextIndent(Length::Percent(5.0), true)
    );
    assert!(parse_str("text-indent", "calc(5% + 1em)").is_ok());
    for v in ["10px hanging", "min(5%, 10px)"] {
        assert!(
            matches!(parse_str("text-indent", v), Err(DeclError::UnsupportedValue { .. })),
            "{v}"
        );
    }
}

#[test]
fn alignment_and_justification_parse() {
    assert_eq!(
        parse_str("text-align", "justify").unwrap(),
        [Decl::TextAlign(TextAlign::Justify)]
    );
    assert_eq!(
        spacing("text-align-last", "center"),
        Spacing::AlignLast(TextAlignLast::Center)
    );
    assert!(matches!(
        parse_str("text-align-last", "match-parent"),
        Err(DeclError::UnsupportedValue { .. })
    ));
    assert_eq!(
        spacing("text-justify", "inter-character"),
        Spacing::Justify(TextJustify::InterCharacter)
    );
    assert_eq!(
        spacing("text-justify", "distribute"),
        Spacing::Justify(TextJustify::InterCharacter)
    );
}

#[test]
fn hyphenation_and_line_breaking_parse() {
    assert_eq!(spacing("hyphens", "none"), Spacing::Hyphens(Hyphens::None));
    assert_eq!(spacing("hyphens", "auto"), Spacing::Hyphens(Hyphens::Auto));
    assert_eq!(
        spacing("hyphenate-character", "auto"),
        Spacing::HyphenateCharacter(None)
    );
    assert_eq!(
        spacing("hyphenate-character", "'='"),
        Spacing::HyphenateCharacter(Some('='))
    );
    assert!(matches!(
        parse_str("hyphenate-character", "'->'"),
        Err(DeclError::UnsupportedValue { .. })
    ));
    assert_eq!(
        spacing("hyphenate-limit-chars", "6 auto 2"),
        Spacing::HyphenateLimitChars([Some(6), None, Some(2)])
    );
    assert_eq!(
        spacing("line-break", "anywhere"),
        Spacing::LineBreak(LineBreak::Anywhere)
    );
    assert!(parse_str("line-break", "never").is_err());
}
