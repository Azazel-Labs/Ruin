//! `corner-shape`: which curve each rounded corner is cut along, from a square one to a notch.
//!
//! Each is a quarter of a superellipse, `x^n + y^n = 1` with `n` two to the power of its parameter: 1 is the ellipse
//! that `border-radius` draws, 2 a squircle, 0 a straight cut, infinity a square corner. Below 0 is the same curve
//! turned inwards, as far as a square notch.

use crate::style::token::{Tok, lowercase, name_eq};
use crate::style::values::Input;

/// A corner's curve, by its `superellipse()` parameter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CornerShape(pub f32);

/// Every corner's, clockwise from the top left.
pub type CornerShapes = [CornerShape; 4];

impl Default for CornerShape {
    fn default() -> CornerShape {
        CornerShape::ROUND
    }
}

impl CornerShape {
    pub const ROUND: CornerShape = CornerShape(1.0);
    pub const SQUIRCLE: CornerShape = CornerShape(2.0);
    pub const SQUARE: CornerShape = CornerShape(f32::INFINITY);
    pub const BEVEL: CornerShape = CornerShape(0.0);
    pub const SCOOP: CornerShape = CornerShape(-1.0);
    pub const NOTCH: CornerShape = CornerShape(f32::NEG_INFINITY);

    /// The shape `name` (lowercase) names.
    pub fn named(name: &str) -> Option<CornerShape> {
        Some(match name {
            "round" => Self::ROUND,
            "squircle" => Self::SQUIRCLE,
            "square" => Self::SQUARE,
            "bevel" => Self::BEVEL,
            "scoop" => Self::SCOOP,
            "notch" => Self::NOTCH,
            _ => return None,
        })
    }

    /// A `<corner-shape-value>`: a keyword, or `superellipse(<number> | infinity | -infinity)`.
    pub(crate) fn parse(i: &mut Input<'_, '_>) -> Option<CornerShape> {
        let save = i.clone();
        if let Some(Tok::Function(name)) = i.next() {
            if !name_eq(name, "superellipse") {
                return None;
            }
            let mut args = i.args()?;
            let k = match args.number() {
                Some(k) => k,
                None => match &*lowercase(args.ident()?) {
                    "infinity" => f32::INFINITY,
                    "-infinity" => f32::NEG_INFINITY,
                    _ => return None,
                },
            };
            return args.at_end().then_some(CornerShape(k)).filter(|s| !s.0.is_nan());
        }
        *i = save;
        CornerShape::named(&lowercase(i.ident()?))
    }

    /// Whether it's the ellipse `border-radius` draws by itself.
    #[inline]
    pub fn is_round(self) -> bool {
        self.0 == 1.0
    }

    /// The exponent of its curve, or of the convex one it's turned inwards from.
    pub fn exponent(self) -> f32 {
        self.0.abs().exp2()
    }

    /// How far along the corner's diagonal its curve crosses it, from 0 at the inside (a notch) to 1 at the corner
    /// itself (a square one), which is what's interpolated between two shapes.
    pub fn half(self) -> f32 {
        let convex = 0.5f32.powf(1.0 / self.exponent());
        if self.0 < 0.0 { 1.0 - convex } else { convex }
    }

    /// The shape whose curve crosses the diagonal at `half` ([`CornerShape::half`]).
    pub fn of_half(half: f32) -> CornerShape {
        let convex = half.clamp(0.0, 1.0).max(1.0 - half);
        let k = if convex >= 1.0 {
            f32::INFINITY
        } else {
            (0.5f32.ln() / convex.ln()).log2().max(0.0)
        };
        CornerShape(if half < 0.5 { -k } else { k })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::token::tokenize;

    fn parse(s: &str) -> Option<CornerShape> {
        let toks = tokenize(s);
        let mut i = Input::new(&toks);
        CornerShape::parse(&mut i).filter(|_| i.at_end())
    }

    #[test]
    fn shapes_parse() {
        for (s, k) in [
            ("round", 1.0),
            ("Squircle", 2.0),
            ("square", f32::INFINITY),
            ("bevel", 0.0),
            ("scoop", -1.0),
            ("notch", f32::NEG_INFINITY),
            ("superellipse(1.5)", 1.5),
            ("superellipse(-0.25)", -0.25),
            ("superellipse(calc(1 + 2))", 3.0),
            ("SUPERELLIPSE(Infinity)", f32::INFINITY),
            ("superellipse(\\69 nfinity)", f32::INFINITY),
            ("superellipse(-infinity)", f32::NEG_INFINITY),
        ] {
            assert_eq!(parse(s), Some(CornerShape(k)), "{s}");
        }
        for s in [
            "",
            "none",
            "superellipse()",
            "superellipse(1px)",
            "superellipse(1 2)",
            "superellipse(20%)",
            "superellipse(round)",
        ] {
            assert_eq!(parse(s), None, "{s}");
        }
    }

    #[test]
    fn halves_go_there_and_back() {
        for k in [
            f32::NEG_INFINITY,
            -3.0,
            -1.0,
            -0.25,
            0.0,
            0.5,
            1.0,
            2.0,
            4.0,
            f32::INFINITY,
        ] {
            let back = CornerShape::of_half(CornerShape(k).half()).0;
            assert!(back == k || (back - k).abs() < 1e-3, "{k}: {back}");
        }
        assert_eq!(CornerShape::NOTCH.half(), 0.0);
        assert_eq!(CornerShape::BEVEL.half(), 0.5);
        assert_eq!(CornerShape::SQUARE.half(), 1.0);
        assert!((CornerShape::ROUND.half() - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
    }
}
