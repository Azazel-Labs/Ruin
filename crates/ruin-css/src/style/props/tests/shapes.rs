use super::*;
use crate::style::computed::{BasicShape, ShapeBox, ShapeOutside};
use crate::style::shape::ShapePath;
use crate::style::values::{FontUnits, LengthCtx};

fn ctx() -> LengthCtx {
    LengthCtx {
        font_size: 16.0,
        line_height: 20.0,
        root_font_size: 16.0,
        root_line_height: 20.0,
        viewport: (800.0, 600.0),
        container: (800.0, 600.0),
        units: FontUnits::DEFAULT,
        root_units: FontUnits::DEFAULT,
    }
}

fn outside(value: &str) -> Option<ShapeOutside> {
    match parse_str("shape-outside", value).ok()?.as_slice() {
        [Decl::FloatShape(ShapeDecl::Outside(s))] => Some(s.clone()),
        other => panic!("{value}: {other:?}"),
    }
}

/// `value`'s `shape()` as path data in a 200 by 100 box.
fn path(value: &str) -> String {
    let Some(ShapeOutside::Shape(shape, _)) = outside(value) else {
        panic!("{value} isn't a shape");
    };
    let BasicShape::Shape { path, .. } = &*shape else {
        panic!("{value} isn't shape()");
    };
    let path: &ShapePath = path;
    let p = path.resolve(200.0, 100.0, &ctx());
    crate::style::path::PathNumbers::text(&p.commands, &p.numbers)
}

#[test]
fn a_shape_and_its_box_come_in_either_order() {
    let circle = |b: ShapeBox| match outside("circle()") {
        Some(ShapeOutside::Shape(s, ShapeBox::Margin)) => Some(ShapeOutside::Shape(s, b)),
        other => panic!("{other:?}"),
    };
    assert_eq!(outside("circle() margin-box"), circle(ShapeBox::Margin));
    assert_eq!(outside("circle() content-box"), circle(ShapeBox::Content));
    assert_eq!(outside("padding-box circle()"), circle(ShapeBox::Padding));
    assert_eq!(outside("border-box"), Some(ShapeOutside::Box(ShapeBox::Border)));
    assert_eq!(outside("none"), Some(ShapeOutside::None));
    assert!(matches!(
        outside("linear-gradient(red, transparent)"),
        Some(ShapeOutside::Image(_))
    ));
    for wrong in [
        "",
        "circle() circle()",
        "border-box border-box",
        "fill-box",
        "none circle()",
        "circle() none",
        "linear-gradient(red, blue) border-box",
        "xywh(0 0 -1px 10px)",
        "xywh(0 0 10px)",
        "rect(0 0 0)",
        "rect(0 0 0 0 0)",
        "shape(from 0 0)",
        "shape(line to 0 0)",
        "shape(nonzero, from 0 0, close)",
        "shape(from 0 0, line 0 0)",
        "shape(from 0 0, arc to 0 0)",
        "shape(from 0 0, arc to 0 0 of 1px cw ccw)",
        "shape(from 0 0, curve to 0 0)",
        "shape(from 0 0, curve by 0 0 with left top)",
        "shape(from 0 0, curve by 0 0 with 0 0 from middle)",
        "shape(from 0 0, hline by left)",
        "shape(from 0 0, vline to left)",
        "shape(from 0 0, close,)",
    ] {
        assert_eq!(outside(wrong), None, "{wrong}");
    }
}

#[test]
fn xywh_and_rect_are_insets() {
    for (shape, inset) in [
        ("xywh(0 0 100% 100%)", "inset(0)"),
        (
            "xywh(10px 20% 30px 40% round 5px)",
            "inset(20% calc(100% - 40px) 40% 10px round 5px)",
        ),
        ("rect(10px 80% 90% 5%)", "inset(10px 20% 10% 5%)"),
        ("rect(auto auto auto auto round 5px)", "inset(0 round 5px)"),
    ] {
        let insets = |v: &str| match outside(v) {
            Some(ShapeOutside::Shape(s, _)) => match &*s {
                BasicShape::Inset { insets, radii } => {
                    let ctx = ctx();
                    // Top and bottom, then left and right, in a box 200 by 100.
                    let at = |k: usize| insets[k].resolve(if k.is_multiple_of(2) { 100.0 } else { 200.0 }, &ctx);
                    ([at(0), at(1), at(2), at(3)].map(|v| (v * 100.0).round()), *radii)
                }
                other => panic!("{v}: {other:?}"),
            },
            other => panic!("{v}: {other:?}"),
        };
        assert_eq!(insets(shape), insets(inset), "{shape}");
    }
}

#[test]
fn shape_commands_end_and_curve_where_they_say() {
    for (shape, d) in [
        (
            "shape(from 10px 10%, line to 50% 50%, line by 10% 10%, close)",
            "M 10 10L 100 50L 120 60Z",
        ),
        (
            "shape(evenodd from left top, hline to right, vline by 20px, hline by -10%, vline to center, hline to x-start)",
            "M 0 0L 200 0L 200 20L 180 20L 180 50L 0 50",
        ),
        // After a close, a command starts where the subpath did.
        (
            "shape(from 5px 5px, line by 10px 0, close, line by 0 10px)",
            "M 5 5L 15 5ZL 5 15",
        ),
        (
            "shape(from 0 0, move to 10px 10px, line by 1px 1px)",
            "M 0 0M 10 10L 11 11",
        ),
        (
            "shape(from 10px 10px, curve to 50px 50px with 20px 20px, smooth to right 10px bottom 5px)",
            "M 10 10Q 20 20 50 50T 190 95",
        ),
        (
            "shape(from 10px 10px, curve by 50px 50px with 20px 20px / 5px 5px from end, smooth by 1px 1px with 2px 2px)",
            "M 10 10C 30 30 65 65 60 60S 62 62 61 61",
        ),
        (
            "shape(from 10px 10px, curve to 50px 50px with 1px 1px from start / center bottom)",
            "M 10 10C 11 11 100 100 50 50",
        ),
        (
            "shape(from 0 0, arc to 10px 10px of 10% 20%, arc by 10px 10px of 5px rotate 20deg large cw)",
            "M 0 0A 20 20 0 0 0 10 10A 5 5 20 1 1 20 20",
        ),
    ] {
        assert_eq!(path(shape), d, "{shape}");
    }
}

#[test]
fn an_images_own_shape_says_that_it_isnt_read() {
    for v in ["url(leaf.png)", "url('leaf.svg')"] {
        assert!(
            matches!(parse_str("shape-outside", v), Err(DeclError::UnsupportedValue { .. })),
            "{v}"
        );
    }
}
