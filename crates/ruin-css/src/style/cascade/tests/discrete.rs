use super::*;
use crate::style::transition::{Animatable, TransitionBehavior};

#[test]
fn discrete_behavior_cascades_resets_and_uses_the_matching_list_slot() {
    let d = doc(
        "<div id='p'><div id='inherit'></div><div id='reset'></div><div id='wide'></div></div>",
        "#p {transition-property:all,opacity,-webkit-text-stroke-width;transition-duration:1s,2s;
             transition-behavior:allow-discrete,normal}
         #inherit {transition:nav-right 1s;transition-behavior:inherit}
         #reset {transition-behavior:allow-discrete;transition:nav-right 1s}
         #wide {transition:all 1s allow-discrete;transition-behavior:initial}",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    let t = d.by_id("p").transitions.as_ref().unwrap();
    assert_eq!(t.of(Animatable::TextStrokeWidth).unwrap().duration, 1.0);
    assert_eq!(
        t.of(Animatable::NavRight).unwrap().behavior,
        TransitionBehavior::AllowDiscrete
    );
    assert_eq!(t.of(Animatable::Opacity).unwrap().behavior, TransitionBehavior::Normal);
    assert!(
        d.by_id("inherit")
            .transitions
            .as_ref()
            .unwrap()
            .of(Animatable::NavRight)
            .is_some()
    );
    for id in ["reset", "wide"] {
        assert!(
            d.by_id(id)
                .transitions
                .as_ref()
                .unwrap()
                .of(Animatable::NavRight)
                .is_none()
        );
    }
}

#[test]
fn stroke_shorthand_matches_both_longhands_without_changing_list_positions() {
    let d = doc(
        "<div id='p'></div>",
        "#p {transition:-webkit-text-stroke 3s linear allow-discrete, -webkit-text-stroke-color 1s, opacity 2s}",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    let t = d.by_id("p").transitions.as_ref().unwrap();
    assert_eq!(t.of(Animatable::TextStrokeWidth).unwrap().duration, 3.0);
    assert_eq!(t.of(Animatable::TextStrokeColor).unwrap().duration, 1.0);
    assert_eq!(t.of(Animatable::Opacity).unwrap().duration, 2.0);
}

#[test]
fn discrete_properties_and_variable_stroke_keyframes_are_recognized() {
    let d = doc(
        "<div></div>",
        "@keyframes route {to {nav-up:#u;nav-right:#r;nav-down:auto;nav-left:#l}}
         @keyframes stroke {to {-webkit-text-stroke:var(--outline)}}
         div {transition:nav-up 1s allow-discrete;-webkit-text-stroke-width:2px}",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    let sheet = parse_sheet(
        "@keyframes x {to {-webkit-text-stroke:var(--outline)}}",
        SourceId(0),
        0,
        Origin::Author,
        &mut Atoms::default(),
        &mut Vec::new(),
    );
    let properties: Vec<_> = crate::style::animation::properties(&sheet.keyframes[0]).collect();
    assert_eq!(properties, [Animatable::TextStrokeColor, Animatable::TextStrokeWidth]);
}
