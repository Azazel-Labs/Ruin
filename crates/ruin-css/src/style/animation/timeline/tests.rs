
use super::*;
use crate::dom::{Atoms, SourceId};
use crate::style::ComputedStyle;
use crate::style::animation::{Animations, stops};
use crate::style::props::{self, Decl};
use crate::style::sheet::{Origin, parse_sheet};
use crate::style::token::tokenize;
use crate::style::transition::{Animatable, AnimatedValue, Easing, Prim};
use crate::style::values::Root;

fn decls(css: &str) -> Result<Vec<Decl>, props::DeclError> {
    let (name, value) = css.split_once(':').unwrap();
    props::parse(name.trim(), &tokenize(value.trim()))
}

fn styled(css: &[&str]) -> ComputedStyle {
    let mut s = ComputedStyle::default();
    for c in css {
        for d in &decls(c).unwrap() {
            props::apply(&mut s, d, &ComputedStyle::default(), Root::default(), (800.0, 600.0));
        }
    }
    s
}

fn animations(css: &[&str]) -> Animations {
    (*styled(css).animations.unwrap()).clone()
}

#[test]
fn animation_timeline_parses() {
    let a = animations(&[
        "animation-timeline: auto, none, --a, scroll(), scroll(x root), scroll(self inline), view(), \
             view(inline 10px), view(auto 20%), view(y 1px 2px)",
    ]);
    let px = |v| Some(Length::Px(v));
    assert_eq!(
        *a.timeline,
        [
            AnimationTimeline::Auto,
            AnimationTimeline::None,
            AnimationTimeline::Named(Arc::from("--a")),
            AnimationTimeline::Scroll(Scroller::Nearest, TimelineAxis::Block),
            AnimationTimeline::Scroll(Scroller::Root, TimelineAxis::X),
            AnimationTimeline::Scroll(Scroller::Own, TimelineAxis::Inline),
            AnimationTimeline::View(TimelineAxis::Block, [None, None]),
            AnimationTimeline::View(TimelineAxis::Inline, [px(10.0), px(10.0)]),
            AnimationTimeline::View(TimelineAxis::Block, [None, Some(Length::Percent(20.0))]),
            AnimationTimeline::View(TimelineAxis::Y, [px(1.0), px(2.0)]),
        ]
    );
    for bad in [
        "animation-timeline: a",
        "animation-timeline: scroll(root self)",
        "animation-timeline: scroll(x y)",
        "animation-timeline: view(1px 2px 3px)",
        "animation-timeline: nope()",
    ] {
        assert!(decls(bad).is_err(), "{bad}");
    }
}

#[test]
fn animation_range_parses() {
    let a = animations(&["animation-range: normal, 10% 90%, entry, contain 20% exit 50px, cover 10%"]);
    let pc = Length::Percent;
    assert_eq!(
        *a.range_start,
        [
            RangeEdge::Normal,
            RangeEdge::At(None, pc(10.0)),
            RangeEdge::At(Some(RangeName::Entry), pc(0.0)),
            RangeEdge::At(Some(RangeName::Contain), pc(20.0)),
            RangeEdge::At(Some(RangeName::Cover), pc(10.0)),
        ]
    );
    // One named value ends at the same range's 100%; otherwise the end is normal.
    assert_eq!(
        *a.range_end,
        [
            RangeEdge::Normal,
            RangeEdge::At(None, pc(90.0)),
            RangeEdge::At(Some(RangeName::Entry), pc(100.0)),
            RangeEdge::At(Some(RangeName::Exit), Length::Px(50.0)),
            RangeEdge::At(Some(RangeName::Cover), pc(100.0)),
        ]
    );
    let a = animations(&[
        "animation-range-end: exit-crossing",
        "animation-range-start: entry-crossing 5%",
    ]);
    assert_eq!(
        (a.range_start[0], a.range_end[0]),
        (
            RangeEdge::At(Some(RangeName::EntryCrossing), pc(5.0)),
            RangeEdge::At(Some(RangeName::ExitCrossing), pc(100.0))
        )
    );
    assert!(decls("animation-range: 1px 2px 3px").is_err());
    assert!(decls("animation-range-start: middle").is_err());
}

#[test]
fn the_animation_shorthand_resets_timeline_and_range() {
    let a = animations(&[
        "animation-timeline: scroll()",
        "animation-range: entry",
        "animation-composition: add",
        "animation: 1s spin",
    ]);
    assert_eq!(*a.timeline, [AnimationTimeline::Auto]);
    assert_eq!(
        (&*a.range_start, &*a.range_end),
        (&[RangeEdge::Normal][..], &[RangeEdge::Normal][..])
    );
    // `animation-composition` isn't one of its sub-properties.
    assert_eq!(*a.composition, [Composite::Add]);
    // Nor can it set them.
    assert!(decls("animation: 1s spin scroll()").is_err());
    let (name, timing) = a.each().next().unwrap();
    assert_eq!((&**name, timing.composite), ("spin", Composite::Add));
}

#[test]
fn named_timelines_parse() {
    let s = styled(&[
        "scroll-timeline: --a x, --b",
        "view-timeline: --v inline 10px auto, --w 5% y",
        "timeline-scope: --a, --v",
    ]);
    let t = s.timelines();
    assert_eq!(t.scroll("--a"), Some(TimelineAxis::X));
    assert_eq!(t.scroll("--b"), Some(TimelineAxis::Block));
    assert_eq!(t.scroll("--v"), None);
    assert_eq!(
        t.view("--v"),
        Some((TimelineAxis::Inline, [Some(Length::Px(10.0)), None]))
    );
    assert_eq!(t.view("--w"), Some((TimelineAxis::Y, [Some(Length::Percent(5.0)); 2])));
    assert!(t.scope.scopes("--a") && !t.scope.scopes("--b"));
    // The longhands repeat to the names' length.
    let s = styled(&["scroll-timeline-name: --a, none, --c", "scroll-timeline-axis: inline"]);
    assert_eq!(s.timelines().scroll("--c"), Some(TimelineAxis::Inline));
    assert!(styled(&["timeline-scope: all"]).timelines().scope.scopes("--z"));
    // All initial again, nothing is kept.
    assert!(
        styled(&["scroll-timeline: --a", "scroll-timeline: none"])
            .timelines
            .is_none()
    );
    for bad in [
        "scroll-timeline-name: a",
        "view-timeline-inset: 1px 2px 3px",
        "timeline-scope: --a all",
    ] {
        assert!(decls(bad).is_err(), "{bad}");
    }
}

#[test]
fn composition_adds_keyframes_to_the_element() {
    let mut diags = Vec::new();
    let sheet = parse_sheet(
        "@keyframes o { to { opacity: .25 } } @keyframes t { to { transform: translateX(10px) rotate(10deg) } }",
        SourceId(0),
        0,
        Origin::Author,
        &mut Atoms::default(),
        &mut diags,
    );
    let style = styled(&["opacity: .5", "transform: translateX(5px) rotate(20deg)"]);
    let at = |k: usize, p, c| {
        stops(
            &sheet.keyframes[k],
            p,
            Easing::LINEAR,
            c,
            &style,
            &ComputedStyle::default(),
            Root::default(),
            (800.0, 600.0),
            &Default::default(),
            (100.0, 50.0),
        )
        .unwrap()
        .0
    };
    let values = |k, p, c| at(k, p, c).iter().map(|s| s.value.clone()).collect::<Vec<_>>();
    // The implicit 0% stays the element's own; the keyframe is added to it.
    assert_eq!(
        values(0, Animatable::Opacity, Composite::Add),
        [AnimatedValue::Opacity(0.5), AnimatedValue::Opacity(0.75)]
    );
    assert_eq!(
        values(0, Animatable::Opacity, Composite::Replace)[1],
        AnimatedValue::Opacity(0.25)
    );
    let prims = |c| match &values(1, Animatable::Transform, c)[1] {
        AnimatedValue::Transform(t) => t.prims().to_vec(),
        v => panic!("{v:?}"),
    };
    assert_eq!(
        prims(Composite::Accumulate),
        [Prim::Translate(15.0, 0.0), Prim::Rotate(30.0)]
    );
    // Added, the keyframe's functions follow the element's.
    let added = prims(Composite::Add);
    assert_eq!(added.len(), 4);
    assert_eq!(added[3], Prim::Rotate(10.0));
}
