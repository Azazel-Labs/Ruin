use super::*;
use crate::style::computed::{BoxRendering, ImageRendering, ObjectFit};

#[test]
fn object_fit_takes_scale_down_with_contain_or_cover_in_either_order() {
    for (v, want) in [
        ("fill", ObjectFit::Fill),
        ("NONE", ObjectFit::None),
        ("contain", ObjectFit::Contain),
        ("cover", ObjectFit::Cover),
        ("scale-down", ObjectFit::ScaleDown),
        ("contain scale-down", ObjectFit::ScaleDown),
        ("scale-down contain", ObjectFit::ScaleDown),
        ("cover scale-down", ObjectFit::CoverScaleDown),
        ("scale-down cover", ObjectFit::CoverScaleDown),
    ] {
        assert_eq!(parse_str("object-fit", v).unwrap(), [Decl::ObjectFit(want)], "{v}");
    }
    for invalid in [
        "fill scale-down",
        "none cover",
        "contain cover",
        "scale-down scale-down",
        "cover cover",
        "auto",
    ] {
        assert!(parse_str("object-fit", invalid).is_err(), "{invalid}");
    }
}

#[test]
fn object_position_takes_every_position_form() {
    let (px, pc) = (Length::Px, Length::Percent);
    for (v, want) in [
        ("left top", (pc(0.0), pc(0.0))),
        ("bottom", (pc(50.0), pc(100.0))),
        ("10px", (px(10.0), pc(50.0))),
        ("right 20%", (pc(100.0), pc(20.0))),
        ("center 5px", (pc(50.0), px(5.0))),
    ] {
        assert_eq!(
            parse_str("object-position", v).unwrap(),
            [Decl::ObjectPosition(want)],
            "{v}"
        );
    }
    // Offsets from the far edges come out as lengths that count back from 100%.
    let ctx = LengthCtx {
        font_size: 16.0,
        line_height: 20.0,
        root_font_size: 16.0,
        root_line_height: 20.0,
        viewport: (800.0, 600.0),
        container: (800.0, 600.0),
        units: FontUnits::DEFAULT,
        root_units: FontUnits::DEFAULT,
    };
    match parse_str("object-position", "right 10px bottom 25%").unwrap()[..] {
        [Decl::ObjectPosition((x, y))] => {
            assert_eq!(x.resolve(200.0, &ctx), 190.0);
            assert_eq!(y.resolve(200.0, &ctx), 150.0);
        }
        ref d => panic!("{d:?}"),
    }
}

#[test]
fn image_rendering_takes_its_keywords_and_the_old_aliases() {
    for (v, want) in [
        ("auto", ImageRendering::Auto),
        ("smooth", ImageRendering::Auto),
        ("high-quality", ImageRendering::Auto),
        ("optimizeQuality", ImageRendering::Auto),
        ("crisp-edges", ImageRendering::CrispEdges),
        ("optimizeSpeed", ImageRendering::CrispEdges),
        ("PIXELATED", ImageRendering::Pixelated),
    ] {
        assert_eq!(
            parse_str("image-rendering", v).unwrap(),
            [Decl::ImageRendering(want)],
            "{v}"
        );
    }
    assert!(parse_str("image-rendering", "sharp").is_err());
}

#[test]
fn box_rendering_is_smooth_or_on_whole_pixels() {
    for (v, want) in [("auto", BoxRendering::Auto), ("CRISP-edges", BoxRendering::CrispEdges)] {
        assert_eq!(
            parse_str("-ruin-box-rendering", v).unwrap(),
            [Decl::BoxRendering(want)],
            "{v}"
        );
    }
    for invalid in ["pixelated", "none", "crisp-edges auto"] {
        assert!(parse_str("-ruin-box-rendering", invalid).is_err(), "{invalid}");
    }
}
