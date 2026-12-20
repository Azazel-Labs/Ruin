use super::*;
use crate::style::computed::{RubyAlign, RubyMerge, RubyPosition};

#[test]
fn ruby_position_takes_a_side_and_alternate_in_either_order() {
    for (v, want) in [
        ("over", RubyPosition::Over),
        ("UNDER", RubyPosition::Under),
        ("alternate", RubyPosition::AlternateOver),
        ("alternate over", RubyPosition::AlternateOver),
        ("over alternate", RubyPosition::AlternateOver),
        ("under alternate", RubyPosition::AlternateUnder),
    ] {
        assert_eq!(
            parse_str("ruby-position", v).unwrap(),
            [Decl::RubyPosition(want)],
            "{v}"
        );
    }
    for invalid in [
        "over under",
        "alternate alternate",
        "left",
        "over inter-character",
        "1px",
    ] {
        assert!(
            matches!(parse_str("ruby-position", invalid), Err(DeclError::Invalid { .. })),
            "{invalid}"
        );
    }
    assert!(matches!(
        parse_str("ruby-position", "inter-character"),
        Err(DeclError::UnsupportedValue { .. })
    ));
}

#[test]
fn ruby_align_and_merge_take_their_keywords() {
    for (v, want) in [
        ("start", RubyAlign::Start),
        ("center", RubyAlign::Center),
        ("space-between", RubyAlign::SpaceBetween),
        ("Space-Around", RubyAlign::SpaceAround),
    ] {
        assert_eq!(parse_str("ruby-align", v).unwrap(), [Decl::RubyAlign(want)], "{v}");
    }
    for (v, want) in [
        ("separate", RubyMerge::Separate),
        ("merge", RubyMerge::Merge),
        ("auto", RubyMerge::Auto),
    ] {
        assert_eq!(parse_str("ruby-merge", v).unwrap(), [Decl::RubyMerge(want)], "{v}");
    }
    for (name, invalid) in [
        ("ruby-align", "end"),
        ("ruby-align", "center start"),
        ("ruby-merge", "none"),
    ] {
        assert!(
            matches!(parse_str(name, invalid), Err(DeclError::Invalid { .. })),
            "{name}: {invalid}"
        );
    }
}

#[test]
fn ruby_displays() {
    assert_eq!(parse_str("display", "ruby").unwrap(), [Decl::Display(Display::Ruby)]);
    assert_eq!(
        parse_str("display", "ruby-text").unwrap(),
        [Decl::Display(Display::RubyText)]
    );
    for v in ["ruby-base", "ruby-base-container", "ruby-text-container"] {
        assert!(
            matches!(parse_str("display", v), Err(DeclError::UnsupportedValue { .. })),
            "{v}"
        );
    }
}
