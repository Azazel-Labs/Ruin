use super::*;

#[test]
fn easings() {
    for e in [
        Easing::LINEAR,
        Easing::EASE,
        Easing::EASE_IN,
        Easing::EASE_OUT,
        Easing::EASE_IN_OUT,
    ] {
        assert_eq!((e.at(-1.0), e.at(0.0)), (0.0, 0.0), "{e:?}");
        assert!(
            (e.at(1.0) - 1.0).abs() < 1e-5 && (e.at(2.0) - 1.0).abs() < 1e-5,
            "{e:?}"
        );
    }
    assert_eq!(Easing::LINEAR.at(0.25), 0.25);
    // ease-in-out is symmetric; ease is ahead of linear by the middle.
    let m = Easing::EASE_IN_OUT;
    assert!((m.at(0.3) + m.at(0.7) - 1.0).abs() < 1e-4);
    assert!((m.at(0.5) - 0.5).abs() < 1e-4);
    assert!((Easing::EASE.at(0.5) - 0.8024).abs() < 1e-3, "{}", Easing::EASE.at(0.5));
    // An overshooting curve passes 1.
    assert!(Easing::CubicBezier([0.3, 1.6, 0.6, 1.0]).at(0.6) > 1.0);
    let steps = |n, p, t| Easing::Steps(n, p).at(t);
    assert_eq!(
        [0.0, 0.24, 0.25, 0.99, 1.0].map(|t| steps(4, StepPosition::End, t)),
        [0.0, 0.0, 0.25, 0.75, 1.0]
    );
    assert_eq!(
        [0.0, 0.24, 0.99, 1.0].map(|t| steps(4, StepPosition::Start, t)),
        [0.25, 0.25, 1.0, 1.0]
    );
    assert_eq!(
        [0.0, 0.5, 1.0].map(|t| steps(3, StepPosition::None, t)),
        [0.0, 0.5, 1.0]
    );
    assert_eq!(
        [0.0, 0.5, 1.0].map(|t| steps(2, StepPosition::Both, t)),
        [1.0 / 3.0, 2.0 / 3.0, 1.0]
    );
}

#[test]
fn colors_mix_premultiplied() {
    let red = Color::rgba(1.0, 0.0, 0.0, 1.0);
    // From transparent, the color doesn't pass through black: it fades in as itself.
    let half = mix_color(Color::TRANSPARENT, red, 0.5);
    assert_eq!((half.r, half.g, half.a), (1.0, 0.0, 0.5));
    let mid = mix_color(red, Color::rgba(0.0, 0.0, 1.0, 1.0), 0.25);
    assert_eq!((mid.r, mid.b, mid.a), (0.75, 0.25, 1.0));
    let a = AnimatedValue::Opacity(0.2).mix(&AnimatedValue::Opacity(1.0), 0.5);
    assert_eq!(a, AnimatedValue::Opacity(0.6));
}

/// How far a transform track scales what's inside it, whatever the time: past its ends as far as its easing
/// goes, and over every keyframe.
#[test]
fn a_track_knows_how_far_it_scales() {
    let of = |prims: &[Prim]| AnimatedValue::Transform(TransformValue::of(prims));
    let track = |from: &AnimatedValue, to: &AnimatedValue, easing: Easing| Track {
        node: NodeId::from_bits(1 << 32).unwrap(),
        property: Animatable::Transform,
        from: from.clone(),
        to: to.clone(),
        start: 0.0,
        duration: 1.0,
        easing,
        pivot: [40.0, 30.0, 40.0, 30.0],
        perspective: [0.0; 3],
        radii_mask: 15,
        scale: 1.0,
        animation: None,
    };
    let close = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).abs() < 1e-5 && (a[1] - b[1]).abs() < 1e-5;
    let (small, big) = (of(&[Prim::Scale(0.5, 0.8)]), of(&[Prim::Scale(1.2, 1.5)]));
    let s = track(&small, &big, Easing::LINEAR).scales();
    assert!(close(s, [0.5, 1.5]), "{s:?}");
    // An overshoot goes past the end, and its values stay within what was said.
    let t = track(&small, &big, Easing::CubicBezier([0.3, 1.6, 0.6, 1.0]));
    let s = t.scales();
    assert!(s[1] > 1.5, "{s:?}");
    for k in 0..=50 {
        let [lo, hi] = plane_scales(&t.transform_at(f64::from(k) / 50.0).unwrap());
        assert!(lo >= s[0] - 1e-5 && hi <= s[1] + 1e-5, "{k}: {lo} {hi} {s:?}");
    }
    // Moving and turning scale nothing, exactly.
    let (a, b) = (
        of(&[Prim::Translate(3.0, 4.0), Prim::Rotate(10.0)]),
        of(&[Prim::Translate(90.0, 0.0), Prim::Rotate(200.0)]),
    );
    assert_eq!(track(&a, &b, Easing::EASE).scales(), [1.0, 1.0]);
    let turned = plane_scales(&TransformValue::of(&[Prim::Rotate(37.0)]).matrix());
    assert!(close(turned, [1.0, 1.0]), "{turned:?}");
    // Another property scales nothing.
    let fade = track(&AnimatedValue::Opacity(0.0), &AnimatedValue::Opacity(1.0), Easing::EASE);
    assert_eq!(fade.scales(), [1.0, 1.0]);
}

/// The middle of a transform transition, from `from` to `to` (lists of functions, in a 100 by 50 box).
/// A transform's keyframes line up with each other, so each mixes with the next function by function: as
/// written when they pair as CSS pairs two, taken apart as matrices otherwise.
#[test]
fn transform_keyframes_line_up() {
    use crate::style::values::Length;
    use TransformFn as F;
    let ctx = LengthCtx {
        font_size: 16.0,
        line_height: 20.0,
        root_font_size: 16.0,
        root_line_height: 20.0,
        viewport: (800.0, 600.0),
        container: (800.0, 600.0),
        units: crate::style::values::FontUnits::DEFAULT,
        root_units: crate::style::values::FontUnits::DEFAULT,
    };
    let ops = |list: &[TransformFn]| Ops::of(list, (100.0, 50.0), &ctx);
    let kinds = |v: &TransformValue| v.prims().iter().map(|p| p.kind()).collect::<Vec<_>>();
    let lined = transform_stops(&[
        ops(&[]),
        ops(&[F::Translate(Length::Percent(10.0), Length::ZERO)]),
        ops(&[F::Translate(Length::Px(20.0), Length::ZERO), F::Rotate(720.0)]),
    ]);
    assert!(lined.iter().all(|v| kinds(v) == [0, 2]), "{lined:?}");
    assert_eq!(lined[0].prims(), [Prim::Translate(0.0, 0.0), Prim::Rotate(0.0)]);
    assert_eq!(
        lined[1].prims()[0],
        Prim::Translate(10.0, 0.0),
        "a percentage of the box"
    );
    assert_eq!(lined[2].prims()[1], Prim::Rotate(720.0), "turns as written");
    let apart = transform_stops(&[ops(&[F::Rotate(170.0)]), ops(&[F::Scale(2.0, 2.0), F::Rotate(-170.0)])]);
    assert!(apart.iter().all(|v| kinds(v) == [0, 2, 3, 1]), "{apart:?}");
    let Prim::Rotate(turn) = apart[1].prims()[1] else {
        unreachable!()
    };
    assert!((turn - 190.0).abs() < 1e-3, "the short way: {turn}");
    assert_eq!(
        Ops::value(&ops(&[F::Matrix([1.0, 0.0, 0.0, 1.0, 5.0, 6.0])])).prims()[0],
        Prim::Translate(5.0, 6.0)
    );
}

fn halfway(from: &[TransformFn], to: &[TransformFn]) -> [f32; 6] {
    let ctx = LengthCtx {
        font_size: 16.0,
        line_height: 20.0,
        root_font_size: 16.0,
        root_line_height: 20.0,
        viewport: (800.0, 600.0),
        container: (800.0, 600.0),
        units: crate::style::values::FontUnits::DEFAULT,
        root_units: crate::style::values::FontUnits::DEFAULT,
    };
    let (a, b) = transform_pair(&Ops::of(from, (100.0, 50.0), &ctx), &Ops::of(to, (100.0, 50.0), &ctx));
    a.mix(b, 0.5).matrix()
}

fn near(a: [f32; 6], b: [f32; 6]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-3)
}

/// Lists of the same functions mix function by function (two turns go round twice, from `none` too, with
/// percentages of the box); any others as matrices taken apart, turning the short way; and the ends are the
/// lists' own matrices.
#[test]
fn transforms_pair_their_functions() {
    use crate::style::values::Length;
    use TransformFn as F;
    let turn = |deg: f32| Prim::Rotate(deg).matrix();
    assert!(near(halfway(&[F::Rotate(0.0)], &[F::Rotate(720.0)]), turn(360.0)));
    assert!(near(halfway(&[], &[F::Rotate(720.0)]), turn(360.0)));
    let moved = halfway(&[], &[F::Translate(Length::Percent(50.0), Length::Px(10.0))]);
    assert!(near(moved, [1.0, 0.0, 0.0, 1.0, 25.0, 5.0]), "{moved:?}");
    // A turn of 350deg against a scale: as matrices, 10deg back the other way, halfway at -5deg.
    let m = halfway(&[F::Scale(1.0, 1.0)], &[F::Rotate(350.0)]);
    assert!(near(m, turn(-5.0)), "{m:?}");
    // Matrices taken apart are made again at the ends.
    let ends = [
        [F::Rotate(30.0), F::Scale(2.0, 0.5)],
        [F::Skew(20.0, 0.0), F::Translate(Length::Px(4.0), Length::Px(-3.0))],
    ];
    let ctx = LengthCtx {
        font_size: 16.0,
        line_height: 20.0,
        root_font_size: 16.0,
        root_line_height: 20.0,
        viewport: (800.0, 600.0),
        container: (800.0, 600.0),
        units: crate::style::values::FontUnits::DEFAULT,
        root_units: crate::style::values::FontUnits::DEFAULT,
    };
    let (from, to) = (Ops::of(&ends[0], (1.0, 1.0), &ctx), Ops::of(&ends[1], (1.0, 1.0), &ctx));
    let (a, b) = transform_pair(&from, &to);
    assert!(near(a.mix(b, 0.0).matrix(), from.matrix_2d()) && near(a.mix(b, 1.0).matrix(), to.matrix_2d()));
    let (m, back) = (
        from.matrix_2d(),
        TransformValue::of(&decompose(&from.matrix_2d())).matrix(),
    );
    assert!(near(m, back), "{m:?} {back:?}");
}

#[test]
fn the_last_entry_naming_a_property_wins() {
    let t = Transitions {
        property: Arc::from([
            TransitionProperty::All,
            TransitionProperty::Other("width".into()),
            TransitionProperty::One(Animatable::Opacity),
        ]),
        duration: Arc::from([1.0, 2.0]),
        delay: Arc::from([0.0]),
        easing: Arc::from([Easing::LINEAR]),
        behavior: Arc::from([TransitionBehavior::Normal]),
    };
    assert_eq!(t.of(Animatable::Opacity).map(|t| t.duration), Some(1.0));
    assert_eq!(t.of(Animatable::Color).map(|t| t.duration), Some(1.0));
    assert_eq!(Transitions::initial().of(Animatable::Color), None);
}

#[test]
fn a_property_the_list_does_not_name_does_not_transition() {
    let lists: [&[TransitionProperty]; 6] = [
        &[],
        &[TransitionProperty::All],
        &[TransitionProperty::One(Animatable::Place)],
        &[
            TransitionProperty::FontSize,
            TransitionProperty::One(Animatable::Opacity),
        ],
        &[
            TransitionProperty::Many(Arc::from(Animatable::RADII)),
            TransitionProperty::Display,
        ],
        &[TransitionProperty::One(Animatable::Color), TransitionProperty::All],
    ];
    for property in lists {
        let t = Transitions {
            property: property.into(),
            duration: Arc::from([1.0]),
            behavior: Arc::from([TransitionBehavior::AllowDiscrete]),
            ..Transitions::initial()
        };
        for p in Animatable::ALL {
            let named = t.named() & p.bit() != 0;
            assert_eq!(named, t.of(p).is_some(), "{p:?} in {property:?}");
            assert_eq!(named, t.covers(p), "{p:?} in {property:?}");
        }
    }
}
