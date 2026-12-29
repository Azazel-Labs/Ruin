//! Pages that stand in the game's world.

use bevy::math::Affine3A;
use bevy::prelude::*;
use ruin::render::{Bend, WorldPanel, WorldPointer};

use crate::page::RuinPage;

/// Stands the [`RuinPage`] on the same entity in the world, where the entity is, instead of over a camera's view. Each 3D
/// camera draws it straight into its picture, as sharp as the screen is: what's in front hides it, and what the page lifts
/// with `translateZ` stands off it.
///
/// ```no_run
/// # use bevy::prelude::*;
/// # use bevy_ruin::{Bend, RuinPage, RuinPanel};
/// # fn setup(mut commands: Commands, assets: Res<AssetServer>) {
/// commands.spawn((
///     RuinPage::load(assets.load("shop.html")),
///     RuinPanel {
///         size: Vec2::new(1280.0, 720.0),
///         width: 1.8,
///         bend: Bend::Y(40.0),
///         ..default()
///     },
///     Transform::from_xyz(0.0, 1.5, 0.0),
/// ));
/// # }
/// ```
///
/// It faces along the entity's z axis, toward a camera there that looks at it, as Bevy's own `Text2d` does. The page's
/// `camera`, when it has one, is the only one that sees it.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[require(Transform, Visibility)]
pub struct RuinPanel {
    /// The size the page is laid out at, in CSS pixels.
    pub size: Vec2,
    /// How wide the panel is, along its bend, before the entity's scale. Its height follows from the page's size.
    pub width: f32,
    /// How it goes around whoever reads it: side to side, top to bottom or as a dome, by an angle in degrees that's less than
    /// 0 to bulge toward them. A page with a bend of its own (`:root { -ruin-host-bend: y 40deg }`) is bent as it says.
    pub bend: Bend,
    /// Pixels to a CSS pixel in what's drawn into textures first: blurs, masks and faded groups. All the rest is as sharp as
    /// the screen.
    pub resolution: f32,
    /// How bright the page's white is, in the scene's light: over 1, bright parts glow through the camera's bloom.
    pub brightness: f32,
    /// How much of the page shows, from 0 to 1.
    pub opacity: f32,
    /// How much of the page's text shows through what hides it, from 0 to 1.
    pub ghost: f32,
    /// How much of the page shows from behind, where it's mirrored: 0 for none of it.
    pub behind: f32,
    /// How dark scan lines are drawn over it, from 0 to 1.
    pub scan_lines: f32,
    /// How far behind something the page may be and still be fading: a little keeps it whole on a wall.
    pub fade: f32,
    /// A mark on the page, for a player who points at it with something that has no cursor.
    pub pointer: Option<WorldPointer>,
}

impl Default for RuinPanel {
    fn default() -> RuinPanel {
        RuinPanel {
            size: Vec2::new(1280.0, 720.0),
            width: 1.2,
            bend: Bend::FLAT,
            resolution: 1.5,
            brightness: 1.0,
            opacity: 1.0,
            ghost: 0.0,
            behind: 0.0,
            scan_lines: 0.0,
            fade: 0.002,
            pointer: None,
        }
    }
}

impl RuinPanel {
    /// Whether there's anything to lay a page out on.
    pub(crate) fn is_real(&self) -> bool {
        let real = |v: f32| v.is_finite() && v > 0.0;
        real(self.size.x) && real(self.size.y) && real(self.width) && real(self.resolution)
    }

    pub(crate) fn shape(&self, bend: Bend) -> WorldPanel {
        WorldPanel {
            page: self.size.to_array(),
            width: self.width,
            bend,
        }
    }
}

impl RuinPage {
    /// How `panel`, which this page is on, is bent now: as the page says, or else as the panel does.
    pub fn bend_on(&mut self, panel: &RuinPanel) -> Bend {
        let own = self.doc_mut().and_then(|doc| doc.host_bend());
        own.unwrap_or(panel.bend)
    }

    /// Where `ray` meets the front of this page on `panel`, which stands at `at`: the point of the page, in CSS pixels, and
    /// how far along the ray it is. What's between isn't looked at.
    ///
    /// The mouse and touches find panels by themselves. This is for a crosshair or a hand: give the page what you find with
    /// `page.doc_mut()?.input(User::FIRST, Input::PointerMove(Pointer::mouse(point.x, point.y)))`.
    pub fn trace(&mut self, panel: &RuinPanel, at: &GlobalTransform, ray: Ray3d) -> Option<(Vec2, f32)> {
        let shape = panel.shape(self.bend_on(panel));
        let back = at.affine().inverse();
        // How far along is the same there, as the direction isn't made one long.
        let from = back.transform_point3(ray.origin);
        let along = back.transform_vector3(*ray.direction);
        let (point, far) = shape.trace(from.to_array(), along.to_array())?;
        Some((point.into(), far))
    }

    /// Where a point of this page, in CSS pixels, is in the world, on `panel`, which stands at `at`.
    pub fn point_in_world(&mut self, panel: &RuinPanel, at: &GlobalTransform, point: Vec2) -> Vec3 {
        let shape = panel.shape(self.bend_on(panel));
        at.transform_point(shape.place(point.to_array()).0.into())
    }
}

/// From the space of an entity at `at` to the clip space of a camera at `camera`. The camera's place comes off first, so that
/// numbers stay small far from the world's middle.
pub(crate) fn clip_from_local(clip_from_view: Mat4, camera: &GlobalTransform, at: &GlobalTransform) -> Mat4 {
    let (mut eye, mut place) = (camera.affine(), at.affine());
    place.translation -= eye.translation;
    eye.translation = Affine3A::IDENTITY.translation;
    clip_from_view * Mat4::from(eye.inverse() * place)
}

/// A panel as a camera sees it, to find what's under the mouse.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Standing {
    pub clip_from_local: Mat4,
    pub shape: WorldPanel,
    /// How far away its middle is.
    pub distance: f32,
}

impl Standing {
    /// The ray at a point of the camera's view, from (-1, -1) to (1, 1) with y up.
    fn ray(&self, at: Vec2) -> ([f32; 3], [f32; 3]) {
        let back = self.clip_from_local.inverse();
        // Depth is 1 at the near plane, and less farther on.
        let near = back.project_point3(at.extend(1.0));
        let far = back.project_point3(at.extend(0.01));
        (near.to_array(), (far - near).to_array())
    }

    pub fn hits(&self, at: Vec2) -> bool {
        let (from, along) = self.ray(at);
        self.shape.trace(from, along).is_some()
    }

    pub fn follow(&self, at: Vec2) -> Vec2 {
        let (from, along) = self.ray(at);
        self.shape.follow(from, along).into()
    }

    /// Where the camera sees a point of the page.
    pub fn seen(&self, point: Vec2) -> Vec2 {
        let (place, _) = self.shape.place(point.to_array());
        self.clip_from_local.project_point3(place.into()).truncate()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn standing(bend: Bend) -> Standing {
        let panel = RuinPanel {
            size: Vec2::new(800.0, 400.0),
            width: 2.0,
            ..default()
        };
        // Far from the world's middle, turned a little, and seen from a step to its side.
        let far = Vec3::new(9000.0, 20.0, -7000.0);
        let at = Transform::from_translation(far).with_rotation(Quat::from_rotation_y(0.3));
        let camera = Transform::from_translation(far + Vec3::new(0.5, 0.2, 2.5)).looking_at(far, Vec3::Y);
        let clip_from_view = bevy::math::proj::perspective_infinite_reverse(1.0, 1.5, 0.1);
        Standing {
            clip_from_local: clip_from_local(clip_from_view, &camera.into(), &at.into()),
            shape: panel.shape(bend),
            distance: 2.5,
        }
    }

    #[test]
    fn the_mouse_is_on_the_point_that_is_drawn_there() {
        for bend in [
            Bend::FLAT,
            Bend::Y(70.0),
            Bend::Y(-70.0),
            Bend::X(70.0),
            Bend::Dome(-70.0),
        ] {
            let s = standing(bend);
            for point in [Vec2::new(5.0, 5.0), Vec2::new(400.0, 200.0), Vec2::new(700.0, 390.0)] {
                let at = s.seen(point);
                assert!(s.hits(at), "{point} bent {bend:?}");
                let found = s.follow(at);
                assert!(found.distance(point) < 0.2, "{found} for {point} bent {bend:?}");
            }
        }
    }
}
