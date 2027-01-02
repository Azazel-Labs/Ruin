use super::*;
use crate::style::token::tokenize;

#[test]
fn primary_and_all_pointer_queries_are_independent_and_discrete() {
    for pointer in [PointerAccuracy::None, PointerAccuracy::Coarse, PointerAccuracy::Fine] {
        for mask in 0..16 {
            let input = InputCapabilities {
                pointer,
                hover: mask & 1 != 0,
                any_coarse: mask & 2 != 0,
                any_fine: mask & 4 != 0,
                any_hover: mask & 8 != 0,
            };
            let env = Environment {
                input,
                ..Environment::from((800.0, 600.0))
            };
            for (text, expected) in [
                ("(pointer)", pointer != PointerAccuracy::None),
                ("(pointer:none)", pointer == PointerAccuracy::None),
                ("(pointer:coarse)", pointer == PointerAccuracy::Coarse),
                ("(pointer:fine)", pointer == PointerAccuracy::Fine),
                ("(hover)", input.hover),
                ("(hover:hover)", input.hover),
                ("(hover:none)", !input.hover),
                ("(any-pointer)", input.any_coarse || input.any_fine),
                ("(any-pointer:none)", !input.any_coarse && !input.any_fine),
                ("(any-pointer:coarse)", input.any_coarse),
                ("(any-pointer:fine)", input.any_fine),
                ("(any-hover)", input.any_hover),
                ("(any-hover:hover)", input.any_hover),
                ("(any-hover:none)", !input.any_hover),
                (
                    "(any-pointer:coarse) and (any-pointer:fine)",
                    input.any_coarse && input.any_fine,
                ),
                ("not (hover)", !input.hover),
            ] {
                let q = QueryList::parse(&tokenize(text));
                assert_eq!(q.invalid, 0, "{text}");
                assert!(!q.unknown, "{text}");
                assert_eq!(q.matches(env), expected, "{text}: {input:?}");
            }
        }
    }
    for text in [
        "not (min-pointer:fine)",
        "not (max-hover:hover)",
        "not (any-pointer > coarse)",
        "not (any-hover:coarse)",
    ] {
        let q = QueryList::parse(&tokenize(text));
        assert!(q.unknown, "{text}");
        assert!(!q.matches((800.0, 600.0)), "{text}");
    }
}

#[test]
fn resolution_units_ranges_math_and_infinite_output() {
    let env = Environment {
        resolution: Resolution::dppx(2.0).unwrap(),
        ..Environment::from((800.0, 600.0))
    };
    for (text, expected) in [
        ("(resolution)", true),
        ("(resolution:2dppx)", true),
        ("(resolution:192dpi)", true),
        ("(resolution:2x)", true),
        ("(resolution:76dpcm)", false),
        ("(min-resolution:75dpcm)", true),
        ("(max-resolution:76dpcm)", true),
        ("(1dppx < resolution <= 192dpi)", true),
        ("(3x > resolution > 1x)", true),
        ("(resolution > -1dppx)", true),
        ("(resolution:0dppx)", false),
        ("not (resolution:-1dppx)", true),
        ("(resolution:infinite)", false),
        ("(resolution < infinite)", true),
        ("(resolution:calc(96dpi * 2))", true),
        ("(resolution:calc(1dppx + 96dpi))", true),
        ("(resolution:min(3dppx,192dpi))", true),
        ("(resolution:max(96dpi,2x))", true),
        ("(resolution:clamp(1x,3dppx,192dpi))", true),
        ("(resolution:calc((6x / 3)))", true),
        ("(resolution:calc(4dppx / 2dppx * 1x))", true),
        ("not (resolution:calc(2x / 0))", true),
        ("(resolution < calc(infinity * 1x))", true),
        ("not (resolution:calc(NaN * 1x))", true),
    ] {
        let q = QueryList::parse(&tokenize(text));
        assert_eq!(q.invalid, 0, "{text}");
        assert!(!q.unknown, "{text}");
        assert_eq!(q.matches(env), expected, "{text}");
    }
    for text in [
        "(resolution:0)",
        "(resolution:96px)",
        "(resolution:50%)",
        "(resolution:calc(1x + 1))",
        "(resolution:calc(1x +1x))",
        "(resolution:calc(1x+ 1x))",
        "(resolution:calc(1x * 1x))",
    ] {
        let q = QueryList::parse(&tokenize(&format!("not {text}")));
        assert!(q.unknown, "{text}");
        assert!(!q.matches(env), "{text}");
    }
    let env = Environment {
        resolution: Resolution::INFINITE,
        ..env
    };
    for text in [
        "(resolution:infinite)",
        "(resolution >= infinite)",
        "(resolution > 100000dpi)",
        "(resolution)",
    ] {
        assert!(QueryList::parse(&tokenize(text)).matches(env), "{text}");
    }
    assert!(!QueryList::parse(&tokenize("(resolution > infinite)")).matches(env));
    for value in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        assert!(Resolution::dppx(value).is_none());
    }
    assert_eq!(Resolution::default().value(), 1.0);
    let deep = format!("(resolution:{}1dppx{})", "calc(".repeat(128), ")".repeat(128));
    assert!(QueryList::parse(&tokenize(&deep)).unknown);
}
