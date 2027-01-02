//! Values the CSS standard's own tests (web-platform-tests) found Ruin taking or refusing wrongly.

use super::*;

fn refused(name: &str, values: &[&str]) {
    for v in values {
        assert!(parse_str(name, v).is_err(), "{name}: {v}");
    }
}

fn taken(name: &str, values: &[&str]) {
    for v in values {
        assert!(parse_str(name, v).is_ok(), "{name}: {v}");
    }
}

#[test]
fn sizes_are_never_negative_as_written() {
    for name in ["width", "height", "min-width", "min-height", "max-width", "max-height"] {
        refused(name, &["-1px", "-10%", "-2em"]);
        taken(name, &["0", "1px", "calc(10px - 20px)"]);
    }
    refused("flex-basis", &["-1px"]);
    refused("grid-template-columns", &["-1px", "-1fr", "fit-content(-1px)"]);
    // Math is held at zero instead.
    assert_eq!(
        parse_str("width", "calc(10px - 20px)").unwrap(),
        [Decl::Width(Size::Length(Length::Px(0.0)))]
    );
}

#[test]
fn line_widths_have_names_and_no_percentages() {
    for name in [
        "border-width",
        "border-top-width",
        "border-inline-width",
        "outline-width",
        "column-rule-width",
    ] {
        taken(name, &["thin", "Medium", "thick", "2px"]);
        refused(name, &["-1px", "10%", "wide"]);
    }
    assert_eq!(
        parse_str("border-width", "thin medium thick 7px").unwrap(),
        [1.0, 3.0, 5.0, 7.0]
            .iter()
            .enumerate()
            .map(|(k, &w)| Decl::BorderWidth(k, Length::Px(w)))
            .collect::<Vec<_>>()
    );
    taken("border", &["thick solid red", "solid", "red medium double"]);
    refused("border", &["1px 2px solid", "solid dashed", "red blue", "-1px solid"]);
}

#[test]
fn a_shadow_has_its_lengths_together_and_no_negative_blur() {
    taken(
        "box-shadow",
        &["1px 2px red", "inset 1px 2px 3px -4px red", "red 1px 2px inset"],
    );
    refused(
        "box-shadow",
        &["1px red 2px", "1px 2px -3px", "inset 1px 2px inset", "red 1px 2px blue"],
    );
}

#[test]
fn a_color_written_with_commas_is_all_of_one_kind() {
    taken(
        "color",
        &[
            "rgb(255, 0, 0)",
            "rgb(100%, 0%, 0%, 50%)",
            "hsl(120, 100%, 50%)",
            "hsl(120deg, 100%, 50%, 0.5)",
            "rgb(100% 0 50%)",
        ],
    );
    refused(
        "color",
        &[
            "rgb(100%, 0, 0)",
            "rgb(255, 0 0)",
            "rgb(255 0, 0)",
            "hsl(120, 100, 50)",
            "hsl(50%, 100%, 50%)",
            "hwb(120, 0%, 0%)",
            "lab(50, 0, 0)",
        ],
    );
}

#[test]
fn a_background_without_an_image_keeps_how_one_repeats() {
    let mut s = ComputedStyle::default();
    for (name, value) in [
        ("background", "repeat-x"),
        ("background-image", "linear-gradient(red, blue)"),
    ] {
        for d in parse_str(name, value).unwrap() {
            apply(&mut s, &d, &ComputedStyle::default(), Root::default(), (800.0, 600.0));
        }
    }
    let mut whole = ComputedStyle::default();
    for d in parse_str("background", "linear-gradient(red, blue) repeat-x").unwrap() {
        apply(
            &mut whole,
            &d,
            &ComputedStyle::default(),
            Root::default(),
            (800.0, 600.0),
        );
    }
    assert_eq!(s.background_repeat, whole.background_repeat);
    assert_eq!(s.background_image, whole.background_image);
}

#[test]
fn overflow_beside_a_scroll_container_axis_computes_to_one() {
    let axes = |v: &str| {
        let mut s = ComputedStyle::default();
        for d in parse_str("overflow", v).unwrap() {
            apply(&mut s, &d, &ComputedStyle::default(), Root::default(), (800.0, 600.0));
        }
        s.finish_overflow();
        (s.overflow_x, s.overflow_y)
    };
    use Overflow::*;
    assert_eq!(axes("clip visible"), (Clip, Visible));
    assert_eq!(axes("clip"), (Clip, Clip));
    assert_eq!(axes("clip hidden"), (Hidden, Hidden));
    assert_eq!(axes("hidden visible"), (Hidden, Auto));
    assert_eq!(axes("visible scroll"), (Auto, Scroll));
}

#[test]
fn the_grid_shorthand_takes_a_template_or_a_flow() {
    taken(
        "grid",
        &[
            "none",
            "auto / auto",
            "[a] 10px / none",
            "[a] 'a' 10px [a]",
            "'a a a' / 20%",
            "100px / auto-flow dense 100px",
            "100px / dense auto-flow 100px",
            "dense auto-flow 1fr 2fr / 100px",
            "none / auto-flow",
            "auto-flow / none",
        ],
    );
    refused(
        "grid",
        &[
            "10px",
            "none none",
            "'a' / none",
            "none / 'a'",
            "auto-flow 100px",
            "auto-flow / auto-flow",
            "dense / 10px",
            "auto-flow dense dense / 10px",
            "auto / auto-flow foo()",
            "auto / auto-flow / 10px",
        ],
    );
    let after = |css: &[(&str, &str)]| {
        let mut s = ComputedStyle::default();
        for (name, v) in css {
            for d in parse_str(name, v).unwrap() {
                apply(&mut s, &d, &ComputedStyle::default(), Root::default(), (800.0, 600.0));
            }
        }
        s
    };
    // What it doesn't name goes back to its initial value.
    let first = [
        ("grid-auto-flow", "column dense"),
        ("grid-auto-rows", "5px"),
        ("grid-template-areas", "'a'"),
    ];
    let s = after(&[&first[..], &[("grid", "10px / auto-flow 20px")]].concat());
    let parts = after(&[
        ("grid-template-rows", "10px"),
        ("grid-auto-flow", "column"),
        ("grid-auto-columns", "20px"),
    ]);
    assert_eq!(s, parts);
    assert_eq!(
        after(&[&first[..], &[("grid", "none")]].concat()),
        ComputedStyle::default()
    );
    assert_eq!(
        after(&[&first[..], &[("grid", "initial")]].concat()),
        ComputedStyle::default()
    );
}

#[test]
fn a_grid_flow_has_its_words_in_either_order() {
    let flow = |v: &str| match parse_str("grid-auto-flow", v).as_deref() {
        Ok([Decl::GridAutoFlow(f)]) => Some(*f),
        _ => None,
    };
    assert_eq!(flow("dense column"), Some(GridAutoFlow::ColumnDense));
    assert_eq!(flow("column dense"), Some(GridAutoFlow::ColumnDense));
    assert_eq!(flow("dense"), Some(GridAutoFlow::RowDense));
    assert_eq!(flow("row"), Some(GridAutoFlow::Row));
    refused("grid-auto-flow", &["dense dense", "row column", "dense row dense", ""]);
}

#[test]
fn overflow_goes_by_the_lines_direction() {
    let axes = |css: &[(&str, &str)]| {
        let mut s = ComputedStyle::default();
        for (name, v) in css {
            for d in parse_str(name, v).unwrap() {
                apply(&mut s, &d, &ComputedStyle::default(), Root::default(), (800.0, 600.0));
            }
        }
        (s.overflow_x, s.overflow_y)
    };
    use Overflow::*;
    let both = [("overflow-inline", "hidden"), ("overflow-block", "scroll")];
    assert_eq!(axes(&both), (Hidden, Scroll));
    assert_eq!(
        axes(&[&[("writing-mode", "vertical-rl")], &both[..]].concat()),
        (Scroll, Hidden)
    );
    refused("overflow-block", &["hidden scroll", "none"]);
}

#[test]
fn will_change_lists_names() {
    taken(
        "will-change",
        &[
            "auto",
            "scroll-position, contents",
            "TRANSFORM, transform",
            "Not-A-Property, --var",
        ],
    );
    refused(
        "will-change",
        &[
            "auto, transform",
            "contents auto",
            "none",
            "all",
            "will-change",
            "transform, initial",
            "transform,",
            "",
        ],
    );
}

#[test]
fn gutters_and_fields_have_their_words() {
    taken(
        "scrollbar-gutter",
        &["auto", "stable", "stable both-edges", "both-edges stable"],
    );
    refused(
        "scrollbar-gutter",
        &[
            "both-edges",
            "auto stable",
            "stable stable",
            "stable both-edges stable",
            "none",
        ],
    );
    taken("field-sizing", &["fixed", "content"]);
    refused("field-sizing", &["auto", "fixed content"]);
}

#[test]
fn a_fit_content_argument_is_a_single_nonnegative_length_or_percentage() {
    assert_eq!(
        parse_str("width", "FIT-CONTENT(35%)").unwrap(),
        [Decl::Width(Size::FitContentLimit(Length::Percent(35.0).into()))]
    );
    assert_eq!(
        parse_str("flex-basis", "fit-content(10px)").unwrap(),
        [Decl::FlexBasis(Size::FitContentLimit(Length::Px(10.0).into()))]
    );
    assert_eq!(
        parse_str("width", "fit-content").unwrap(),
        [Decl::Width(Size::FitContent)]
    );
    for value in ["", "auto", "10", "-1px", "-5%", "1px 2px", "50%, 10px"] {
        assert!(parse_str("width", &format!("fit-content({value})")).is_err(), "{value}");
    }
}
