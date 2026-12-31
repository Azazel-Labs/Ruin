//! `-ruin-host-bend`: how the panel that an app shows a page on goes around its reader.

use super::values::Input;

/// How a page's panel is bent, by an angle in degrees: 0 is flat, and less than 0 bulges toward the reader instead of going
/// around them.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Bend {
    /// About the upright axis, side to side: the page's width goes this far around a cylinder.
    Y(f32),
    /// About the axis that goes across, top to bottom: the page's height goes this far around a cylinder.
    X(f32),
    /// Both ways, as part of a ball: the longer of the page's sides goes this far around it, through its middle. Distances
    /// from the middle of the page are what they are on the flat page, and those across them shrink a little toward its
    /// corners.
    Dome(f32),
}

impl Default for Bend {
    fn default() -> Bend {
        Bend::FLAT
    }
}

impl Bend {
    pub const FLAT: Bend = Bend::Y(0.0);

    /// The way that comes next in `i`, for an angle still to come.
    pub(crate) fn named(i: &mut Input<'_, '_>) -> Option<fn(f32) -> Bend> {
        if i.eat_ident("y") {
            Some(Bend::Y)
        } else if i.eat_ident("x") {
            Some(Bend::X)
        } else if i.eat_ident("dome") {
            Some(Bend::Dome)
        } else {
            None
        }
    }

    /// How far it goes around, in degrees.
    pub fn degrees(self) -> f32 {
        match self {
            Bend::Y(a) | Bend::X(a) | Bend::Dome(a) => a,
        }
    }

    /// The same way around, as far as `degrees`.
    pub fn by(self, degrees: f32) -> Bend {
        match self {
            Bend::Y(_) => Bend::Y(degrees),
            Bend::X(_) => Bend::X(degrees),
            Bend::Dome(_) => Bend::Dome(degrees),
        }
    }

    /// The most degrees it can go either way: a cylinder just short of meeting itself, and half of a ball, as a page's corners
    /// are farther around one than its sides are.
    pub fn most(self) -> f32 {
        match self {
            Bend::Y(_) | Bend::X(_) => 359.99,
            Bend::Dome(_) => 180.0,
        }
    }

    /// Whether there's something between the two: they bend the same way, or one of them is flat.
    pub fn interpolates(self, to: Bend) -> bool {
        std::mem::discriminant(&self) == std::mem::discriminant(&to) || self.degrees() == 0.0 || to.degrees() == 0.0
    }

    /// `e` of the way from this to `to`, for two that [interpolate](Bend::interpolates).
    pub fn mix(self, to: Bend, e: f32) -> Bend {
        let (a, b) = (self.degrees(), to.degrees());
        // What's flat bends whichever way the other does.
        let way = if b == 0.0 { self } else { to };
        way.by(a + (b - a) * e)
    }

    /// The radius of the cylinder or ball that a page of this size bends around, in its units: less than 0 for one that
    /// bulges toward its reader, and `None` for a flat page.
    pub fn radius(self, page: [f32; 2]) -> Option<f32> {
        let long = match self {
            Bend::Y(_) => page[0],
            Bend::X(_) => page[1],
            Bend::Dome(_) => page[0].max(page[1]),
        };
        let turn = self.degrees().clamp(-self.most(), self.most());
        (turn.abs() >= 0.05).then(|| long / turn.to_radians())
    }
}
