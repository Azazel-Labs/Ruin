//! Scroll-driven animations (CSS Scroll-driven Animations): the timelines an animation follows instead of the
//! clock (`animation-timeline`), the part of one it plays over (`animation-range`), the timelines elements name
//! for others to follow (`scroll-timeline`, `view-timeline`, `timeline-scope`), and how an animation's keyframes
//! combine with the element's own value (`animation-composition`).

use std::sync::Arc;

use crate::style::values::Length;

/// An axis a timeline measures scrolling along: `block` and `inline` are of the scroll container's writing mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TimelineAxis {
    #[default]
    Block,
    Inline,
    X,
    Y,
}

impl TimelineAxis {
    pub fn named(name: &str) -> Option<TimelineAxis> {
        Some(match name {
            "block" => TimelineAxis::Block,
            "inline" => TimelineAxis::Inline,
            "x" => TimelineAxis::X,
            "y" => TimelineAxis::Y,
            _ => return None,
        })
    }

    /// The page's axis, 0 for x and 1 for y, in a scroll container whose inline axis is vertical or not.
    pub fn physical(self, vertical: bool) -> usize {
        match self {
            TimelineAxis::X => 0,
            TimelineAxis::Y => 1,
            TimelineAxis::Block => usize::from(!vertical),
            TimelineAxis::Inline => usize::from(vertical),
        }
    }
}

/// Which scroll container a `scroll()` timeline follows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scroller {
    /// The nearest scroll container around the element.
    #[default]
    Nearest,
    /// The document's root element's.
    Root,
    /// The element itself.
    Own,
}

/// A view timeline's inset (`view-timeline-inset`, `view()`'s): how far in from the scrollport's start and end
/// its edges are taken to be. `None` is `auto`, the scroll container's `scroll-padding` there.
pub type Inset = [Option<Length>; 2];

/// One `animation-timeline` entry.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum AnimationTimeline {
    /// The document's clock.
    #[default]
    Auto,
    /// No timeline: the animation has no effect.
    None,
    /// A timeline an element names with `scroll-timeline-name` or `view-timeline-name`, `--` and all.
    Named(Arc<str>),
    /// `scroll()`: a scroll container's scroll position.
    Scroll(Scroller, TimelineAxis),
    /// `view()`: where the element is in its nearest scroll container's scrollport.
    View(TimelineAxis, Inset),
}

impl AnimationTimeline {
    /// Whether it follows scrolling rather than the clock.
    pub fn scroll_driven(&self) -> bool {
        !matches!(self, AnimationTimeline::Auto)
    }
}

/// A named range of a view timeline: where in its scrollport the element is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RangeName {
    /// From when the element starts to come into view to when it's wholly gone.
    Cover,
    /// While it's wholly in view (or, bigger than the scrollport, fills it).
    Contain,
    /// From when it starts to come in to when it's wholly in (`cover` 0% to `contain` 0%).
    Entry,
    /// From when it starts to go to when it's gone (`contain` 100% to `cover` 100%).
    Exit,
    /// While it crosses the scrollport's end edge.
    EntryCrossing,
    /// While it crosses the scrollport's start edge.
    ExitCrossing,
}

impl RangeName {
    pub fn named(name: &str) -> Option<RangeName> {
        Some(match name {
            "cover" => RangeName::Cover,
            "contain" => RangeName::Contain,
            "entry" => RangeName::Entry,
            "exit" => RangeName::Exit,
            "entry-crossing" => RangeName::EntryCrossing,
            "exit-crossing" => RangeName::ExitCrossing,
            _ => return None,
        })
    }
}

/// Where an animation's range starts or ends on its timeline (`animation-range-start`, `-end`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum RangeEdge {
    /// The timeline's start (for the range's start) or end.
    #[default]
    Normal,
    /// This far into the named range, or into the whole timeline: a percentage is of its length.
    At(Option<RangeName>, Length),
}

/// `animation-composition`: how an animation's keyframes combine with the value under them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Composite {
    /// The keyframe's value takes the place of the element's.
    #[default]
    Replace,
    /// The keyframe's value is added to the element's (a transform's functions after the element's).
    Add,
    /// The keyframe's value is accumulated onto the element's (a transform's functions combined one by one).
    Accumulate,
}

impl Composite {
    pub fn named(name: &str) -> Option<Composite> {
        Some(match name {
            "replace" => Composite::Replace,
            "add" => Composite::Add,
            "accumulate" => Composite::Accumulate,
            _ => return None,
        })
    }
}

/// `timeline-scope`: names whose timelines, wherever they're declared in the element, its subtree's elements
/// find through it.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum TimelineScope {
    #[default]
    None,
    All,
    Names(Arc<[Arc<str>]>),
}

impl TimelineScope {
    pub fn scopes(&self, name: &str) -> bool {
        match self {
            TimelineScope::None => false,
            TimelineScope::All => true,
            TimelineScope::Names(names) => names.iter().any(|n| **n == *name),
        }
    }
}

/// The timelines an element names for animations to follow, and the names it scopes:
/// [`crate::style::ComputedStyle::timelines`] has them, `None` while they're all initial.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Timelines {
    /// `scroll-timeline-name`: `None` entries are `none`.
    pub scroll_name: Arc<[Option<Arc<str>>]>,
    /// `scroll-timeline-axis`, repeated to as many as the names.
    pub scroll_axis: Arc<[TimelineAxis]>,
    /// `view-timeline-name`.
    pub view_name: Arc<[Option<Arc<str>>]>,
    pub view_axis: Arc<[TimelineAxis]>,
    pub view_inset: Arc<[Inset]>,
    pub scope: TimelineScope,
    /// The triggers it names (`timeline-trigger`), and the names of triggers it scopes (`trigger-scope`).
    pub triggers: super::TimelineTriggers,
    pub trigger_scope: TimelineScope,
    /// The triggers input fires that it names (`event-trigger`).
    pub events: super::EventTriggers,
}

impl Default for Timelines {
    fn default() -> Timelines {
        Timelines {
            scroll_name: Arc::from([None]),
            scroll_axis: Arc::from([TimelineAxis::Block]),
            view_name: Arc::from([None]),
            view_axis: Arc::from([TimelineAxis::Block]),
            view_inset: Arc::from([[None, None]]),
            scope: TimelineScope::None,
            triggers: super::TimelineTriggers::default(),
            trigger_scope: TimelineScope::None,
            events: super::EventTriggers::default(),
        }
    }
}

/// `list[i]`, the list repeated as CSS repeats the others of a list-valued group to the names' length.
pub(crate) fn cycled<T: Clone>(list: &[T], i: usize, or: T) -> T {
    if list.is_empty() {
        or
    } else {
        list[i % list.len()].clone()
    }
}

impl Timelines {
    /// The axis of the scroll timeline it names `name`, if it names one (the last of that name wins).
    pub fn scroll(&self, name: &str) -> Option<TimelineAxis> {
        let i = self.scroll_name.iter().rposition(|n| n.as_deref() == Some(name))?;
        Some(cycled(&self.scroll_axis, i, TimelineAxis::Block))
    }

    /// The axis and inset of the view timeline it names `name`, if it names one.
    pub fn view(&self, name: &str) -> Option<(TimelineAxis, Inset)> {
        let i = self.view_name.iter().rposition(|n| n.as_deref() == Some(name))?;
        Some((
            cycled(&self.view_axis, i, TimelineAxis::Block),
            cycled(&self.view_inset, i, [None, None]),
        ))
    }
}

impl crate::style::ComputedStyle {
    /// The timelines it names and scopes, initial where unset.
    pub fn timelines(&self) -> &Timelines {
        static INITIAL: std::sync::LazyLock<Timelines> = std::sync::LazyLock::new(Timelines::default);
        self.timelines.as_deref().unwrap_or(&INITIAL)
    }

    pub(crate) fn set_timelines(&mut self, change: impl FnOnce(&mut Timelines)) {
        let mut t = self.timelines.as_deref().cloned().unwrap_or_default();
        change(&mut t);
        self.timelines = (t != Timelines::default()).then(|| Arc::new(t));
    }
}

#[cfg(test)]
mod tests {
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
}
