use super::*;
use crate::style::computed::{
    CoordBox, OffsetPath, OffsetPosition, OffsetRotate, Ray, RaySize, RotateFollow, TransformBox,
};

fn path(value: &str) -> (OffsetPath, CoordBox) {
    match parse_str("offset-path", value).unwrap().as_slice() {
        [Decl::OffsetPath(p, b)] => (p.clone(), *b),
        other => panic!("{value}: {other:?}"),
    }
}

#[test]
fn offset_paths_parse() {
    assert_eq!(path("none"), (OffsetPath::None, CoordBox::BorderBox));
    assert_eq!(
        path("path('M0 0 H100')"),
        (OffsetPath::Path("M0 0 H100".into()), CoordBox::BorderBox)
    );
    assert_eq!(
        path("ray(90deg closest-corner contain at 10px 20%) padding-box"),
        (
            OffsetPath::Ray(Ray {
                angle: 90.0,
                size: RaySize::ClosestCorner,
                contain: true,
                at: Some((Length::Px(10.0), Length::Percent(20.0))),
            }),
            CoordBox::PaddingBox
        )
    );
    assert_eq!(
        path("ray(sides 0.25turn)").0,
        OffsetPath::Ray(Ray {
            angle: 90.0,
            size: RaySize::Sides,
            contain: false,
            at: None,
        })
    );
    assert_eq!(path("content-box"), (OffsetPath::Box, CoordBox::ContentBox));
    match path("content-box circle(40%)") {
        (OffsetPath::Shape { at: false, .. }, CoordBox::ContentBox) => {}
        other => panic!("{other:?}"),
    }
    assert!(matches!(
        path("ellipse(4px 8px at left)").0,
        OffsetPath::Shape { at: true, .. }
    ));
    assert!(matches!(path("inset(10px round 4px)").0, OffsetPath::Shape { .. }));
    assert!(matches!(
        path("polygon(0 0, 10px 0, 10px 10px)").0,
        OffsetPath::Shape { .. }
    ));
    for bad in [
        "ray()",
        "ray(10px)",
        "ray(1deg 2deg)",
        "path(1)",
        "border-box border-box",
        "foo",
        "none border-box",
    ] {
        assert!(parse_str("offset-path", bad).is_err(), "{bad}");
    }
    // A reference isn't drawn yet: said so, not taken silently.
    assert!(matches!(
        parse_str("offset-path", "url(#p)"),
        Err(DeclError::UnsupportedValue { .. })
    ));
}

#[test]
fn offset_rotate_anchor_position_and_transform_box_parse() {
    let rotate = |v: &str| match parse_str("offset-rotate", v).unwrap().as_slice() {
        [Decl::OffsetRotate(r)] => *r,
        other => panic!("{other:?}"),
    };
    let r = |follow, angle| OffsetRotate { follow, angle };
    assert_eq!(rotate("auto"), r(RotateFollow::Auto, 0.0));
    assert_eq!(rotate("30deg reverse"), r(RotateFollow::Reverse, 30.0));
    assert_eq!(rotate("-0.5turn"), r(RotateFollow::Fixed, -180.0));
    assert!(parse_str("offset-rotate", "auto reverse").is_err());
    assert_eq!(parse_str("offset-anchor", "auto").unwrap(), [Decl::OffsetAnchor(None)]);
    assert_eq!(
        parse_str("offset-anchor", "right top").unwrap(),
        [Decl::OffsetAnchor(Some((Length::Percent(100.0), Length::Percent(0.0))))]
    );
    assert_eq!(
        parse_str("offset-position", "normal").unwrap(),
        [Decl::OffsetPosition(OffsetPosition::Normal)]
    );
    assert_eq!(
        parse_str("offset-position", "10px center").unwrap(),
        [Decl::OffsetPosition(OffsetPosition::At(
            Length::Px(10.0),
            Length::Percent(50.0)
        ))]
    );
    assert_eq!(
        parse_str("offset-distance", "25%").unwrap(),
        [Decl::OffsetDistance(Length::Percent(25.0))]
    );
    assert_eq!(
        parse_str("transform-box", "Fill-Box").unwrap(),
        [Decl::TransformBox(TransformBox::FillBox)]
    );
    assert!(parse_str("transform-box", "margin-box").is_err());
}

#[test]
fn offset_shorthand_sets_every_part() {
    let all = parse_str("offset", "10px 20px path('M0 0 H10') 40% reverse / left top").unwrap();
    assert_eq!(
        all,
        [
            Decl::OffsetPosition(OffsetPosition::At(Length::Px(10.0), Length::Px(20.0))),
            Decl::OffsetPath(OffsetPath::Path("M0 0 H10".into()), CoordBox::BorderBox),
            Decl::OffsetDistance(Length::Percent(40.0)),
            Decl::OffsetRotate(OffsetRotate {
                follow: RotateFollow::Reverse,
                angle: 0.0
            }),
            Decl::OffsetAnchor(Some((Length::Percent(0.0), Length::Percent(0.0)))),
        ]
    );
    // What it leaves out goes back to its initial value.
    let short = parse_str("offset", "ray(0deg)").unwrap();
    assert_eq!(short[0], Decl::OffsetPosition(OffsetPosition::Normal));
    assert_eq!(short[2], Decl::OffsetDistance(Length::ZERO));
    assert_eq!(short[3], Decl::OffsetRotate(OffsetRotate::default()));
    assert_eq!(short[4], Decl::OffsetAnchor(None));
    assert!(parse_str("offset", "auto").is_ok());
    assert!(parse_str("offset", "10px / auto").is_ok());
    for bad in ["", "/ center", "ray(0deg) 1px 2px", "path('M0 0') / ", "1deg"] {
        assert!(parse_str("offset", bad).is_err(), "{bad}");
    }
}
