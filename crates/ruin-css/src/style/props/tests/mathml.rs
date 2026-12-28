use super::*;
use crate::style::computed::{MathShift, MathStyle, TextTransform};
use crate::style::props::MathDepth;

#[test]
fn math_properties_take_their_values() {
    for (name, v, want) in [
        ("math-style", "normal", Decl::MathStyle(MathStyle::Normal)),
        ("math-style", "COMPACT", Decl::MathStyle(MathStyle::Compact)),
        ("math-shift", "compact", Decl::MathShift(MathShift::Compact)),
        ("math-depth", "auto-add", Decl::MathDepth(MathDepth::AutoAdd)),
        ("math-depth", "add(2)", Decl::MathDepth(MathDepth::Add(2))),
        ("math-depth", "add(-1)", Decl::MathDepth(MathDepth::Add(-1))),
        ("math-depth", "3", Decl::MathDepth(MathDepth::Is(3))),
        (
            "text-transform",
            "math-auto",
            Decl::TextTransform(TextTransform::MathAuto),
        ),
    ] {
        assert_eq!(parse_str(name, v).unwrap(), [want], "{name}: {v}");
    }
    for (name, v) in [
        ("math-style", "big"),
        ("math-shift", "1"),
        ("math-depth", "add(1.5)"),
        ("math-depth", "add()"),
        ("math-depth", "1 2"),
    ] {
        assert!(
            matches!(parse_str(name, v), Err(DeclError::Invalid { .. })),
            "{name}: {v}"
        );
    }
}

#[test]
fn a_formula_is_a_block_or_in_a_line() {
    use crate::style::computed::Display;
    for (v, want) in [
        ("math", Display::InlineMath),
        ("inline math", Display::InlineMath),
        ("block math", Display::Math),
        ("math block", Display::Math),
    ] {
        assert_eq!(parse_str("display", v).unwrap(), [Decl::Display(want)], "{v}");
    }
}
