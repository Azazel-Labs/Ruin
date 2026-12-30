//! Gizmos hovered and dragged by a pointer that aims at points of the scene, as a person's does.

use super::super::View3d;
use super::super::piece::{add, cross, scale, sub};
use super::super::scene::Transform;
use super::*;

mod rare;
mod shapes;

const SIZE: [f32; 2] = [800.0, 600.0];

/// A view with gizmos in it, and a pointer.
struct Rig {
    view: View3d,
    gizmos: Gizmos,
    input: GizmoInput,
    gizmo: TransformGizmo,
    items: Vec<Transform>,
}

impl Rig {
    fn new(gizmo: TransformGizmo, items: &[Transform]) -> Rig {
        Rig::through(Camera::orbit([0.0; 3], 35.0, 30.0, 12.0), gizmo, items)
    }

    fn through(camera: Camera, gizmo: TransformGizmo, items: &[Transform]) -> Rig {
        let mut rig = Rig {
            view: View3d::new(camera),
            gizmos: Gizmos::default(),
            input: GizmoInput::new(camera, SIZE),
            gizmo,
            items: items.to_vec(),
        };
        let _ = rig.frame();
        rig
    }

    fn frame(&mut self) -> Edit<()> {
        let Rig {
            view,
            gizmos,
            input,
            gizmo,
            items,
        } = self;
        let mut edit = Edit::default();
        view.record(|d| edit = gizmos.frame(d, input).transforms(7, items, gizmo));
        edit
    }

    fn seen(&self) -> Frame3d {
        let [w, h] = SIZE;
        Frame3d::over(
            &self.input.camera,
            Rect::new(0.0, 0.0, w, h),
            [0.0, 0.0, w, h],
            1.0,
            1.0,
        )
        .unwrap()
    }

    /// Where scene point `p` is on the screen.
    fn at(&self, p: Vec3) -> [f32; 2] {
        let f = self.seen();
        f.screen(f.view(p))
    }

    /// The gizmo's size in scene units at `p`.
    fn size(&self, p: Vec3) -> f32 {
        let f = self.seen();
        self.gizmo.size / f.px_per_unit(f.view(p)[2])
    }

    fn to(&mut self, at: [f32; 2], down: bool) -> Edit<()> {
        self.input = GizmoInput {
            pressed_at: None,
            released_at: None,
            ..self.input.at(at).down(down)
        };
        self.frame()
    }

    /// Hovers `from`, presses it and drags to `to`, the button still down.
    fn drag(&mut self, from: [f32; 2], to: [f32; 2]) -> Edit<()> {
        assert_eq!(self.to(from, false).phase, Phase::Hovered);
        assert_eq!(self.to(from, true).phase, Phase::Began);
        let mid = [0, 1].map(|i| (from[i] + to[i]) / 2.0);
        assert_eq!(self.to(mid, true).phase, Phase::Dragging);
        self.to(to, true)
    }
}

#[track_caller]
fn near(a: Vec3, b: Vec3) {
    assert!(len(sub(a, b)) < 0.01, "{a:?} isn't {b:?}");
}

fn with(tool: Tool) -> TransformGizmo {
    TransformGizmo {
        tool,
        ..TransformGizmo::default()
    }
}

use super::super::len;

#[test]
fn an_arrow_dragged_moves_its_item_along_its_axis_under_the_pointer() {
    for (k, axis) in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
        .into_iter()
        .enumerate()
    {
        let start = Transform::translate([0.5, 0.2, -0.4]);
        let mut rig = Rig::new(with(Tool::Move), &[start]);
        let grip = add(start.translate, scale(axis, 0.7 * rig.size(start.translate)));
        let edit = rig.drag(rig.at(grip), rig.at(add(grip, scale(axis, 1.5))));
        assert!(edit.changed && edit.dragging(), "axis {k}");
        near(rig.items[0].translate, add(start.translate, scale(axis, 1.5)));
        let end = rig.to(rig.input.at.unwrap(), false);
        assert_eq!(end.phase, Phase::Ended);
        assert_eq!(rig.gizmos.before(), [start]);
        assert!(!rig.gizmos.busy());
    }
}

/// A move gizmo on an item at the origin, where on the screen its x arrow is held, and where that is with the item
/// `x` along.
fn arrow(x: f32) -> (Rig, [f32; 2], [f32; 2]) {
    let rig = Rig::new(with(Tool::Move), &[Transform::IDENTITY]);
    let grip = 0.7 * rig.size([0.0; 3]);
    let (a, b) = (rig.at([grip, 0.0, 0.0]), rig.at([grip + x, 0.0, 0.0]));
    (rig, a, b)
}

/// Far from every handle.
const AWAY: [f32; 2] = [20.0, 20.0];

#[test]
fn a_drag_ends_where_it_was_let_go_though_the_pointer_went_on() {
    let (mut rig, a, b) = arrow(1.5);
    let _ = rig.drag(a, a.map(|v| v + 4.0));
    rig.input = rig.input.at(AWAY).down(false).released_at(b);
    let end = rig.frame();
    assert!(end.phase == Phase::Ended && end.changed && !rig.gizmos.busy());
    near(rig.items[0].translate, [1.5, 0.0, 0.0]);
    assert_eq!(rig.to(AWAY, false).phase, Phase::Idle);
    near(rig.items[0].translate, [1.5, 0.0, 0.0]);
}

#[test]
fn a_handle_is_taken_where_the_button_went_down_though_the_pointer_went_on() {
    let (mut rig, a, b) = arrow(1.5);
    assert_eq!(rig.to(a, false).phase, Phase::Hovered);
    rig.input = rig.input.at(b).down(true).pressed_at(a);
    assert_eq!(rig.frame().phase, Phase::Began);
    near(rig.items[0].translate, [0.0; 3]);
    assert_eq!(rig.to(b, true).phase, Phase::Dragging);
    near(rig.items[0].translate, [1.5, 0.0, 0.0]);
    // Pressed on nothing, a pointer that's then dragged over a handle doesn't take it.
    let (mut rig, a, _) = arrow(1.5);
    assert_eq!(rig.to(AWAY, false).phase, Phase::Idle);
    rig.input = rig.input.at(a).down(true).pressed_at(AWAY);
    assert_eq!(rig.frame().phase, Phase::Idle);
    assert!(!rig.gizmos.busy());
}

#[test]
fn a_drag_within_one_frame_begins_in_it_and_ends_in_the_next() {
    let (mut rig, a, b) = arrow(1.5);
    assert_eq!(rig.to(a, false).phase, Phase::Hovered);
    rig.input = rig.input.at(AWAY).down(false).pressed_at(a).released_at(b);
    assert_eq!(rig.frame().phase, Phase::Began);
    assert!(rig.gizmos.busy());
    let end = rig.to(AWAY, false);
    assert!(end.phase == Phase::Ended && end.changed && !rig.gizmos.busy());
    near(rig.items[0].translate, [1.5, 0.0, 0.0]);
    assert_eq!(rig.gizmos.before(), [Transform::IDENTITY]);
}

#[test]
fn letting_go_and_pressing_again_within_a_frame_is_two_drags() {
    let (mut rig, a, b) = arrow(1.5);
    let _ = rig.drag(a, a.map(|v| v + 4.0));
    let mut input = rig.input.at(a).down(true).released_at(b).pressed_at(b);
    rig.input = input;
    assert_eq!(rig.frame().phase, Phase::Ended);
    near(rig.items[0].translate, [1.5, 0.0, 0.0]);
    assert_eq!(rig.to(a, true).phase, Phase::Began);
    near(rig.gizmos.before()[0].translate, [1.5, 0.0, 0.0]);
    assert_eq!(rig.to(a, true).phase, Phase::Dragging);
    near(rig.items[0].translate, [0.0; 3]);
    // Pressed again on nothing, the second takes no handle, and what the first dragged stays.
    input = rig.input.at(AWAY).down(true).released_at(b).pressed_at(AWAY);
    rig.input = input;
    assert_eq!(rig.frame().phase, Phase::Ended);
    assert_eq!(rig.to(a, true).phase, Phase::Idle);
    near(rig.items[0].translate, [1.5, 0.0, 0.0]);
}

#[test]
fn one_items_edit_is_an_undo_step_only_when_it_changed() {
    let mut gizmos = Gizmos::default();
    let mut item = Transform::IDENTITY;
    let camera = Camera::orbit([0.0; 3], 35.0, 30.0, 12.0);
    let mut view = View3d::new(camera);
    let rig = Rig::new(with(Tool::Move), &[item]);
    let (a, b) = (rig.at([0.8, 0.0, 0.0]), rig.at([2.8, 0.0, 0.0]));
    let mut step = |at, down| {
        let mut edit = Edit::default();
        let input = GizmoInput::new(camera, SIZE).at(at).down(down);
        view.record(|d| edit = gizmos.frame(d, &input).transform(1, &mut item, &with(Tool::Move)));
        edit.finished(item)
    };
    // A click moves nothing, so there's nothing to undo.
    for down in [false, true, false] {
        assert_eq!(step(a, down), None);
    }
    for (at, down) in [(a, true), (b, true)] {
        assert_eq!(step(at, down), None);
    }
    assert_eq!(step(b, false), Some(Transform::IDENTITY));
    assert_eq!(step(b, false), None);
    near(item.translate, [2.0, 0.0, 0.0]);
}

#[test]
fn a_square_moves_on_its_plane() {
    let mut rig = Rig::new(with(Tool::Move), &[Transform::IDENTITY]);
    let m = 0.4 * rig.size([0.0; 3]);
    // The ground's, whose normal is y.
    let edit = rig.drag(rig.at([m, 0.0, m]), rig.at([m + 2.0, 0.0, m - 1.0]));
    assert!(edit.changed);
    near(rig.items[0].translate, [2.0, 0.0, -1.0]);
}

#[test]
fn from_straight_above_or_in_front_handles_move_and_turn_an_item_under_the_pointer() {
    // An editor's top, front and side views, and one from a corner.
    let looks = [[0.0, 90.0], [0.0, 0.0], [90.0, 0.0], [30.0, 40.0]];
    for ([yaw, pitch], normal) in looks.into_iter().zip([1, 2, 0, 1]) {
        let camera = Camera::orbit([3.0, 0.0, 0.0], yaw, pitch, 80.0).orthographic(20.0);
        let start = Transform::translate([1.0, 2.0, 3.0]);
        let (a, b) = ((normal + 1) % 3, (normal + 2) % 3);
        let axis = |k: usize| std::array::from_fn(|i| f32::from(u8::from(i == k)));
        let from = start.translate;
        // Along an arrow across the view, then on the square facing it.
        let mut rig = Rig::through(camera, with(Tool::Move), &[start]);
        let grip = add(from, scale(axis(a), 0.7 * rig.size(from)));
        assert!(rig.drag(rig.at(grip), rig.at(add(grip, scale(axis(a), 4.0)))).changed);
        near(rig.items[0].translate, add(from, scale(axis(a), 4.0)));
        let mut rig = Rig::through(camera, with(Tool::Move), &[start]);
        let grip = add(from, scale(add(axis(a), axis(b)), 0.4 * rig.size(from)));
        let way = add(scale(axis(a), -3.0), scale(axis(b), 2.0));
        assert!(rig.drag(rig.at(grip), rig.at(add(grip, way))).changed);
        near(rig.items[0].translate, add(from, way));
        // A quarter turn of the ring facing it.
        let mut rig = Rig::through(camera, with(Tool::Rotate), &[start]);
        let r = rig.size(from);
        let on = |deg: f32| {
            let (s, c) = deg.to_radians().sin_cos();
            add(from, add(scale(axis(a), r * c), scale(axis(b), r * s)))
        };
        let mut deg = if pitch == 40.0 { -20.0 } else { 20.0 };
        let end = deg + 90.0;
        assert_eq!(rig.to(rig.at(on(deg)), false).phase, Phase::Hovered);
        let _ = rig.to(rig.at(on(deg)), true);
        while deg < end {
            deg += 10.0;
            let _ = rig.to(rig.at(on(deg)), true);
        }
        let want = Transform::IDENTITY.rotate(axis(normal), 90.0).rotate;
        let same: f32 = (0..4).map(|i| rig.items[0].rotate[i] * want[i]).sum();
        assert!(same.abs() > 0.9999, "{:?} isn't {want:?}", rig.items[0].rotate);
    }
}

#[test]
fn a_ring_turns_its_item_with_the_pointer_and_on_past_a_whole_turn() {
    let mut rig = Rig::new(with(Tool::Rotate), &[Transform::IDENTITY]);
    let r = rig.size([0.0; 3]);
    let on = |deg: f32| {
        let (s, c) = deg.to_radians().sin_cos();
        [r * c, 0.0, -r * s]
    };
    // Round y, from the side toward the eye.
    let from = -40.0;
    assert_eq!(rig.to(rig.at(on(from)), false).phase, Phase::Hovered);
    let _ = rig.to(rig.at(on(from)), true);
    let mut deg = from;
    while deg < from + 360.0 + 90.0 {
        deg += 10.0;
        let _ = rig.to(rig.at(on(deg)), true);
    }
    let want = Transform::IDENTITY.rotate([0.0, 1.0, 0.0], 90.0).rotate;
    let same: f32 = (0..4).map(|i| rig.items[0].rotate[i] * want[i]).sum();
    assert!(same.abs() > 0.9999, "{:?} isn't {want:?}", rig.items[0].rotate);
    let grab = rig.gizmos.grab.as_ref().unwrap().start.as_ref().unwrap();
    assert!(
        (grab.amount[0].to_degrees() - 450.0).abs() < 1.0,
        "{}",
        grab.amount[0].to_degrees()
    );
}

#[test]
fn a_box_scales_along_the_items_own_axis() {
    let start = Transform::IDENTITY.rotate([0.0, 1.0, 0.0], 90.0);
    let mut rig = Rig::new(with(Tool::Scale), &[start]);
    // Its own x points down -z.
    let s = 0.95 * rig.size([0.0; 3]);
    let _ = rig.drag(rig.at([0.0, 0.0, -s]), rig.at([0.0, 0.0, -2.0 * s]));
    near(rig.items[0].scale, [2.0, 1.0, 1.0]);
    assert_eq!(rig.items[0].translate, [0.0; 3]);
}

#[test]
fn several_turn_and_scale_about_their_middle_or_each_its_own() {
    let items = [
        Transform::translate([-1.0, 0.0, 0.0]),
        Transform::translate([1.0, 0.0, 0.0]),
    ];
    for (pivot, x) in [(Pivot::Middle, 2.0), (Pivot::Own, 1.0)] {
        let mut rig = Rig::new(
            TransformGizmo {
                pivot,
                ..with(Tool::Scale)
            },
            &items,
        );
        let at = rig.at([0.0; 3]);
        // The box in the middle, dragged the gizmo's size to the right: twice as big.
        let _ = rig.drag(at, [at[0] + rig.gizmo.size, at[1]]);
        near(rig.items[1].translate, [x, 0.0, 0.0]);
        near(rig.items[0].translate, [-x, 0.0, 0.0]);
        near(rig.items[0].scale, [2.0; 3]);
    }
}

#[test]
fn steps_hold_a_move_to_the_distance_or_the_grid() {
    for (step, want) in [(Step::By(0.5), 1.8), (Step::Grid(0.5), 2.0)] {
        let mut gizmo = with(Tool::Move);
        gizmo.steps.moved = step;
        let mut rig = Rig::new(gizmo, &[Transform::translate([0.3, 0.0, 0.0])]);
        rig.input.step_key = true;
        let grip = 0.3 + 0.7 * rig.size([0.3, 0.0, 0.0]);
        let _ = rig.drag(rig.at([grip, 0.0, 0.0]), rig.at([grip + 1.6, 0.0, 0.0]));
        near(rig.items[0].translate, [want, 0.0, 0.0]);
        // Without the key it goes just where the pointer is.
        rig.input.step_key = false;
        let _ = rig.frame();
        near(rig.items[0].translate, [1.9, 0.0, 0.0]);
    }
}

#[test]
fn a_drag_called_off_puts_everything_back() {
    let start = Transform::translate([0.1, 0.2, 0.3]);
    let mut rig = Rig::new(with(Tool::Move), &[start]);
    let g = add(start.translate, [0.7 * rig.size(start.translate), 0.0, 0.0]);
    let _ = rig.drag(rig.at(g), rig.at(add(g, [2.0, 0.0, 0.0])));
    assert_ne!(rig.items[0], start);
    assert!(rig.gizmos.cancel());
    let edit = rig.frame();
    assert_eq!((edit.phase, edit.changed), (Phase::Cancelled, true));
    assert_eq!(rig.items[0], start);
    // The button is still down: it takes nothing till it's pressed again.
    let edit = rig.to(rig.at(g), true);
    assert_eq!((edit.phase, edit.changed), (Phase::Idle, false));
    assert!(!rig.gizmos.cancel());
}

#[test]
fn a_press_beside_the_gizmo_is_the_scenes() {
    let mut rig = Rig::new(with(Tool::All), &[Transform::IDENTITY]);
    assert_eq!(rig.to([20.0, 20.0], false).phase, Phase::Idle);
    assert_eq!(rig.to([20.0, 20.0], true).phase, Phase::Idle);
    // Dragged onto it from there, it isn't taken either.
    assert_eq!(rig.to(rig.at([0.0; 3]), true).phase, Phase::Idle);
    assert!(!rig.gizmos.busy());
}

#[test]
fn every_drag_leaves_a_transform_that_can_be_drawn() {
    // Every handle of every tool, pressed wherever the pointer can and flung about, past the horizon too.
    let odd = Transform::translate([0.3, 0.0, 0.2])
        .rotate([1.0, 2.0, 0.5], 40.0)
        .scale3([1.0, 2.0, 0.5]);
    for tool in [Tool::Move, Tool::Rotate, Tool::Scale, Tool::All] {
        for space in [Space::World, Space::Local, Space::Turned([0.0; 4])] {
            for x in (300..500).step_by(12) {
                for y in (200..400).step_by(12) {
                    let mut rig = Rig::new(TransformGizmo { space, ..with(tool) }, &[odd]);
                    let _ = rig.to([x as f32, y as f32], false);
                    let _ = rig.to([x as f32, y as f32], true);
                    for to in [[0.0, 0.0], [800.0, 600.0], [400.0, -4000.0], [-3000.0, 300.0]] {
                        let _ = rig.to(to, true);
                        let t = rig.items[0];
                        assert!(
                            t.valid() && t.scale.iter().all(|s| *s > 0.0),
                            "{tool:?} {space:?} {x},{y} {to:?}: {t:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn a_handle_keeps_its_size_on_the_screen_at_any_distance() {
    for away in [3.0, 30.0, 3000.0] {
        let camera = Camera::orbit([0.0; 3], 35.0, 30.0, away);
        let mut rig = Rig::new(with(Tool::Move), &[Transform::IDENTITY]);
        rig.input.camera = camera;
        rig.view.camera = camera;
        let _ = rig.frame();
        let (o, tip) = (rig.at([0.0; 3]), rig.at([0.0, 1.08 * rig.size([0.0; 3]), 0.0]));
        let px = distance(o, tip);
        assert!((70.0..110.0).contains(&px), "{px} pixels at {away}");
        assert_eq!(rig.to(tip, false).phase, Phase::Hovered);
    }
}

/// A pointer over handles that `draw` draws.
struct Own<F> {
    rig: Rig,
    draw: F,
}

impl<T, F: FnMut(&mut GizmoFrame<'_, '_, '_>) -> T> Own<F> {
    fn new(draw: F) -> Own<F> {
        let mut own = Own {
            rig: Rig::new(TransformGizmo::default(), &[]),
            draw,
        };
        own.frame();
        own
    }

    fn frame(&mut self) -> T {
        let Rig {
            view, gizmos, input, ..
        } = &mut self.rig;
        let mut out = None;
        view.record(|d| out = Some((self.draw)(&mut gizmos.frame(d, input))));
        out.unwrap()
    }

    fn to(&mut self, at: [f32; 2], down: bool) -> T {
        self.rig.input = self.rig.input.at(at).down(down);
        self.frame()
    }

    /// Drags from scene point `a` to `b`, the button still down.
    fn drag(&mut self, a: Vec3, b: Vec3) -> T {
        let [a, b] = [a, b].map(|p| self.rig.at(p));
        self.to(a, false);
        self.to(a, true);
        self.to([0, 1].map(|i| (a[i] + b[i]) / 2.0), true);
        self.to(b, true)
    }
}

#[test]
fn a_handle_goes_along_its_line_or_plane_and_ends_with_what_it_had() {
    let style = HandleStyle::default();
    let (mut p, was) = ([1.0, 0.5, 0.0], [1.0, 0.5, 0.0]);
    let mut own = Own::new(|g| (g.axis(1, &mut p, [0.0, 2.0, 0.0], &style), p));
    let (edit, now) = own.drag(was, [1.0, 2.0, 0.0]);
    near(now, [1.0, 2.0, 0.0]);
    assert!(edit.dragging() && edit.changed && own.rig.gizmos.busy());
    let at = own.rig.at([1.0, 2.0, 0.0]);
    let (edit, now) = own.to(at, false);
    assert_eq!((edit.phase, edit.finished(now)), (Phase::Ended, Some(was)));
    assert!(!own.rig.gizmos.busy());

    let mut p = was;
    let mut own = Own::new(|g| (g.plane(1, &mut p, [0.0, 1.0, 0.0], &style), p));
    near(own.drag(was, [-1.0, 0.5, 2.0]).1, [-1.0, 0.5, 2.0]);

    // Across the screen, it stays under the pointer and as deep.
    let was = [3.0, 0.5, -2.0];
    let mut p = was;
    let mut own = Own::new(|g| (g.point(1, &mut p, &style), p));
    let to = [-1.0, 1.5, 2.0];
    let now = own.drag(was, to).1;
    let f = own.rig.seen();
    assert!(distance(own.rig.at(now), own.rig.at(to)) < 0.1);
    assert!((f.view(now)[2] - f.view(was)[2]).abs() < 0.01);
}

#[test]
fn a_handle_steps_by_its_own_step_or_to_a_grid() {
    for (step, to) in [(Step::By(0.5), 1.8), (Step::Grid(0.5), 2.0)] {
        let style = HandleStyle {
            step,
            when: StepsWhen::NotHeld,
            ..HandleStyle::default()
        };
        let mut p = [0.3, 0.0, 0.0];
        let mut own = Own::new(|g| (g.axis(1, &mut p, [1.0, 0.0, 0.0], &style), p));
        near(own.drag([0.3, 0.0, 0.0], [1.9, 0.0, 0.0]).1, [to, 0.0, 0.0]);
    }
}

#[test]
fn a_ring_is_turned_by_its_knob_from_the_angle_it_had() {
    let style = HandleStyle::default();
    let up = [0.0, 1.0, 0.0];
    let from = math::beside(up);
    let side = cross(up, from);
    let at = |deg: f32| {
        let (s, c) = deg.to_radians().sin_cos();
        scale(add(scale(from, c), scale(side, s)), 2.0)
    };
    let mut deg = 30.0;
    let mut own = Own::new(|g| (g.ring(1, [0.0; 3], up, 2.0, &mut deg, &style), deg));
    let (edit, now) = own.drag(at(30.0), at(100.0));
    assert!((now - 100.0).abs() < 0.2 && edit.before == 30.0, "{now}");
}

#[test]
fn a_radius_and_a_boxs_sides_follow_the_pointer_and_stop_at_nothing() {
    let style = HandleStyle::default();
    let mut r = 1.0;
    let mut own = Own::new(|g| (g.radius(1, [0.0; 3], &mut r, &style), r));
    let (edit, now) = own.drag([0.0, 1.0, 0.0], [0.0, 2.5, 0.0]);
    assert!((now - 2.5).abs() < 0.01 && edit.before == 1.0, "{now}");
    let at = own.rig.at([0.0, -3.0, 0.0]);
    assert_eq!(own.to(at, true).1, 0.0);
    // Called off, it's what it was.
    assert!(own.rig.gizmos.cancel());
    let (edit, now) = own.frame();
    assert_eq!((edit.phase, now), (Phase::Cancelled, 1.0));

    // A box twice as long as it says, on its side: the scene's y is its x.
    let place = Transform::translate([0.5, 0.0, 0.0])
        .rotate([0.0, 0.0, 1.0], 90.0)
        .scale3([2.0, 1.0, 1.0]);
    let was = [[-0.5; 3], [0.5; 3]];
    let mut b = was;
    let mut own = Own::new(|g| (g.bounds(1, &place, &mut b, &style), b));
    let (edit, now) = own.drag([0.5, 1.0, 0.0], [0.5, 2.0, 0.0]);
    near(now[1], [1.0, 0.5, 0.5]);
    assert_eq!((now[0], edit.before), (was[0], was));
    let at = own.rig.at([0.5, -3.0, 0.0]);
    assert_eq!(own.to(at, true).1[1][0], -0.5);
}

#[test]
fn a_rectangle_picks_what_is_in_it_and_leaves_handles_their_presses() {
    let style = HandleStyle::default();
    let mut p = [0.0; 3];
    let mut own = Own::new(|g| {
        let edit = g.axis(1, &mut p, [1.0, 0.0, 0.0], &style);
        (edit.phase, g.marquee(2, style.hot))
    });
    let (phase, none) = own.drag([0.0; 3], [1.0, 0.0, 0.0]);
    assert!(phase == Phase::Dragging && none.is_none());
    let (at, off) = (own.rig.at([1.0, 0.0, 0.0]), own.rig.at([2.0, 1.0, 0.0]));
    let _ = own.to(at, false);

    let _ = own.to(off, false);
    assert!(own.to(off, true).1.unwrap().click());
    let m = own.to([off[0] + 80.0, off[1] + 60.0], true).1.unwrap();
    assert!(m.phase == Phase::Dragging && !m.click());
    let mid = own.rig.seen();
    let [_, ray] = mid.ray([off[0] + 40.0, off[1] + 30.0]);
    let inside = add(mid.eye, scale(ray, 5.0));
    assert!(m.holds(inside) && !m.holds([0.0; 3]) && !m.holds(add(mid.eye, scale(ray, -5.0))));
    let put = Transform::translate(inside);
    let cube = |half: f32| [[-half; 3], [half; 3]];
    // One in it, one it's inside of, one round the camera, and one across the view.
    assert!(m.touches(cube(0.01), &put) && m.touches(cube(1.5), &put));
    // One that goes from in it to behind the camera, and the part of it behind, alone.
    let beam = Transform {
        rotate: facing(ray),
        ..put
    };
    assert!(m.touches([[-0.1, -9.0, -0.1], [0.1, 0.0, 0.1]], &beam));
    assert!(!m.touches([[-0.1, -9.0, -0.1], [0.1, -6.0, 0.1]], &beam));
    assert!(!m.touches(cube(0.1), &Transform::translate([-2.0, -1.0, 0.0])));
    assert_eq!(
        own.to([off[0] + 80.0, off[1] + 60.0], false).1.unwrap().phase,
        Phase::Ended
    );
    assert!(own.frame().1.is_none());
}

#[test]
fn a_handle_writes_its_amount_as_it_is_dragged_and_a_ring_turns_by_its_own_steps() {
    let up = [0.0, 1.0, 0.0];
    let mut engine = crate::text::TextEngine::new();
    let font = engine.choose(&["sans-serif".into()], 400, crate::style::computed::FontStyle::Normal);
    // Whether a label is drawn before a drag, during one and after it.
    let mut labels = |style: HandleStyle| {
        let (mut rig, mut p) = (Rig::new(TransformGizmo::default(), &[]), [0.0; 3]);
        let (from, to) = (rig.at([0.0; 3]), rig.at([0.0, 2.0, 0.0]));
        let steps = [(from, false), (from, true), (to, true), (to, false), (to, false)];
        steps.map(|(at, down)| {
            rig.input = rig.input.at(at).down(down);
            rig.view.shapes_mut().clear();
            let (gizmos, input) = (&mut rig.gizmos, &rig.input);
            let letters = super::super::Letters::new(&mut engine, font);
            rig.view.add_with(Some(letters), |d| {
                let _ = gizmos.frame(d, input).axis(1, &mut p, up, &style);
            });
            let flat = |s: &super::super::Shape3d| matches!(s.geometry, super::super::Geometry::Flat { .. });
            rig.view.shapes().iter().any(flat)
        })
    };
    assert_eq!(labels(HandleStyle::default()), [false, false, true, false, false]);
    let quiet = HandleStyle {
        readout: 0.0,
        ..Default::default()
    };
    assert_eq!(labels(quiet), [false; 5]);

    // `step` is for what moves.
    let style = HandleStyle {
        step: Step::Grid(7.0),
        turn_step: Step::Grid(30.0),
        when: StepsWhen::NotHeld,
        ..Default::default()
    };
    let (from, side) = (math::beside(up), cross(up, math::beside(up)));
    let at = |deg: f32| {
        let (s, c) = deg.to_radians().sin_cos();
        scale(add(scale(from, c), scale(side, s)), 2.0)
    };
    let mut deg = 0.0;
    let mut own = Own::new(|g| (g.ring(1, [0.0; 3], up, 2.0, &mut deg, &style), deg));
    assert_eq!(own.drag(at(0.0), at(50.0)).1, 60.0);
}
