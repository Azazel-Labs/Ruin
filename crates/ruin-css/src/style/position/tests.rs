use super::*;
use crate::style::{
    props,
    token::tokenize,
    values::{FontUnits, LengthCtx},
};

fn parse_value(value: &str, background: bool) -> Option<(Length, Length)> {
    let tokens = tokenize(value);
    let mut input = Input::new(&tokens);
    let value = if background {
        background_position(&mut input)?
    } else {
        position(&mut input)?
    };
    input.at_end().then_some(value)
}
fn context() -> LengthCtx {
    LengthCtx {
        font_size: 10.0,
        line_height: 12.0,
        root_font_size: 16.0,
        root_line_height: 20.0,
        viewport: (1000.0, 500.0),
        container: (1000.0, 500.0),
        units: FontUnits::DEFAULT,
        root_units: FontUnits::DEFAULT,
    }
}
#[test]
fn physical_positions_preserve_axis_order_and_resolve_edge_offsets() {
    for (value, x, y) in [
        ("left", 0.0, 50.0),
        ("bottom", 100.0, 100.0),
        ("center", 100.0, 50.0),
        ("10px", 10.0, 50.0),
        ("center left", 0.0, 50.0),
        ("top right", 200.0, 0.0),
        ("left 15px", 0.0, 15.0),
        ("15px bottom", 15.0, 100.0),
        ("center 15px", 100.0, 15.0),
        ("right 20%", 200.0, 20.0),
        ("right 10px bottom 5px", 190.0, 95.0),
        ("bottom -5px left 12px", 12.0, 105.0),
        ("right 20% top 15%", 160.0, 15.0),
        ("right 2em bottom 1rem", 180.0, 84.0),
        ("right min(10%, 30px) bottom clamp(1px, 5%, 20px)", 180.0, 95.0),
        ("right calc(10% + 2px) bottom calc(1em + 5px)", 178.0, 85.0),
        (r"r\69ght 1vw boTTom 1vh", 190.0, 95.0),
    ] {
        for background in [false, true] {
            let (a, b) = parse_value(value, background).unwrap_or_else(|| panic!("{value}"));
            assert_eq!(
                (a.resolve(200.0, &context()), b.resolve(100.0, &context())),
                (x, y),
                "{value}"
            );
        }
    }
    for (value, x, y) in [
        ("right 10px bottom", 190.0, 100.0),
        ("right bottom 5px", 200.0, 95.0),
        ("center bottom 5px", 100.0, 95.0),
        ("right 10px center", 190.0, 50.0),
        ("top 5px left", 0.0, 5.0),
        ("left top 5px", 0.0, 5.0),
    ] {
        assert!(parse_value(value, false).is_none(), "only backgrounds allow {value}");
        let (a, b) = parse_value(value, true).unwrap();
        assert_eq!((a.resolve(200.0, &context()), b.resolve(100.0, &context())), (x, y));
    }
}
#[test]
fn invalid_positions_are_not_reordered_or_partially_consumed() {
    for value in [
        "",
        "left left",
        "top bottom",
        "left right",
        "10px left",
        "top 10px",
        "center center center",
        "10px top 20px",
        "left 10px 20px",
        "center 10px top",
        "right 1px left 2px",
        "bottom 1px top 2px",
        "left 1px top 2px center",
        "left calc(bad)",
        "left calc(1px +)",
        "right auto bottom auto",
    ] {
        for background in [false, true] {
            assert!(parse_value(value, background).is_none(), "accepted {value}");
        }
    }
}
#[test]
fn all_position_consumers_use_their_standard_grammar() {
    for position in [
        "right 10px bottom 5px",
        "bottom 5px left 10px",
        "center left",
        "20% 70%",
    ] {
        for (property, value) in [
            ("background-position", position.to_owned()),
            ("object-position", position.to_owned()),
            (
                "background",
                format!("linear-gradient(red, blue) {position} / 30px 40px no-repeat"),
            ),
            (
                "background-image",
                format!("radial-gradient(circle at {position}, red, blue)"),
            ),
            (
                "background-image",
                format!("conic-gradient(from 30deg at {position}, red, blue)"),
            ),
            ("clip-path", format!("circle(30px at {position})")),
            ("clip-path", format!("ellipse(30px 20px at {position})")),
        ] {
            assert!(props::parse(property, &tokenize(&value)).is_ok(), "{property}: {value}");
        }
    }
    for position in [
        "left 10px top",
        "right bottom 5px",
        "top 10px",
        "20% left",
        "left left",
        "",
    ] {
        for (property, value) in [
            ("object-position", position.to_owned()),
            ("background-image", format!("radial-gradient(at {position}, red, blue)")),
            ("background-image", format!("conic-gradient(at {position}, red, blue)")),
            ("clip-path", format!("circle(30px at {position})")),
        ] {
            assert!(
                props::parse(property, &tokenize(&value)).is_err(),
                "{property}: {value}"
            );
        }
    }
    assert!(
        props::parse(
            "background-image",
            &tokenize("radial-gradient(at left circle, red, blue)")
        )
        .is_err()
    );
}

#[test]
fn transform_origins_keep_lengths_positional_and_unitless_lengths_in_svg() {
    use crate::style::props::{parse, parse_presentation};

    for value in [
        "left right",
        "top top",
        "top 100%",
        "2px left",
        "top 150",
        "left 4px top 1px",
    ] {
        let t = tokenize(value);
        assert!(parse("transform-origin", &t).is_err(), "{value}");
        assert!(parse_presentation("transform-origin", &t).is_err(), "{value}");
    }
    let t = tokenize("-75 center");
    assert!(parse("transform-origin", &t).is_err());
    assert_eq!(
        parse_presentation("transform-origin", &t).unwrap(),
        parse("transform-origin", &tokenize("-75px 50%")).unwrap()
    );
}
