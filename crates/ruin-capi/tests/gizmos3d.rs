//! Gizmos through the C boundary: hovered, dragged and let go by a pointer, and what they refuse.
#![cfg(feature = "views3d")]
#![allow(unsafe_code)]
use std::ptr::{null, null_mut};

use ruin_capi::ffi::{RUIN_CHANGE_FAILED, RUIN_CHANGED, RUIN_UNCHANGED, ruin_last_status};
use ruin_capi::{document::*, ffi::*, gizmos3d::*, input::*, models3d::*, scenes3d::*, views3d::*, volumes3d::*};

fn v(x: f32, y: f32, z: f32) -> RuinVec3 {
    RuinVec3 { x, y, z }
}

/// 200 pixels square, a scene unit 10 of them where the origin is, which is in the middle.
const CAMERA: RuinCamera = RuinCamera {
    eye: RuinVec3 {
        x: 0.0,
        y: 0.0,
        z: 10.0,
    },
    target: RuinVec3 { x: 0.0, y: 0.0, z: 0.0 },
    up: RuinVec3 { x: 0.0, y: 1.0, z: 0.0 },
    fov_deg: 90.0,
    near_plane: 0.1,
    height: 0.0,
};

fn still(at: RuinVec3) -> RuinTransform3d {
    RuinTransform3d {
        translate: at,
        rotate: [0.0; 4],
        scale: v(1.0, 1.0, 1.0),
    }
}

/// A view, its gizmos, and the pointer over it.
struct Rig {
    doc: *mut RuinDocument,
    view: RuinNode,
    gizmos: *mut RuinGizmos,
    input: RuinGizmoInput,
}

impl Rig {
    fn new() -> Rig {
        // SAFETY: the document is live.
        unsafe {
            let html =
                "<body style='margin:0'><div id='a' style='width:200px;height:200px'></div><p id='p'>x</p></body>";
            let doc = ruin_document_from_html(RuinStr::of(html));
            let view = ruin_document_element(doc, RuinStr::of("a"));
            assert_eq!(ruin_view3d_set_camera(doc, view, CAMERA), RUIN_CHANGED);
            ruin_document_update(doc, 400, 400, 1.0);
            Rig {
                doc,
                view,
                gizmos: ruin_gizmos_new(),
                input: RuinGizmoInput {
                    camera: CAMERA,
                    width: 200.0,
                    height: 200.0,
                    over: true,
                    ..Default::default()
                },
            }
        }
    }

    /// A frame with the pointer at `at`, its button `down`.
    fn frame(&mut self, at: [f32; 2], down: bool, draw: &mut dyn FnMut(*mut RuinGizmos) -> RuinEdit) -> RuinEdit {
        (self.input.x, self.input.y, self.input.down) = (at[0], at[1], down);
        // SAFETY: the handles are live, and nothing else uses them.
        unsafe {
            assert_eq!(
                ruin_gizmos_begin(self.gizmos, self.doc, self.view, &self.input),
                RUIN_OK
            );
            let edit = draw(self.gizmos);
            assert_ne!(ruin_gizmos_end(self.gizmos), RUIN_CHANGE_FAILED);
            edit
        }
    }

    /// The phases of hovering `from`, pressing it, dragging to `to` and letting go, and the last edit.
    fn drag(&mut self, from: [f32; 2], to: [f32; 2], draw: &mut dyn FnMut(*mut RuinGizmos) -> RuinEdit) -> RuinEdit {
        let _ = self.frame(from, false, draw);
        assert_eq!(self.frame(from, false, draw).phase, RUIN_EDIT_HOVERED);
        assert_eq!(self.frame(from, true, draw).phase, RUIN_EDIT_BEGAN);
        assert_eq!(self.frame(to, true, draw).phase, RUIN_EDIT_DRAGGING);
        let edit = self.frame(to, false, draw);
        assert_eq!(edit.phase, RUIN_EDIT_ENDED);
        edit
    }
}

impl Drop for Rig {
    fn drop(&mut self) {
        // SAFETY: both are live or null, and not used again.
        unsafe {
            ruin_gizmos_free(self.gizmos);
            ruin_document_free(self.doc);
        }
    }
}

fn near(a: f32, b: f32) {
    assert!((a - b).abs() < 0.02, "{a} isn't {b}");
}

fn near3(a: RuinVec3, b: RuinVec3) {
    near(a.x, b.x);
    near(a.y, b.y);
    near(a.z, b.z);
}

#[test]
fn a_gizmo_of_all_zeros_moves_transforms_and_keeps_what_they_were() {
    let mut rig = Rig::new();
    let mut items = [still(v(-2.0, 0.0, 0.0)), still(v(2.0, 0.0, 0.0))];
    let was = items;
    let gizmo = RuinTransformGizmo::default();
    // SAFETY: the values outlive the calls.
    let mut draw = |g| unsafe { ruin_gizmos_transforms(g, 7, items.as_mut_ptr(), 2, &gizmo) };
    // The x arrow goes from the middle of the two, which is the middle of the view, 90 pixels right.
    rig.drag([160.0, 100.0], [190.0, 104.0], &mut draw);
    near3(items[0].translate, v(1.0, 0.0, 0.0));
    near3(items[1].translate, v(5.0, 0.0, 0.0));
    // SAFETY: the gizmos are live, and what they return is read before the next frame.
    unsafe {
        let mut count = 0;
        let before = ruin_gizmos_before(rig.gizmos, &mut count);
        assert_eq!(count, 2);
        let before = std::slice::from_raw_parts(before, count);
        near3(before[0].translate, was[0].translate);
        near3(before[1].translate, was[1].translate);
        assert!(!ruin_gizmos_busy(rig.gizmos));
    }
}

#[test]
fn a_gizmo_says_which_is_hovered_and_a_drag_can_be_called_off() {
    let mut rig = Rig::new();
    let mut item = still(v(0.0, 0.0, 0.0));
    let at = &raw mut item;
    // SAFETY: the value outlives the calls, and is read between them.
    let mut draw = |g| unsafe { ruin_gizmos_transforms(g, 7, at, 1, null()) };
    // SAFETY: as above, and the gizmos are live.
    unsafe {
        let mut id = 1;
        assert!(!ruin_gizmos_hovered(rig.gizmos, &mut id));
        assert_eq!(id, 0);
        let _ = rig.frame([160.0, 100.0], false, &mut draw);
        let _ = rig.frame([160.0, 100.0], false, &mut draw);
        assert!(ruin_gizmos_hovered(rig.gizmos, &mut id));
        assert_eq!(id, 7);
        assert!(!ruin_gizmos_cancel(rig.gizmos), "nothing is dragged");
        let _ = rig.frame([160.0, 100.0], true, &mut draw);
        let edit = rig.frame([180.0, 100.0], true, &mut draw);
        assert_eq!((edit.phase, edit.change), (RUIN_EDIT_DRAGGING, RUIN_CHANGED));
        near3((*at).translate, v(2.0, 0.0, 0.0));
        assert!(ruin_gizmos_busy(rig.gizmos));
        // Asked for in the middle of a frame, it's the next one's.
        let edit = rig.frame([180.0, 100.0], true, &mut |g| {
            assert!(ruin_gizmos_cancel(g));
            draw(g)
        });
        assert_eq!((edit.phase, edit.change), (RUIN_EDIT_DRAGGING, RUIN_UNCHANGED));
        let edit = rig.frame([180.0, 100.0], true, &mut draw);
        assert_eq!((edit.phase, edit.change), (RUIN_EDIT_CANCELLED, RUIN_CHANGED));
        near3((*at).translate, v(0.0, 0.0, 0.0));
    }
}

#[test]
fn handles_of_the_hosts_own_change_places_angles_and_sizes() {
    let mut rig = Rig::new();
    let up = v(0.0, 1.0, 0.0);
    let toward = v(0.0, 0.0, 1.0);
    // SAFETY: the values outlive the calls.
    unsafe {
        let (mut at, mut was) = (v(1.0, 0.0, 0.0), v(9.0, 9.0, 9.0));
        rig.drag([110.0, 100.0], [110.0, 70.0], &mut |g| {
            ruin_gizmos_axis(g, 1, &mut at, up, null(), &mut was)
        });
        near3(at, v(1.0, 3.0, 0.0));
        near3(was, v(1.0, 0.0, 0.0));

        let grid = RuinHandleStyle {
            shape: RUIN_HANDLE_CUBE,
            step: 2.0,
            grid: true,
            steps_when: RUIN_STEPS_NOT_HELD,
            ..Default::default()
        };
        let mut at = v(1.0, 0.0, 0.0);
        rig.drag([110.0, 100.0], [137.0, 72.0], &mut |g| {
            ruin_gizmos_plane(g, 2, &mut at, toward, &grid, null_mut())
        });
        near3(at, v(4.0, 2.0, 0.0));

        let mut at = v(1.0, 0.0, 0.0);
        rig.drag([110.0, 100.0], [140.0, 70.0], &mut |g| {
            ruin_gizmos_point(g, 3, &mut at, null(), null_mut())
        });
        near3(at, v(4.0, 3.0, 0.0));

        let (mut radius, mut was) = (4.0, 0.0);
        rig.drag([140.0, 100.0], [160.0, 100.0], &mut |g| {
            ruin_gizmos_radius(g, 4, v(0.0, 0.0, 0.0), &mut radius, null(), &mut was)
        });
        near(radius, 6.0);
        near(was, 4.0);

        let mut bounds = [v(-3.0, -3.0, 0.0), v(3.0, 3.0, 0.0)];
        let mut was = [v(0.0, 0.0, 0.0); 2];
        rig.drag([130.0, 100.0], [150.0, 100.0], &mut |g| {
            ruin_gizmos_bounds(
                g,
                5,
                still(v(0.0, 0.0, 0.0)),
                bounds.as_mut_ptr(),
                null(),
                was.as_mut_ptr(),
            )
        });
        near3(bounds[0], v(-3.0, -3.0, 0.0));
        near3(bounds[1], v(5.0, 3.0, 0.0));
        near3(was[1], v(3.0, 3.0, 0.0));

        // A quarter turn, from the knob's place at 0 degrees, on the right.
        let (mut degrees, mut was) = (0.0, 9.0);
        let mut ring = |g| ruin_gizmos_ring(g, 6, v(0.0, 0.0, 0.0), toward, 5.0, &mut degrees, null(), &mut was);
        rig.drag([150.0, 100.0], [100.0, 50.0], &mut ring);
        near(degrees, 90.0);
        near(was, 0.0);

        // It turns by its own steps: 50 degrees is nearest 60, whatever `step` says of moves.
        let turns = RuinHandleStyle {
            step: 7.0,
            turn_step: 30.0,
            readout: -1.0,
            ..grid
        };
        let mut degrees = 0.0;
        rig.drag([150.0, 100.0], [132.1, 61.7], &mut |g| {
            ruin_gizmos_ring(g, 7, v(0.0, 0.0, 0.0), toward, 5.0, &mut degrees, &turns, null_mut())
        });
        near(degrees, 60.0);
    }
}

#[test]
fn boxes_go_by_their_corners_and_rods_by_their_ends_and_width() {
    let mut rig = Rig::new();
    // SAFETY: the values outlive the calls.
    unsafe {
        let whole = [v(-3.0, -3.0, 0.0), v(3.0, 3.0, 0.0)];
        let (mut bounds, mut was) = (whole, [v(0.0, 0.0, 0.0); 2]);
        let mut corners = |g| {
            let place = still(v(0.0, 0.0, 0.0));
            let (now, before) = (bounds.as_mut_ptr(), was.as_mut_ptr());
            ruin_gizmos_bounds_by(g, 1, place, now, RUIN_BOX_HANDLES_CORNERS, null(), before)
        };
        rig.drag([130.0, 70.0], [150.0, 60.0], &mut corners);
        near3(bounds[0], whole[0]);
        near3(bounds[1], v(5.0, 4.0, 0.0));
        assert_eq!(was, whole);

        // Its left side stays put, and so does the one across, though it grows from its middle.
        let mut bounds = whole;
        let still_left = RuinHandleStyle {
            locked: RUIN_LOCKED_X_LOW,
            ..Default::default()
        };
        let mut sides = |g| {
            let place = still(v(0.0, 0.0, 0.0));
            ruin_gizmos_bounds(g, 2, place, bounds.as_mut_ptr(), &still_left, null_mut())
        };
        rig.input.from_middle = true;
        let _ = rig.frame([70.0, 100.0], false, &mut sides);
        assert_eq!(rig.frame([70.0, 100.0], false, &mut sides).phase, RUIN_EDIT_IDLE);
        rig.drag([130.0, 100.0], [150.0, 100.0], &mut sides);
        near3(bounds[0], whole[0]);
        near3(bounds[1], v(5.0, 3.0, 0.0));
        rig.input.from_middle = false;

        let rod = RuinRod3d {
            a: v(-3.0, 0.0, 0.0),
            b: v(3.0, 0.0, 0.0),
            radius_a: 1.0,
            radius_b: 1.0,
        };
        let (mut now, mut was) = (rod, RuinRod3d::default());
        rig.drag([130.0, 100.0], [150.0, 100.0], &mut |g| {
            ruin_gizmos_cylinder(g, 3, &mut now, null(), &mut was)
        });
        near3(now.b, v(5.0, 0.0, 0.0));
        assert_eq!((now.a, was), (rod.a, rod));
        // A capsule's end is on its round cap.
        let mut now = rod;
        rig.drag([140.0, 100.0], [150.0, 100.0], &mut |g| {
            ruin_gizmos_capsule(g, 4, &mut now, null(), null_mut())
        });
        near3(now.b, v(4.0, 0.0, 0.0));
        let mut now = RuinRod3d { radius_a: 0.0, ..rod };
        rig.drag([130.0, 90.0], [130.0, 80.0], &mut |g| {
            ruin_gizmos_cut_cone(g, 5, &mut now, null(), null_mut())
        });
        near(now.radius_b, 2.0);
        assert_eq!(now.radius_a, 0.0);
    }
}

/// A perimeter volume with no handles but those of its floor.
fn floor_only() -> RuinPrismGizmo {
    RuinPrismGizmo {
        off: RUIN_PRISM_NO_WALLS | RUIN_PRISM_NO_TOP | RUIN_PRISM_NO_BOTTOM,
        ..Default::default()
    }
}

#[test]
fn a_perimeter_volume_gains_and_loses_corners_in_the_room_there_is() {
    let mut rig = Rig::new();
    let square = [
        v(-4.0, -4.0, 0.0),
        v(4.0, -4.0, 0.0),
        v(4.0, 4.0, 0.0),
        v(-4.0, 4.0, 0.0),
    ];
    let up = v(0.0, 0.0, 1.0);
    let place = still(v(0.0, 0.0, 0.0));
    let mut points = [v(0.0, 0.0, 0.0); 5];
    points[..4].copy_from_slice(&square);
    let (mut count, mut height) = (4, 1.0);
    let floor = floor_only();
    // SAFETY: `points` has room for what's said, and the values outlive the calls.
    unsafe {
        assert_eq!(ruin_gizmos_prism_before(rig.gizmos, null_mut(), null_mut()), null());
        // With no room for a fifth, an edge has nothing to press.
        let at = [120.0, 140.0];
        let mut full = |g| ruin_gizmos_prism(g, 1, place, points.as_mut_ptr(), &mut count, 4, up, &mut height, &floor);
        let _ = rig.frame(at, false, &mut full);
        assert_eq!(rig.frame(at, false, &mut full).phase, RUIN_EDIT_IDLE);
        // With room it's added, and the drag goes on once the room is taken.
        let mut roomy = |g| ruin_gizmos_prism(g, 1, place, points.as_mut_ptr(), &mut count, 5, up, &mut height, &floor);
        let _ = rig.frame(at, false, &mut roomy);
        let _ = rig.frame(at, false, &mut roomy);
        assert_eq!(rig.frame(at, true, &mut roomy).phase, RUIN_EDIT_BEGAN);
        let _ = rig.frame([120.0, 160.0], true, &mut roomy);
        assert_eq!(rig.frame([120.0, 170.0], true, &mut roomy).phase, RUIN_EDIT_DRAGGING);
        assert_eq!(rig.frame([120.0, 170.0], false, &mut roomy).phase, RUIN_EDIT_ENDED);
        assert_eq!(count, 5);
        near3(points[1], v(2.0, -7.0, 0.0));
        near3(points[2], square[1]);

        let (mut n, mut high) = (0, 0.0);
        let was = ruin_gizmos_prism_before(rig.gizmos, &mut n, &mut high);
        assert_eq!((std::slice::from_raw_parts(was, n), high), (&square[..], 1.0));

        let mut corner = 9;
        assert!(ruin_gizmos_picked_corner(rig.gizmos, 1, &mut corner));
        assert_eq!(corner, 1);
        assert!(!ruin_gizmos_picked_corner(rig.gizmos, 2, null_mut()));
        assert_eq!(ruin_gizmos_pick_corner(rig.gizmos, 1, RUIN_NO_CORNER), RUIN_OK);
        assert!(!ruin_gizmos_picked_corner(rig.gizmos, 1, null_mut()));
        assert_eq!(ruin_gizmos_pick_corner(rig.gizmos, 1, 3), RUIN_OK);
        assert!(ruin_gizmos_picked_corner(rig.gizmos, 1, &mut corner));
        assert_eq!(corner, 3);

        // Onto the corner beside it, it's gone.
        let mut roomy = |g| ruin_gizmos_prism(g, 1, place, points.as_mut_ptr(), &mut count, 5, up, &mut height, &floor);
        rig.drag([120.0, 170.0], [140.0, 140.0], &mut roomy);
        assert_eq!((count, &points[..4]), (4, &square[..]));
        assert_eq!(height, 1.0);

        assert!(!ruin_outline_crosses(points.as_ptr(), 4, up));
        points.swap(1, 2);
        assert!(ruin_outline_crosses(points.as_ptr(), 4, up));
        assert!(!ruin_outline_crosses(null(), 0, up));
        assert!(!ruin_outline_crosses(points.as_ptr(), 4, v(0.0, 0.0, 0.0)));
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
    }
}

#[test]
fn a_volume_that_cannot_be_drawn_fails_and_is_left() {
    let rig = Rig::new();
    let g = rig.gizmos;
    let up = v(0.0, 1.0, 0.0);
    let place = still(v(0.0, 0.0, 0.0));
    // SAFETY: the document and the gizmos are live, and the values outlive the calls.
    unsafe {
        let failed = |edit: RuinEdit, status: RuinStatus| {
            assert_eq!((edit.phase, edit.change), (RUIN_EDIT_IDLE, RUIN_CHANGE_FAILED));
            assert_eq!(ruin_last_status(), status);
        };
        assert_eq!(ruin_gizmos_begin(g, rig.doc, rig.view, &rig.input), RUIN_OK);
        let mut bounds = [v(-1.0, -1.0, -1.0), v(1.0, 1.0, 1.0)];
        failed(
            ruin_gizmos_bounds_by(g, 1, place, bounds.as_mut_ptr(), 3, null(), null_mut()),
            RUIN_ERROR_RANGE,
        );
        let locked = RuinHandleStyle {
            locked: RUIN_LOCKED_ALL + 1,
            ..Default::default()
        };
        let mut at = v(0.0, 0.0, 0.0);
        failed(ruin_gizmos_point(g, 1, &mut at, &locked, null_mut()), RUIN_ERROR_RANGE);
        let mut rod = RuinRod3d {
            b: up,
            radius_a: -1.0,
            ..Default::default()
        };
        failed(
            ruin_gizmos_cylinder(g, 1, &mut rod, null(), null_mut()),
            RUIN_ERROR_RANGE,
        );
        failed(
            ruin_gizmos_capsule(g, 1, null_mut(), null(), null_mut()),
            RUIN_ERROR_NULL,
        );

        let floor = [v(0.0, 0.0, 0.0), v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0)];
        let mut points = floor;
        let mut prism = |mut count: usize, capacity: usize, up: RuinVec3, mut height: f32, off: u32| {
            let gizmo = RuinPrismGizmo {
                off,
                ..Default::default()
            };
            let points = points.as_mut_ptr();
            ruin_gizmos_prism(g, 1, place, points, &mut count, capacity, up, &mut height, &gizmo)
        };
        failed(prism(2, 3, up, 1.0, 0), RUIN_ERROR_RANGE);
        failed(prism(3, 2, up, 1.0, 0), RUIN_ERROR_RANGE);
        failed(prism(3, 3, v(0.0, 0.0, 0.0), 1.0, 0), RUIN_ERROR_RANGE);
        failed(prism(3, 3, up, -1.0, 0), RUIN_ERROR_RANGE);
        failed(prism(3, 3, up, f32::NAN, 0), RUIN_ERROR_RANGE);
        failed(prism(3, 3, up, 1.0, 64), RUIN_ERROR_RANGE);
        assert_eq!(prism(3, 3, up, 1.0, 0).change, RUIN_UNCHANGED);
        assert_eq!(points, floor);
        let mut height = 1.0;
        failed(
            ruin_gizmos_prism(g, 1, place, points.as_mut_ptr(), null_mut(), 3, up, &mut height, null()),
            RUIN_ERROR_NULL,
        );
        assert_eq!(ruin_gizmos_end(g), RUIN_CHANGED);
    }
}

#[test]
fn a_marquee_picks_what_is_in_it() {
    let mut rig = Rig::new();
    let mut m = RuinMarquee::default();
    // SAFETY: the marquee outlives the calls, and the gizmos are live.
    unsafe {
        let to = &raw mut m;
        let mut draw = |g| ruin_gizmos_marquee(g, 1, 0, to);
        assert_eq!(rig.frame([110.0, 90.0], false, &mut draw).phase, RUIN_EDIT_IDLE);
        assert_eq!(rig.frame([110.0, 90.0], true, &mut draw).phase, RUIN_EDIT_BEGAN);
        assert!((*to).click);
        assert_eq!(rig.frame([150.0, 50.0], true, &mut draw).phase, RUIN_EDIT_DRAGGING);
        assert_eq!(rig.frame([150.0, 50.0], false, &mut draw).phase, RUIN_EDIT_ENDED);
        let edges = [(*to).from_x, (*to).from_y, (*to).to_x, (*to).to_y];
        assert_eq!((edges, (*to).click), ([110.0, 90.0, 150.0, 50.0], false));
        // From 1 to 5 across, and 1 to 5 up. What's in it can be asked until the next frame begins.
        assert!(ruin_gizmos_marquee_holds(rig.gizmos, v(3.0, 3.0, 0.0)));
        assert!(!ruin_gizmos_marquee_holds(rig.gizmos, v(-3.0, 3.0, 0.0)));
        let (lo, hi) = (v(-0.5, -0.5, -0.5), v(0.5, 0.5, 0.5));
        assert!(ruin_gizmos_marquee_touches(rig.gizmos, lo, hi, still(v(5.2, 3.0, 0.0))));
        assert!(!ruin_gizmos_marquee_touches(
            rig.gizmos,
            lo,
            hi,
            still(v(7.0, 3.0, 0.0))
        ));
        let _ = rig.frame([150.0, 50.0], false, &mut draw);
        assert!(!ruin_gizmos_marquee_holds(rig.gizmos, v(3.0, 3.0, 0.0)));
    }
}

#[test]
fn a_pages_own_pointer_drags_a_gizmo_among_the_hosts_shapes() {
    let rig = Rig::new();
    let mut value = v(1.0, 0.0, 0.0);
    let at: *mut RuinVec3 = &mut value;
    // SAFETY: the document and the gizmos are live, and the value outlives the calls.
    unsafe {
        let doc = rig.doc;
        let frame = || {
            let mut input = RuinGizmoInput::default();
            assert_eq!(ruin_document_gizmo_input(doc, rig.view, 1, &mut input), RUIN_OK);
            assert_eq!((input.camera, input.width, input.height), (CAMERA, 200.0, 200.0));
            assert_eq!(ruin_gizmos_begin(rig.gizmos, doc, rig.view, &input), RUIN_OK);
            assert_eq!(ruin_view3d_segment(doc, v(-1.0, 0.0, 0.0), v(1.0, 0.0, 0.0)), RUIN_OK);
            let edit = ruin_gizmos_point(rig.gizmos, 1, at, null(), null_mut());
            assert_eq!(ruin_view3d_segment(doc, v(0.0, -1.0, 0.0), v(0.0, 1.0, 0.0)), RUIN_OK);
            let changed = ruin_gizmos_end(rig.gizmos);
            ruin_document_update(doc, 400, 400, 1.0);
            (input.over, edit.phase, changed)
        };
        assert_eq!(frame(), (false, RUIN_EDIT_IDLE, RUIN_CHANGED));
        assert_eq!(
            frame(),
            (false, RUIN_EDIT_IDLE, RUIN_UNCHANGED),
            "the same frame changes nothing"
        );
        ruin_document_pointer_move(doc, 110.0, 100.0);
        assert_eq!(frame(), (true, RUIN_EDIT_HOVERED, RUIN_CHANGED));
        ruin_document_pointer_down(doc, 110.0, 100.0, 0);
        assert_eq!(frame().1, RUIN_EDIT_BEGAN);
        ruin_document_pointer_move(doc, 130.0, 100.0);
        assert_eq!(frame().1, RUIN_EDIT_DRAGGING);
        ruin_document_pointer_up(doc, 130.0, 100.0, 0);
        assert_eq!(frame().1, RUIN_EDIT_ENDED);
        near3(*at, v(3.0, 0.0, 0.0));
        // Taken and let go where the button was, though the pointer went on before the frame.
        assert_eq!(frame().1, RUIN_EDIT_HOVERED);
        ruin_document_pointer_down(doc, 130.0, 100.0, 0);
        ruin_document_pointer_move(doc, 60.0, 100.0);
        assert_eq!(frame().1, RUIN_EDIT_BEGAN);
        ruin_document_pointer_move(doc, 110.0, 100.0);
        ruin_document_pointer_up(doc, 110.0, 100.0, 0);
        ruin_document_pointer_move(doc, 20.0, 20.0);
        assert_eq!(frame().1, RUIN_EDIT_ENDED);
        near3(*at, v(1.0, 0.0, 0.0));

        let p = ruin_document_element(doc, RuinStr::of("p"));
        assert_eq!(ruin_document_gizmo_input(doc, p, 1, null_mut()), RUIN_ERROR_STATE);
        assert_eq!(
            ruin_document_gizmo_input(doc, rig.view, 99, null_mut()),
            RUIN_ERROR_RANGE
        );
    }
}

#[test]
fn what_a_gizmo_cannot_draw_fails_and_leaves_the_value() {
    let rig = Rig::new();
    let (g, doc) = (rig.gizmos, rig.doc);
    // SAFETY: the document and the gizmos are live, and the values outlive the calls.
    unsafe {
        let failed = |edit: RuinEdit, status: RuinStatus| {
            assert_eq!((edit.phase, edit.change), (RUIN_EDIT_IDLE, RUIN_CHANGE_FAILED));
            assert_eq!(ruin_last_status(), status);
        };
        let mut at = v(1.0, 0.0, 0.0);
        let mut item = still(at);
        failed(ruin_gizmos_point(g, 1, &mut at, null(), null_mut()), RUIN_ERROR_STATE);
        assert_eq!(
            (ruin_gizmos_end(g), ruin_last_status()),
            (RUIN_CHANGE_FAILED, RUIN_ERROR_STATE)
        );
        assert_eq!(ruin_gizmos_begin(g, doc, rig.view, null()), RUIN_ERROR_NULL);
        assert_eq!(ruin_gizmos_begin(g, null_mut(), rig.view, &rig.input), RUIN_ERROR_NULL);
        let p = ruin_document_element(doc, RuinStr::of("p"));
        assert_eq!(ruin_gizmos_begin(g, doc, p, &rig.input), RUIN_ERROR_STATE);

        assert_eq!(ruin_gizmos_begin(g, doc, rig.view, &rig.input), RUIN_OK);
        failed(ruin_gizmos_point(g, 1, null_mut(), null(), null_mut()), RUIN_ERROR_NULL);
        let nowhere = v(0.0, 0.0, 0.0);
        failed(
            ruin_gizmos_axis(g, 1, &mut at, nowhere, null(), null_mut()),
            RUIN_ERROR_RANGE,
        );
        let round = RuinHandleStyle {
            shape: 9,
            ..Default::default()
        };
        failed(ruin_gizmos_point(g, 1, &mut at, &round, null_mut()), RUIN_ERROR_RANGE);
        let mut degrees = 0.0;
        let up = v(0.0, 1.0, 0.0);
        failed(
            ruin_gizmos_ring(g, 1, nowhere, up, 0.0, &mut degrees, null(), null_mut()),
            RUIN_ERROR_RANGE,
        );
        let mut radius = -1.0;
        failed(
            ruin_gizmos_radius(g, 1, nowhere, &mut radius, null(), null_mut()),
            RUIN_ERROR_RANGE,
        );
        failed(ruin_gizmos_transforms(g, 1, null_mut(), 1, null()), RUIN_ERROR_NULL);
        let gizmos = [
            RuinTransformGizmo {
                tool: 9,
                ..Default::default()
            },
            RuinTransformGizmo {
                size: f32::NAN,
                ..Default::default()
            },
        ];
        for gizmo in &gizmos {
            failed(ruin_gizmos_transforms(g, 1, &mut item, 1, gizmo), RUIN_ERROR_RANGE);
        }
        item.scale.x = f32::INFINITY;
        failed(ruin_gizmos_transforms(g, 1, &mut item, 1, null()), RUIN_ERROR_RANGE);
        assert_eq!(at, v(1.0, 0.0, 0.0));
        // None of that ended the frame, and none of nothing is fine.
        let none = ruin_gizmos_transforms(g, 1, null_mut(), 0, null());
        assert_eq!((none.phase, none.change), (RUIN_EDIT_IDLE, RUIN_UNCHANGED));

        // While a model is recorded, what's drawn is the model's.
        assert_eq!(ruin_model3d_begin(doc, rig.view), RUIN_OK);
        failed(ruin_gizmos_point(g, 1, &mut at, null(), null_mut()), RUIN_ERROR_STATE);
        ruin_model3d_free(ruin_model3d_end(doc));
        assert_eq!(
            ruin_gizmos_point(g, 1, &mut at, null(), null_mut()).change,
            RUIN_UNCHANGED
        );
        assert_eq!(ruin_gizmos_end(g), RUIN_CHANGED);
    }
}

#[test]
fn gizmos_outlive_the_document_they_drew_in() {
    let mut rig = Rig::new();
    // SAFETY: the gizmos are live, and the document isn't used once freed but through them, which tell that it's gone.
    unsafe {
        assert_eq!(ruin_gizmos_begin(rig.gizmos, rig.doc, rig.view, &rig.input), RUIN_OK);
        ruin_document_free(rig.doc);
        rig.doc = null_mut();
        let mut at = v(1.0, 0.0, 0.0);
        let edit = ruin_gizmos_point(rig.gizmos, 1, &mut at, null(), null_mut());
        assert_eq!(edit.change, RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_STATE);
        assert_eq!(
            (ruin_gizmos_end(rig.gizmos), ruin_last_status()),
            (RUIN_CHANGE_FAILED, RUIN_ERROR_STATE)
        );
        assert!(ruin_gizmos_before(rig.gizmos, null_mut()).is_null());
    }
}
