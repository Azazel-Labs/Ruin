
use super::{MaybeResolve, ResolveOrZero};
use crate::flow::style_helpers::TaffyZero;
use core::fmt::Debug;

// MaybeResolve test runner
fn mr_case<Lhs, Rhs, Out>(input: Lhs, context: Rhs, expected: Out)
where
    Lhs: MaybeResolve<Rhs, Out>,
    Out: PartialEq + Debug,
{
    assert_eq!(input.maybe_resolve(context, |_, _| 42.42), expected);
}

// ResolveOrZero test runner
fn roz_case<Lhs, Rhs, Out>(input: Lhs, context: Rhs, expected: Out)
where
    Lhs: ResolveOrZero<Rhs, Out>,
    Out: PartialEq + Debug + TaffyZero,
{
    assert_eq!(input.resolve_or_zero(context, |_, _| 42.42), expected);
}

mod maybe_resolve_dimension {
    use super::mr_case;
    use crate::flow::style::Dimension;
    use crate::flow::style_helpers::*;

    /// `Dimension::Auto` should always return `None`
    ///
    /// The parent / context should not affect the outcome.
    #[test]
    fn resolve_auto() {
        mr_case(Dimension::AUTO, None, None);
        mr_case(Dimension::AUTO, Some(5.0), None);
        mr_case(Dimension::AUTO, Some(-5.0), None);
        mr_case(Dimension::AUTO, Some(0.), None);
    }

    /// `Dimension::Length` should always return `Some(f32)`
    /// where the f32 value is the inner absolute length.
    ///
    /// The parent / context should not affect the outcome.
    #[test]
    fn resolve_length() {
        mr_case(Dimension::from_length(1.0), None, Some(1.0));
        mr_case(Dimension::from_length(1.0), Some(5.0), Some(1.0));
        mr_case(Dimension::from_length(1.0), Some(-5.0), Some(1.0));
        mr_case(Dimension::from_length(1.0), Some(0.), Some(1.0));
    }

    /// `Dimension::Percent` should return `None` if context is  `None`.
    /// Otherwise it should return `Some(f32)`
    /// where the f32 value is the inner value of the percent * context value.
    ///
    /// The parent / context __should__ affect the outcome.
    #[test]
    fn resolve_percent() {
        mr_case(Dimension::from_percent(1.0), None, None);
        mr_case(Dimension::from_percent(1.0), Some(5.0), Some(5.0));
        mr_case(Dimension::from_percent(1.0), Some(-5.0), Some(-5.0));
        mr_case(Dimension::from_percent(1.0), Some(50.0), Some(50.0));
    }
}

mod maybe_resolve_size_dimension {
    use super::mr_case;
    use crate::flow::geometry::Size;
    use crate::flow::style::Dimension;

    /// Size<Dimension::Auto> should always return Size<None>
    ///
    /// The parent / context should not affect the outcome.
    #[test]
    fn maybe_resolve_auto() {
        mr_case(Size::<Dimension>::auto(), Size::NONE, Size::NONE);
        mr_case(Size::<Dimension>::auto(), Size::new(5.0, 5.0), Size::NONE);
        mr_case(Size::<Dimension>::auto(), Size::new(-5.0, -5.0), Size::NONE);
        mr_case(Size::<Dimension>::auto(), Size::new(0.0, 0.0), Size::NONE);
    }

    /// Size<Dimension::Length> should always return a Size<Some(f32)>
    /// where the f32 values are the absolute length.
    ///
    /// The parent / context should not affect the outcome.
    #[test]
    fn maybe_resolve_length() {
        mr_case(Size::from_lengths(5.0, 5.0), Size::NONE, Size::new(5.0, 5.0));
        mr_case(Size::from_lengths(5.0, 5.0), Size::new(5.0, 5.0), Size::new(5.0, 5.0));
        mr_case(Size::from_lengths(5.0, 5.0), Size::new(-5.0, -5.0), Size::new(5.0, 5.0));
        mr_case(Size::from_lengths(5.0, 5.0), Size::new(0.0, 0.0), Size::new(5.0, 5.0));
    }

    /// `Size<Dimension::Percent>` should return `Size<None>` if context is `Size<None>`.
    /// Otherwise it should return `Size<Some(f32)>`
    /// where the f32 value is the inner value of the percent * context value.
    ///
    /// The context __should__ affect the outcome.
    #[test]
    fn maybe_resolve_percent() {
        mr_case(Size::from_percent(5.0, 5.0), Size::NONE, Size::NONE);
        mr_case(Size::from_percent(5.0, 5.0), Size::new(5.0, 5.0), Size::new(25.0, 25.0));
        mr_case(
            Size::from_percent(5.0, 5.0),
            Size::new(-5.0, -5.0),
            Size::new(-25.0, -25.0),
        );
        mr_case(Size::from_percent(5.0, 5.0), Size::new(0.0, 0.0), Size::new(0.0, 0.0));
    }
}

mod resolve_or_zero_dimension_to_option_f32 {
    use super::roz_case;
    use crate::flow::style::Dimension;
    use crate::flow::style_helpers::*;

    #[test]
    fn resolve_or_zero_auto() {
        roz_case(Dimension::AUTO, None, 0.0);
        roz_case(Dimension::AUTO, Some(5.0), 0.0);
        roz_case(Dimension::AUTO, Some(-5.0), 0.0);
        roz_case(Dimension::AUTO, Some(0.0), 0.0);
    }
    #[test]
    fn resolve_or_zero_length() {
        roz_case(Dimension::from_length(5.0), None, 5.0);
        roz_case(Dimension::from_length(5.0), Some(5.0), 5.0);
        roz_case(Dimension::from_length(5.0), Some(-5.0), 5.0);
        roz_case(Dimension::from_length(5.0), Some(0.0), 5.0);
    }
    #[test]
    fn resolve_or_zero_percent() {
        roz_case(Dimension::from_percent(5.0), None, 0.0);
        roz_case(Dimension::from_percent(5.0), Some(5.0), 25.0);
        roz_case(Dimension::from_percent(5.0), Some(-5.0), -25.0);
        roz_case(Dimension::from_percent(5.0), Some(0.0), 0.0);
    }
}

mod resolve_or_zero_rect_dimension_to_rect {
    use super::roz_case;
    use crate::flow::geometry::{Rect, Size};
    use crate::flow::style::Dimension;

    #[test]
    fn resolve_or_zero_auto() {
        roz_case(Rect::<Dimension>::auto(), Size::NONE, Rect::zero());
        roz_case(Rect::<Dimension>::auto(), Size::new(5.0, 5.0), Rect::zero());
        roz_case(Rect::<Dimension>::auto(), Size::new(-5.0, -5.0), Rect::zero());
        roz_case(Rect::<Dimension>::auto(), Size::new(0.0, 0.0), Rect::zero());
    }

    #[test]
    fn resolve_or_zero_length() {
        roz_case(
            Rect::from_length(5.0, 5.0, 5.0, 5.0),
            Size::NONE,
            Rect::new(5.0, 5.0, 5.0, 5.0),
        );
        roz_case(
            Rect::from_length(5.0, 5.0, 5.0, 5.0),
            Size::new(5.0, 5.0),
            Rect::new(5.0, 5.0, 5.0, 5.0),
        );
        roz_case(
            Rect::from_length(5.0, 5.0, 5.0, 5.0),
            Size::new(-5.0, -5.0),
            Rect::new(5.0, 5.0, 5.0, 5.0),
        );
        roz_case(
            Rect::from_length(5.0, 5.0, 5.0, 5.0),
            Size::new(0.0, 0.0),
            Rect::new(5.0, 5.0, 5.0, 5.0),
        );
    }

    #[test]
    fn resolve_or_zero_percent() {
        roz_case(Rect::from_percent(5.0, 5.0, 5.0, 5.0), Size::NONE, Rect::zero());
        roz_case(
            Rect::from_percent(5.0, 5.0, 5.0, 5.0),
            Size::new(5.0, 5.0),
            Rect::new(25.0, 25.0, 25.0, 25.0),
        );
        roz_case(
            Rect::from_percent(5.0, 5.0, 5.0, 5.0),
            Size::new(-5.0, -5.0),
            Rect::new(-25.0, -25.0, -25.0, -25.0),
        );
        roz_case(
            Rect::from_percent(5.0, 5.0, 5.0, 5.0),
            Size::new(0.0, 0.0),
            Rect::zero(),
        );
    }
}

mod resolve_or_zero_rect_dimension_to_rect_f32_via_option {
    use super::roz_case;
    use crate::flow::geometry::Rect;
    use crate::flow::style::Dimension;

    #[test]
    fn resolve_or_zero_auto() {
        roz_case(Rect::<Dimension>::auto(), None, Rect::zero());
        roz_case(Rect::<Dimension>::auto(), Some(5.0), Rect::zero());
        roz_case(Rect::<Dimension>::auto(), Some(-5.0), Rect::zero());
        roz_case(Rect::<Dimension>::auto(), Some(0.0), Rect::zero());
    }

    #[test]
    fn resolve_or_zero_length() {
        roz_case(
            Rect::from_length(5.0, 5.0, 5.0, 5.0),
            None,
            Rect::new(5.0, 5.0, 5.0, 5.0),
        );
        roz_case(
            Rect::from_length(5.0, 5.0, 5.0, 5.0),
            Some(5.0),
            Rect::new(5.0, 5.0, 5.0, 5.0),
        );
        roz_case(
            Rect::from_length(5.0, 5.0, 5.0, 5.0),
            Some(-5.0),
            Rect::new(5.0, 5.0, 5.0, 5.0),
        );
        roz_case(
            Rect::from_length(5.0, 5.0, 5.0, 5.0),
            Some(0.0),
            Rect::new(5.0, 5.0, 5.0, 5.0),
        );
    }

    #[test]
    fn resolve_or_zero_percent() {
        roz_case(Rect::from_percent(5.0, 5.0, 5.0, 5.0), None, Rect::zero());
        roz_case(
            Rect::from_percent(5.0, 5.0, 5.0, 5.0),
            Some(5.0),
            Rect::new(25.0, 25.0, 25.0, 25.0),
        );
        roz_case(
            Rect::from_percent(5.0, 5.0, 5.0, 5.0),
            Some(-5.0),
            Rect::new(-25.0, -25.0, -25.0, -25.0),
        );
        roz_case(Rect::from_percent(5.0, 5.0, 5.0, 5.0), Some(0.0), Rect::zero());
    }
}
