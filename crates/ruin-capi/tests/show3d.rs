//! Pictures of what can't be seen, their handles and the orbit camera, through the C boundary.
#![cfg(feature = "views3d")]
#![allow(unsafe_code)]
use std::ffi::c_void;
use std::ptr::{null, null_mut};

use ruin_capi::ffi::{RUIN_CHANGE_FAILED, RUIN_CHANGED, RUIN_UNCHANGED, ruin_last_status};
use ruin_capi::{
    cut3d::*, document::*, effect_shapes::*, ffi::*, gizmos3d::*, handles3d::*, models3d::*, orbit3d::*, scenes3d::*,
    show3d::*, solids3d::*, splines3d::*, views3d::*,
};

fn v(x: f32, y: f32, z: f32) -> RuinVec3 {
    RuinVec3 { x, y, z }
}

const UP: RuinVec3 = RuinVec3 { x: 0.0, y: 1.0, z: 0.0 };
const NONE: RuinVec3 = RuinVec3 { x: 0.0, y: 0.0, z: 0.0 };

/// Two hundred pixels square, a scene unit ten of them where the origin is, which is in the middle.
fn camera() -> RuinCamera {
    RuinCamera {
        eye: v(0.0, 0.0, 10.0),
        target: NONE,
        up: UP,
        fov_deg: 90.0,
        near_plane: 0.1,
        height: 0.0,
    }
}

fn still(at: RuinVec3) -> RuinTransform3d {
    RuinTransform3d {
        translate: at,
        rotate: [0.0; 4],
        scale: v(1.0, 1.0, 1.0),
    }
}

/// A page with a view, laid out.
struct Page {
    doc: *mut RuinDocument,
    view: RuinNode,
}

impl Page {
    fn new() -> Page {
        let html = "<body style='margin:0'><div id='a' style='width:200px;height:200px'></div><p id='p'>x</p></body>";
        // SAFETY: the document is live.
        unsafe {
            let doc = ruin_document_from_html(RuinStr::of(html));
            let view = ruin_document_element(doc, RuinStr::of("a"));
            assert_eq!(ruin_view3d_set_camera(doc, view, camera()), RUIN_CHANGED);
            ruin_document_update(doc, 400, 400, 1.0);
            Page { doc, view }
        }
    }

    /// Draws the view with `draw`, in a stroke, a fill and the pick id 7, and whether that changed it.
    fn draw(&self, draw: impl FnOnce(*mut RuinDocument)) -> RuinChange {
        // SAFETY: the document is live, and nothing else uses it.
        unsafe {
            assert_eq!(ruin_view3d_begin(self.doc, self.view), RUIN_OK);
            let style = RuinStyle3d {
                fill_on: true,
                fill: 0xff80_8080,
                stroke_on: true,
                stroke: 0xffff_ffff,
                width: RuinLength3d {
                    value: 2.0,
                    unit: RUIN_LENGTH3D_PX,
                },
                pick: 7,
                ..Default::default()
            };
            assert_eq!(ruin_view3d_style(self.doc, style), RUIN_OK);
            draw(self.doc);
            ruin_view3d_end(self.doc)
        }
    }
}

impl Drop for Page {
    fn drop(&mut self) {
        // SAFETY: it's live, and not used again.
        unsafe { ruin_document_free(self.doc) }
    }
}

fn near(a: f32, b: f32) {
    assert!((a - b).abs() < 0.02, "{a} isn't {b}");
}

fn heat() -> RuinColorScale {
    RuinColorScale {
        from: 0.0,
        to: 10.0,
        ..Default::default()
    }
}

fn knots() -> [RuinKnot3d; 3] {
    [v(-4.0, 0.0, 0.0), NONE, v(4.0, 0.0, 0.0)].map(|at| RuinKnot3d {
        at,
        before: v(-1.0, 0.0, 0.0),
        after: v(1.0, 0.0, 0.0),
        tangents: RUIN_TANGENTS_MIRRORED,
    })
}

unsafe extern "C" fn how_far(at: RuinVec3, data: *mut c_void) -> f32 {
    // SAFETY: `data` is the counter the test passed, alive through the call.
    unsafe { *data.cast::<u32>() += 1 };
    (at.x * at.x + at.y * at.y).sqrt()
}

/// Each of them alone draws something the view didn't have, the same again changes nothing, and a click on it finds its id
/// somewhere in the view.
#[test]
fn each_picture_is_drawn_and_picked() {
    let page = Page::new();
    let points = [v(-3.0, -3.0, 0.0), v(3.0, -3.0, 0.0), v(0.0, 4.0, 0.0)];
    let data = RuinMeshData3d {
        points: points.as_ptr(),
        point_count: 3,
        indices: [0_u32, 1, 2].as_ptr(),
        index_count: 3,
        ..Default::default()
    };
    // SAFETY: the arrays outlive the call.
    let mesh = unsafe { ruin_mesh3d_new(&data) };
    let trail = ruin_trail3d_new(5.0);
    for i in 0..20 {
        let t = i as f32 / 10.0;
        assert_eq!(
            // SAFETY: the trail is live.
            unsafe { ruin_trail3d_add(trail, t, still(v(t * 3.0 - 3.0, 0.0, 0.0))) },
            RUIN_OK
        );
    }
    let light = RuinLightCone3d {
        at: v(0.0, 4.0, 0.0),
        way: v(0.0, -1.0, 0.0),
        range: 6.0,
        angle_deg: 50.0,
        inner_deg: 20.0,
    };
    let seen = RuinFrustum3d {
        camera: RuinCamera {
            eye: v(-4.0, 0.0, 0.0),
            ..camera()
        },
        aspect: 1.5,
        far_plane: 6.0,
        focus: 3.0,
    };
    let dial = RuinDial3d {
        center: NONE,
        axis: v(0.0, 0.0, 1.0),
        zero: v(1.0, 0.0, 0.0),
        radius: 4.0,
        start_deg: 0.0,
        turn_deg: 90.0,
    };
    let joint = RuinJoint3d {
        at: v(0.0, 3.0, 0.0),
        way: v(0.0, -1.0, 0.0),
        side: v(1.0, 0.0, 0.0),
        length: 4.0,
        swing_deg: [40.0, 20.0],
        twist_deg: [-30.0, 30.0],
    };
    let pose = RuinJointPose3d {
        way: v(0.2, -1.0, 0.0),
        twist_deg: 10.0,
    };
    let plinth = RuinCutPyramid3d {
        a: v(0.0, -4.0, 0.0),
        b: v(0.0, 4.0, 0.0),
        across: v(1.0, 0.0, 0.0),
        size_a: [6.0, 4.0],
        size_b: [3.0, 2.0],
    };
    let sees = RuinWedge3d {
        at: v(-4.0, 0.0, 0.0),
        way: v(1.0, 0.0, 0.0),
        to: 8.0,
        across_deg: 60.0,
        high_deg: 40.0,
        ..Default::default()
    };
    let bend = RuinTorus3d {
        axis: v(0.0, 0.0, 1.0),
        from: v(1.0, 0.0, 0.0),
        radius: 3.0,
        thick: 0.5,
        sweep_deg: 120.0,
        ..Default::default()
    };
    let egg = RuinTransform3d {
        scale: v(4.0, 2.0, 1.0),
        ..still(NONE)
    };
    let floor = [v(-4.0, -2.0, 2.0), v(4.0, -2.0, 2.0), v(0.0, -2.0, -3.0)];
    let cut = RuinSlice3d {
        min: v(-4.0, -4.0, -4.0),
        max: v(4.0, 4.0, 4.0),
        axis: 2,
        at: 0.0,
    };
    let (scale, knots, samples) = (
        heat(),
        knots(),
        [-3.0, 0.0, 3.0].map(|x| RuinSample3d {
            at: v(x, 0.0, 0.0),
            way: v(0.0, 5.0, 0.0),
        }),
    );
    let (joints, parents) = ([v(0.0, 3.0, 0.0), NONE, v(3.0, -2.0, 0.0)], [-1, 0, 1]);
    let text = |s| RuinStr::of(s);
    let mut asked = 0_u32;
    let data = (&raw mut asked).cast::<c_void>();
    type Draw<'a> = (&'a str, Box<dyn Fn(*mut RuinDocument) -> RuinStatus + 'a>);
    // SAFETY: the document, mesh and trail are live, and what's pointed at outlives the call.
    let all: Vec<Draw<'_>> = unsafe {
        vec![
            (
                "wire_block",
                Box::new(|d| ruin_view3d_wire_block(d, still(NONE), v(6.0, 6.0, 6.0))),
            ),
            ("wire_sphere", Box::new(|d| ruin_view3d_wire_sphere(d, NONE, 5.0))),
            ("wire_capsule", Box::new(|d| ruin_view3d_wire_capsule(d, NONE, UP, 3.0))),
            (
                "wire_cylinder",
                Box::new(|d| ruin_view3d_wire_cylinder(d, NONE, UP, 3.0)),
            ),
            (
                "wire_cone",
                Box::new(|d| ruin_view3d_wire_cone(d, v(0.0, 4.0, 0.0), NONE, 3.0)),
            ),
            (
                "wire_cut_cone",
                Box::new(|d| ruin_view3d_wire_cut_cone(d, NONE, UP, 3.0, 2.0)),
            ),
            (
                "wire_cut_pyramid",
                Box::new(|d| ruin_view3d_wire_cut_pyramid(d, plinth)),
            ),
            (
                "cut_cone",
                Box::new(|d| ruin_view3d_cut_cone(d, v(0.0, -4.0, 0.0), v(0.0, 4.0, 0.0), 3.0, 2.0)),
            ),
            ("cut_pyramid", Box::new(|d| ruin_view3d_cut_pyramid(d, plinth))),
            ("wedge", Box::new(|d| ruin_view3d_wedge(d, sees))),
            ("wire_wedge", Box::new(|d| ruin_view3d_wire_wedge(d, sees))),
            ("torus", Box::new(|d| ruin_view3d_torus(d, bend))),
            ("wire_torus", Box::new(|d| ruin_view3d_wire_torus(d, bend))),
            ("ellipsoid", Box::new(|d| ruin_view3d_ellipsoid(d, egg))),
            ("wire_ellipsoid", Box::new(|d| ruin_view3d_wire_ellipsoid(d, egg))),
            ("half_sphere", Box::new(|d| ruin_view3d_half_sphere(d, NONE, UP, 4.0))),
            (
                "wire_half_sphere",
                Box::new(|d| ruin_view3d_wire_half_sphere(d, NONE, UP, 4.0)),
            ),
            (
                "solid_arrow",
                Box::new(|d| ruin_view3d_solid_arrow(d, v(0.0, -4.0, 0.0), v(0.0, 4.0, 0.0), 0.5)),
            ),
            (
                "wire_arrow",
                Box::new(|d| ruin_view3d_wire_arrow(d, v(0.0, -4.0, 0.0), v(0.0, 4.0, 0.0), 0.5)),
            ),
            (
                "prism",
                Box::new(|d| ruin_view3d_prism(d, floor.as_ptr(), 3, v(0.0, 4.0, 0.0))),
            ),
            (
                "wire_prism",
                Box::new(|d| ruin_view3d_wire_prism(d, floor.as_ptr(), 3, v(0.0, 4.0, 0.0))),
            ),
            (
                "wire_mesh",
                Box::new(|d| ruin_view3d_wire_mesh(d, mesh, still(NONE), 0.0)),
            ),
            ("label", Box::new(|d| ruin_view3d_label(d, NONE, text("MMMM"), 30.0))),
            ("light_cone", Box::new(|d| ruin_view3d_light_cone(d, light))),
            ("frustum", Box::new(|d| ruin_view3d_frustum(d, seen))),
            ("dial", Box::new(|d| ruin_view3d_dial(d, dial))),
            ("joint", Box::new(|d| ruin_view3d_joint(d, joint, null()))),
            ("joint with a bone", Box::new(|d| ruin_view3d_joint(d, joint, &pose))),
            (
                "bone",
                Box::new(|d| ruin_view3d_bone(d, v(0.0, -4.0, 0.0), v(0.0, 4.0, 0.0))),
            ),
            (
                "skeleton",
                Box::new(|d| ruin_view3d_skeleton(d, joints.as_ptr(), parents.as_ptr(), 3)),
            ),
            ("axes", Box::new(|d| ruin_view3d_axes(d, still(NONE), 5.0))),
            (
                "field",
                Box::new(|d| ruin_view3d_field(d, samples.as_ptr(), 3, &scale, 4.0)),
            ),
            (
                "force",
                Box::new(|d| ruin_view3d_force(d, NONE, v(0.0, 8.0, 0.0), &scale, 0.5)),
            ),
            (
                "contact",
                Box::new(|d| ruin_view3d_contact(d, NONE, UP, 8.0, &scale, 0.5)),
            ),
            (
                "cast",
                Box::new(|d| ruin_view3d_cast(d, v(-5.0, 0.0, 0.0), v(5.0, 0.0, 0.0), null())),
            ),
            (
                "cast that hit",
                Box::new(|d| ruin_view3d_cast(d, v(-5.0, 0.0, 0.0), v(5.0, 0.0, 0.0), &samples[1])),
            ),
            (
                "sweep",
                Box::new(|d| ruin_view3d_sweep(d, v(-5.0, 0.0, 0.0), v(5.0, 0.0, 0.0), 1.0, 0.5)),
            ),
            (
                "measure",
                Box::new(|d| ruin_view3d_measure(d, v(-5.0, 0.0, 0.0), v(5.0, 0.0, 0.0), UP, text("10 m"))),
            ),
            (
                "measure_angle",
                Box::new(|d| ruin_view3d_measure_angle(d, v(5.0, 0.0, 0.0), NONE, v(0.0, 5.0, 0.0), 3.0)),
            ),
            ("probe", Box::new(|d| ruin_view3d_probe(d, NONE, UP, 3.0, text("20")))),
            (
                "plot",
                Box::new(|d| ruin_view3d_plot(d, NONE, [1.0_f32, 5.0, 2.0].as_ptr(), 3, 8.0, 4.0, 0.0, 0.0)),
            ),
            (
                "ground",
                Box::new(|d| ruin_view3d_ground(d, v(0.0, -2.0, 0.0), 1.0, 0.0)),
            ),
            (
                "slice",
                Box::new(move |d| ruin_view3d_slice(d, cut, &scale, Some(how_far), data)),
            ),
            (
                "contours",
                Box::new(|d| {
                    ruin_view3d_contours(d, mesh, [0.0_f32, 0.0, 9.0].as_ptr(), 3, [3.0_f32, 6.0].as_ptr(), 2)
                }),
            ),
            (
                "spline",
                Box::new(|d| ruin_view3d_spline(d, knots.as_ptr(), 3, RUIN_POLYLINE_OPEN)),
            ),
            (
                "ribs",
                Box::new(|d| ruin_view3d_ribs(d, knots.as_ptr(), 3, RUIN_POLYLINE_OPEN, 4.0, 0.5)),
            ),
            ("trail", Box::new(|d| ruin_view3d_trail(d, trail, 4.0, &scale))),
            ("view_cube", Box::new(|d| ruin_view3d_view_cube(d, v(0.0, 0.0, 1.0)))),
        ]
    };
    for (name, draw) in &all {
        page.draw(|_| {});
        let one = |d| assert_eq!(draw(d), RUIN_OK, "{name}");
        assert_eq!(page.draw(one), RUIN_CHANGED, "{name} drew nothing");
        assert_eq!(page.draw(one), RUIN_UNCHANGED, "{name} isn't the same twice");
        let found = (0..200).step_by(9).any(|y| {
            (0..200).step_by(9).any(|x| {
                let mut pick = 0;
                // SAFETY: the document is live and `pick` is writable.
                unsafe { ruin_view3d_pick(page.doc, page.view, x as f32, y as f32, &mut pick) };
                pick == 7
            })
        });
        assert!(found, "{name} isn't found by a click");
    }
    assert!(asked > 100, "a slice was asked about {asked} places");
    // SAFETY: both are live, and not used again.
    unsafe {
        ruin_mesh3d_free(mesh);
        ruin_trail3d_free(trail);
    }
}

#[test]
fn bad_input_says_what_is_wrong() {
    let page = Page::new();
    let scale = heat();
    // SAFETY: the document is live, and nulls are what's tested.
    unsafe {
        let failed = |did: RuinStatus, with: RuinStatus| assert_eq!((did, ruin_last_status()), (with, with));
        failed(ruin_view3d_bone(page.doc, NONE, UP), RUIN_ERROR_STATE);
        failed(ruin_view3d_bone(null_mut(), NONE, UP), RUIN_ERROR_NULL);
        page.draw(|d| {
            failed(ruin_view3d_field(d, null(), 2, &scale, 1.0), RUIN_ERROR_NULL);
            failed(ruin_view3d_force(d, NONE, UP, null(), 1.0), RUIN_ERROR_NULL);
            let cut = RuinSlice3d {
                axis: 3,
                ..Default::default()
            };
            failed(
                ruin_view3d_slice(d, cut, &scale, Some(how_far), null_mut()),
                RUIN_ERROR_RANGE,
            );
            let cut = RuinSlice3d { axis: 1, ..cut };
            failed(ruin_view3d_slice(d, cut, &scale, None, null_mut()), RUIN_ERROR_NULL);
            let mut bent = knots();
            bent[1].tangents = 9;
            failed(
                ruin_view3d_spline(d, bent.as_ptr(), 3, RUIN_POLYLINE_OPEN),
                RUIN_ERROR_RANGE,
            );
            let endless = RuinColorScale {
                to: f32::INFINITY,
                ..scale
            };
            failed(ruin_view3d_force(d, NONE, UP, &endless, 1.0), RUIN_ERROR_RANGE);
        });
        assert!(ruin_trail3d_new(0.0).is_null());
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
    }
}

#[test]
fn a_scale_gives_colors_and_ticks() {
    let scale = heat();
    let mut colors = [0_u32; 4];
    let values = [-1.0, 5.0, 10.0, 99.0];
    // SAFETY: the arrays are as long as is said.
    unsafe {
        assert_eq!(
            ruin_color_scale_colors(&scale, values.as_ptr(), 4, colors.as_mut_ptr()),
            RUIN_OK
        );
        assert_eq!((colors[0], colors[3]), (0xff00_0000, 0xffff_ffff), "{colors:x?}");
        assert_eq!(colors[2], colors[3]);
        let [r, g, b, _] = colors[1].to_le_bytes();
        assert!(r > g && g > b, "halfway is a hot color: {:x}", colors[1]);

        let own = [0xff00_00ff_u32, 0xffff_0000];
        let mine = RuinColorScale {
            colors: own.as_ptr(),
            color_count: 2,
            ..scale
        };
        assert_eq!(
            ruin_color_scale_colors(&mine, values.as_ptr(), 4, colors.as_mut_ptr()),
            RUIN_OK
        );
        assert_eq!((colors[0], colors[3]), (own[0], own[1]));

        let mut ticks = [0.0_f32; 16];
        let count = ruin_color_scale_ticks(&scale, 5, ticks.as_mut_ptr(), 16);
        assert_eq!(&ticks[..count], [0.0, 2.0, 4.0, 6.0, 8.0, 10.0]);
        assert_eq!(ruin_color_scale_ticks(&scale, 5, null_mut(), 0), count);
    }
}

#[test]
fn a_trail_a_curve_and_a_mesh_are_asked() {
    let trail = ruin_trail3d_new(2.0);
    // SAFETY: the trail and mesh are live, and the outputs writable.
    unsafe {
        for t in 0..=4 {
            assert_eq!(ruin_trail3d_add(trail, t as f32, still(v(t as f32, 0.0, 0.0))), RUIN_OK);
        }
        let mut place = still(NONE);
        assert!(ruin_trail3d_at(trail, 2.5, &mut place));
        near(place.translate.x, 2.5);
        assert!(ruin_trail3d_at(trail, 0.0, &mut place));
        near(place.translate.x, 2.0); // It's two seconds long.
        assert_eq!(ruin_trail3d_clear(trail), RUIN_OK);
        assert!(!ruin_trail3d_at(trail, 2.5, &mut place));
        ruin_trail3d_free(trail);

        let (knots, mut at, mut way) = (knots(), NONE, NONE);
        let ends = RUIN_POLYLINE_OPEN;
        assert_eq!(
            ruin_spline3d_at(knots.as_ptr(), 3, ends, 1.0, &mut at, &mut way),
            RUIN_OK
        );
        near(at.x, 0.0);
        assert!(way.x > 0.0 && way.y == 0.0);
        assert_eq!(
            ruin_spline3d_at(null(), 0, ends, 1.0, &mut at, &mut way),
            RUIN_ERROR_RANGE
        );

        let points = [v(-3.0, -3.0, 0.0), v(3.0, -3.0, 0.0), v(0.0, 3.0, 0.0)];
        let mesh = ruin_mesh3d_new(&RuinMeshData3d {
            points: points.as_ptr(),
            point_count: 3,
            indices: [0_u32, 1, 2].as_ptr(),
            index_count: 3,
            ..Default::default()
        });
        let mut hit = RuinMeshHit3d::default();
        let toward = v(0.0, 0.0, -1.0);
        assert!(ruin_mesh3d_hit(mesh, v(0.0, 0.0, 5.0), toward, &mut hit));
        near(hit.distance, 5.0);
        let height: f32 = (0..3).map(|i| hit.weights[i] * points[hit.corners[i] as usize].y).sum();
        near(height, 0.0);
        assert!(!ruin_mesh3d_hit(mesh, v(9.0, 0.0, 5.0), toward, &mut hit));
        ruin_mesh3d_free(mesh);
    }
}

#[test]
fn the_view_cube_says_which_side_is_under_the_pointer() {
    let cube = ruin_view_cube_camera(camera());
    let mut side = NONE;
    // SAFETY: `side` is writable.
    unsafe {
        assert!(ruin_view_cube_side(camera(), 80.0, 80.0, 40.0, 40.0, &mut side));
        assert_eq!(side, v(0.0, 0.0, 1.0), "the scene is seen from the front");
        assert!(!ruin_view_cube_side(camera(), 80.0, 80.0, 1.0, 1.0, &mut side));
    }
    assert!(cube.eye.z > 0.0 && cube.eye.x == 0.0, "{cube:?}");
}

#[test]
fn an_orbit_turns_zooms_and_goes_to_a_side() {
    let mut orbit = RuinOrbit3d {
        distance: 10.0,
        least_pitch: -80.0,
        most_pitch: 80.0,
        ..Default::default()
    };
    // SAFETY: `orbit` is readable and writable.
    unsafe {
        near(ruin_orbit3d_camera(orbit).eye.z, 10.0);
        assert_eq!(ruin_orbit3d_turn(&mut orbit, 100.0, 0.0), RUIN_CHANGED);
        near(orbit.yaw_deg.abs(), 30.0);
        assert_eq!(ruin_orbit3d_turn(&mut orbit, 0.0, 0.0), RUIN_UNCHANGED);
        assert_eq!(ruin_orbit3d_zoom(&mut orbit, 2.0, 0.0, 0.0, 200.0), RUIN_CHANGED);
        near(orbit.distance, 5.0);
        assert_eq!((orbit.fov_deg, orbit.speed), (0.0, 0.0), "what was left at 0 stays so");
        assert_eq!(ruin_orbit3d_look_from(&mut orbit, UP, f32::INFINITY), RUIN_CHANGED);
        near(orbit.pitch_deg, 80.0);
        assert_eq!(ruin_orbit3d_look_from(&mut orbit, UP, 0.1), RUIN_UNCHANGED);
        assert_eq!(ruin_orbit3d_look_from(&mut orbit, NONE, 0.1), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_orbit3d_turn(null_mut(), 1.0, 1.0), RUIN_CHANGE_FAILED);

        let page = Page::new();
        let did = ruin_document_orbit3d(page.doc, page.view, 1, &mut orbit);
        assert_ne!(did.change, RUIN_CHANGE_FAILED);
        assert!(!did.clicked);
        let mut camera = camera();
        assert_eq!(ruin_view3d_camera(page.doc, page.view, &mut camera), RUIN_OK);
        assert_eq!(camera, ruin_orbit3d_camera(orbit), "the view looks from there");
        assert_eq!(
            ruin_document_orbit3d(page.doc, page.view, 0, &mut orbit).change,
            RUIN_CHANGE_FAILED
        );
    }
}

#[test]
fn a_point_of_the_scene_is_found_in_the_page() {
    let page = Page::new();
    let (mut x, mut y) = (0.0, 0.0);
    // SAFETY: the document is live, and the outputs writable.
    unsafe {
        assert!(ruin_view3d_project(
            page.doc,
            page.view,
            v(2.0, 1.0, 0.0),
            &mut x,
            &mut y
        ));
        near(x, 120.0);
        near(y, 90.0);
        assert!(
            !ruin_view3d_project(page.doc, page.view, v(0.0, 0.0, 20.0), &mut x, &mut y),
            "behind it"
        );
    }
}

#[test]
fn what_is_on_top_is_picked_first() {
    let page = Page::new();
    let px = |value| RuinLength3d {
        value,
        unit: RUIN_LENGTH3D_WORLD,
    };
    let style = |pick| RuinStyle3d {
        fill_on: true,
        fill: 0xffff_ffff,
        pick,
        ..Default::default()
    };
    for on_top in [false, true] {
        // SAFETY: the document is live.
        page.draw(|d| unsafe {
            ruin_view3d_style(d, style(1));
            ruin_view3d_sphere(d, v(0.0, 0.0, 2.0), px(2.0));
            ruin_view3d_style(d, style(2));
            let first = if on_top { RUIN_CHANGED } else { RUIN_UNCHANGED };
            assert_eq!(ruin_view3d_set_on_top(d, on_top), first);
            ruin_view3d_sphere(d, v(0.0, 0.0, -2.0), px(1.0));
        });
        let mut pick = 0;
        // SAFETY: as above, and `pick` is writable.
        unsafe { ruin_view3d_pick(page.doc, page.view, 100.0, 100.0, &mut pick) };
        assert_eq!(pick, if on_top { 2 } else { 1 });
    }
    // SAFETY: as above.
    assert_eq!(unsafe { ruin_view3d_set_on_top(page.doc, true) }, RUIN_CHANGE_FAILED);
}

/// A frame with the pointer at `at`, its button `down`, in which `draw` draws a handle.
fn frame(
    page: &Page,
    gizmos: *mut RuinGizmos,
    (at, down): ([f32; 2], bool),
    draw: &mut dyn FnMut(*mut RuinGizmos) -> RuinEdit,
) -> RuinEdit {
    let input = RuinGizmoInput {
        camera: camera(),
        width: 200.0,
        height: 200.0,
        over: true,
        x: at[0],
        y: at[1],
        down,
        ..Default::default()
    };
    // SAFETY: both are live.
    unsafe {
        assert_eq!(ruin_gizmos_begin(gizmos, page.doc, page.view, &input), RUIN_OK);
        let edit = draw(gizmos);
        assert_ne!(ruin_gizmos_end(gizmos), RUIN_CHANGE_FAILED);
        edit
    }
}

#[test]
fn rarer_handles_change_what_they_show() {
    let page = Page::new();
    let gizmos = ruin_gizmos_new();
    let drag = |from: [f32; 2], to: [f32; 2], draw: &mut dyn FnMut(*mut RuinGizmos) -> RuinEdit| {
        for step in [(from, false), (from, false), (from, true), (to, true)] {
            frame(&page, gizmos, step, draw);
        }
        let edit = frame(&page, gizmos, (to, false), draw);
        assert_eq!(edit.phase, RUIN_EDIT_ENDED);
    };
    let cut = RuinSlice3d {
        min: v(-4.0, -4.0, -4.0),
        max: v(4.0, 4.0, 4.0),
        axis: 0,
        at: 0.0,
    };
    let mut dial = RuinDial3d {
        center: NONE,
        axis: v(0.0, 0.0, 1.0),
        zero: v(1.0, 0.0, 0.0),
        radius: 4.0,
        start_deg: 0.0,
        turn_deg: 0.0,
    };
    let mut was = dial;
    // Its far end is a little farther out than its start, so that both can be caught.
    drag([146.0, 100.0], [100.0, 54.0], &mut |g| {
        // SAFETY: the gizmos are live and in a frame, and the values and outputs are writable.
        unsafe { ruin_gizmos_dial(g, 1, &mut dial, null(), &mut was) }
    });
    near(dial.turn_deg, 90.0);
    near(was.turn_deg, 0.0);

    let mut knots = knots();
    drag([140.0, 100.0], [150.0, 80.0], &mut |g| {
        // SAFETY: the gizmos are live and in a frame, and the values and outputs are writable.
        unsafe {
            ruin_gizmos_spline(
                g,
                2,
                knots.as_mut_ptr(),
                3,
                RUIN_POLYLINE_OPEN,
                NONE,
                null(),
                null_mut(),
            )
        }
    });
    near(knots[2].at.x, 5.0);
    near(knots[2].at.y, 2.0);

    let mut bad = cut;
    bad.axis = 7;
    let edit = frame(&page, gizmos, ([0.0, 0.0], false), &mut |g| {
        // SAFETY: the gizmos are live and in a frame, and the values and outputs are writable.
        unsafe { ruin_gizmos_slice(g, 3, &mut bad, null(), null_mut()) }
    });
    assert_eq!(edit.change, RUIN_CHANGE_FAILED);
    // SAFETY: it's live, and not used again.
    unsafe { ruin_gizmos_free(gizmos) };
}

#[test]
fn a_wedge_holds_what_is_in_it() {
    let sees = RuinWedge3d {
        at: v(0.0, 2.0, 0.0),
        way: v(0.0, 0.0, 1.0),
        from: 1.0,
        to: 10.0,
        across_deg: 90.0,
        high_deg: 30.0,
        ..Default::default()
    };
    // Ahead, too near, too far, too far round and too low.
    for (point, held) in [
        (v(1.0, 2.0, 5.0), true),
        (v(0.0, 2.0, 0.5), false),
        (v(0.0, 2.0, 11.0), false),
        (v(5.0, 2.0, 4.0), false),
        (v(0.0, 0.0, 5.0), false),
    ] {
        assert_eq!(ruin_wedge3d_holds(sees, point), held, "{point:?}");
    }
    // With no angle up it's a cylinder's, as high all the way out.
    let flat = RuinWedge3d {
        high_deg: 0.0,
        height: 5.0,
        ..sees
    };
    assert!(ruin_wedge3d_holds(flat, v(0.0, 0.0, 5.0)));
    assert!(!ruin_wedge3d_holds(RuinWedge3d::default(), NONE));
}

#[test]
fn a_solid_that_cannot_be_read_says_so() {
    let page = Page::new();
    page.draw(|d| {
        // SAFETY: the document is live, and what's null is said to be allowed.
        unsafe {
            assert_eq!(ruin_view3d_prism(d, null(), 0, UP), RUIN_OK);
            assert_ne!(ruin_view3d_prism(d, null(), 3, UP), RUIN_OK);
            assert_ne!(ruin_view3d_wire_mesh(d, null(), still(NONE), 0.0), RUIN_OK);
            assert_ne!(ruin_view3d_ellipsoid(d, still(v(f32::NAN, 0.0, 0.0))), RUIN_OK);
            // Nothing of it, which is no mistake.
            assert_eq!(ruin_view3d_torus(d, RuinTorus3d::default()), RUIN_OK);
        }
    });
}

#[test]
fn each_kind_of_curve_is_knots_to_draw() {
    let points = [v(-4.0, 0.0, 0.0), v(0.0, 3.0, 0.0), v(0.5, 3.0, 0.0), v(4.0, 0.0, 0.0)];
    let fit = |kind, ends| {
        let mut knots = [RuinKnot3d::default(); 4];
        let fit = RuinSplineFit3d {
            kind,
            ..RuinSplineFit3d::default()
        };
        // SAFETY: there are four points, and room for four knots.
        let made = unsafe { ruin_spline3d_fit(points.as_ptr(), 4, ends, fit, knots.as_mut_ptr(), 4) };
        (made, knots)
    };
    for ends in [RUIN_POLYLINE_OPEN, RUIN_POLYLINE_CLOSED] {
        for kind in [
            RUIN_SPLINE_FIT_THROUGH,
            RUIN_SPLINE_FIT_CENTRIPETAL,
            RUIN_SPLINE_FIT_B_SPLINE,
            RUIN_SPLINE_FIT_TCB,
        ] {
            let (made, knots) = fit(kind, ends);
            assert_eq!(made, 4);
            assert_eq!(knots[1].at == points[1], kind != RUIN_SPLINE_FIT_B_SPLINE);
        }
    }
    assert_eq!(fit(4, RUIN_POLYLINE_OPEN).0, 0);
    assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);

    let mut knots = [RuinKnot3d::default(); 4];
    let mut at = NONE;
    let out = knots.as_mut_ptr();
    // SAFETY: each pointer is to what's above, of the count given with it.
    unsafe {
        // Only as many as there's room for.
        assert_eq!(ruin_spline3d_quadratic(points.as_ptr(), 3, out, 1), 2);
        assert_eq!((knots[0].at, knots[1]), (points[0], RuinKnot3d::default()));
        assert_eq!(ruin_spline3d_quadratic(points.as_ptr(), 3, null_mut(), 0), 2);

        assert_eq!(ruin_spline3d_hermite(points.as_ptr(), points.as_ptr(), 4, out, 4), 4);
        near(knots[3].after.x, 4.0 / 3.0);

        let (speed, gravity) = (v(2.0, 10.0, 0.0), v(0.0, -10.0, 0.0));
        assert_eq!(ruin_spline3d_thrown(NONE, speed, gravity, 2.0, out, 4), 2);
        let ends = RUIN_POLYLINE_OPEN;
        assert_eq!(ruin_spline3d_at(out, 2, ends, 0.5, &mut at, null_mut()), RUIN_OK);
        near(at.x, 2.0);
        near(at.y, 5.0);

        let count = ruin_spline3d_helix(NONE, UP, v(1.0, 0.0, 0.0), 0.5, 3.0, null_mut(), 0);
        let mut spring = vec![RuinKnot3d::default(); count];
        assert_eq!(
            ruin_spline3d_helix(NONE, UP, v(1.0, 0.0, 0.0), 0.5, 3.0, spring.as_mut_ptr(), count),
            count
        );
        near(spring[0].at.x, 0.5);
        near(spring[count - 1].at.y, 1.0);
        assert_eq!(ruin_spline3d_helix(UP, UP, NONE, 0.5, 3.0, out, 4), 0);
    }
}
