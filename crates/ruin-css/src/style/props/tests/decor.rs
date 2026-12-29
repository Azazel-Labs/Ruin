use super::*;

fn root() -> Root {
    Root {
        font_size: 16.0,
        line_height: 19.2,
        ..Root::default()
    }
}

/// `child`'s style, from `parent`'s, with `css` (a declaration list) applied and its decorations finished.
fn styled(parent: &ComputedStyle, css: &[(&str, &str)]) -> ComputedStyle {
    let mut s = ComputedStyle::inherit(parent);
    for (name, value) in css {
        for d in parse_str(name, value).unwrap() {
            apply(&mut s, &d, parent, root(), (800.0, 600.0));
        }
    }
    s.finish_decorations(root(), (800.0, 600.0));
    s
}

#[test]
fn underline_offset_and_position_parse() {
    assert_eq!(
        parse_str("text-underline-offset", "auto").unwrap(),
        [Decl::TextUnderlineOffset(None)]
    );
    assert_eq!(
        parse_str("text-underline-offset", "-2px").unwrap(),
        [Decl::TextUnderlineOffset(Some(Length::Px(-2.0)))]
    );
    assert!(parse_str("text-underline-offset", "20%").is_ok());
    assert!(parse_str("text-underline-offset", "calc(1px + 1em)").is_ok());
    let pos = |metric, side| [Decl::TextUnderlinePosition(UnderlinePosition { metric, side })];
    for (v, want) in [
        ("auto", pos(UnderlineMetric::Auto, UnderlineSide::Auto)),
        ("under", pos(UnderlineMetric::Under, UnderlineSide::Auto)),
        ("FROM-FONT", pos(UnderlineMetric::FromFont, UnderlineSide::Auto)),
        ("left", pos(UnderlineMetric::Auto, UnderlineSide::Left)),
        ("right under", pos(UnderlineMetric::Under, UnderlineSide::Right)),
    ] {
        assert_eq!(parse_str("text-underline-position", v).unwrap(), want, "{v}");
    }
    for (name, v) in [
        ("text-underline-offset", "1"),
        ("text-underline-offset", "1px 2px"),
        ("text-underline-position", "under from-font"),
        ("text-underline-position", "left right"),
        ("text-underline-position", "auto under"),
        ("text-decoration-skip-ink", "some"),
        ("text-decoration-skip-ink", "all none"),
    ] {
        assert!(
            matches!(parse_str(name, v), Err(DeclError::Invalid { .. })),
            "{name}: {v}"
        );
    }
    assert_eq!(
        parse_str("text-decoration-skip-ink", "ALL").unwrap(),
        [Decl::TextDecorationSkipInk(SkipInk::All)]
    );
    for name in [
        "text-underline-offset",
        "text-underline-position",
        "text-decoration-skip-ink",
    ] {
        assert!(spec(name).unwrap().inherited, "{name}");
    }
}

#[test]
fn emphasis_parses_and_its_shorthand_resets_style_and_color() {
    let shape = |open, shape| EmphasisStyle::Shape { open, shape };
    for (v, want) in [
        ("none", EmphasisStyle::None),
        ("filled", shape(false, None)),
        ("open", shape(true, None)),
        ("sesame", shape(false, Some(EmphasisShape::Sesame))),
        ("double-circle open", shape(true, Some(EmphasisShape::DoubleCircle))),
        ("'x'", EmphasisStyle::String("x".into())),
    ] {
        assert_eq!(
            parse_str("text-emphasis-style", v).unwrap(),
            [Decl::TextEmphasisStyle(want)],
            "{v}"
        );
    }
    let red = ColorValue::Color(Color::from_hex(0xff0000));
    assert_eq!(
        parse_str("text-emphasis", "red triangle").unwrap(),
        [
            Decl::TextEmphasisStyle(shape(false, Some(EmphasisShape::Triangle))),
            Decl::TextEmphasisColor(red)
        ]
    );
    assert_eq!(
        parse_str("text-emphasis", "red").unwrap(),
        [
            Decl::TextEmphasisStyle(EmphasisStyle::None),
            Decl::TextEmphasisColor(red)
        ]
    );
    assert_eq!(
        parse_str("text-emphasis-position", "left under").unwrap(),
        [Decl::TextEmphasisPosition(EmphasisPosition {
            under: true,
            left: true
        })]
    );
    for (name, v) in [
        ("text-emphasis-style", "filled open"),
        ("text-emphasis-style", "dot circle"),
        ("text-emphasis-style", "none dot"),
        ("text-emphasis", "red blue"),
        ("text-emphasis", "dot dot"),
        ("text-emphasis-position", "left"),
        ("text-emphasis-position", "over under"),
        ("caret-color", "auto red"),
    ] {
        assert!(
            matches!(parse_str(name, v), Err(DeclError::Invalid { .. })),
            "{name}: {v}"
        );
    }
    assert_eq!(
        parse_str("caret-color", "auto").unwrap(),
        [Decl::CaretColor(ColorValue::CurrentColor)]
    );
}

#[test]
fn emphasis_marks_default_by_writing_mode() {
    let filled = EmphasisStyle::Shape {
        open: false,
        shape: None,
    };
    assert_eq!(filled.mark(false), Some("\u{25CF}"));
    assert_eq!(filled.mark(true), Some("\u{FE45}"));
    let open_dot = EmphasisStyle::Shape {
        open: true,
        shape: Some(EmphasisShape::Dot),
    };
    assert_eq!(open_dot.mark(true), Some("\u{25E6}"));
    assert_eq!(EmphasisStyle::String("\u{203B}x".into()).mark(false), Some("\u{203B}"));
    assert_eq!(EmphasisStyle::String("".into()).mark(false), None);
    assert_eq!(EmphasisStyle::None.mark(false), None);
}

#[test]
fn the_decor_group_inherits_and_is_dropped_when_initial() {
    let root_style = ComputedStyle::initial();
    assert!(root_style.text_decor.is_none());
    let a = styled(
        &root_style,
        &[
            ("font-size", "20px"),
            ("text-underline-offset", "10%"),
            ("text-emphasis", "dot"),
            ("caret-color", "lime"),
        ],
    );
    let b = styled(&a, &[("font-size", "40px")]);
    assert!(Arc::ptr_eq(
        a.text_decor.as_ref().unwrap(),
        b.text_decor.as_ref().unwrap()
    ));
    // Percentages stay percentages; lengths compute on the declaring element.
    assert_eq!(b.decor().underline_offset, Some(Length::Percent(10.0)));
    let c = styled(&b, &[("text-underline-offset", ".5em")]);
    assert_eq!(c.decor().underline_offset, Some(Length::Px(20.0)));
    // Back to every initial value: no group.
    let d = styled(
        &a,
        &[
            ("text-underline-offset", "initial"),
            ("text-emphasis", "initial"),
            ("caret-color", "auto"),
        ],
    );
    assert!(d.text_decor.is_none(), "{:?}", d.text_decor);
}

#[test]
fn a_line_through_outlined_text_is_in_the_outlines_color() {
    let line = |more: &[(&str, &str)]| {
        let stroke = [("text-decoration", "underline"), ("-webkit-text-stroke", "1px blue")];
        let all: Vec<_> = stroke.iter().chain(more).copied().collect();
        styled(&ComputedStyle::initial(), &all)
            .decorations
            .underline
            .as_deref()
            .unwrap()
            .color
    };
    let blue = Color::rgba(0.0, 0.0, 1.0, 1.0);
    let red = Color::rgba(1.0, 0.0, 0.0, 1.0);
    assert_eq!(line(&[]), blue);
    assert_eq!(line(&[("text-decoration-color", "red")]), red, "a color of its own");
    assert_eq!(line(&[("-webkit-text-stroke-width", "0")]), Color::BLACK, "no outline");
    assert_eq!(
        line(&[("-webkit-text-stroke-color", "transparent")]),
        Color::BLACK,
        "none to see"
    );
}

#[test]
fn decorations_take_their_placement_from_the_decorating_element() {
    let a = styled(
        &ComputedStyle::initial(),
        &[
            ("font-size", "20px"),
            ("text-decoration", "underline"),
            ("text-underline-offset", "25%"),
            ("text-underline-position", "under"),
            ("text-decoration-skip-ink", "none"),
        ],
    );
    let b = styled(&a, &[("font-size", "40px"), ("text-underline-offset", "1px")]);
    let line = b.decorations.underline.as_deref().unwrap();
    assert_eq!(line.offset, Some(5.0));
    assert_eq!(line.position.metric, UnderlineMetric::Under);
    assert_eq!(line.skip_ink, SkipInk::None);
    // A descendant that decorates again uses its own.
    let c = styled(&b, &[("text-decoration", "underline")]);
    assert_eq!(c.decorations.underline.as_deref().unwrap().offset, Some(1.0));
}
