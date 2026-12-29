use super::*;

/// `content-visibility`, `contain-intrinsic-size` on each axis or both, and `overflow-anchor`.
#[test]
fn skipping_properties_parse() {
    let px = |v: f32| IntrinsicSize {
        remembered: false,
        length: Some(Length::Px(v)),
    };
    let none = IntrinsicSize::default();
    let auto = |s: IntrinsicSize| IntrinsicSize { remembered: true, ..s };
    let both = |x, y| Ok(vec![Decl::ContainIntrinsic(0, x), Decl::ContainIntrinsic(1, y)]);
    for (v, is) in [
        ("visible", ContentVisibility::Visible),
        ("AUTO", ContentVisibility::Auto),
        ("hidden", ContentVisibility::Hidden),
    ] {
        assert_eq!(
            parse_str("content-visibility", v),
            Ok(vec![Decl::ContentVisibility(is)])
        );
    }
    assert_eq!(parse_str("contain-intrinsic-size", "none"), both(none, none));
    assert_eq!(parse_str("contain-intrinsic-size", "300px"), both(px(300.0), px(300.0)));
    assert_eq!(
        parse_str("contain-intrinsic-size", "10px auto 20px"),
        both(px(10.0), auto(px(20.0)))
    );
    assert_eq!(
        parse_str("contain-intrinsic-size", "auto none auto 5px"),
        both(auto(none), auto(px(5.0)))
    );
    assert_eq!(
        parse_str("contain-intrinsic-width", "auto 40px"),
        Ok(vec![Decl::ContainIntrinsic(0, auto(px(40.0)))])
    );
    assert_eq!(
        parse_str("contain-intrinsic-height", "0"),
        Ok(vec![Decl::ContainIntrinsic(1, px(0.0))])
    );
    assert_eq!(
        parse_str("overflow-anchor", "none"),
        Ok(vec![Decl::OverflowAnchor(true)])
    );
    assert_eq!(
        parse_str("overflow-anchor", "auto"),
        Ok(vec![Decl::OverflowAnchor(false)])
    );
    for (name, bad) in [
        ("content-visibility", "collapse"),
        ("contain-intrinsic-size", "auto"),
        ("contain-intrinsic-size", "10%"),
        ("contain-intrinsic-size", "-1px"),
        ("contain-intrinsic-size", "1px 2px 3px"),
        ("contain-intrinsic-width", "1px 2px"),
        ("contain-intrinsic-height", "none auto"),
        ("overflow-anchor", "visible"),
    ] {
        assert!(
            matches!(parse_str(name, bad), Err(DeclError::Invalid { .. })),
            "{name}: {bad}"
        );
    }
}
