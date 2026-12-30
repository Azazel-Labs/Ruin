//! What a handle isn't to change: axes, or single sides of a box.

use std::ops::BitOr;

use super::super::Vec3;
use super::super::piece::{cross, dot, unit};
use super::handles::way;
use super::math::beside;

/// Axes, and single sides, that handles leave as they are: the `locked` of a [`HandleStyle`](super::HandleStyle) or a
/// [`TransformGizmo`](super::TransformGizmo). A handle that could change nothing else isn't drawn and can't be taken.
///
/// ```
/// # extern crate ruin_paint as ruin;
/// # use ruin::paint::view3d::gizmo::{HandleStyle, Locked};
/// // A room whose floor stays where it is, and that's never made longer or shorter along z.
/// let style = HandleStyle {
///     locked: Locked::Y_LOW | Locked::Z,
///     ..HandleStyle::default()
/// };
/// assert!(style.locked.has(Locked::Z_LOW) && !style.locked.has(Locked::Y));
/// ```
///
/// What the axes are is said by each call: a box's own, a rod's, or the scene's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Locked(u8);

impl Locked {
    /// Nothing is.
    pub const NONE: Locked = Locked(0);
    /// The side of a box, or of a ball, that x grows toward.
    pub const X_HIGH: Locked = Locked(1);
    /// The one across from it.
    pub const X_LOW: Locked = Locked(1 << 1);
    /// The top.
    pub const Y_HIGH: Locked = Locked(1 << 2);
    /// The floor.
    pub const Y_LOW: Locked = Locked(1 << 3);
    pub const Z_HIGH: Locked = Locked(1 << 4);
    pub const Z_LOW: Locked = Locked(1 << 5);
    /// Both sides along x: nothing changes along it.
    pub const X: Locked = Locked::X_HIGH.and(Locked::X_LOW);
    pub const Y: Locked = Locked::Y_HIGH.and(Locked::Y_LOW);
    pub const Z: Locked = Locked::Z_HIGH.and(Locked::Z_LOW);
    /// Everything is: there are no handles at all, and what they'd be on is still drawn.
    pub const ALL: Locked = Locked::X.and(Locked::Y).and(Locked::Z);

    /// These and those of `other`: what `|` does, where a constant is needed.
    pub const fn and(self, other: Locked) -> Locked {
        Locked(self.0 | other.0)
    }

    /// All but those of `free`: `Locked::all_but(Locked::Y)` lets handles change only the height.
    pub const fn all_but(free: Locked) -> Locked {
        Locked(Locked::ALL.0 & !free.0)
    }

    /// Whether all of `other` are.
    pub const fn has(self, other: Locked) -> bool {
        self.0 & other.0 == other.0
    }

    /// A bit for each: x high, x low, y high, y low, z high, z low, from the lowest.
    pub const fn bits(self) -> u8 {
        self.0
    }

    /// From [`Locked::bits`]. Bits past those are left out.
    pub const fn from_bits(bits: u8) -> Locked {
        Locked(bits & Locked::ALL.0)
    }

    /// Whether side `side` of a box is: +x, -x, +y and so on.
    pub(super) fn side(self, side: u32) -> bool {
        self.0 >> side & 1 == 1
    }

    /// Whether nothing changes along axis `k`.
    pub(super) fn axis(self, k: usize) -> bool {
        self.0 >> (2 * k) & 3 == 3
    }

    /// Whether something can't go the way `d` without going toward a locked side.
    pub(super) fn stops(self, d: Vec3) -> bool {
        const LEAST: f32 = 1e-3;
        (0..6).any(|side| self.side(side) && dot(d, way(side)) > LEAST)
    }

    /// Two directions, square to each other, that something on the plane with unit normal `n` can move along with the
    /// locked axes left as they are. One it hasn't is nothing long.
    pub(super) fn freed(self, n: Vec3) -> [Vec3; 2] {
        let locked = [0, 1, 2].map(|k| self.axis(k));
        let mut free = [beside(n), cross(n, beside(n))];
        for (k, _) in locked.iter().enumerate().filter(|(_, locked)| **locked) {
            // Along both the plane and the one square to the axis; an axis square to the plane takes nothing from it.
            let Some(on) = unit(cross(n, way(2 * k as u32))).filter(|_| n[k].abs() < SQUARE) else {
                continue;
            };
            free = match free {
                [a, b] if b != [0.0; 3] || dot(a, on).abs() > SQUARE => [on, [0.0; 3]],
                _ => [[0.0; 3]; 2],
            };
        }
        free
    }
}

/// How near to one the cosine of what's all but the same direction is.
const SQUARE: f32 = 0.9999;

impl BitOr for Locked {
    type Output = Locked;

    fn bitor(self, other: Locked) -> Locked {
        self.and(other)
    }
}
