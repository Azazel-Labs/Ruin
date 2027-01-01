//! Helper trait to calculate dimensions during layout resolution

use crate::flow::CompactLength;
use crate::flow::geometry::{Rect, Size};
use crate::flow::style::CalcHandle;
use crate::flow::style::{Dimension, LengthPercentage, LengthPercentageAuto};
use crate::flow::style_helpers::TaffyZero;

/// What works out a `calc()`. The bodies below take it so, not as a type of its own: each place that resolves a length has
/// a closure for it, and each would get its own copy of them. Laying out one box ran through more code than a processor
/// keeps at hand (32 KB), and fetched it again for the next.
type Calc<'a> = &'a dyn Fn(CalcHandle, f32) -> f32;

/// A length that isn't absolute, nor `auto`.
#[inline(never)]
fn relative(length: CompactLength, context: Option<f32>, calc: Calc<'_>) -> Option<f32> {
    match length.tag() {
        CompactLength::PERCENT_TAG => context.map(|dim| dim * length.value()),
        // Only valid for flex-basis: in any other context it behaves as auto.
        CompactLength::CONTENT_TAG => None,
        _ if length.is_plain_calc() => context.map(|dim| calc(length.calc_value(), dim)),
        // Intrinsic sizing keywords cannot be resolved to a definite size out of context.
        // Layout algorithms that support them must handle them explicitly.
        _ if length.is_sizing_keyword() => None,
        _ => unreachable!(),
    }
}

/// Any length.
#[inline(always)]
fn resolved(length: CompactLength, context: Option<f32>, calc: Calc<'_>) -> Option<f32> {
    match length.tag() {
        CompactLength::LENGTH_TAG => Some(length.value()),
        CompactLength::AUTO_TAG => None,
        _ => relative(length, context, calc),
    }
}

/// The sides of a box, a horizontal one against `across` and a vertical one against `down`.
#[inline(never)]
fn sides<In: Copy, Out: TaffyZero, T: ResolveOrZero<In, Out>>(
    sides: Rect<T>,
    across: In,
    down: In,
    calc: Calc<'_>,
) -> Rect<Out> {
    // Nearly every box's.
    if let (Some(left), Some(right), Some(top), Some(bottom)) = (
        sides.left.absolute(),
        sides.right.absolute(),
        sides.top.absolute(),
        sides.bottom.absolute(),
    ) {
        return Rect {
            left,
            right,
            top,
            bottom,
        };
    }
    relative_sides(sides, across, down, calc)
}

/// Resolve each side against its axis when at least one side needs a reference length.
#[inline(never)]
fn relative_sides<In: Copy, Out: TaffyZero, T: ResolveOrZero<In, Out>>(
    sides: Rect<T>,
    across: In,
    down: In,
    calc: Calc<'_>,
) -> Rect<Out> {
    Rect {
        left: sides.left.resolve_or_zero(across, calc),
        right: sides.right.resolve_or_zero(across, calc),
        top: sides.top.resolve_or_zero(down, calc),
        bottom: sides.bottom.resolve_or_zero(down, calc),
    }
}

/// Trait to encapsulate behaviour where we need to resolve from a
/// potentially context-dependent size or dimension into
/// a context-independent size or dimension.
///
/// Will return a `None` if it unable to resolve.
pub trait MaybeResolve<In, Out> {
    /// Resolve a dimension that might be dependent on a context, with `None` as fallback value
    fn maybe_resolve(self, context: In, calc: impl Fn(CalcHandle, f32) -> f32) -> Out;
}

/// Trait to encapsulate behaviour where we need to resolve from a
/// potentially context-dependent size or dimension into
/// a context-independent size or dimension.
///
/// Will return a default value if it unable to resolve.
pub trait ResolveOrZero<TContext, TOutput: TaffyZero> {
    /// Resolve a dimension that might be dependent on a context, with a default fallback value
    fn resolve_or_zero(self, context: TContext, calc: impl Fn(CalcHandle, f32) -> f32) -> TOutput;

    /// What it is whatever the context, when it's absolute.
    #[doc(hidden)]
    #[inline(always)]
    fn absolute(&self) -> Option<TOutput> {
        None
    }
}

impl MaybeResolve<Option<f32>, Option<f32>> for LengthPercentage {
    /// Converts the given [`LengthPercentage`] into an absolute length
    /// Can return `None`
    #[inline]
    fn maybe_resolve(self, context: Option<f32>, calc: impl Fn(CalcHandle, f32) -> f32) -> Option<f32> {
        resolved(self.0, context, &calc)
    }
}

impl MaybeResolve<Option<f32>, Option<f32>> for LengthPercentageAuto {
    /// Converts the given [`LengthPercentageAuto`] into an absolute length
    /// Can return `None`
    #[inline]
    fn maybe_resolve(self, context: Option<f32>, calc: impl Fn(CalcHandle, f32) -> f32) -> Option<f32> {
        resolved(self.0, context, &calc)
    }
}

impl MaybeResolve<Option<f32>, Option<f32>> for Dimension {
    /// Converts the given [`Dimension`] into an absolute length
    ///
    /// Can return `None`
    #[inline]
    fn maybe_resolve(self, context: Option<f32>, calc: impl Fn(CalcHandle, f32) -> f32) -> Option<f32> {
        resolved(self.0, context, &calc)
    }
}

// Generic implementation of MaybeResolve for f32 context where MaybeResolve is implemented
// for Option<f32> context
impl<T: MaybeResolve<Option<f32>, Option<f32>>> MaybeResolve<f32, Option<f32>> for T {
    /// Converts the given MaybeResolve value into an absolute length
    /// Can return `None`
    fn maybe_resolve(self, context: f32, calc: impl Fn(CalcHandle, f32) -> f32) -> Option<f32> {
        self.maybe_resolve(Some(context), calc)
    }
}

// Generic MaybeResolve for Size
impl<In, Out, T: MaybeResolve<In, Out>> MaybeResolve<Size<In>, Size<Out>> for Size<T> {
    /// Converts any `parent`-relative values for size into an absolute size
    #[inline(always)]
    fn maybe_resolve(self, context: Size<In>, calc: impl Fn(CalcHandle, f32) -> f32) -> Size<Out> {
        Size {
            width: self.width.maybe_resolve(context.width, &calc),
            height: self.height.maybe_resolve(context.height, &calc),
        }
    }
}

impl ResolveOrZero<Option<f32>, f32> for LengthPercentage {
    /// Will return a default value of result is evaluated to `None`
    #[inline]
    fn resolve_or_zero(self, context: Option<f32>, calc: impl Fn(CalcHandle, f32) -> f32) -> f32 {
        self.maybe_resolve(context, calc).unwrap_or(0.0)
    }

    #[inline(always)]
    fn absolute(&self) -> Option<f32> {
        (self.0.tag() == CompactLength::LENGTH_TAG).then(|| self.0.value())
    }
}

impl ResolveOrZero<Option<f32>, f32> for LengthPercentageAuto {
    /// Will return a default value of result is evaluated to `None`
    #[inline]
    fn resolve_or_zero(self, context: Option<f32>, calc: impl Fn(CalcHandle, f32) -> f32) -> f32 {
        self.maybe_resolve(context, calc).unwrap_or(0.0)
    }

    #[inline(always)]
    fn absolute(&self) -> Option<f32> {
        (self.0.tag() == CompactLength::LENGTH_TAG).then(|| self.0.value())
    }
}

impl ResolveOrZero<Option<f32>, f32> for Dimension {
    /// Will return a default value of result is evaluated to `None`
    #[inline]
    fn resolve_or_zero(self, context: Option<f32>, calc: impl Fn(CalcHandle, f32) -> f32) -> f32 {
        self.maybe_resolve(context, calc).unwrap_or(0.0)
    }

    #[inline(always)]
    fn absolute(&self) -> Option<f32> {
        (self.0.tag() == CompactLength::LENGTH_TAG).then(|| self.0.value())
    }
}

// Generic ResolveOrZero for Size
impl<In, Out: TaffyZero, T: ResolveOrZero<In, Out>> ResolveOrZero<Size<In>, Size<Out>> for Size<T> {
    /// Converts any `parent`-relative values for size into an absolute size
    fn resolve_or_zero(self, context: Size<In>, calc: impl Fn(CalcHandle, f32) -> f32) -> Size<Out> {
        Size {
            width: self.width.resolve_or_zero(context.width, &calc),
            height: self.height.resolve_or_zero(context.height, &calc),
        }
    }
}

// Generic ResolveOrZero for resolving Rect against Size
impl<In: Copy, Out: TaffyZero, T: ResolveOrZero<In, Out>> ResolveOrZero<Size<In>, Rect<Out>> for Rect<T> {
    /// Converts any `parent`-relative values for Rect into an absolute Rect
    #[inline]
    fn resolve_or_zero(self, context: Size<In>, calc: impl Fn(CalcHandle, f32) -> f32) -> Rect<Out> {
        sides(self, context.width, context.height, &calc)
    }
}

// Generic ResolveOrZero for resolving Rect against Option
impl<Out: TaffyZero, T: ResolveOrZero<Option<f32>, Out>> ResolveOrZero<Option<f32>, Rect<Out>> for Rect<T> {
    /// Converts any `parent`-relative values for Rect into an absolute Rect
    #[inline]
    fn resolve_or_zero(self, context: Option<f32>, calc: impl Fn(CalcHandle, f32) -> f32) -> Rect<Out> {
        sides(self, context, context, &calc)
    }
}

// Generic ResolveOrZero for resolving Rect against f32
impl<Out: TaffyZero, T: ResolveOrZero<f32, Out>> ResolveOrZero<f32, Rect<Out>> for Rect<T> {
    /// Converts any `parent`-relative values for Rect into an absolute Rect
    #[inline]
    fn resolve_or_zero(self, context: f32, calc: impl Fn(CalcHandle, f32) -> f32) -> Rect<Out> {
        sides(self, context, context, &calc)
    }
}

#[cfg(test)]
mod tests;
