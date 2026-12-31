
use super::*;
use crate::dom::{Atoms, Diagnostic, SourceId};
use crate::style::sheet::{Origin, parse_sheet};
use crate::style::transition::{Animatable, StepPosition};
use crate::style::values::Color;

fn sheet(css: &str) -> (crate::style::StyleSheet, Vec<Diagnostic>) {
    let mut diags = Vec::new();
    let s = parse_sheet(css, SourceId(0), 0, Origin::Author, &mut Atoms::default(), &mut diags);
    (s, diags)
}

fn decls(css: &str) -> Vec<Decl> {
    let (name, value) = css.split_once(':').unwrap();
    props::parse(name.trim(), &tokenize(value.trim())).unwrap()
}

#[test]
fn keyframes_parse() {
    let (s, diags) = sheet(
        "@keyframes pulse { from { opacity: 0 } 50%, 75% { opacity: 1; animation-timing-function: step-end; \
             letter-spacing: 1px } to { opacity: .5 } } p { color: red }",
    );
    assert_eq!(s.rules.len(), 1);
    let k = &s.keyframes[0];
    assert_eq!(&*k.name, "pulse");
    let offsets: Vec<f32> = k.frames.iter().map(|f| f.offset).collect();
    assert_eq!(offsets, [0.0, 0.5, 0.75, 1.0]);
    assert_eq!(k.frames[1].easing, Some(Easing::Steps(1, StepPosition::End)));
    assert_eq!(k.frames[1].declarations.len(), 1, "letter-spacing is left out");
    assert_eq!(diags.len(), 1, "{diags:?}");
    assert_eq!(diags[0].code, "not-animated");
    assert!(diags[0].message.contains("`letter-spacing`"), "{}", diags[0].message);
    let (_, diags) = sheet("@keyframes { to { opacity: 0 } } @keyframes x { 120% { opacity: 0 } }");
    let codes: Vec<&str> = diags.iter().map(|d| d.code).collect();
    assert_eq!(codes, ["expected-keyframes-name", "bad-keyframe-selector"]);
}

/// A shorthand keeps what animates of it, and says what doesn't.
#[test]
fn a_keyframe_keeps_the_animated_parts_of_a_shorthand() {
    for (css, kept, said) in [
        (
            "background: linear-gradient(red, blue) right 2px top / 10px",
            5,
            "of `background`, a keyframe sets only the color",
        ),
        (
            "mask: linear-gradient(red, blue) 0 0 / 10px",
            3,
            "of `mask`, a keyframe sets only the image",
        ),
        (
            "border-image: linear-gradient(red, blue) 1",
            1,
            "of `border-image`, a keyframe sets only the source",
        ),
    ] {
        let (s, diags) = sheet(&format!("@keyframes k {{ to {{ {css} }} }}"));
        let set = |p: &Animatable| s.keyframes[0].frames[0].declarations.iter().any(|d| p.set_by(&d.decl));
        assert_eq!(Animatable::ALL.iter().filter(|p| set(p)).count(), kept, "{css}");
        assert_eq!(diags.len(), 1, "{diags:?}");
        assert!(diags[0].message.starts_with(said), "{}", diags[0].message);
    }
}

#[test]
fn animation_properties_parse() {
    let a = decls("animation: 2s ease-in 1s infinite alternate both spin, fade .5s");
    let mut s = ComputedStyle::default();
    for d in &a {
        props::apply(&mut s, d, &ComputedStyle::default(), Root::default(), (800.0, 600.0));
    }
    let anims = s.animations.unwrap();
    let each: Vec<_> = anims.each().map(|(n, t)| (n.to_string(), t)).collect();
    assert_eq!(each.len(), 2);
    assert_eq!(each[0].0, "spin");
    assert_eq!(
        each[0].1,
        Timing {
            duration: 2.0,
            delay: 1.0,
            easing: Easing::EASE_IN,
            iterations: f32::INFINITY,
            direction: Direction::Alternate,
            fill: Fill::Both,
            paused: false,
            timeline: AnimationTimeline::Auto,
            range: (RangeEdge::Normal, RangeEdge::Normal),
            composite: Composite::Replace,
            trigger: Arc::from([]),
        }
    );
    assert_eq!(
        (each[1].0.as_str(), each[1].1.duration, each[1].1.iterations),
        ("fade", 0.5, 1.0)
    );
    // A keyword names the animation once its place is taken.
    let d = decls("animation: 1s reverse reverse");
    assert!(matches!(&d[0], Decl::AnimationName(n) if n[0].as_deref() == Some("reverse")));
    assert!(matches!(&d[5], Decl::AnimationDirection(v) if v[0] == Direction::Reverse));
    assert!(props::parse("animation-iteration-count", &tokenize("-1")).is_err());
    assert!(
        matches!(&decls("animation-name: none, \"a b\"")[0], Decl::AnimationName(n) if n[0].is_none() && n[1].as_deref() == Some("a b"))
    );
}

fn opacity(v: f32, offset: f32) -> Stop {
    Stop {
        offset,
        value: AnimatedValue::Opacity(v),
        easing: Easing::LINEAR,
    }
}

#[test]
fn stops_fill_in_the_ends_with_the_element() {
    let (s, _) = sheet(
        ":root { --dim: .25 } @keyframes a { 50% { opacity: var(--dim) } 50% { opacity: .5 } } \
             @keyframes b { to { background-color: currentColor } 30% { opacity: 0 } }",
    );
    let style = ComputedStyle {
        opacity: 0.75,
        color: Color::rgba(1.0, 0.0, 0.0, 1.0),
        ..ComputedStyle::default()
    };
    let parent = ComputedStyle::default();
    let at = |k: usize, p| {
        stops(
            &s.keyframes[k],
            p,
            Easing::LINEAR,
            Composite::Replace,
            &style,
            &parent,
            Root::default(),
            (800.0, 600.0),
            &Default::default(),
            (100.0, 50.0),
        )
        .map(|(s, _)| s)
    };
    // The later 50% wins; the ends are the element's.
    assert_eq!(
        *at(0, Animatable::Opacity).unwrap(),
        [opacity(0.75, 0.0), opacity(0.5, 0.5), opacity(0.75, 1.0)]
    );
    assert_eq!(at(0, Animatable::Color), None);
    let bg = at(1, Animatable::BackgroundColor).unwrap();
    assert_eq!(bg.len(), 2);
    assert_eq!(bg[1].value, AnimatedValue::Colors([style.color; 4]));
    assert_eq!(
        properties(&s.keyframes[1]).collect::<Vec<_>>(),
        [Animatable::BackgroundColor, Animatable::Opacity]
    );
}

#[test]
fn progress_follows_iterations_direction_and_fill() {
    let anim = |iterations, direction, fill| Animation {
        name: Arc::from("a"),
        delay: 0.0,
        stops: Arc::from([opacity(0.0, 0.0), opacity(1.0, 1.0)]),
        iterations,
        direction,
        fill,
        held: None,
        size: None,
    };
    let a = anim(2.0, Direction::Normal, Fill::None);
    assert_eq!(a.progress(-0.5, 1.0), None);
    assert_eq!(a.progress(0.25, 1.0), Some(0.25));
    assert_eq!(a.progress(1.25, 1.0), Some(0.25));
    assert_eq!(a.progress(2.0, 1.0), None);
    let a = anim(2.0, Direction::Alternate, Fill::Both);
    assert_eq!(a.progress(-0.5, 1.0), Some(0.0));
    assert_eq!(a.progress(1.25, 1.0), Some(0.75));
    assert_eq!(a.progress(5.0, 1.0), Some(0.0), "it ends going back");
    let a = anim(1.5, Direction::Reverse, Fill::Forwards);
    assert_eq!(a.progress(0.25, 2.0), Some(0.875));
    assert_eq!(
        a.progress(9.0, 2.0),
        Some(0.5),
        "it holds where the half iteration ended"
    );
    let a = anim(f32::INFINITY, Direction::AlternateReverse, Fill::None);
    assert_eq!(a.progress(1000.25, 1.0), Some(0.75));
    assert_eq!(a.length(1.0), f64::INFINITY);
    assert_eq!(a.value_at(0.25), AnimatedValue::Opacity(0.25));
    // Steps hold each stop's value until the next.
    let blink = Animation {
        name: Arc::from("blink"),
        delay: 0.0,
        stops: Arc::from([
            Stop {
                easing: Easing::Steps(1, StepPosition::End),
                ..opacity(1.0, 0.0)
            },
            Stop {
                easing: Easing::Steps(1, StepPosition::End),
                ..opacity(0.0, 0.5)
            },
            opacity(1.0, 1.0),
        ]),
        iterations: f32::INFINITY,
        direction: Direction::Normal,
        fill: Fill::None,
        held: None,
        size: None,
    };
    let at = |t: f64| blink.value_at(blink.progress(t, 1.0).unwrap());
    assert_eq!(
        (at(0.1), at(0.49), at(0.5), at(0.99), at(1.0)),
        (
            AnimatedValue::Opacity(1.0),
            AnimatedValue::Opacity(1.0),
            AnimatedValue::Opacity(0.0),
            AnimatedValue::Opacity(0.0),
            AnimatedValue::Opacity(1.0),
        )
    );
}
