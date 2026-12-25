use super::*;
use crate::style::transition::{Animatable, AnimatedValue, Easing};

#[test]
fn first_declaration_orders_layers_before_specificity_and_source_order() {
    let d = doc(
        "<div id='c'></div><div id='u'></div>",
        r"
        @layer reset, theme;
        @layer theme { div {color:green; width:30px} }
        @layer reset { #c {color:red; width:10px} }
        @layer reset { #c {width:20px} }
        #u {color:blue}
    ",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(d.by_id("c").color, Color::from_hex(0x008000));
    assert_eq!(d.by_id("c").width, Size::Length(Length::Px(30.0)));
    assert_eq!(d.by_id("u").color, Color::from_hex(0x0000ff));
}

#[test]
fn nesting_anonymous_layers_and_parent_tails_follow_tree_order() {
    let d = doc(
        "<div id='c'></div><div id='tail'></div>",
        r"
        @layer lib.base, lib.theme;
        @layer lib { @layer theme { #c {color:green} } @layer base {#c {color:red}} }
        @layer lib.theme { #c {color:blue} }
        @layer { #c {color:red} }
        @layer { #c {color:green} }
        @layer lib { #tail {width:25px} @layer last { #tail {width:1px} } }
    ",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(d.by_id("c").color, Color::from_hex(0x008000));
    assert_eq!(d.by_id("tail").width, Size::Length(Length::Px(25.0)));
}

#[test]
fn important_reverses_layer_order_but_inline_still_wins() {
    let d = doc(
        "<div id='c'></div><div id='i' style='color:blue!important'></div>",
        r"
        @layer first, last;
        div { color:red!important; width:1px!important }
        @layer first { div {color:green!important; width:30px!important} @layer child {div {width:40px!important}} }
        @layer last { #c, #i {color:red!important; width:20px!important} }
    ",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(d.by_id("c").color, Color::from_hex(0x008000));
    assert_eq!(d.by_id("i").color, Color::from_hex(0x0000ff));
    assert_eq!(d.by_id("c").width, Size::Length(Length::Px(40.0)));
}

#[test]
fn layer_rollback_skips_the_layer_and_preserves_lower_declarations() {
    let d = doc(
        "<div id='c'></div><div id='all'></div><div id='i' style='color:revert-layer!important'></div>",
        r"
        @layer first, second;
        @layer first { div {color:green; margin:1px 2px 3px 4px; --size:37px} }
        @layer second {
            #c {color:red; margin:90px; --size:80px}
            #c {color:revert-layer; margin:var(--missing,revert-layer); --size:revert-layer; width:var(--size);margin-left:8px}
            #all {color:red;all:revert-layer}
            #i {color:blue!important}
        }
        #c {color:revert-layer}
    ",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    let c = d.by_id("c");
    assert_eq!(c.color, Color::from_hex(0x008000));
    assert_eq!(c.width, Size::Length(Length::Px(37.0)));
    assert_eq!(
        c.margin,
        [1.0, 2.0, 3.0, 8.0].map(|v| LengthAuto::Length(Length::Px(v)))
    );
    assert_eq!(d.by_id("all").color, Color::from_hex(0x008000));
    assert_eq!(d.by_id("i").color, Color::from_hex(0x0000ff));
}

#[test]
fn important_rollback_removes_the_interval_between_normal_and_important() {
    let d = doc(
        "<div id='p' style='color:blue'><div id='c'></div></div>",
        r"
        @layer first, middle, last;
        @layer first {#c {width:30px}}
        @layer middle {#c {width:revert-layer!important; color:revert-layer!important}}
        @layer last {#c {width:99px!important; color:red!important}}
        #c {width:100px; color:red}
    ",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(d.by_id("c").width, Size::Length(Length::Px(30.0)));
    assert_eq!(d.by_id("c").color, Color::from_hex(0x0000ff));
}

#[test]
fn named_layers_merge_across_sheets_but_not_origins() {
    let mut d = doc(
        "<div id='c'></div>",
        "@layer first, last; @layer last {#c {width:40px;color:green}} ",
    );
    for (origin, css) in [
        (Origin::Author, "@layer first {#c {width:20px;color:red}}"),
        (
            Origin::User,
            "@layer last, first; @layer first {#c {height:30px!important;opacity:.3}} @layer last {#c {height:20px!important}}",
        ),
        (
            Origin::Author,
            "@layer first {#c {opacity:revert;height:99px!important}}",
        ),
    ] {
        d.sheets
            .push(parse_sheet(css, SourceId(3), 0, origin, &mut d.atoms, &mut d.diags));
    }
    d.index = RuleIndex::new(&d.sheets, (800.0, 600.0));
    d.styles = unshared(&mut d);
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(d.by_id("c").width, Size::Length(Length::Px(40.0)));
    assert_eq!(d.by_id("c").color, Color::from_hex(0x008000));
    assert_eq!(d.by_id("c").height, Size::Length(Length::Px(20.0)));
    assert_eq!(d.by_id("c").opacity, 0.3);
}

#[test]
fn important_user_layer_rollback_does_not_reveal_author_values() {
    let mut d = doc("<div id='c'></div>", "#c {width:99px!important}");
    d.sheets.push(parse_sheet(
        "@layer a, b; @layer a {#c {width:35px}} @layer b {#c {width:revert-layer!important}}",
        SourceId(3),
        0,
        Origin::User,
        &mut d.atoms,
        &mut d.diags,
    ));
    d.index = RuleIndex::new(&d.sheets, (800.0, 600.0));
    d.styles = unshared(&mut d);
    assert_eq!(d.by_id("c").width, Size::Length(Length::Px(35.0)));
}

#[test]
fn inline_rollback_keeps_rules_and_layer_rollback_keeps_presentation_hints() {
    let d = doc(
        "<div id='c' style='color:red;color:revert-layer'></div><svg><rect id='r' fill='green'/></svg>",
        r"
        @layer a { #c {color:green} #r {fill:red} }
        #r {fill:revert-layer}
        @layer a { #r {fill:revert-layer} }
    ",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(d.by_id("c").color, Color::from_hex(0x008000));
    assert_eq!(
        d.by_id("r").svg.fill,
        crate::style::computed::SvgFill::Color(ColorValue::Color(Color::from_hex(0x008000)))
    );
}

#[test]
fn restyles_variables_and_pseudo_elements_match_fresh_cascade() {
    let mut d = doc(
        "<div id='c'></div><div id='d'></div>",
        r"
        @layer base, theme;
        @layer base {div {--size:23px; width:var(--size)} div::before {content:'base';color:green}}
        @layer theme {div {width:50px} div::before {content:'theme';color:red} .reset {width:revert-layer} .reset::before {all:revert-layer}}
    ",
    );
    d.add_class("c", "reset");
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(d.by_id("c").width, Size::Length(Length::Px(23.0)));
    assert_eq!(d.by_id("d").width, Size::Length(Length::Px(50.0)));
    assert_eq!(
        d.by_id("c").generated.as_ref().unwrap().before.as_ref().unwrap().color,
        Color::from_hex(0x008000)
    );
    assert_same_as_unshared(&mut d);
}

#[test]
fn keyframe_names_follow_layers_and_revert_layer_uses_underlying_author_style() {
    let d = doc(
        "<div id='c'></div>",
        r"
        #c {color:green; animation:a 1s linear}
        @layer base, theme;
        @layer theme { @keyframes a {from {color:red;color:var(--absent,revert-layer)} to {color:blue}} }
        @layer base { @keyframes a {from {color:red} to {color:red}} }
    ",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    let frames = d.index.keyframes(&d.sheets, "a").unwrap();
    assert!(std::ptr::eq(
        frames,
        crate::style::animation::find(&d.sheets, "a", (800.0, 600.0)).unwrap()
    ));
    let stops = crate::style::animation::stops(
        frames,
        Animatable::Color,
        Easing::LINEAR,
        crate::style::animation::Composite::Replace,
        d.by_id("c"),
        &ComputedStyle::initial(),
        Root::default(),
        (800.0, 600.0),
        &Default::default(),
        (40.0, 40.0),
    )
    .unwrap();
    assert_eq!(stops.0[0].value, AnimatedValue::Colors([Color::from_hex(0x008000); 4]));
    assert_eq!(stops.0[1].value, AnimatedValue::Colors([Color::from_hex(0x0000ff); 4]));
}

#[test]
fn layer_names_keep_case_and_reject_invalid_or_unsupported_preludes_atomically() {
    let d = doc(
        "<div id='c'></div>",
        r"
        @layer lower, Upper;
        @layer Upper {#c {color:green}}
        @layer lower {#c {color:red}}
        @layer u\70per {#c {width:31px}}
        @layer upper {#c {width:32px}}
        @layer bad, initial;
        @layer bad .child {#c {height:99px}}
        @layer a,b {#c {height:99px}}
        @layer ;
        @layer bad {#c {height:20px}}
    ",
    );
    assert_eq!(d.diags.iter().filter(|d| d.code == "invalid-layer").count(), 4);
    assert_eq!(d.sheets[1].layers.len(), 4);
    assert_eq!(d.by_id("c").color, Color::from_hex(0x008000));
    assert_eq!(d.by_id("c").width, Size::Length(Length::Px(32.0)));
    assert_eq!(d.by_id("c").height, Size::Length(Length::Px(20.0)));
}

#[test]
fn unclosed_nested_layers_are_diagnosed_without_panicking() {
    let d = doc("<div id='c'></div>", "@layer a { @layer b { #c {color:green}");
    assert_eq!(d.by_id("c").color, Color::from_hex(0x008000));
    assert_eq!(d.diags.iter().filter(|d| d.code == "unclosed-block").count(), 2);
}

#[test]
fn unknown_media_features_do_not_establish_layer_order() {
    let d = doc(
        "<div id='c'></div>",
        r"
        @media (unknown-feature > 1px) { @layer theme; }
        @layer base, theme;
        @layer theme {#c {color:green}}
        @layer base {#c {color:red}}
    ",
    );
    assert_eq!(d.sheets[1].layers.len(), 2);
    assert_eq!(d.by_id("c").color, Color::from_hex(0x008000));
    assert!(d.diags.iter().any(|d| d.code == "unsupported-media-feature"));
}

#[test]
fn nested_layers_do_not_use_recursive_parser_or_ordering_calls() {
    let css = format!("{}#c {{width:17px}}{}", "@layer {".repeat(2048), "}".repeat(2048));
    let d = doc("<div id='c'></div>", &css);
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(d.by_id("c").width, Size::Length(Length::Px(17.0)));
}

#[test]
fn unlayered_keyframes_beat_later_layered_names() {
    let mut d = doc(
        "<div id='c'></div>",
        "@keyframes a {to {opacity:.7}} @layer x {@keyframes a {to {opacity:.2}}}",
    );
    d.sheets.push(parse_sheet(
        "@layer y {@keyframes a {to {opacity:.1}}}",
        SourceId(3),
        0,
        Origin::Author,
        &mut d.atoms,
        &mut d.diags,
    ));
    d.index = RuleIndex::new(&d.sheets, (800.0, 600.0));
    assert!(std::ptr::eq(
        d.index.keyframes(&d.sheets, "a").unwrap(),
        &d.sheets[1].keyframes[0]
    ));
}

#[test]
fn invalid_nested_rules_do_not_discard_following_outer_rules() {
    let d = doc("<div id='c'></div>", "@layer a {div} #c {width:21px}");
    assert_eq!(d.by_id("c").width, Size::Length(Length::Px(21.0)));
    assert!(d.diags.iter().any(|d| d.code == "expected-block"));
}

/// `revert-rule` is as if its rule said nothing of the property, important or not, and what's under it may say the same.
#[test]
fn revert_rule_takes_back_its_rule_alone() {
    let d = doc(
        "<div id='a' class='x'></div><div id='b' class='x' style='color: revert-rule'></div><div id='c'></div>",
        "div { color: #111; --n: 1 }
         .x { color: #222; --n: 2 }
         .x { color: #333; color: revert-rule !important; --n: revert-rule }
         #a { color: revert-rule; --n: if(style(--none): 3; else: 4) }
         #c { color: if(style(--n: 1): revert-rule; else: #444) }",
    );
    assert_eq!(d.diags, []);
    let color = |id| d.by_id(id).color;
    assert_eq!(
        [color("a"), color("b"), color("c")],
        [0x222222, 0x222222, 0x111111].map(Color::from_hex)
    );
    assert_eq!(d.by_id("b").custom_property("--n").as_deref(), Some("2"));
}
