//! Pictures of what can't be seen: a light's reach, a camera's view, a joint's limits, a wind, a trail, the heat in a
//! wall. Each is a call on [`Draw3d`], drawn in its fill and its stroke and clicked as its pick id, as its own shapes
//! are; those that stand for amounts take a [`ColorScale`] for their colors.
//!
//! | To show | Call |
//! | --- | --- |
//! | a spot light | [`Draw3d::light_cone`] |
//! | a camera | [`Draw3d::frustum`] |
//! | a collider, a trigger, a reach | [`Draw3d::wire_block`] and the other `wire_` shapes |
//! | a curve through points | [`Draw3d::spline`], [`Draw3d::ribs`] |
//! | how far something is turned | [`Draw3d::dial`] |
//! | how far a joint may turn | [`Draw3d::joint`] |
//! | a rig | [`Draw3d::bone`], [`Draw3d::skeleton`] |
//! | a wind, a current, a slope | [`Draw3d::field`] |
//! | a force, a contact | [`Draw3d::force`], [`Draw3d::contact`] |
//! | where something has been | [`Draw3d::trail`] |
//! | a length, an angle | [`Draw3d::measure`], [`Draw3d::measure_angle`] |
//! | an amount all over a surface | [`Mesh::by_value`](super::Mesh::by_value), [`Draw3d::contours`], [`Draw3d::probe`] |
//! | an amount all through a space | [`Draw3d::slice`] |
//! | a ray cast, a shape swept | [`Draw3d::cast`], [`Draw3d::sweep`] |
//! | the ground | [`Draw3d::ground`] |
//! | which way the camera looks | [`ViewCube`] |
//! | a value over time, beside what has it | [`Draw3d::plot`], [`Draw3d::label`] |
//! | where most of many points are | [`Draw3d::shells`] |
//! | how far points scatter, and which way | [`Draw3d::spread`] |
//! | the way a flow takes what's in it | [`Stream`] |
//! | three amounts for each of many things | [`Draw3d::rulers`], [`Draw3d::shadows`] |
//! | land, from its heights | [`Terrain`] |
//! | how much there is on each square of the ground | [`Draw3d::towers`] |
//!
//! Many have handles too, that change what they show as they're dragged: `light_cone`, `frustum`, `spline`, `dial`,
//! `joint` and `slice` of [`GizmoFrame`](super::gizmo::GizmoFrame).

mod arrows;
mod bones;
mod cube;
mod curves;
mod flow;
mod ground;
mod heat;
mod light;
mod measure;
mod plot;
mod rulers;
mod shells;
mod spline;
mod spread;
mod terrain;
mod towers;
mod trail;
mod turn;

#[cfg(test)]
mod tests;

pub use arrows::lattice;
pub use cube::{CubeSide, ViewCube};
pub use curves::SplineFit;
pub use flow::Stream;
pub use ground::Ground;
pub use heat::{MeshHit, Slice};
pub use light::{Frustum, LightCone};
pub use plot::Plot;
pub use rulers::Rulers;
pub use shells::{Shell, Shells};
pub use spline::{Knot, Spline, Tangents};
pub use spread::Spread;
pub use terrain::{Cover, Terrain};
pub use towers::Towers;
pub use trail::Trail;
pub use turn::{Dial, JointLimits};

use super::{Color, Draw3d, Px, Stroke, Vec3};
pub use crate::paint::ramp::{ColorScale, Ramp, ticks};

/// What's behind a label's letters, so that they read over anything.
const EDGE: Color = Color::rgba(0.04, 0.05, 0.07, 0.9);

/// How high the letters of the labels that these write are, in pixels.
const LETTERS: f32 = 13.0;

impl<'a> Draw3d<'a> {
    /// Draws with `f`, leaving the fill, the stroke, the pick id and what's on top as they were.
    fn apart(&mut self, f: impl FnOnce(&mut Draw3d<'a>)) -> &mut Self {
        let was = (self.fill, self.stroke, self.pick, self.on_top);
        f(self);
        (self.fill, self.stroke, self.pick, self.on_top) = was;
        self
    }

    /// The stroke, or, with none, a thin line of the fill's color.
    fn line(&self) -> Stroke {
        let color = self.fill.map_or(Color::WHITE, |c| c.with_alpha(1.0));
        self.stroke.unwrap_or(Stroke::px(1.5).color(color))
    }

    /// Writes `text` over the scene in letters `px` pixels high, the same at any distance, its first line's middle at `at`:
    /// in the fill's color, or white with none, with a dark edge that keeps it readable over anything. As with
    /// [`Draw3d::text`], it takes a view that's drawn with a font, as a document's are.
    pub fn label(&mut self, at: Vec3, text: &str, px: f32) -> &mut Self {
        self.label_at(at, text, px, [0.0, -0.36])
    }

    /// [`Draw3d::label`], its first line's baseline `off` ems from `at`, right and up.
    fn label_at(&mut self, at: Vec3, text: &str, px: f32, off: [f32; 2]) -> &mut Self {
        self.apart(|d| {
            d.fill(d.fill.unwrap_or(Color::WHITE));
            d.stroke(Stroke::px(px * 0.3).color(EDGE)).on_top();
            d.flat_text(at, text, Px(px), off);
        })
    }

    /// A dot that faces the camera, `px` pixels round, in `color` with a dark edge.
    fn dot(&mut self, at: Vec3, px: f32, color: Color) {
        self.apart(|d| {
            d.fill(color)
                .stroke(Stroke::px(1.5).color(EDGE.with_alpha(0.8 * color.a)));
            d.disc(at, Px(px)).facing_camera();
        });
    }

    /// The outline of a shape through `points`, back to the first, never filled.
    fn outline(&mut self, points: &[Vec3]) {
        let fill = self.fill.take();
        self.polygon(points);
        self.fill = fill;
    }
}

/// `c` with `share` of its alpha.
fn thin(c: Color, share: f32) -> Color {
    c.with_alpha(c.a * share)
}

/// `stroke` with `share` of its alpha.
fn faint(stroke: Stroke, share: f32) -> Stroke {
    stroke.color(thin(stroke.color, share))
}
