use super::*;
use crate::style::transition::{Animatable, AnimatedValue, Easing};

fn origins(html: &str, ua: &str, user: &str, author: &str) -> Doc {
    let mut d = doc(html, author);
    // Deliberately store the lower origins after author sheets.
    for (css, origin) in [(user, Origin::User), (ua, Origin::UserAgent)] {
        d.sheets
            .push(parse_sheet(css, SourceId(3), 0, origin, &mut d.atoms, &mut d.diags));
    }
    d.index = RuleIndex::new(&d.sheets, (800.0, 600.0));
    d.styles = unshared(&mut d);
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    d
}

#[test]
fn priority_reverses_origins_and_preserves_specificity_and_inline_order() {
    let html = "<div id='c' style='width:90px'></div><div id='i' style='width:91px !important'></div>";
    let author =
        "div {width:11px !important} #c {width:12px !important} #c {width:13px !important} #i {width:14px !important}";
    let d = origins(html, "div {width:1px}", "div {width:2px}", author);
    assert_eq!(d.by_id("c").width, Size::Length(Length::Px(13.0)));
    assert_eq!(d.by_id("i").width, Size::Length(Length::Px(91.0)));
    let d = origins(html, "div {width:1px}", "div {width:2px !important}", author);
    assert_eq!(d.by_id("i").width, Size::Length(Length::Px(2.0)));
    let d = origins(html, "div {width:1px !important}", "div {width:2px !important}", author);
    assert_eq!(d.by_id("c").width, Size::Length(Length::Px(1.0)));
    let d = origins(
        "<div id='c'></div>",
        "div {width:1px}",
        "div {width:2px}",
        "div {width:3px}",
    );
    assert_eq!(d.by_id("c").width, Size::Length(Length::Px(3.0)));
}

#[test]
fn important_shorthands_expand_before_side_overrides() {
    let d = doc(
        "<div id='c' style='padding:90px'></div>",
        "div {padding:1px 2px 3px 4px ! /* gap */ ImPoRtAnT; padding-left:8px !important; padding-top:99px}",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(d.by_id("c").padding, [1.0, 2.0, 3.0, 8.0].map(Length::Px));
}

#[test]
fn variable_priority_is_not_inherited_or_transferred_to_its_consumer() {
    let d = doc(
        "<div id='p'><div id='c'></div></div>",
        "#p {--size:13px !important; color:red !important} #c {--size:20px; width:var(--size);width:30px;color:blue} #p {--size:90px;width:var(--size)}",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(d.by_id("p").width, Size::Length(Length::Px(13.0)));
    assert_eq!(d.by_id("c").width, Size::Length(Length::Px(30.0)));
    assert_eq!(d.by_id("c").color, Color::from_hex(0x0000ff));
    assert_eq!(d.by_id("c").important, crate::style::animation::Important::default());
}

#[test]
fn important_revert_rolls_back_the_whole_origin_including_normal_rules() {
    let d = origins(
        "<div id='c'></div>",
        "div {width:7px;height:8px}",
        "div {width:9px;height:10px !important;height:revert !important}",
        "div {width:20px !important;width:revert !important;height:99px}",
    );
    assert_eq!(d.by_id("c").width, Size::Length(Length::Px(9.0)));
    assert_eq!(d.by_id("c").height, Size::Length(Length::Px(8.0)));
}

#[test]
fn invalid_computed_important_values_default_instead_of_revealing_a_loser() {
    let d = doc(
        "<div id='p'><div id='c'></div></div>",
        "#p {color:blue} #c {width:30px;width:var(--missing) !important;color:red;color:var(--bad) !important;--bad:20px}",
    );
    assert_eq!(d.by_id("c").width, Size::Auto);
    assert_eq!(d.by_id("c").color, Color::from_hex(0x0000ff));
    assert!(d.diags.iter().any(|d| d.code == "undefined-variable"));
}

#[test]
fn animation_masks_protect_only_important_sides_and_resolve_variable_shorthands() {
    let d = doc(
        "<div id='c'></div>",
        "#c {border-color:blue;border-left-color:green !important;--edge:red;animation:a 1s} @keyframes a {from {border-color:var(--edge)} to {border-color:white}} ",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    let style = d.by_id("c");
    let frames = crate::style::animation::find(&d.sheets, "a", (800.0, 600.0)).unwrap();
    for (side, property) in Animatable::BORDER_COLORS.into_iter().enumerate() {
        let stops = crate::style::animation::stops(
            frames,
            property,
            Easing::LINEAR,
            crate::style::animation::Composite::Replace,
            style,
            &ComputedStyle::default(),
            Root::default(),
            (800.0, 600.0),
            &Default::default(),
            (100.0, 100.0),
        );
        if side == 3 {
            assert!(stops.is_none(), "important side has no animation track");
        } else {
            let (stops, _) = stops.unwrap();
            assert_eq!(stops[0].value, AnimatedValue::Colors([Color::from_hex(0xff0000); 4]));
            assert_eq!(stops[1].value, AnimatedValue::Colors([Color::WHITE; 4]));
        }
    }
}

#[test]
fn important_keyframes_are_invalid_and_literal_bangs_are_content() {
    let d = doc(
        "<div id='c'></div>",
        "div::before {content:'!important'} @keyframes a {from {opacity:0 !important;animation-timing-function:linear !important} to {opacity:1}}",
    );
    assert_eq!(d.diags.iter().filter(|d| d.code == "important-keyframe").count(), 2);
    let frames = crate::style::animation::find(&d.sheets, "a", (800.0, 600.0)).unwrap();
    assert!(frames.frames[0].declarations.is_empty());
    assert!(frames.frames[0].easing.is_none());
}

#[test]
fn important_corner_does_not_disable_other_radius_keyframes() {
    let d = doc(
        "<div id='c'></div>",
        "#c {border-top-right-radius:3px !important;--corner:10px;animation:a 1s} @keyframes a {from {border-radius:var(--corner)} to {border-radius:20px}}",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    for (corner, property) in Animatable::RADII.into_iter().enumerate() {
        let stops = crate::style::animation::stops(
            crate::style::animation::find(&d.sheets, "a", (800.0, 600.0)).unwrap(),
            property,
            Easing::LINEAR,
            crate::style::animation::Composite::Replace,
            d.by_id("c"),
            &ComputedStyle::default(),
            Root::default(),
            (800.0, 600.0),
            &Default::default(),
            (100.0, 100.0),
        );
        if corner == 1 {
            assert!(stops.is_none(), "important corner has no animation track");
        } else {
            for (stop, radius) in stops.unwrap().0.iter().zip([10.0, 20.0]) {
                assert_eq!(stop.value, AnimatedValue::Radii([radius; 4]));
            }
        }
    }
}
