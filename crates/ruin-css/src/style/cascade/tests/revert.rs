use super::*;
use crate::style::transition::{Animatable, AnimatedValue, Easing};
use crate::style::values::Root;

fn origins(html: &str, ua: &str, author: &str) -> Doc {
    let mut d = doc(html, "");
    d.sheets[1] = parse_sheet(author, SourceId(2), 0, Origin::Author, &mut d.atoms, &mut d.diags);
    d.sheets[0] = parse_sheet(
        &format!("{}\n{ua}", crate::style::USER_AGENT_CSS),
        SourceId(1),
        0,
        Origin::UserAgent,
        &mut d.atoms,
        &mut d.diags,
    );
    d.index = RuleIndex::new(&d.sheets, (800.0, 600.0));
    d.styles = unshared(&mut d);
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    d
}

#[test]
fn revert_exposes_the_origin_not_the_previous_rule_or_initial_value() {
    let d = origins(
        "<div id='p'><div id='c' style='display:revert;color:revert;padding-left:revert'></div></div>",
        "#c { display:flex; color:green; padding:2em }",
        "#p {color:blue} #c {display:grid;color:red;padding:20px;font-size:30px} #c {display:none}",
    );
    let c = d.by_id("c");
    assert_eq!(c.display, Display::Flex);
    assert_eq!(c.color, Color::from_hex(0x008000));
    assert_eq!(c.padding[0], Length::Px(20.0));
    assert_eq!(
        c.padding[3].resolve(100.0, &c.length_ctx(Root::default(), (800.0, 600.0))),
        60.0
    );
}

#[test]
fn later_normal_declaration_beats_revert_and_ua_revert_defaults() {
    let d = origins(
        "<div id='p'><div id='c'></div></div>",
        "#c { color:red; color:revert; width:90px; width:revert; display:flex }",
        "#p {color:blue} #c {color:revert;width:revert;display:revert;display:grid}",
    );
    assert_eq!(d.by_id("c").color, d.by_id("p").color);
    assert_eq!(d.by_id("c").width, Size::Auto);
    assert_eq!(d.by_id("c").display, Display::Grid);
}

#[test]
fn shorthand_and_alias_rollback_leave_unrelated_sides_and_properties() {
    let d = origins(
        "<div id='c'></div>",
        "#c { margin:1px 2px 3px 4px; overflow-wrap:anywhere; vertical-align:super }",
        "#c {margin:20px; margin:revert; margin-left:8px; word-wrap:break-word; overflow-wrap:revert; vertical-align:3px; vertical-align:revert}",
    );
    assert_eq!(
        d.by_id("c").margin,
        [1.0, 2.0, 3.0, 8.0].map(|v| LengthAuto::Length(Length::Px(v)))
    );
    assert_eq!(
        d.by_id("c").overflow_wrap,
        crate::style::computed::OverflowWrap::Anywhere
    );
    assert_eq!(
        d.by_id("c").vertical_align,
        crate::style::computed::VerticalAlign::Super
    );
}

#[test]
fn variables_are_selected_by_origin_before_pending_shorthands_resolve() {
    let d = origins(
        "<div id='p'><div id='c'></div><div id='d'></div></div>",
        "#c { --size: 2em; padding:1em 2em 3em 4em; color:green }",
        "#p {--base:13px; --inherited:var(--base)} #c {font-size:10px;--size:60px;--size:revert;width:var(--size);padding:90px;padding:var(--missing,revert);color:var(--absent,revert);--base:99px;--inherited:revert;height:var(--inherited)} #d {--base:77px;height:var(--inherited)}",
    );
    let c = d.by_id("c");
    assert_eq!(c.width, Size::Length(Length::Em(2.0)));
    assert_eq!(c.padding, [1.0, 2.0, 3.0, 4.0].map(Length::Em));
    assert_eq!(c.color, Color::from_hex(0x008000));
    assert_eq!(c.height, Size::Length(Length::Px(13.0)));
    assert_eq!(d.by_id("d").height, Size::Length(Length::Px(13.0)));
}

#[test]
fn svg_presentation_attributes_belong_to_author_origin() {
    let d = origins(
        "<svg><rect id='c' fill='red' stroke-width='20' style='fill:revert;stroke-width:revert'/></svg>",
        "#c {fill:green;stroke-width:3px}",
        "#c {fill:blue;stroke-width:8px}",
    );
    assert_eq!(
        d.by_id("c").svg.fill,
        crate::style::computed::SvgFill::Color(ColorValue::Color(Color::from_hex(0x008000)))
    );
    assert_eq!(d.by_id("c").svg.stroke_width, Length::Px(3.0));
}

#[test]
fn generated_content_and_restyles_keep_origin_and_match_fresh_styles() {
    let mut d = origins(
        "<div id='c'></div><div id='d'></div>",
        "div::before { content:'UA';color:green } div {display:flex}",
        "div {display:grid} div::before {content:'author';color:red} .reset {display:revert} .reset::before {content:revert;color:revert}",
    );
    d.add_class("c", "reset");
    let c = d.by_id("c");
    assert_eq!(c.display, Display::Flex);
    let before = c.generated.as_ref().unwrap().before.as_ref().unwrap();
    assert_eq!(before.color, Color::from_hex(0x008000));
    assert_ne!(
        before.content,
        d.by_id("d")
            .generated
            .as_ref()
            .unwrap()
            .before
            .as_ref()
            .unwrap()
            .content
    );
    assert_same_as_unshared(&mut d);
}

#[test]
fn animation_revert_uses_lower_origin_and_var_substitution() {
    let d = origins(
        "<div id='c'></div>",
        "#c { color:green; opacity:.4 }",
        "#c {color:red;opacity:.8;animation:a 1s linear} @keyframes a {from {color:blue; color:var(--missing,revert);opacity:revert} to {color:red;opacity:1}}",
    );
    let c = d.by_id("c");
    let keyframes = crate::style::animation::find(&d.sheets, "a", (800.0, 600.0)).unwrap();
    let parent = ComputedStyle::initial();
    let stops = |property| {
        crate::style::animation::stops(
            keyframes,
            property,
            Easing::LINEAR,
            crate::style::animation::Composite::Replace,
            c,
            &parent,
            Root::default(),
            (800.0, 600.0),
            &Default::default(),
            (40.0, 40.0),
        )
    };
    assert_eq!(
        stops(Animatable::Color).unwrap().0[0].value,
        AnimatedValue::Colors([Color::from_hex(0x008000); 4])
    );
    assert_eq!(
        stops(Animatable::Opacity).unwrap().0[0].value,
        AnimatedValue::Opacity(0.4)
    );
}

#[test]
fn ordinary_animations_do_not_retain_a_second_set_of_declarations() {
    let d = origins(
        "<div id='c'></div>",
        "#c {color:green}",
        "#c {animation:a 1s} @keyframes a {to {color:red}}",
    );
    assert!(d.by_id("c").animations.is_some());
    assert!(d.by_id("c").animation_origin.is_none());
}

#[test]
fn browser_confirmed_defaults_survive_author_rules_and_presentation_hints() {
    // These expected values also match Chromium's getComputedStyle for the same rules.
    let d = doc(
        "<div id='parent'><div id='box' style='display:revert;color:revert;margin:revert'></div><strong id='weight' style='font-weight:revert'>bold</strong><div id='vars'></div><svg><rect id='svg' fill='red' style='fill:revert'/></svg></div>",
        "#parent {color:blue;--base:13px;--size:var(--base)} #box {display:flex;color:red;margin:24px} #weight {font-weight:400} #vars {--base:99px;--size:revert;width:var(--size)} #svg {fill:blue}",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(d.by_id("box").display, Display::Block);
    assert_eq!(d.by_id("box").color, Color::from_hex(0x0000ff));
    assert_eq!(d.by_id("box").margin, [LengthAuto::Length(Length::Px(0.0)); 4]);
    assert_eq!(d.by_id("weight").font_weight, 700);
    assert_eq!(d.by_id("vars").width, Size::Length(Length::Px(13.0)));
    assert_eq!(
        d.by_id("svg").svg.fill,
        crate::style::computed::SvgFill::Color(ColorValue::Color(Color::BLACK))
    );
}
