use super::*;
use crate::dom::{Atoms, SourceId};
use crate::style::sheet::{Origin, parse_sheet};
use crate::style::token::tokenize;
use crate::style::transition::{Prim, concat};

/// The stops of the transform of a 100 by 50 box styled `own`, by `keyframes`.
fn played(own: &str, keyframes: &str, easing: Easing, composite: Composite) -> Vec<Stop> {
    let mut diags = Vec::new();
    let css = format!("@keyframes k {{ {keyframes} }}");
    let sheet = parse_sheet(&css, SourceId(0), 0, Origin::Author, &mut Atoms::default(), &mut diags);
    assert!(diags.is_empty(), "{diags:?}");
    let mut style = ComputedStyle::default();
    let parent = ComputedStyle::default();
    let viewport = (800.0, 600.0);
    for d in own.split(';').filter(|d| !d.trim().is_empty()) {
        let (name, value) = d.split_once(':').unwrap();
        for d in props::parse(name.trim(), &tokenize(value.trim())).unwrap() {
            props::apply(&mut style, &d, &parent, Root::default(), viewport);
        }
    }
    let (stops, _) = super::super::stops(
        &sheet.keyframes[0],
        Animatable::Transform,
        easing,
        composite,
        &style,
        &parent,
        Root::default(),
        viewport,
        &Default::default(),
        (100.0, 50.0),
    )
    .unwrap();
    assert!(stops.windows(2).all(|s| s[0].offset <= s[1].offset), "in order");
    assert_eq!((stops[0].offset, stops[stops.len() - 1].offset), (0.0, 1.0));
    stops.to_vec()
}

/// The matrix `p` of the way through `stops`, as [`Animation::value_at`] has it.
fn at(stops: &[Stop], p: f32) -> [f32; 6] {
    let animation = Animation {
        name: Arc::from("k"),
        delay: 0.0,
        stops: Arc::from(stops),
        iterations: 1.0,
        direction: Direction::Normal,
        fill: Fill::Both,
        held: None,
        size: None,
    };
    match animation.value_at(p) {
        AnimatedValue::Transform(v) => v.matrix(),
        v => panic!("{v:?}"),
    }
}

#[track_caller]
fn assert_near(got: [f32; 6], want: [f32; 6], within: f32) {
    let near = got.iter().zip(&want).all(|(a, b)| (a - b).abs() <= within);
    assert!(near, "{got:?} isn't {want:?}");
}

/// A scale of `s`, moved `x` along.
fn moved(x: f32, s: f32) -> [f32; 6] {
    [s, 0.0, 0.0, s, x, 0.0]
}

#[test]
fn a_keyframe_without_a_property_leaves_it_where_it_was_going() {
    let still = "0% { translate: 300px 0; scale: 1 } 50% { scale: .5 } 100% { translate: 300px 0; scale: 1 }";
    let stops = played("", still, Easing::EASE, Composite::Replace);
    assert_eq!(stops.len(), 3, "a part that stays needs no more stops");
    assert_eq!(stops[0].easing, Easing::EASE);
    assert_eq!(at(&stops, 0.5), moved(300.0, 0.5));
    let e = Easing::EASE.at(0.5);
    assert_near(at(&stops, 0.25), moved(300.0, 1.0 - 0.5 * e), 1e-4);
    // One that moves is half way there, exactly: between keyframes of its own there's no stop.
    let moving = "0% { translate: 0 0; scale: 1 } 50% { scale: .5 } 100% { translate: 300px 0; scale: 1 }";
    let stops = played("", moving, Easing::LINEAR, Composite::Replace);
    assert_eq!(stops.len(), 3);
    for (p, x, s) in [
        (0.25, 75.0, 0.75),
        (0.5, 150.0, 0.5),
        (0.75, 225.0, 0.75),
        (1.0, 300.0, 1.0),
    ] {
        assert_near(at(&stops, p), moved(x, s), 1e-3);
    }
}

/// Every pair of the four, one with keyframes at the ends and the other in the middle: at each time, each has the
/// value it has when it's animated alone.
#[test]
fn every_pair_animates_as_each_does_alone() {
    let values = [
        ("translate", "10px 0", "90px 20px"),
        ("rotate", "0deg", "300deg"),
        ("scale", "1", "3"),
        ("transform", "skewX(0deg)", "skewX(30deg)"),
    ];
    let easings = [
        Easing::LINEAR,
        Easing::EASE,
        Easing::EASE_IN_OUT,
        Easing::CubicBezier([0.3, 1.6, 0.6, -0.4]),
        Easing::Steps(5, crate::style::transition::StepPosition::End),
        Easing::Steps(3, crate::style::transition::StepPosition::Both),
    ];
    for easing in easings {
        for a in 0..4 {
            for b in (0..4).filter(|b| *b != a) {
                let one = {
                    let (name, from, to) = values[a];
                    format!("0% {{ {name}: {from} }} 100% {{ {name}: {to} }}")
                };
                let (name, _, to) = values[b];
                let other = format!("40% {{ {name}: {to} }}");
                let play = |k: &str| played("", k, easing.clone(), Composite::Replace);
                let (both, one, other) = (play(&format!("{one} {other}")), play(&one), play(&other));
                for p in (0..=1000).map(|p| p as f32 / 1000.0) {
                    let (first, second) = if a < b { (&one, &other) } else { (&other, &one) };
                    let want = concat(&at(first, p), &at(second, p));
                    let got = at(&both, p);
                    // Right where one jumps, rounding may put the time on either side.
                    let jumps = matches!(easing, Easing::Steps(..))
                        && [-1e-4, 1e-4].iter().any(|d| {
                            let near = (p + d).clamp(0.0, 1.0);
                            concat(&at(first, near), &at(second, near)) != want
                        });
                    if !jumps {
                        assert_near(got, want, 0.5);
                    }
                }
            }
        }
    }
}

#[test]
fn each_goes_by_the_easing_of_its_own_keyframe() {
    let k = "0% { translate: 0 0; animation-timing-function: step-end } 0% { scale: 1 } 50% { scale: 3 } \
             100% { translate: 80px 0; scale: 1 }";
    let stops = played("", k, Easing::LINEAR, Composite::Replace);
    for (p, x, s) in [(0.25, 0.0, 2.0), (0.5, 0.0, 3.0), (0.99, 0.0, 1.04), (1.0, 80.0, 1.0)] {
        assert_near(at(&stops, p), moved(x, s), 1e-3);
    }
}

/// `none` at one stop and a full turn at another still turn, whichever the others have.
#[test]
fn a_full_turn_beside_a_move_turns() {
    let stops = played(
        "",
        "50% { translate: 40px 0 } to { rotate: 360deg }",
        Easing::LINEAR,
        Composite::Replace,
    );
    assert_near(at(&stops, 0.25), [0.0, 1.0, -1.0, 0.0, 20.0, 0.0], 1e-3);
    assert!(stops.iter().all(|s| match &s.value {
        AnimatedValue::Transform(v) => matches!(v.prims(), [Prim::Translate(..), Prim::Rotate(_)]),
        _ => false,
    }));
}

#[test]
fn composition_adds_each_to_its_own() {
    // The element's own move is there once, beside a scale that's composed.
    for composite in [Composite::Add, Composite::Accumulate] {
        let stops = played("translate: 50px 0", "to { scale: 2 }", Easing::LINEAR, composite);
        assert_eq!(at(&stops, 1.0), moved(50.0, 2.0), "{composite:?}");
        let own = "translate: 50px 0; scale: 2";
        let stops = played(own, "to { translate: 30px 0 }", Easing::LINEAR, composite);
        assert_eq!(at(&stops, 0.0), moved(50.0, 2.0), "{composite:?}");
        assert_eq!(at(&stops, 1.0), moved(80.0, 2.0), "{composite:?}");
    }
}
