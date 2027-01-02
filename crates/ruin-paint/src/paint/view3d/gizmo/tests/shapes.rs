//! The handles of boxes, rods and perimeter volumes, and what's locked.

use ruin_css::{Change, SetError};

use super::super::super::model::turn_round;
use super::rare::{about, held};
use super::*;

const IDLE: Phase = Phase::Idle;

#[test]
fn a_boxs_corner_moves_two_sides_and_stops_at_the_ones_across() {
    let style = HandleStyle::default();
    let was = [[-1.0; 3], [1.0; 3]];
    let place = Transform::translate([0.2, 0.0, 0.0]).scale(2.0);
    let shown = |handles, style: HandleStyle| held(was, move |g, b| g.bounds_by(1, &place, b, handles, &style));
    // Seen from in front and above, z is what the plane faces, so x and y are what's dragged.
    let corner = [2.2, 2.0, 2.0];
    let mut own = shown(BoxHandles::Corners, style);
    let (edit, now) = own.drag(corner, [3.2, 2.6, 2.0]);
    near(now[1], [1.5, 1.3, 1.0]);
    assert_eq!((now[0], now[1][2], edit.before), (was[0], 1.0, was));
    let at = own.rig.at([-6.0, -6.0, 2.0]);
    assert_eq!(own.to(at, true).1[1], [-1.0, -1.0, 1.0]);
    // It has none on its sides, unless they're asked for, and those have none on its corners.
    let side = own.rig.at([2.2, 0.0, 0.0]);
    let mut own = shown(BoxHandles::Corners, style);
    assert_eq!(own.to(side, false).0.phase, IDLE);
    let mut own = shown(BoxHandles::All, style);
    assert_eq!(own.to(side, false).0.phase, Phase::Hovered);
    let at = own.rig.at(corner);
    assert_eq!(own.to(at, false).0.phase, Phase::Hovered);
    let mut own = shown(BoxHandles::Sides, style);
    assert_eq!(own.to(at, false).0.phase, IDLE);

    // With x locked it's y and z, and with y too it's z alone.
    let locked = |locked| HandleStyle { locked, ..style };
    let mut own = shown(BoxHandles::Corners, locked(Locked::X));
    let now = own.drag(corner, [2.2, 3.0, 2.8]).1;
    near(now[1], [1.0, 1.5, 1.4]);
    let mut own = shown(BoxHandles::Corners, locked(Locked::X | Locked::Y_HIGH));
    near(own.drag(corner, [2.2, 2.0, 3.0]).1[1], [1.0, 1.0, 1.5]);
    // On a grid, the side it doesn't move isn't put on it either.
    let grid = HandleStyle {
        step: Step::Grid(0.4),
        when: StepsWhen::NotHeld,
        ..style
    };
    let now = shown(BoxHandles::Corners, grid).drag(corner, [3.2, 2.6, 2.0]).1;
    near(now[1], [1.6, 1.2, 1.0]);
}

#[test]
fn a_side_dragged_from_the_middle_takes_the_one_across_with_it_unless_thats_locked() {
    let was = [[-1.0; 3], [1.0; 3]];
    let place = Transform::IDENTITY;
    let shown = |locked| {
        let style = HandleStyle {
            locked,
            ..HandleStyle::default()
        };
        let mut own = held(was, move |g, b| g.bounds_by(1, &place, b, BoxHandles::All, &style));
        own.rig.input.from_middle = true;
        own
    };
    let mut own = shown(Locked::NONE);
    let now = own.drag([1.0, 0.0, 0.0], [1.5, 0.0, 0.0]).1;
    near(now[0], [-1.5, -1.0, -1.0]);
    near(now[1], [1.5, 1.0, 1.0]);
    // They stop at each other, in the middle.
    let at = own.rig.at([-3.0, 0.0, 0.0]);
    let now = own.to(at, true).1;
    assert_eq!([now[0][0], now[1][0]], [0.0, 0.0]);
    let now = shown(Locked::NONE).drag([1.0; 3], [1.5, 1.25, 1.0]).1;
    near(now[0], [-1.5, -1.25, -1.0]);
    near(now[1], [1.5, 1.25, 1.0]);

    let mut own = shown(Locked::Y_LOW);
    let now = own.drag([0.0, 1.0, 0.0], [0.0, 2.0, 0.0]).1;
    assert_eq!(now[0], was[0]);
    near(now[1], [1.0, 2.0, 1.0]);
    let mut own = shown(Locked::Y_LOW);
    let floor = own.rig.at([0.0, -1.0, 0.0]);
    assert_eq!(own.to(floor, false).0.phase, IDLE);
}

#[test]
fn a_locked_axis_keeps_a_point_where_it_is_along_it_and_takes_a_gizmos_handles() {
    let locked = |locked| HandleStyle {
        locked,
        ..HandleStyle::default()
    };
    let up = [0.0, 1.0, 0.0];
    let ground = |style: HandleStyle| held([0.0; 3], move |g, p| g.plane(1, p, up, &style));
    let now = ground(locked(Locked::X)).drag([0.0; 3], [1.0, 0.0, 1.0]).1;
    assert_eq!([now[0], now[1]], [0.0, 0.0]);
    about(now[2], 1.0);
    // Locked upright, a point on the ground goes everywhere there.
    near(
        ground(locked(Locked::Y)).drag([0.0; 3], [1.0, 0.0, 1.0]).1,
        [1.0, 0.0, 1.0],
    );
    let mut own = ground(locked(Locked::X | Locked::Z));
    let at = own.rig.at([0.0; 3]);
    assert_eq!(own.to(at, false).0.phase, IDLE);

    let point = |style: HandleStyle| held([0.0; 3], move |g, p| g.point(1, p, &style));
    near(
        point(locked(Locked::Y)).drag([0.0; 3], [1.0, 0.0, 1.0]).1,
        [1.0, 0.0, 1.0],
    );
    let rod = Locked::all_but(Locked::Y);
    near(point(locked(rod)).drag([0.0; 3], [0.0, 1.0, 0.0]).1, up);
    assert_eq!(point(locked(Locked::ALL)).to(at, false).0.phase, IDLE);

    // One side of a ball.
    let mut own = held(1.0, |g, r| g.radius(1, [0.0; 3], r, &locked(Locked::X_HIGH)));
    let [high, low] = [1.0, -1.0].map(|x| own.rig.at([x, 0.0, 0.0]));
    assert_eq!(own.to(high, false).0.phase, IDLE);
    assert_eq!(own.to(low, false).0.phase, Phase::Hovered);

    let gizmo = TransformGizmo {
        locked: Locked::X,
        ..with(Tool::Move)
    };
    let mut rig = Rig::new(gizmo, &[Transform::IDENTITY]);
    let grip = 0.7 * rig.size([0.0; 3]);
    let [x, y] = [[grip, 0.0, 0.0], [0.0, grip, 0.0]].map(|p| rig.at(p));
    let phases = [x, y].map(|at| {
        let _ = rig.to(at, false);
        rig.to(at, false).phase
    });
    assert_eq!(phases, [IDLE, Phase::Hovered]);
    // The middle, which goes every way, isn't there: another handle that starts there may be.
    let to = rig.at([1.0; 3]);
    let _ = rig.drag(rig.at([0.0; 3]), to);
    let _ = rig.to(to, false);
    let now = rig.items[0].translate;
    assert!(now[0] == 0.0 && now != [0.0; 3], "{now:?}");
    rig.items[0] = Transform::IDENTITY;
    // An axis locked while it's dragged lets go of it.
    rig.gizmo.locked = Locked::NONE;
    let _ = rig.frame();
    let to = rig.at([grip + 1.0, 0.0, 0.0]);
    assert!(rig.drag(x, to).changed);
    rig.gizmo.locked = Locked::X;
    let left = rig.items[0];
    assert_eq!(rig.to(x, true).phase, IDLE);
    assert!(!rig.gizmos.busy() && rig.items[0] == left);
}

#[test]
fn a_rods_ends_and_width_are_dragged() {
    let style = HandleStyle::default();
    let was = Rod::new([0.0, -1.0, 0.0], [0.0, 1.0, 0.0], 0.5);
    let mut own = held(was, |g, r| g.cylinder(1, r, &style));
    let (edit, now) = own.drag([0.0, 1.0, 0.0], [0.0, 2.0, 0.0]);
    near(now.b, [0.0, 2.0, 0.0]);
    assert_eq!((now.a, now.radii, edit.before), (was.a, was.radii, was));
    // Down past its other end, it's all but nothing, and can be pulled up again.
    let at = own.rig.at([0.0, -4.0, 0.0]);
    let long = own.to(at, true).1.b[1] + 1.0;
    assert!(long > 0.0 && long < 0.05, "{long}");

    for side in [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]] {
        let mut own = held(was, |g, r| g.cylinder(1, r, &style));
        let now = own.drag(scale(side, 0.5), scale(side, 1.2)).1;
        about(now.radii[0], 1.2);
        assert_eq!((now.radii[0], now.a, now.b), (now.radii[1], was.a, was.b));
    }

    let mut own = held(was, |g, r| g.capsule(1, r, &style));
    near(own.drag([0.0, 1.5, 0.0], [0.0, 2.5, 0.0]).1.b, [0.0, 2.0, 0.0]);
    let mut own = held(was, |g, r| g.cylinder(1, r, &style));
    own.rig.input.from_middle = true;
    let now = own.drag([0.0, 1.0, 0.0], [0.0, 2.0, 0.0]).1;
    near(now.a, [0.0, -2.0, 0.0]);
    near(now.b, [0.0, 2.0, 0.0]);

    // Its foot stays, and it's as wide.
    let foot = HandleStyle {
        locked: Locked::all_but(Locked::Y_HIGH),
        ..style
    };
    let mut own = held(was, |g, r| g.cylinder(1, r, &foot));
    own.rig.input.from_middle = true;
    let [low, round] = [was.a, [0.5, 0.0, 0.0]].map(|p| own.rig.at(p));
    assert_eq!([low, round].map(|at| own.to(at, false).0.phase), [IDLE; 2]);
    assert_eq!(own.drag([0.0, 1.0, 0.0], [0.0, 2.0, 0.0]).1.a, was.a);
}

#[test]
fn a_cone_keeps_its_tip_and_a_cut_off_one_has_two_ends_to_widen() {
    let style = HandleStyle::default();
    let was = Rod::cone([0.0, 1.0, 0.0], [0.0, -1.0, 0.0], 1.0);
    let mut own = held(was, |g, r| g.cut_cone(1, r, &style));
    let now = own.drag([1.0, -1.0, 0.0], [1.5, -1.0, 0.0]).1;
    about(now.radii[1], 1.5);
    assert_eq!(now.radii[0], 0.0);
    let was = Rod {
        radii: [0.6, 1.0],
        ..was
    };
    let mut own = held(was, |g, r| g.cut_cone(1, r, &style));
    let now = own.drag([0.6, 1.0, 0.0], [0.9, 1.0, 0.0]).1;
    about(now.radii[0], 0.9);
    assert_eq!(now.radii[1], 1.0);
}

/// Four units square and one and a half high, its corners counterclockwise seen from above but for the way z goes.
fn zone() -> Prism {
    Prism::new(
        [[-2.0, 0.0, -2.0], [2.0, 0.0, -2.0], [2.0, 0.0, 2.0], [-2.0, 0.0, 2.0]],
        1.5,
    )
}

/// `was` with the handles of `gizmo`.
fn prism(
    was: &Prism,
    gizmo: PrismGizmo,
) -> Own<impl FnMut(&mut GizmoFrame<'_, '_, '_>) -> (Edit<Prism>, Prism) + use<>> {
    held(was.clone(), move |g, p| g.prism(1, &Transform::IDENTITY, p, &gizmo))
}

#[test]
fn a_perimeters_corner_goes_along_the_floor_and_is_picked() {
    let was = zone();
    let mut own = prism(&was, PrismGizmo::default());
    let (edit, now) = own.drag([2.0, 0.0, 2.0], [3.0, 0.0, 2.5]);
    near(now.points[2], [3.0, 0.0, 2.5]);
    assert_eq!((now.points.len(), now.height, &edit.before), (4, 1.5, &was));
    assert_eq!((now.points[1], now.points[3]), (was.points[1], was.points[3]));
    assert_eq!(own.rig.gizmos.picked_corner(1), Some(2));
    let at = own.rig.at([3.0, 0.0, 2.5]);
    let (edit, now) = own.to(at, false);
    assert_eq!(edit.finished(now), Some(was.clone()));
    assert_eq!(own.rig.gizmos.before_prism(), Some(&was));
    // It stays picked until a press somewhere else, here on nothing.
    let _ = own.to(AWAY, false);
    assert_eq!(own.rig.gizmos.picked_corner(1), Some(2));
    let _ = own.to(AWAY, true);
    assert_eq!(own.rig.gizmos.picked_corner(1), None);

    // Called off, it's back.
    let mut own = prism(&was, PrismGizmo::default());
    let _ = own.drag([2.0, 0.0, 2.0], [3.0, 0.0, 2.5]);
    assert!(own.rig.gizmos.cancel());
    let (edit, now) = own.frame();
    assert_eq!((edit.phase, now), (Phase::Cancelled, was));
}

#[test]
fn a_drag_from_an_edge_puts_a_corner_there_and_one_onto_the_next_takes_it_out() {
    let was = zone();
    let mut own = prism(&was, PrismGizmo::default());
    // A press alone adds nothing.
    let edge = own.rig.at([0.8, 0.0, 2.0]);
    let _ = own.to(edge, false);
    let _ = own.to(edge, true);
    assert_eq!(own.to(edge, true).1, was);
    assert_eq!(own.to(edge, false).1, was);

    let now = own.drag([0.8, 0.0, 2.0], [0.8, 0.0, 3.0]).1;
    assert_eq!(now.points.len(), 5);
    near(now.points[3], [0.8, 0.0, 3.0]);
    assert_eq!((now.points[2], now.points[4]), (was.points[2], was.points[3]));
    assert_eq!(own.rig.gizmos.picked_corner(1), Some(3));
    // Onto the one beside it and off again, before it's let go.
    let [onto, off] = [was.points[2], [1.0, 0.0, 3.0]].map(|p| own.rig.at(p));
    assert_eq!(own.to(onto, true).1, was);
    assert_eq!(own.rig.gizmos.picked_corner(1), None);
    assert_eq!(own.to(off, true).1.points.len(), 5);
    let _ = own.to(off, false);
    // It's a corner like the others now.
    assert_eq!(own.to(off, false).0.phase, Phase::Hovered);
    let now = own.drag([1.0, 0.0, 3.0], was.points[2]).1;
    assert_eq!(now, was);
    let _ = own.to(onto, false);

    // Down to three, and no fewer.
    let now = own.drag(was.points[2], was.points[1]).1;
    assert_eq!(now.points, [was.points[0], was.points[1], was.points[3]]);
    let at = own.rig.at(was.points[1]);
    let _ = own.to(at, false);
    let now = own.drag(was.points[1], was.points[0]).1;
    assert_eq!(now.points.len(), 3);
}

#[test]
fn a_perimeters_top_bottom_and_walls_move() {
    let was = zone();
    let own = || prism(&was, PrismGizmo::default());
    let now = own().drag([0.0, 1.6, 0.0], [0.0, 2.6, 0.0]).1;
    about(now.height, 2.5);
    assert_eq!(now.points, was.points);
    let mut down = own();
    let now = down.drag([0.0, -0.1, 0.0], [0.0, -1.1, 0.0]).1;
    about(now.height, 2.5);
    near(now.points[2], [2.0, -1.0, 2.0]);
    // Up to its top, where it's flat.
    let at = down.rig.at([0.0, 4.0, 0.0]);
    let now = down.to(at, true).1;
    assert_eq!(now.height, 0.0);
    near(now.points[2], [2.0, 1.5, 2.0]);
    let mut both = own();
    both.rig.input.from_middle = true;
    let now = both.drag([0.0, 1.6, 0.0], [0.0, 2.1, 0.0]).1;
    about(now.height, 2.5);
    near(now.points[2], [2.0, -0.5, 2.0]);

    // A wall goes out the same way whichever way round the corners go.
    let mut back = was.clone();
    back.points.reverse();
    for was in [was, back] {
        let now = prism(&was, PrismGizmo::default())
            .drag([0.0, 0.75, 2.0], [0.0, 0.75, 3.0])
            .1;
        for (p, q) in now.points.iter().zip(&was.points) {
            near(*p, [q[0], 0.0, if q[2] > 0.0 { 3.0 } else { q[2] }]);
        }
    }
}

#[test]
fn a_perimeter_is_shaped_where_its_put() {
    let place = Transform {
        translate: [0.5, 0.0, 0.0],
        rotate: turn_round([0.0, 1.0, 0.0], 30.0).unwrap(),
        scale: [1.5, 1.0, 0.5],
    };
    let was = zone();
    let mut own = held(was.clone(), |g, p| g.prism(1, &place, p, &PrismGizmo::default()));
    let to = [2.4, 0.0, 3.5];
    near(own.drag(place.put(was.points[2]), place.put(to)).1.points[2], to);
}

#[test]
fn each_kind_of_a_perimeters_handles_can_be_off() {
    let was = zone();
    let all = PrismGizmo::default();
    let places = [
        [2.0, 0.0, 2.0],
        [0.0, 0.75, 2.0],
        [0.8, 0.0, 2.0],
        [0.0, 1.6, 0.0],
        [0.0, -0.1, 0.0],
    ];
    let found = |gizmo: PrismGizmo| {
        places.map(|p| {
            let mut own = prism(&was, gizmo);
            let at = own.rig.at(p);
            own.to(at, false).0.phase == Phase::Hovered
        })
    };
    assert_eq!(found(all), [true; 5]);
    // Where a corner can't be dragged, its edges can still be.
    let corners = PrismGizmo { corners: false, ..all };
    assert_eq!(found(corners)[1..], [true; 4]);
    let mut own = prism(&was, PrismGizmo { adds: false, ..corners });
    let at = own.rig.at(places[0]);
    assert_eq!(own.to(at, false).0.phase, IDLE);
    assert_eq!(
        found(PrismGizmo { walls: false, ..all }),
        [true, false, true, true, true]
    );
    assert_eq!(
        found(PrismGizmo { adds: false, ..all }),
        [true, true, false, true, true]
    );
    assert_eq!(found(PrismGizmo { top: false, ..all }), [true, true, true, false, true]);
    assert_eq!(
        found(PrismGizmo { bottom: false, ..all }),
        [true, true, true, true, false]
    );
    let locked = |locked| PrismGizmo {
        style: HandleStyle { locked, ..all.style },
        ..all
    };
    assert_eq!(found(locked(Locked::ALL)), [false; 5]);
    assert_eq!(found(locked(Locked::Y_LOW)), [true, true, true, true, false]);
    assert_eq!(found(locked(Locked::Z_HIGH)), [true, false, true, true, true]);

    let mut own = prism(&was, locked(Locked::X));
    let now = own.drag([2.0, 0.0, 2.0], [2.0, 0.0, 3.0]).1;
    assert_eq!(now.points[2][0], 2.0);
    about(now.points[2][2], 3.0);
    // Without removing, one dropped on the next stays.
    let mut own = prism(&was, PrismGizmo { removes: false, ..all });
    assert_eq!(own.drag(was.points[2], was.points[1]).1.points.len(), 4);
}

#[test]
fn an_outline_knows_when_it_crosses_itself_and_keeps_three_corners() {
    let flat = |points: &[[f32; 2]]| {
        let points: Vec<Vec3> = points.iter().map(|p| [p[0], 0.0, p[1]]).collect();
        Prism::new(points, 1.0)
    };
    let l = flat(&[[0.0, 0.0], [4.0, 0.0], [4.0, 1.0], [1.0, 1.0], [1.0, 4.0], [0.0, 4.0]]);
    assert!(!zone().crosses() && !l.crosses());
    assert!(flat(&[[0.0, 0.0], [2.0, 2.0], [2.0, 0.0], [0.0, 2.0]]).crosses());
    // A corner on another wall touches it, and one past it, or that goes through right there, crosses.
    let dent = |y: f32| flat(&[[0.0, 0.0], [4.0, 0.0], [4.0, 2.0], [2.0, y], [0.0, 2.0]]);
    assert!(!dent(0.5).crosses() && !dent(0.0).crosses() && dent(-0.5).crosses());
    assert!(flat(&[[0.0, 0.0], [4.0, 0.0], [3.0, 2.0], [2.0, 0.0], [1.0, -2.0], [0.0, -2.0]]).crosses());
    // Two corners in one place are one.
    assert!(!flat(&[[0.0, 0.0], [2.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0], [0.0, 0.0]]).crosses());

    let mut p = zone();
    assert_eq!(p.remove(4), Change::Failed(SetError::Gone));
    assert_eq!(p.remove(1), Change::Changed);
    assert_eq!(p.points, [zone().points[0], zone().points[2], zone().points[3]]);
    assert_eq!(p.remove(0), Change::Failed(SetError::Invalid));
}
