//! Pictures of many points, of amounts and of land, through the C boundary.
#![cfg(feature = "views3d")]
#![allow(unsafe_code)]
use std::ffi::c_void;
use std::ptr::{null, null_mut};

use ruin_capi::ffi::{RUIN_CHANGED, RUIN_UNCHANGED, ruin_last_status};
use ruin_capi::{charts3d::*, document::*, ffi::*, models3d::*, scenes3d::*, show3d::*, views3d::*};

fn v(x: f32, y: f32, z: f32) -> RuinVec3 {
    RuinVec3 { x, y, z }
}

const NONE: RuinVec3 = RuinVec3 { x: 0.0, y: 0.0, z: 0.0 };

fn near(a: f32, b: f32) {
    assert!((a - b).abs() < 0.02, "{a} isn't {b}");
}

/// 300 places, three times as wide as they're high.
fn places() -> Vec<RuinVec3> {
    (0..300)
        .map(|i| {
            let (a, far) = (i as f32 * 2.4, (i as f32 / 300.0).sqrt());
            v(3.0 * far * a.cos(), far * a.sin(), (i as f32 * 1.7).sin() * 0.5)
        })
        .collect()
}

fn scale() -> RuinColorScale {
    RuinColorScale {
        from: 0.0,
        to: 10.0,
        ..Default::default()
    }
}

fn hills(heights: &[f32]) -> RuinTerrain3d {
    RuinTerrain3d {
        min_x: -4.0,
        min_z: -3.0,
        max_x: 4.0,
        max_z: 3.0,
        heights: heights.as_ptr(),
        points_x: 32,
        points_z: 24,
        ..Default::default()
    }
}

fn heights() -> Vec<f32> {
    (0..32 * 24)
        .map(|i| 1.5 * ((i % 32) as f32 * 0.4).sin() * ((i / 32) as f32 * 0.3).cos())
        .collect()
}

unsafe extern "C" fn ball(at: RuinVec3, data: *mut c_void) -> f32 {
    // SAFETY: `data` is the counter the test passed, alive through the call.
    unsafe { *data.cast::<u32>() += 1 };
    3.0 - (at.x * at.x + at.y * at.y + at.z * at.z).sqrt()
}

unsafe extern "C" fn falling(at: RuinVec3, data: *mut c_void) -> RuinVec3 {
    // SAFETY: `data` is the counter the test passed, alive through the call.
    unsafe { *data.cast::<u32>() += 1 };
    v(2.0, -0.4 * at.x, 0.0)
}

/// Each of them alone draws something the view didn't have, and the same again changes nothing.
#[test]
fn each_chart_is_drawn() {
    let html = "<body style='margin:0'><div id='a' style='width:200px;height:200px'></div></body>";
    let (places, heights, scale) = (places(), heights(), scale());
    let mut asked = 0_u32;
    let data = (&raw mut asked).cast::<c_void>();
    let here = RuinTransform3d {
        translate: NONE,
        rotate: [0.0; 4],
        scale: v(1.0, 1.0, 1.0),
    };
    // SAFETY: the document and what's drawn are live, and what's pointed at outlives the calls.
    unsafe {
        let shares = [0.5, 0.9];
        let shells = ruin_shells3d_model(places.as_ptr(), 300, shares.as_ptr(), 2, 0.0, null());
        let shell = ruin_mesh3d_shell(v(-2.0, -2.0, -2.0), v(2.0, 2.0, 2.0), 8, 8, 8, 1.5, Some(ball), data);
        assert_eq!(asked, 9 * 9 * 9);
        let ends = [v(-3.0, 0.0, 0.0), v(3.0, 0.0, 0.0)];
        let tube = ruin_mesh3d_tube(ends.as_ptr(), 2, [0.5].as_ptr(), 1, null(), 0);
        let space = (v(-5.0, -5.0, -5.0), v(5.0, 5.0, 5.0));
        let stream = ruin_stream3d_mesh(v(-4.0, 0.0, 0.0), space.0, space.1, 0.2, &scale, Some(falling), data);
        let land = ruin_terrain3d_model(&hills(&heights));
        assert!(!shells.is_null() && !shell.is_null() && !tube.is_null() && !stream.is_null() && !land.is_null());
        let mut spread = RuinSpread3d::default();
        assert!(ruin_spread3d_of(places.as_ptr(), 300, &mut spread));
        let points = [v(1.0, 12.0, 0.1), v(9.0, 88.0, 0.9)];
        let mut rulers = RuinRulers3d {
            min: v(-4.0, -4.0, -2.0),
            max: v(4.0, 4.0, 2.0),
            x_name: RuinStr::of("Range"),
            ..Default::default()
        };
        assert_eq!(ruin_rulers3d_fit(points.as_ptr(), 2, &mut rulers), RUIN_OK);
        let towers = RuinTowers3d {
            min: v(-4.0, -4.0, -4.0),
            max: v(4.0, 4.0, 4.0),
            amounts: heights.as_ptr(),
            squares_x: 8,
            squares_z: 8,
        };
        let point = v(5.0, 50.0, 0.5);

        let doc = ruin_document_from_html(RuinStr::of(html));
        let view = ruin_document_element(doc, RuinStr::of("a"));
        let camera = RuinCamera {
            eye: v(3.0, 4.0, 10.0),
            target: NONE,
            up: v(0.0, 1.0, 0.0),
            fov_deg: 60.0,
            near_plane: 0.1,
            height: 0.0,
        };
        assert_eq!(ruin_view3d_set_camera(doc, view, camera), RUIN_CHANGED);
        type Draw<'a> = (&'a str, Box<dyn Fn() -> RuinStatus + 'a>);
        let all: Vec<Draw<'_>> = vec![
            ("shells", Box::new(|| ruin_view3d_model(doc, shells, here, 1.0))),
            ("shell", Box::new(|| ruin_view3d_mesh(doc, shell))),
            ("tube", Box::new(|| ruin_view3d_mesh(doc, tube))),
            ("stream", Box::new(|| ruin_view3d_mesh(doc, stream))),
            ("land", Box::new(|| ruin_view3d_model(doc, land, here, 1.0))),
            ("spread", Box::new(|| ruin_view3d_spread(doc, spread, 0.95))),
            ("rulers", Box::new(|| ruin_view3d_rulers(doc, &rulers))),
            (
                "shadows",
                Box::new(|| ruin_view3d_shadows(doc, &rulers, &point, 1, 0.1)),
            ),
            ("towers", Box::new(|| ruin_view3d_towers(doc, &towers, null()))),
            ("towers' colors", Box::new(|| ruin_view3d_towers(doc, &towers, &scale))),
        ];
        let record = |shape: Option<&dyn Fn() -> RuinStatus>| {
            assert_eq!(ruin_view3d_begin(doc, view), RUIN_OK);
            let style = RuinStyle3d {
                fill_on: true,
                fill: 0xffff_ffff,
                ..Default::default()
            };
            assert_eq!(ruin_view3d_style(doc, style), RUIN_OK);
            if let Some(shape) = shape {
                assert_eq!(shape(), RUIN_OK);
            }
            ruin_view3d_end(doc)
        };
        for (name, shape) in &all {
            record(None);
            assert_eq!(record(Some(shape)), RUIN_CHANGED, "{name}");
            assert_eq!(record(Some(shape)), RUIN_UNCHANGED, "{name}");
        }
        // Drawn by nothing, they say so.
        assert_eq!(ruin_view3d_towers(doc, &towers, null()), RUIN_ERROR_STATE);
        assert_eq!(ruin_view3d_rulers(doc, &rulers), RUIN_ERROR_STATE);
        drop(all);
        ruin_document_free(doc);
        ruin_model3d_free(shells);
        ruin_model3d_free(land);
        for mesh in [shell, tube, stream] {
            ruin_mesh3d_free(mesh);
        }
    }
}

#[test]
fn a_spread_rulers_and_towers_are_asked() {
    let places = places();
    // SAFETY: what's pointed at outlives the calls.
    unsafe {
        let mut spread = RuinSpread3d::default();
        assert!(ruin_spread3d_of(places.as_ptr(), 300, &mut spread));
        assert!(spread.longest.x.abs() > 1.2 && spread.longest.y.abs() < 0.2);
        assert!(
            ruin_spread3d_holds(spread, spread.middle, 0.1) && !ruin_spread3d_holds(spread, v(9.0, 0.0, 0.0), 0.95)
        );
        assert!(!ruin_spread3d_of(places.as_ptr(), 1, &mut spread));

        let points = [v(1.0, 12.0, 0.1), v(9.0, 88.0, 0.9)];
        let mut rulers = RuinRulers3d {
            min: v(-4.0, -4.0, -2.0),
            max: v(4.0, 4.0, 2.0),
            ..Default::default()
        };
        assert_eq!(ruin_rulers3d_fit(points.as_ptr(), 2, &mut rulers), RUIN_OK);
        assert_eq!(ruin_rulers3d_fit(points.as_ptr(), 2, null_mut()), RUIN_ERROR_NULL);
        assert_eq!((rulers.least.x, rulers.most.x), (0.0, 10.0));
        let middle = ruin_rulers3d_at(&rulers, v(5.0, 50.0, 0.5));
        near(middle.x, 0.0);
        near(middle.y, 0.0);

        let (min, max) = (v(0.0, 0.0, 0.0), v(4.0, 3.0, 2.0));
        let visits = [v(0.5, 0.0, 0.5), v(0.6, 9.0, 0.4), v(3.5, 0.0, 1.5), v(9.0, 0.0, 0.0)];
        let mut amounts = [0.0_f32; 8];
        assert_eq!(
            ruin_towers3d_count(visits.as_ptr(), 4, min, max, 4, 2, amounts.as_mut_ptr()),
            RUIN_OK
        );
        assert_eq!(amounts, [2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0]);
        let towers = RuinTowers3d {
            min,
            max,
            amounts: amounts.as_ptr(),
            squares_x: 4,
            squares_z: 2,
        };
        let top = ruin_towers3d_top(&towers, 3, 1);
        near(top.x, 3.5);
        near(top.y, 1.5);
        let (mut x, mut z) = (9, 9);
        assert!(ruin_towers3d_hit(
            &towers,
            v(3.5, 9.0, 1.5),
            v(0.0, -1.0, 0.0),
            &mut x,
            &mut z
        ));
        assert_eq!((x, z), (3, 1));
        assert!(!ruin_towers3d_hit(
            &towers,
            v(1.5, 9.0, 1.5),
            v(0.0, -1.0, 0.0),
            &mut x,
            &mut z
        ));
    }
}

#[test]
fn what_cant_be_made_says_why() {
    let heights = heights();
    // SAFETY: what's pointed at outlives the calls, and null is allowed.
    unsafe {
        assert_eq!(
            ruin_towers3d_count(null(), 0, NONE, NONE, 0, 9, null_mut()),
            RUIN_ERROR_RANGE
        );
        assert_eq!(
            ruin_towers3d_count(null(), 3, NONE, NONE, 9, 9, null_mut()),
            RUIN_ERROR_NULL
        );
        assert!(ruin_terrain3d_model(null()).is_null());
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
        let one_row = RuinTerrain3d {
            points_z: 1,
            ..hills(&heights)
        };
        assert!(ruin_terrain3d_model(&one_row).is_null());
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        let two = [0xff80_8080_u32, 0xffff_ffff];
        let colored = RuinTerrain3d {
            colors: two.as_ptr(),
            color_count: 2,
            ..hills(&heights)
        };
        assert!(ruin_terrain3d_model(&colored).is_null());
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        let clay = ruin_terrain3d_model(&RuinTerrain3d {
            color_count: 1,
            ..colored
        });
        assert!(!clay.is_null());
        ruin_model3d_free(clay);
        assert!(ruin_mesh3d_shell(NONE, v(1.0, 1.0, 1.0), 0, 8, 8, 0.5, Some(ball), null_mut()).is_null());
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert!(ruin_mesh3d_shell(NONE, v(1.0, 1.0, 1.0), 8, 8, 8, 0.5, None, null_mut()).is_null());
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
        assert!(ruin_stream3d_mesh(NONE, NONE, NONE, 1.0, null(), Some(falling), null_mut()).is_null());
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
    }
}
