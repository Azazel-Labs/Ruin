//! `RuinPanel3D`, a Node3D that stands the page of its child `RuinView` in the game's world, drawn straight into what cameras
//! see ([`effect`]) and used with the mouse and with fingers there ([`pointer`]).

use std::cell::RefCell;

use godot::classes::node::InternalMode;
use godot::classes::notify::Node3DNotification;
use godot::classes::{INode3D, Node3D};
use godot::prelude::*;
use ruin::render::{Bend, SceneDepth, WorldPanel, WorldPointer, WorldView};
use ruin::{Button, Input, Pointer};

use crate::gpu::world::Scene;
use crate::view::RuinView;

pub mod effect;
pub mod pointer;

/// Stands a page in the 3D world: that of its child `RuinView` (or `RuinPage` in C#). Each camera draws it straight into its
/// picture, as sharp as the screen is, with no texture between: what's in front hides it, and what the page lifts with
/// `translateZ` stands off it. It faces along its z axis, as a `Sprite3D` does.
///
/// It needs the Forward+ or Mobile renderer.
#[derive(GodotClass)]
#[class(base = Node3D)]
pub struct RuinPanel3D {
    /// The size the page is laid out at, in the pixels of a RuinView's `zoom`.
    #[export]
    page_size: Vector2,
    /// How wide the panel is, along its bend, before the node's scale. Its height follows from the page's size.
    #[export]
    width: f32,
    /// How far it goes around whoever reads it, in degrees: 0 is flat, and less than 0 bulges toward them. A page with a
    /// bend of its own (`:root { -ruin-host-bend: y 40deg }`) is bent as it says.
    #[export]
    curve: f32,
    /// Which way `curve` goes: side to side, top to bottom, or both ways as part of a ball.
    #[export(enum = (SideToSide = 0, TopToBottom = 1, Dome = 2))]
    bend: i32,
    /// Pixels to one of `page_size` in what's drawn into textures first: blurs, masks and faded groups. All the rest is as
    /// sharp as the screen.
    #[export]
    resolution: f32,
    /// How bright the page's white is, in the scene's light: over 1, bright parts glow with the environment's glow.
    #[export]
    brightness: f32,
    /// How much of the page shows, from 0 to 1.
    #[export]
    opacity: f32,
    /// How much of the page's text shows through what hides it, from 0 to 1.
    #[export]
    ghost: f32,
    /// How much of the page shows from behind, where it's mirrored: 0 for none of it.
    #[export]
    behind: f32,
    /// How dark scan lines are drawn over it, from 0 to 1.
    #[export]
    scan_lines: f32,
    /// How far behind something the page may be and still be fading: a little keeps it whole on a wall.
    #[export]
    fade: f32,
    /// Whether the mouse and fingers use the page, where the viewport's camera sees it. What's between isn't looked at.
    #[export]
    interactive: bool,
    /// The color of the mark that `point_at` leaves on the page. A transparent one leaves none.
    #[export]
    pointer_color: Color,
    /// The page's view, while it's a child of this.
    pub(crate) view: Option<Gd<RuinView>>,
    /// Where `point_at` points, in the pixels of `page_size`, and whether it's pressed.
    pointed: Option<(Vector2, bool)>,
    /// Whether it has its [`pointer::RuinPanelInput`].
    hears: bool,
    base: Base<Node3D>,
}

thread_local! {
    /// Those in a world now.
    static PANELS: RefCell<Vec<Gd<RuinPanel3D>>> = const { RefCell::new(Vec::new()) };
}

/// The panels in a world now, in the order they came.
fn panels() -> Vec<Gd<RuinPanel3D>> {
    PANELS.with(|panels| panels.borrow().clone())
}

#[godot_api]
impl INode3D for RuinPanel3D {
    fn init(base: Base<Node3D>) -> RuinPanel3D {
        RuinPanel3D {
            page_size: Vector2::new(1280.0, 720.0),
            width: 1.2,
            curve: 0.0,
            bend: 0,
            resolution: 1.5,
            brightness: 1.0,
            opacity: 1.0,
            ghost: 0.0,
            behind: 0.0,
            scan_lines: 0.0,
            fade: 0.002,
            interactive: true,
            pointer_color: Color::from_rgba(1.0, 1.0, 1.0, 0.9),
            view: None,
            pointed: None,
            hears: false,
            base,
        }
    }

    // As in RuinView: a script on the node has Godot's callbacks to itself.
    fn on_notification(&mut self, what: Node3DNotification) {
        match what {
            Node3DNotification::ENTER_WORLD => {
                let this = self.to_gd();
                PANELS.with(|panels| panels.borrow_mut().push(this.clone()));
                if !std::mem::replace(&mut self.hears, true) {
                    let hears = pointer::RuinPanelInput::of(&this);
                    self.base_mut()
                        .add_child_ex(&hears)
                        .internal(InternalMode::FRONT)
                        .done();
                }
                self.base_mut().set_process_internal(true);
            }
            Node3DNotification::EXIT_WORLD => {
                let this = self.to_gd();
                PANELS.with(|panels| panels.borrow_mut().retain(|p| *p != this));
                pointer::forget(&this);
                if let Some(world) = self.base().get_world_3d() {
                    effect::leave(world.get_scenario());
                }
            }
            Node3DNotification::INTERNAL_PROCESS => effect::attach(&self.base()),
            _ => {}
        }
    }
}

#[godot_api]
impl RuinPanel3D {
    /// Where a ray in the world meets the front of the page: the point of it, in the pixels of `page_size`, or null when it
    /// misses. What's between isn't looked at.
    #[func]
    pub fn get_point_at(&mut self, from: Vector3, direction: Vector3) -> Variant {
        self.trace(from, direction)
            .map_or_else(Variant::nil, |(point, _)| point.to_variant())
    }

    /// Where in the world a point of the page is, in the pixels of `page_size`.
    #[func]
    pub fn get_point_position(&mut self, point: Vector2) -> Vector3 {
        let (place, _) = self.shape().place([point.x, point.y]);
        self.place() * Vector3::from_array(place)
    }

    /// Points at the page along a ray in the world, for a player who aims with a crosshair or a hand: what's there is hovered,
    /// and marked with `pointer_color`. Returns whether the ray meets the page: when it doesn't, nothing is pointed at.
    /// While it's pressed a ray may go on past the page's edges, and drags what it holds.
    #[func]
    pub fn point_at(&mut self, from: Vector3, direction: Vector3) -> bool {
        let point = match self.pointed {
            Some((_, true)) => Some(self.follow(from, direction)),
            _ => self.trace(from, direction).map(|(point, _)| point),
        };
        let Some(point) = point else {
            self.point_away();
            return false;
        };
        let pressed = self.pointed.is_some_and(|(_, pressed)| pressed);
        self.pointed = Some((point, pressed));
        self.send(point, Input::PointerMove);
        true
    }

    /// Presses what `point_at` points at, until `release`. Returns whether the page took it. With `down` false it's
    /// `release` itself, for a game that has a bool.
    #[func]
    pub fn press(&mut self, #[opt(default = true)] down: bool) -> bool {
        let Some((point, pressed)) = &mut self.pointed else {
            return false;
        };
        let point = *point;
        if std::mem::replace(pressed, down) == down {
            return false;
        }
        self.send(point, |pointer| match down {
            true => Input::PointerDown {
                pointer,
                button: Button::Primary,
            },
            false => Input::PointerUp {
                pointer,
                button: Button::Primary,
            },
        })
    }

    /// Lets go of what `press` pressed. Returns whether the page took it.
    #[func]
    pub fn release(&mut self) -> bool {
        self.press(false)
    }

    /// Stops pointing at the page.
    #[func]
    pub fn point_away(&mut self) {
        self.release();
        if let Some((point, _)) = self.pointed.take() {
            self.send(point, Input::PointerLeave);
        }
    }
}

impl RuinPanel3D {
    /// The size of the page, and how many pixels one of its is.
    pub fn layout(&self) -> (Vector2, f32) {
        let real = |v: f32, or: f32| if v.is_finite() && v > 0.0 { v } else { or };
        let size = Vector2::new(real(self.page_size.x, 1.0), real(self.page_size.y, 1.0));
        (size, real(self.resolution, 1.0).clamp(0.05, 16.0))
    }

    /// How it's bent when its page doesn't say.
    fn bend(&self) -> Bend {
        match self.bend {
            1 => Bend::X(self.curve),
            2 => Bend::Dome(self.curve),
            _ => Bend::Y(self.curve),
        }
    }

    fn place(&self) -> Transform3D {
        // Godot has it that asking changes the node.
        let mut node: Gd<Node3D> = (*self.base()).clone();
        node.get_global_transform_interpolated()
    }

    /// The panel's surface, in its own space, for points in the pixels of `page_size`.
    fn shape(&mut self) -> WorldPanel {
        let own = self.view.as_mut().and_then(|view| {
            let mut view = view.bind_mut();
            view.open.as_mut().and_then(|page| page.doc.host_bend())
        });
        let (size, _) = self.layout();
        WorldPanel {
            page: [size.x, size.y],
            width: self.width,
            bend: own.unwrap_or(self.bend()),
        }
    }

    /// A ray of the world's in the panel's space, where what's along it is as many times its direction away.
    fn ray(&self, from: Vector3, direction: Vector3) -> ([f32; 3], [f32; 3]) {
        let back = self.place().affine_inverse();
        ((back * from).to_array(), (back.basis * direction).to_array())
    }

    /// Where a ray meets the page, and how far away in the world.
    fn trace(&mut self, from: Vector3, direction: Vector3) -> Option<(Vector2, f32)> {
        let (a, b) = self.ray(from, direction);
        let ([x, y], far) = self.shape().trace(a, b)?;
        Some((Vector2::new(x, y), far * direction.length()))
    }

    fn follow(&mut self, from: Vector3, direction: Vector3) -> Vector2 {
        let (a, b) = self.ray(from, direction);
        let [x, y] = self.shape().follow(a, b);
        Vector2::new(x, y)
    }

    /// Sends the page the mouse at `point`. Returns whether it took it.
    fn send(&mut self, point: Vector2, input: impl FnOnce(Pointer) -> Input<'static>) -> bool {
        let Some(mut view) = self.view.clone() else {
            return false;
        };
        // What it does may call back in here.
        let _let_go = self.base_mut();
        view.bind_mut().point(point, input)
    }

    /// Draws the page into what a camera sees. Returns whether it could.
    fn draw(&mut self, camera: &Camera, scene: Scene) -> bool {
        let Some(mut view) = self.view.clone() else {
            return false;
        };
        if self.opacity <= 0.0 || !self.base().is_visible_in_tree() {
            return true;
        }
        let mut view = view.bind_mut();
        let zoom = view.scale();
        let Some(page) = view.open.as_mut() else {
            return false;
        };
        let bend = page.doc.host_bend().unwrap_or(self.bend());
        page.draw_in_world(scene, |size, scale| {
            let mut to = camera.view(self.place(), self.width, size);
            to.scale = scale;
            to.bend = bend;
            to.brightness *= self.brightness;
            to.opacity = self.opacity.min(1.0);
            to.ghost = self.ghost;
            to.fade = self.fade;
            to.scan_lines = self.scan_lines;
            to.behind = self.behind;
            let color = self.pointer_color;
            to.pointer = self
                .pointed
                .filter(|_| color.a > 0.0)
                .map(|(at, pressed)| WorldPointer {
                    at: [at.x / zoom, at.y / zoom],
                    pressed,
                    color: {
                        let light = color.srgb_to_linear();
                        [light.r, light.g, light.b, color.a]
                    },
                });
            to
        })
    }
}

/// One eye of a camera, as Godot draws with it.
#[derive(Clone, Copy, Debug)]
struct Camera {
    place: Transform3D,
    /// Its projection, by columns, to a clip space whose y goes up, and whose depth is what the depth texture holds: 1 at the near
    /// plane, and 0 at the far one ([`stored`]).
    projection: [[f32; 4]; 4],
    /// The size of its picture, in pixels.
    size: [f32; 2],
    /// How bright the scene's white is in its texture.
    white: f32,
}

impl Camera {
    /// A panel `width` wide at `place`, with a page of `page` pixels on it, as this sees it.
    fn view(&self, mut place: Transform3D, width: f32, page: [f32; 2]) -> WorldView {
        // The camera's place comes off first, so that numbers stay small far from the world's middle.
        let mut eye = self.place;
        place.origin -= eye.origin;
        eye.origin = Vector3::ZERO;
        let seen = eye.affine_inverse() * place;
        let unit = width / page[0];
        // Godot's bases are by rows.
        let [x, y, z] = [seen.basis.col_a(), seen.basis.col_b(), seen.basis.col_c()];
        let to_clip = |v: Vector3, w: f32| -> [f32; 4] {
            let v = [v.x, v.y, v.z, w];
            std::array::from_fn(|row| (0..4).map(|k| self.projection[k][row] * v[k]).sum())
        };
        // The page's own y goes down.
        let columns = [
            to_clip(x * unit, 0.0),
            to_clip(y * -unit, 0.0),
            to_clip(z * unit, 0.0),
            to_clip(seen.origin, 1.0),
        ];
        let port = [0.0, 0.0, self.size[0], self.size[1]];
        let (decode, near) = depths(&self.projection);
        let mut view = WorldView::new(columns, port, page, SceneDepth { view: port, decode });
        view.near = near;
        view.brightness = self.white;
        view
    }
}

/// A projection of Godot's as [`Camera::projection`] has it, or none when it has no perspective. A camera's own has a depth from
/// -1 to 1 far away, and what an effect is given, since some version, is what Godot draws with: the depth that's stored, and a
/// y that goes down.
fn stored(mut projection: [[f32; 4]; 4]) -> Option<[[f32; 4]; 4]> {
    if projection[2][3] != -1.0 {
        return None;
    }
    let cameras_own = projection[2][2] < -0.5;
    let down = projection[1][1] < 0.0;
    for column in &mut projection {
        if cameras_own {
            column[2] = 0.5 * (column[3] - column[2]);
        }
        if down {
            column[1] = -column[1];
        }
    }
    Some(projection)
}

/// How the depths of a projection say how far away something is ([`SceneDepth::decode`]), and where its near plane is.
fn depths(projection: &[[f32; 4]; 4]) -> ([f32; 2], f32) {
    let (far, near) = (projection[2][2], projection[3][2]);
    ([1.0 / near, far / near], near / (1.0 + far))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEAR: f32 = 0.05;
    const FAR: f32 = 400.0;

    /// A camera 90 degrees high, as `Projection::create_perspective` makes it.
    fn camera(place: Transform3D) -> Camera {
        let depth = FAR - NEAR;
        let own = [
            [0.5, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, -(FAR + NEAR) / depth, -1.0],
            [0.0, 0.0, -2.0 * FAR * NEAR / depth, 0.0],
        ];
        Camera {
            place,
            projection: stored(own).expect("it has perspective"),
            size: [800.0, 400.0],
            white: 1.0,
        }
    }

    #[test]
    fn a_page_is_where_the_camera_sees_it() {
        // Far from the world's middle, and two units from the camera.
        let far = Vector3::new(9000.0, 20.0, -7000.0);
        let at = |v: Vector3| Transform3D::new(Basis::IDENTITY, v);
        let view = camera(at(far + Vector3::new(0.0, 0.0, 2.0))).view(at(far), 1.0, [200.0, 100.0]);
        let seen = |x: f32, y: f32| {
            let m = view.panel_to_clip;
            let row = |r: usize| m[0][r] * x + m[1][r] * y + m[3][r];
            let w = row(3);
            assert!((w - 2.0).abs() < 1e-4, "{w}");
            // The picture's pixels, whose y goes down.
            [(row(0) / w * 0.5 + 0.5) * 800.0, (0.5 - row(1) / w * 0.5) * 400.0]
        };
        // 2 units away it's 100 pixels to a unit, half of the page's.
        for (x, y) in [(0.0, 0.0), (-100.0, -50.0), (100.0, 50.0)] {
            let [px, py] = seen(x, y);
            assert!(
                (px - 400.0 - x * 0.5).abs() < 0.01 && (py - 200.0 - y * 0.5).abs() < 0.01,
                "{px} {py}"
            );
        }
        assert!(view.record().is_some());
    }

    #[test]
    fn depths_are_distances() {
        let camera = camera(Transform3D::IDENTITY);
        let (decode, near) = depths(&camera.projection);
        assert!((near - NEAR).abs() < 1e-5);
        for distance in [NEAR, 1.0, 30.0] {
            let p = camera.projection;
            let depth = (p[2][2] * -distance + p[3][2]) / distance;
            assert!((0.0..=1.0).contains(&depth), "{depth}");
            let found = 1.0 / (depth * decode[0] + decode[1]);
            assert!((found / distance - 1.0).abs() < 1e-2, "{found} for {distance}");
        }
    }

    #[test]
    fn a_projection_is_the_same_however_godot_gives_it() {
        let own = camera(Transform3D::IDENTITY).projection;
        // As it draws with it: the y goes down.
        let mut drawn = own;
        for column in &mut drawn {
            column[1] = -column[1];
        }
        let again = stored(drawn).expect("it has perspective");
        assert_eq!(again, own);
        let mut flat = own;
        (flat[2][3], flat[3][3]) = (0.0, 1.0);
        assert!(stored(flat).is_none(), "an orthogonal one");
    }
}
