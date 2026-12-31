//! The colors that stand for an amount, everywhere Ruin shows one ([`Ramp`]), and which amounts they stand for
//! ([`ColorScale`]).
//!
//! They're those of metal getting hotter: from black through deep red, orange and yellow to white. Each step is as much
//! brighter as the last, so more always looks like more, in gray and to color-blind eyes too, which a rainbow's
//! colors don't.
//!
//! ```
//! # extern crate ruin_paint as ruin;
//! use ruin::paint::ramp::ColorScale;
//!
//! // Room temperature is black, and 90 degrees white.
//! let heat = ColorScale::new([20.0, 90.0]);
//! let oven = heat.color(71.3);
//! // Its key, in the page: a bar with these as its background, and a label at each of these.
//! let (bar, labels) = (heat.ramp.css("to right"), heat.ticks(5));
//! assert_eq!(labels, [20.0, 40.0, 60.0, 80.0]);
//! # assert!(oven.r > oven.b && bar.starts_with("linear-gradient(to right, #000000 0%"));
//! ```

use std::borrow::Cow;

use crate::style::values::Color;

#[cfg(test)]
mod tests;

/// Colors at even steps of an amount, blended between them. [`Ramp::BLACKBODY`] unless an app has its own
/// ([`Ramp::new`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Ramp(Cow<'static, [Color]>);

impl Default for Ramp {
    fn default() -> Ramp {
        Ramp::BLACKBODY
    }
}

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::rgba(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0)
}

/// Evenly apart in lightness (CIE L*, to within 2 of 100 between them).
const HEAT: [Color; 13] = [
    rgb(0, 0, 0),
    rgb(57, 2, 1),
    rgb(89, 5, 3),
    rgb(122, 11, 5),
    rgb(157, 20, 7),
    rgb(188, 41, 8),
    rgb(212, 70, 8),
    rgb(234, 99, 9),
    rgb(244, 134, 15),
    rgb(251, 167, 28),
    rgb(251, 201, 56),
    rgb(251, 232, 135),
    rgb(255, 255, 255),
];

/// How far up its ramp a scale for lines starts: as bright as shows on a dark background (3 to 1 against near black).
const LINES: f32 = 0.42;

/// What isn't a number is drawn in.
const NO_DATA: Color = rgb(128, 128, 128);

impl Ramp {
    /// A body getting hotter: black, deep red, orange, yellow, white, each as much brighter as the last.
    pub const BLACKBODY: Ramp = Ramp(Cow::Borrowed(&HEAT));

    /// A ramp of an app's own, through `colors` at even steps from its least to its most. Colors that go steadily from dark
    /// to light read in gray and to color-blind eyes. With no colors it's the [`Ramp::BLACKBODY`].
    pub fn new(colors: impl Into<Vec<Color>>) -> Ramp {
        let colors = colors.into();
        if colors.is_empty() {
            return Ramp::BLACKBODY;
        }
        Ramp(Cow::Owned(colors))
    }

    /// Its color `t` of the way up it, from 0 to 1; gray for what isn't a number.
    pub fn at(&self, t: f32) -> Color {
        if t.is_nan() {
            return NO_DATA;
        }
        let last = self.0.len() - 1;
        let at = t.clamp(0.0, 1.0) * last as f32;
        let k = (at as usize).min(last.saturating_sub(1));
        let (a, b, t) = (self.0[k], self.0[(k + 1).min(last)], at - k as f32);
        let mix = |a: f32, b: f32| a + (b - a) * t;
        Color::rgba(mix(a.r, b.r), mix(a.g, b.g), mix(a.b, b.b), mix(a.a, b.a))
    }

    /// The part of it between two shares of the way up, as a ramp: `part(0.4, 1.0)` has no black, for a dark background,
    /// and `part(0.0, 0.75)` no white, for a light one.
    pub fn part(&self, from: f32, to: f32) -> Ramp {
        let steps = 12;
        let at = |i: i32| self.at(from + (to - from) * i as f32 / steps as f32);
        Ramp((0..=steps).map(at).collect())
    }

    /// It the other way round: most is darkest.
    pub fn reversed(&self) -> Ramp {
        Ramp(self.0.iter().rev().copied().collect())
    }

    /// It with its least nearly see-through, `least` of its alpha, and more of it the further up: what's in the way of
    /// something hides less of it the less there is. For slices that cross, and clouds.
    pub fn clearing(&self, least: f32) -> Ramp {
        let last = (self.0.len() - 1).max(1) as f32;
        let fade = |(i, c): (usize, &Color)| c.with_alpha(c.a * (least + (1.0 - least) * i as f32 / last));
        Ramp(self.0.iter().enumerate().map(fade).collect())
    }

    /// It as a CSS gradient `toward` a side (`"to right"`, `"to top"`), for the key beside what's drawn with it.
    pub fn css(&self, toward: &str) -> String {
        let last = (self.0.len() - 1).max(1);
        let stop = |(i, c): (usize, &Color)| format!(", {} {}%", c.to_hex(), i as f32 * 100.0 / last as f32);
        let mut stops: String = self.0.iter().enumerate().map(stop).collect();
        if let [one] = *self.0 {
            stops += &format!(", {} 100%", one.to_hex());
        }
        format!("linear-gradient({toward}{stops})")
    }
}

/// Which amounts a [`Ramp`]'s colors stand for: its first color is `from` or less, and its last `to` or more.
#[derive(Clone, Debug, PartialEq)]
pub struct ColorScale {
    pub ramp: Ramp,
    pub from: f32,
    pub to: f32,
}

impl ColorScale {
    /// Amounts between the two, as a surface or a volume is colored.
    pub fn new([from, to]: [f32; 2]) -> ColorScale {
        ColorScale {
            ramp: Ramp::BLACKBODY,
            from,
            to,
        }
    }

    /// Amounts between the two, as lines, arrows and dots are colored: the least is a dull red, not black, so that it shows on
    /// a dark background.
    pub fn lines(between: [f32; 2]) -> ColorScale {
        ColorScale::new(between).ramp(Ramp::BLACKBODY.part(LINES, 1.0))
    }

    /// Between the least and the most of `values`.
    pub fn over(values: &[f32]) -> ColorScale {
        let ends = (values.iter().filter(|v| v.is_finite()))
            .fold([f32::INFINITY, f32::NEG_INFINITY], |[a, b], v| [a.min(*v), b.max(*v)]);
        ColorScale::new(if ends[0] <= ends[1] { ends } else { [0.0, 1.0] })
    }

    /// The scale in the colors of `ramp`.
    pub fn ramp(self, ramp: Ramp) -> ColorScale {
        ColorScale { ramp, ..self }
    }

    /// How far up it `value` is, from 0 to 1.
    pub fn share(&self, value: f32) -> f32 {
        let wide = self.to - self.from;
        if wide == 0.0 {
            return if value.is_nan() {
                f32::NAN
            } else {
                f32::from(value > self.from)
            };
        }
        ((value - self.from) / wide).clamp(0.0, 1.0)
    }

    /// The color of `value`; gray for what isn't a number.
    pub fn color(&self, value: f32) -> Color {
        self.ramp.at(self.share(value))
    }

    /// Round amounts on it, about `count` of them, where a key has its labels and a map its contours: steps of 1, 2 or 5 times
    /// a power of ten.
    pub fn ticks(&self, count: usize) -> Vec<f32> {
        ticks([self.from, self.to], count)
    }
}

/// Round amounts between two, about `count` of them, in steps of 1, 2 or 5 times a power of ten: an axis's labels.
pub fn ticks([from, to]: [f32; 2], count: usize) -> Vec<f32> {
    let (lo, hi) = (f64::from(from.min(to)), f64::from(from.max(to)));
    let count = count.clamp(1, 1000) as f64;
    if !((hi - lo).is_finite() && hi > lo) {
        return Vec::new();
    }
    let rough = (hi - lo) / count;
    let power = 10f64.powf(rough.log10().floor());
    // A hair past each end, so that an end that is itself round has its own.
    let slack = 1e-6;
    let many = |step: f64| (hi / step + slack).floor() - (lo / step - slack).ceil() + 1.0;
    // The step that comes nearest to so many of them, and the coarser of two that come as near.
    let step = [10.0, 5.0, 2.0, 1.0]
        .map(|k| k * power)
        .into_iter()
        .min_by(|&a, &b| (many(a) - count).abs().total_cmp(&(many(b) - count).abs()))
        .unwrap_or(rough);
    let (a, b) = ((lo / step - slack).ceil() as i64, (hi / step + slack).floor() as i64);
    (a..=b).map(|i| (i as f64 * step) as f32).collect()
}
