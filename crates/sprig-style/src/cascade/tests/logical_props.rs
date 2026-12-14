//! Logical properties: block sides are top and bottom, inline sides left and right, swapped in `direction: rtl`.
use super::*;
use crate::computed::BorderStyle;
use crate::props::{CssWide, Decl};
use crate::token::tokenize;

fn px(v: f32) -> Length {
    Length::Px(v)
}

fn auto_px(v: f32) -> LengthAuto {
    LengthAuto::Length(px(v))
}

#[test]
fn logical_sides_map_to_physical_ones_by_direction() {
    let css = r"
        div {
            margin-inline: 1px 2px; margin-block: 3px 4px;
            padding-inline-start: 5px; padding-inline-end: 6px; padding-block: 7px;
            inset-inline-start: 8px; inset-block-end: 9px;
            border-inline-start: 2px solid red; border-block-end-width: 3px;
            border-start-end-radius: 4px; border-end-start-radius: 5px;
            inline-size: 50px; max-block-size: 60px;
        }
    ";
    let d = doc(
        "<div id='l'></div><div id='r' dir='rtl' style='direction:rtl'></div>",
        css,
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    let l = d.by_id("l");
    // [top, right, bottom, left]
    assert_eq!(l.margin, [auto_px(3.0), auto_px(2.0), auto_px(4.0), auto_px(1.0)]);
    assert_eq!(l.padding, [px(7.0), px(6.0), px(7.0), px(5.0)]);
    assert_eq!(l.inset[3], auto_px(8.0));
    assert_eq!(l.inset[2], auto_px(9.0));
    assert_eq!(l.inset[1], LengthAuto::Auto);
    assert_eq!(l.border_width[3], px(2.0));
    assert_eq!(l.border_style[3], BorderStyle::Solid);
    assert_eq!(l.border_color[3], ColorValue::Color(Color::from_hex(0xff0000)));
    assert_eq!(l.border_width[2], px(3.0));
    // [top-left, top-right, bottom-right, bottom-left]
    assert_eq!(l.border_radius[1], px(4.0));
    assert_eq!(l.border_radius[3], px(5.0));
    assert_eq!(l.width, Size::Length(px(50.0)));
    assert_eq!(l.max_height, Size::Length(px(60.0)));

    let r = d.by_id("r");
    assert_eq!(r.margin, [auto_px(3.0), auto_px(1.0), auto_px(4.0), auto_px(2.0)]);
    assert_eq!(r.padding, [px(7.0), px(5.0), px(7.0), px(6.0)]);
    assert_eq!(r.inset[1], auto_px(8.0));
    assert_eq!(r.inset[3], LengthAuto::Auto);
    assert_eq!(r.border_width[1], px(2.0));
    assert_eq!(r.border_style[1], BorderStyle::Solid);
    assert_eq!(r.border_style[3], BorderStyle::None);
    assert_eq!(r.border_radius[0], px(4.0));
    assert_eq!(r.border_radius[2], px(5.0));
    assert_eq!(r.width, Size::Length(px(50.0)));
}

#[test]
fn direction_is_known_before_logical_declarations_apply_whatever_their_order() {
    let d = doc(
        "<div id='a'></div><div id='p' style='direction:rtl'><div id='c'></div></div>",
        "#a { margin-inline-start: 4px; direction: rtl } #c { margin-inline-start: 6px }",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(d.by_id("a").margin[1], auto_px(4.0));
    assert_eq!(d.by_id("a").margin[3], auto_px(0.0));
    // Inherited direction.
    assert_eq!(d.by_id("c").margin[1], auto_px(6.0));
}

#[test]
fn logical_and_physical_declarations_cascade_in_order() {
    let d = doc(
        "<div id='a'></div><div id='b'></div><div id='c' style='direction:rtl'></div>",
        r"
        #a { margin-left: 1px; margin-inline-start: 2px }
        #b { margin-inline-start: 2px; margin-left: 1px }
        #c { margin-inline-start: 2px; margin-right: 1px; margin-left: 3px }
    ",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(d.by_id("a").margin[3], auto_px(2.0));
    assert_eq!(d.by_id("b").margin[3], auto_px(1.0));
    assert_eq!(d.by_id("c").margin[1], auto_px(1.0));
    assert_eq!(d.by_id("c").margin[3], auto_px(3.0));
}

#[test]
fn wide_keywords_on_logical_properties_reach_the_physical_side() {
    let d = doc(
        "<div id='p' style='padding:9px'><div id='l'></div><div id='r' style='direction:rtl'></div></div>",
        r"
        #l, #r { padding: 1px; padding-inline-start: inherit; padding-block-end: inherit }
        #p > div { border-inline: 2px solid; }
        #p > #l { border-inline: initial }
    ",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(d.by_id("l").padding, [px(1.0), px(1.0), px(9.0), px(9.0)]);
    assert_eq!(d.by_id("r").padding, [px(1.0), px(9.0), px(9.0), px(1.0)]);
    assert_eq!(d.by_id("l").border_style[1], BorderStyle::None);
    assert_eq!(d.by_id("l").border_style[3], BorderStyle::None);
    assert_eq!(d.by_id("r").border_style[1], BorderStyle::Solid);
}

#[test]
fn a_class_that_changes_direction_restyles_logical_sides() {
    let mut d = doc(
        "<div id='p'><div id='c'></div></div>",
        ".rtl { direction: rtl } #c { margin-inline: 1px 2px; border-start-start-radius: 3px }",
    );
    assert_eq!(d.by_id("c").margin[3], auto_px(1.0));
    d.add_class("p", "rtl");
    assert_eq!(d.by_id("c").margin[1], auto_px(1.0));
    assert_eq!(d.by_id("c").margin[3], auto_px(2.0));
    assert_eq!(d.by_id("c").border_radius[1], px(3.0));
    assert_same_as_unshared(&mut d);
}

#[test]
fn logical_shorthands_parse() {
    let parse = |n: &str, v: &str| props::parse(n, &tokenize(v));
    // One value for both sides.
    assert_eq!(
        parse("margin-block", "auto").unwrap(),
        [Decl::Margin(0, LengthAuto::Auto), Decl::Margin(2, LengthAuto::Auto)]
    );
    assert_eq!(
        parse("padding-inline", "1px 2px").unwrap(),
        [
            Decl::Logical("padding-inline-start", Box::new(Decl::Padding(3, px(1.0)))),
            Decl::Logical("padding-inline-end", Box::new(Decl::Padding(1, px(2.0)))),
        ]
    );
    assert_eq!(parse("border-block", "1px solid").unwrap().len(), 6);
    assert_eq!(parse("border-inline-end", "red").unwrap().len(), 3);
    assert!(parse("margin-inline", "1px 2px 3px").is_err());
    assert!(parse("border-start-start-radius", "-1px").is_err());
    assert!(parse("inline-size", "fit-content").is_ok());
    assert_eq!(
        parse("margin-inline", "inherit").unwrap(),
        [
            Decl::Wide("margin-inline-start", CssWide::Inherit),
            Decl::Wide("margin-inline-end", CssWide::Inherit),
        ]
    );
    assert_eq!(
        parse("border-block-start", "unset").unwrap(),
        [
            Decl::Wide("border-top-width", CssWide::Unset),
            Decl::Wide("border-top-style", CssWide::Unset),
            Decl::Wide("border-top-color", CssWide::Unset),
        ]
    );
}
