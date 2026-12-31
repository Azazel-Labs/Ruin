//! Meshes, models and voxels through the C boundary: what they draw is what the same calls in Rust draw, and what they
//! refuse.
#![cfg(feature = "views3d")]
#![allow(unsafe_code)]
use ruin::view3d::scene::{Shape, Transform};
use ruin::view3d::{Camera, Color, Draw3d, Mesh, Model3d, Stroke, Voxel, Voxels};
use ruin::{Document, NodeId, Viewport};
use ruin_capi::ffi::{RUIN_CHANGE_FAILED, RUIN_CHANGED, ruin_last_status};
use ruin_capi::{document::*, ffi::*, models3d::*, scenes3d::*, views3d::*, voxels3d::*};
use std::ptr::{null, null_mut};
use std::sync::Arc;

const HTML: &str = "<body style='margin:0'><div id='a' style='width:160px;height:120px'></div></body>";
const EYE: [f32; 3] = [6.0, 7.0, 9.0];
const GREEN: u32 = 0xff45_9f6f;
const AT: RuinTransform3d = RuinTransform3d {
    translate: v(1.0, 0.5, -1.0),
    rotate: [0.0, 0.5, 0.0, 0.866_025_4],
    scale: v(1.0, 2.0, 1.0),
};
const HERE: RuinTransform3d = RuinTransform3d {
    translate: v(0.0, 0.0, 0.0),
    rotate: [0.0; 4],
    scale: v(1.0, 1.0, 1.0),
};

const fn v(x: f32, y: f32, z: f32) -> RuinVec3 {
    RuinVec3 { x, y, z }
}

fn rust(t: RuinTransform3d) -> Transform {
    let [x, y, z, w] = t.rotate;
    let vec = |v: RuinVec3| [v.x, v.y, v.z];
    Transform {
        translate: vec(t.translate),
        rotate: if t.rotate == [0.0; 4] {
            [0.0, 0.0, 0.0, 1.0]
        } else {
            [x, y, z, w]
        },
        scale: vec(t.scale),
    }
}

fn color(c: u32) -> Color {
    let [r, g, b, a] = c.to_le_bytes().map(|b| f32::from(b) / 255.0);
    Color::rgba(r, g, b, a)
}

/// A document from C with a view of the scene's origin, and the view.
fn open() -> (*mut RuinDocument, RuinNode) {
    // SAFETY: the document is live until the test frees it.
    unsafe {
        let doc = ruin_document_from_html(RuinStr::of(HTML));
        let a = ruin_document_element(doc, RuinStr::of("a"));
        let camera = RuinCamera {
            eye: v(EYE[0], EYE[1], EYE[2]),
            target: v(0.0, 0.0, 0.0),
            up: v(0.0, 1.0, 0.0),
            fov_deg: 50.0,
            near_plane: 0.1,
            height: 0.0,
        };
        assert_eq!(ruin_view3d_set_camera(doc, a, camera), RUIN_CHANGED);
        (doc, a)
    }
}

/// The pixels the C document draws.
fn pixels(doc: *mut RuinDocument) -> Vec<u32> {
    // SAFETY: the document is live, and the image is freed once, after it's copied.
    unsafe {
        assert_ne!(ruin_document_update(doc, 160, 120, 1.0), RUIN_DAMAGE_ERROR);
        let mut image = std::mem::zeroed::<RuinImage>();
        assert_eq!(ruin_document_render_cpu(doc, &mut image), RUIN_OK);
        let out = std::slice::from_raw_parts(image.pixels, image.len)
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| u32::from_le_bytes(*p))
            .collect();
        ruin_image_free(&mut image);
        out
    }
}

/// The pixels the same page draws when Rust sets its view up.
fn by_rust(f: impl FnOnce(&mut Document, NodeId)) -> Vec<u32> {
    let mut doc = Document::from_html("a", HTML);
    let a = doc.element_by_id("a").unwrap();
    doc.set_camera3d(a, Camera::look_at(EYE, [0.0; 3]).fov_deg(50.0).near(0.1));
    f(&mut doc, a);
    doc.update(Viewport {
        width: 160.0,
        height: 120.0,
        auto_height: false,
    });
    let (frame, engine) = doc.current_with_engine().unwrap();
    let image = ruin::paint::cpu::render(&frame.display_list.scaled(1.0), engine);
    image
        .pixels
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| u32::from_le_bytes(*p))
        .collect()
}

/// Checks that `a` and `b` are one picture, with something in it.
fn same(a: &[u32], b: &[u32]) {
    let drawn = a.iter().filter(|p| **p != a[0]).count();
    assert!(drawn > 300, "only {drawn} pixels are drawn");
    let differ = a.iter().zip(b).filter(|(a, b)| a != b).count();
    assert_eq!(differ, 0, "pixels differ, of {drawn} drawn");
}

const POINTS: [[f32; 3]; 4] = [[-2.0, 0.0, -2.0], [2.0, 1.0, -2.0], [2.0, 0.0, 2.0], [-2.0, 1.5, 2.0]];
const INDICES: [u32; 6] = [0, 1, 2, 0, 2, 3];
const COLORS: [u32; 4] = [0xff00_00ff, 0xff00_ff00, 0xffff_0000, 0xffff_ffff];

fn mesh() -> *mut RuinMesh3d {
    let points = POINTS.map(|[x, y, z]| v(x, y, z));
    let normals = [v(0.0, 1.0, 0.0), v(0.3, 1.0, 0.0), v(0.0, 1.0, 0.4), v(0.0, 1.0, 0.0)];
    let data = RuinMeshData3d {
        points: points.as_ptr(),
        point_count: 4,
        indices: INDICES.as_ptr(),
        index_count: 6,
        colors: COLORS.as_ptr(),
        normals: normals.as_ptr(),
        matte: true,
    };
    // SAFETY: the arrays are as long as the data says, and outlive the call.
    let m = unsafe { ruin_mesh3d_new(&data) };
    assert!(!m.is_null());
    m
}

fn rust_mesh() -> Arc<Mesh> {
    Arc::new(
        Mesh::new(POINTS.to_vec(), vec![[0, 1, 2], [0, 2, 3]])
            .colors(COLORS.map(color).to_vec())
            .normals(vec![[0.0, 1.0, 0.0], [0.3, 1.0, 0.0], [0.0, 1.0, 0.4], [0.0, 1.0, 0.0]])
            .matte(),
    )
}

/// The style meshes and blocks are drawn in: a fill, no stroke.
fn filled(fill: u32, pick: u64) -> RuinStyle3d {
    RuinStyle3d {
        fill_on: true,
        fill,
        pick,
        ..Default::default()
    }
}

/// A road that's thinner than a pixel from here, but for `least`.
fn road(d: &mut Draw3d<'_>, least: f32) {
    d.no_fill()
        .stroke(
            Stroke::world(0.01)
                .at_least(least)
                .color(Color::WHITE)
                .cap(ruin::paint::vector::LineCap::Butt),
        )
        .segment([-3.0, 0.2, 3.0], [3.0, 0.2, 3.0]);
}

#[test]
fn a_model_recorded_from_c_draws_as_one_recorded_in_rust() {
    // SAFETY: handles are live until freed, each once; outputs are writable locals.
    unsafe {
        let (doc, a) = open();
        let mesh = mesh();
        assert_eq!(ruin_view3d_begin(doc, a), RUIN_OK);
        // Recorded in the middle of a frame, which goes on after it.
        assert_eq!(ruin_view3d_style(doc, filled(GREEN, 0)), RUIN_OK);
        assert_eq!(ruin_model3d_begin(doc, a), RUIN_OK);
        assert_eq!(ruin_view3d_style(doc, filled(u32::MAX, 0)), RUIN_OK);
        assert_eq!(ruin_view3d_mesh(doc, mesh), RUIN_OK);
        let line = RuinStyle3d {
            stroke_on: true,
            stroke: u32::MAX,
            width: RuinLength3d {
                value: 0.01,
                unit: RUIN_LENGTH3D_WORLD,
            },
            ..Default::default()
        };
        assert_eq!(ruin_view3d_style(doc, line), RUIN_OK);
        assert_eq!(ruin_view3d_least_width(doc, 3.0), RUIN_OK);
        assert_eq!(ruin_view3d_segment(doc, v(-3.0, 0.2, 3.0), v(3.0, 0.2, 3.0)), RUIN_OK);
        assert_eq!(
            (ruin_view3d_end(doc), ruin_last_status()),
            (RUIN_CHANGE_FAILED, RUIN_ERROR_STATE),
            "the model isn't ended"
        );
        let model = ruin_model3d_end(doc);
        assert!(!model.is_null());
        ruin_mesh3d_free(mesh);
        let one = v(1.0, 1.0, 1.0);
        assert_eq!(
            ruin_view3d_block(doc, v(-3.0, 0.5, -1.0), one, v(0.0, 0.0, 0.0), v(0.0, 0.0, 0.0), 0.0),
            RUIN_OK
        );
        assert_eq!(ruin_view3d_model(doc, model, AT, 0.6), RUIN_OK);
        assert_eq!(ruin_view3d_end(doc), RUIN_CHANGED);
        let mut info = RuinModelInfo3d::default();
        assert_eq!(ruin_model3d_info(model, &mut info), RUIN_OK);
        assert!(
            (info.min.x + 3.0).abs() < 0.05 && (info.max.x - 3.0).abs() < 0.05,
            "{info:?}"
        );
        assert!(info.bytes > 0);
        // The view goes on drawing it.
        ruin_model3d_free(model);
        let c = pixels(doc);
        ruin_document_free(doc);
        let r = by_rust(|doc, a| {
            let mesh = rust_mesh();
            let model = Model3d::record(|d| {
                d.no_stroke().fill(Color::WHITE).mesh(&mesh);
                road(d, 3.0);
            });
            doc.draw3d(a, |d| {
                d.no_stroke().fill(color(GREEN)).block([-3.0, 0.5, -1.0], [1.0; 3]);
                d.model(&model).placed(rust(AT)).fade(0.6);
            });
        });
        same(&c, &r);
    }
}

#[test]
fn a_model_is_picked_whole_or_by_its_shapes() {
    // SAFETY: handles are live until freed, each once; outputs are writable locals.
    unsafe {
        let (doc, a) = open();
        assert_eq!(ruin_model3d_begin(doc, a), RUIN_OK);
        let one = RuinLength3d {
            value: 1.0,
            unit: RUIN_LENGTH3D_WORLD,
        };
        assert_eq!(ruin_view3d_style(doc, filled(GREEN, 7)), RUIN_OK);
        assert_eq!(ruin_view3d_sphere(doc, v(0.0, 0.0, 0.0), one), RUIN_OK);
        let ball = ruin_model3d_end(doc);
        for (pick, picked) in [(0, 7), (9, 9)] {
            assert_eq!(ruin_view3d_begin(doc, a), RUIN_OK);
            assert_eq!(ruin_view3d_style(doc, filled(GREEN, pick)), RUIN_OK);
            assert_eq!(ruin_view3d_model(doc, ball, HERE, 1.0), RUIN_OK);
            assert_eq!(ruin_view3d_end(doc), RUIN_CHANGED);
            ruin_document_update(doc, 160, 120, 1.0);
            let mut hit = 0;
            assert_eq!(ruin_view3d_pick(doc, a, 80.0, 60.0, &mut hit), RUIN_OK);
            assert_eq!(hit, picked);
        }
        ruin_model3d_free(ball);
        ruin_document_free(doc);
    }
}

#[test]
fn a_model_made_on_a_loading_thread_draws_in_another_document() {
    // SAFETY: each document is used by its own thread; the model crosses once, as an address.
    unsafe {
        let made = std::thread::spawn(|| {
            let (doc, a) = open();
            assert_eq!(ruin_model3d_begin(doc, a), RUIN_OK);
            assert_eq!(ruin_view3d_style(doc, filled(GREEN, 0)), RUIN_OK);
            let size = v(3.0, 3.0, 3.0);
            assert_eq!(
                ruin_view3d_block(doc, HERE.translate, size, HERE.translate, HERE.translate, 0.0),
                RUIN_OK
            );
            let model = ruin_model3d_end(doc);
            ruin_document_free(doc);
            model as usize
        });
        let model = made.join().unwrap() as *mut RuinModel3d;
        let (doc, a) = open();
        assert_eq!(ruin_view3d_begin(doc, a), RUIN_OK);
        assert_eq!(ruin_view3d_model(doc, model, HERE, 1.0), RUIN_OK);
        assert_eq!(ruin_view3d_end(doc), RUIN_CHANGED);
        ruin_model3d_free(model);
        let c = pixels(doc);
        ruin_document_free(doc);
        same(
            &c,
            &by_rust(|doc, a| {
                doc.draw3d(a, |d| {
                    d.no_stroke().fill(color(GREEN)).block([0.0; 3], [3.0; 3]);
                });
            }),
        );
    }
}

const GRID: RuinVoxelGrid3d = RuinVoxelGrid3d {
    cells: [40, 12, 20],
    cell: 0.2,
    origin: v(-4.0, -1.2, -2.0),
    walls: true,
};
const ALL: RuinVoxelBox3d = RuinVoxelBox3d {
    first: [0; 3],
    size: [41, 13, 21],
};
const CORNERS: usize = 41 * 13 * 21;

fn hill([x, y, z]: [f32; 3]) -> f32 {
    (x * 0.9).sin() * 0.4 + (z * 0.7).cos() * 0.3 - y
}

/// Hills, their depths and colors by the corner.
fn hills() -> (Vec<f32>, Vec<u32>) {
    let mut out = (Vec::new(), Vec::new());
    for z in 0..21 {
        for y in 0..13 {
            for x in 0..41 {
                let depth = hill([-4.0 + x as f32 * 0.2, -1.2 + y as f32 * 0.2, -2.0 + z as f32 * 0.2]);
                out.0.push(depth);
                out.1.push(if depth < 0.4 { GREEN } else { 0xff40_6080 });
            }
        }
    }
    out
}

fn rust_hills() -> Voxels {
    let mut ground = Voxels::new([40, 12, 20], 0.2).at([-4.0, -1.2, -2.0]).walls(true);
    ground.fill(|p| {
        let depth = hill(p);
        Voxel::new(depth, color(if depth < 0.4 { GREEN } else { 0xff40_6080 }))
    });
    ground
}

fn draw_voxels(doc: *mut RuinDocument, a: RuinNode, ground: *mut RuinVoxels) {
    // SAFETY: both handles are live.
    unsafe {
        assert_eq!(ruin_view3d_begin(doc, a), RUIN_OK);
        assert_eq!(ruin_view3d_voxels(doc, ground, HERE, 1.0), RUIN_OK);
        assert_ne!(ruin_view3d_end(doc), RUIN_CHANGE_FAILED);
    }
}

#[test]
fn voxels_are_written_dug_and_built_from_c_as_in_rust() {
    // SAFETY: handles are live until freed, each once; arrays are as long as they're said to be.
    unsafe {
        let (doc, a) = open();
        let ground = ruin_voxels_new(&GRID);
        assert!(!ground.is_null());
        let (depths, colors) = hills();
        assert_eq!(
            ruin_voxels_write(ground, ALL, depths.as_ptr(), colors.as_ptr(), CORNERS),
            RUIN_OK
        );
        draw_voxels(doc, a, ground);
        let mut rust = rust_hills();
        let of = |g: &Voxels| {
            let g = g.clone();
            by_rust(move |doc, a| {
                doc.draw3d(a, |d| {
                    d.voxels(&g);
                });
            })
        };
        same(&pixels(doc), &of(&rust));

        // A click's ray finds the ground, and digs there.
        let (mut from, mut way, mut hit) = (v(0.0, 0.0, 0.0), v(0.0, 0.0, 0.0), RuinVoxelHit3d::default());
        assert_eq!(ruin_view3d_ray(doc, a, 80.0, 60.0, &mut from, &mut way), RUIN_OK);
        assert_eq!(from, v(EYE[0], EYE[1], EYE[2]));
        assert_eq!(ruin_voxels_hit(ground, from, way, &mut hit), RUIN_OK);
        assert!(hit.hit && hit.normal.y > 0.0, "{hit:?}");
        assert_eq!(ruin_voxels_dig(ground, hit.at, 0.8), RUIN_OK);
        assert_eq!(ruin_voxels_build(ground, v(2.0, 0.5, 0.0), 0.5, 0xff29_b4f0), RUIN_OK);
        assert_eq!(ruin_voxels_smooth(ground, v(-2.0, 0.2, 0.0), 1.0, 0.8), RUIN_OK);
        rust.dig([hit.at.x, hit.at.y, hit.at.z], 0.8);
        rust.build([2.0, 0.5, 0.0], 0.5, color(0xff29_b4f0));
        rust.smooth([-2.0, 0.2, 0.0], 1.0, 0.8);
        draw_voxels(doc, a, ground);
        let dug = pixels(doc);
        same(&dug, &of(&rust));
        let mut depth = 0.0;
        assert_eq!(ruin_voxels_at(ground, hit.at, &mut depth, null_mut()), RUIN_OK);
        assert!(depth < -0.5, "{depth} deep where it was dug");

        // Read out and written into others, they're the same ground.
        let (mut d, mut c) = (vec![0.0; CORNERS], vec![0; CORNERS]);
        assert_eq!(
            ruin_voxels_read(ground, ALL, d.as_mut_ptr(), c.as_mut_ptr(), CORNERS),
            RUIN_OK
        );
        let copy = ruin_voxels_new(&GRID);
        assert_eq!(ruin_voxels_write(copy, ALL, d.as_ptr(), c.as_ptr(), CORNERS), RUIN_OK);
        draw_voxels(doc, a, copy);
        assert_eq!(pixels(doc), dug);
        ruin_voxels_free(copy);

        // A few corners alone, one row of them, which nothing else changes with.
        let row = RuinVoxelBox3d {
            first: [3, 12, 4],
            size: [5, 1, 1],
        };
        assert_eq!(ruin_voxels_write(ground, row, [1.0; 5].as_ptr(), null(), 5), RUIN_OK);
        let mut after = vec![0.0; CORNERS];
        assert_eq!(
            ruin_voxels_read(ground, ALL, after.as_mut_ptr(), null_mut(), CORNERS),
            RUIN_OK
        );
        let changed: Vec<usize> = (0..CORNERS).filter(|&i| after[i] != d[i]).collect();
        let first = 3 + 41 * (12 + 13 * 4);
        assert_eq!(changed, (first..first + 5).collect::<Vec<_>>());
        ruin_voxels_free(ground);
        ruin_document_free(doc);
    }
}

/// So far out that the places of corners beside each other round to the same one, a corner is still itself: as many are
/// read and written as asked for, and no more.
#[test]
fn a_corner_is_its_number_however_far_out_the_voxels_are() {
    const MARK: f32 = 12345.0;
    // SAFETY: handles are live until freed, each once; arrays have more room than they're said to.
    unsafe {
        for (origin, cell) in [(1e7, 1.0), (1e6, 0.05), (-1e7, 1.0), (3e8, 0.2)] {
            let grid = RuinVoxelGrid3d {
                cells: [32, 8, 32],
                cell,
                origin: v(origin, origin, origin),
                walls: false,
            };
            let ground = ruin_voxels_new(&grid);
            assert!(!ground.is_null());
            let one = |x| RuinVoxelBox3d {
                first: [x, 3, 5],
                size: [1; 3],
            };
            for x in 0..=32 {
                let depth = x as f32 + 1.0;
                assert_eq!(ruin_voxels_write(ground, one(x), &depth, null(), 1), RUIN_OK);
            }
            for x in 0..=32 {
                let (mut depths, mut colors) = ([MARK; 64], [7; 64]);
                assert_eq!(
                    ruin_voxels_read(ground, one(x), depths.as_mut_ptr(), colors.as_mut_ptr(), 1),
                    RUIN_OK
                );
                assert_eq!(depths[0], x as f32 + 1.0, "corner {x} from {origin}, {cell} wide");
                assert!(depths[1..].iter().all(|&d| d == MARK) && colors[1..].iter().all(|&c| c == 7));
            }
            let past = RuinVoxelBox3d {
                first: [32, 0, 0],
                size: [2, 1, 1],
            };
            let mut depths = [MARK; 2];
            assert_eq!(
                ruin_voxels_read(ground, past, depths.as_mut_ptr(), null_mut(), 2),
                RUIN_ERROR_RANGE
            );
            assert_eq!(depths, [MARK; 2]);
            ruin_voxels_free(ground);
        }
    }
}

#[test]
fn a_scene_holds_meshes_models_and_voxels() {
    // SAFETY: handles are live until freed, each once; outputs are writable locals.
    unsafe {
        let (doc, a) = open();
        let ground = ruin_voxels_new(&GRID);
        let (depths, colors) = hills();
        assert_eq!(
            ruin_voxels_write(ground, ALL, depths.as_ptr(), colors.as_ptr(), CORNERS),
            RUIN_OK
        );
        let (mesh, model) = (mesh(), ruin_voxels_model(ground));
        let (mut terrain, mut sheet) = (0, 0);
        assert_eq!(ruin_scene_add_model(doc, a, 0, model, &mut terrain), RUIN_OK);
        assert_eq!(ruin_scene_add_mesh(doc, a, terrain, mesh, &mut sheet), RUIN_OK);
        let (name, value) = (RuinStr::of("fill"), RuinStr::of("white"));
        assert_eq!(
            ruin_scene_set_property(doc, a, sheet, RUIN_SCENE_OWN, name, value),
            RUIN_CHANGED
        );
        assert_eq!(ruin_scene_set_transform(doc, a, terrain, AT), RUIN_CHANGED);
        let before = pixels(doc);
        let scene = |ground: Voxels| {
            by_rust(move |doc, a| {
                let scene = doc.scene3d_mut(a).unwrap();
                let terrain = scene.add(Shape::model(&ground.model()));
                let sheet = scene.add_to(terrain, Shape::mesh(&rust_mesh())).unwrap();
                scene.set_property(sheet, "fill", "white").unwrap();
                scene.set_transform(terrain, rust(AT));
            })
        };
        let mut r = rust_hills();
        same(&before, &scene(r.clone()));

        // Dug, the node is given the new model.
        assert_eq!(ruin_voxels_dig(ground, v(1.0, 0.0, 1.0), 1.0), RUIN_OK);
        r.dig([1.0, 0.0, 1.0], 1.0);
        assert_eq!(pixels(doc), before, "a model stays as it was");
        let dug = ruin_voxels_model(ground);
        assert_eq!(ruin_scene_set_model(doc, a, terrain, dug), RUIN_CHANGED);
        same(&pixels(doc), &scene(r));
        assert_eq!(ruin_scene_set_mesh(doc, a, terrain, null()), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
        assert_eq!(ruin_scene_set_mesh(doc, a, 12345, mesh), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        for m in [model, dug] {
            ruin_model3d_free(m);
        }
        ruin_mesh3d_free(mesh);
        ruin_voxels_free(ground);
        ruin_document_free(doc);
    }
}

#[test]
fn what_c_gets_wrong_is_refused() {
    // SAFETY: handles are null or live; arrays are as long as they're said to be.
    unsafe {
        let (doc, a) = open();
        assert!(ruin_model3d_end(doc).is_null());
        assert_eq!(ruin_last_status(), RUIN_ERROR_STATE);
        assert_eq!(ruin_view3d_mesh(doc, null()), RUIN_ERROR_NULL);
        let good = mesh();
        assert_eq!(ruin_view3d_mesh(doc, good), RUIN_ERROR_STATE, "not recording");
        let points = [v(0.0, 0.0, 0.0); 3];
        for (indices, count) in [(&[0u32, 1, 3][..], 3), (&[0, 1][..], 2)] {
            let data = RuinMeshData3d {
                points: points.as_ptr(),
                point_count: 3,
                indices: indices.as_ptr(),
                index_count: count,
                ..Default::default()
            };
            assert!(ruin_mesh3d_new(&data).is_null());
            assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        }
        assert!(ruin_mesh3d_new(null()).is_null());

        // A recording that failed part way leaves nothing behind.
        assert_eq!(ruin_view3d_begin(doc, a), RUIN_OK);
        assert_eq!(ruin_view3d_least_width(doc, -1.0), RUIN_ERROR_RANGE);
        assert!(ruin_model3d_end(doc).is_null(), "a view's frame isn't a model");
        assert_eq!(ruin_view3d_mesh(doc, good), RUIN_OK, "and it's still being recorded");
        assert_eq!(ruin_view3d_model(doc, null(), HERE, 1.0), RUIN_ERROR_NULL);
        assert_eq!(ruin_model3d_begin(doc, a), RUIN_OK);
        let empty = ruin_model3d_end(doc);
        let nowhere = RuinTransform3d {
            translate: v(f32::NAN, 0.0, 0.0),
            ..HERE
        };
        assert_eq!(ruin_view3d_model(doc, empty, nowhere, 1.0), RUIN_ERROR_RANGE);
        assert_eq!(ruin_view3d_model(doc, empty, HERE, f32::NAN), RUIN_ERROR_RANGE);
        assert_eq!(ruin_view3d_model(doc, empty, HERE, 1.0), RUIN_OK);
        assert_eq!(ruin_view3d_end(doc), RUIN_CHANGED);

        for grid in [
            RuinVoxelGrid3d {
                cells: [0, 4, 4],
                ..GRID
            },
            RuinVoxelGrid3d {
                cells: [u32::MAX; 3],
                ..GRID
            },
            RuinVoxelGrid3d {
                cells: [1023, 1023, 1023],
                ..GRID
            },
            RuinVoxelGrid3d { cell: 0.0, ..GRID },
            RuinVoxelGrid3d { cell: f32::NAN, ..GRID },
        ] {
            assert!(ruin_voxels_new(&grid).is_null(), "{grid:?}");
            assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        }
        let ground = ruin_voxels_new(&GRID);
        let depths = vec![0.0; CORNERS];
        let past = RuinVoxelBox3d {
            first: [1, 0, 0],
            size: ALL.size,
        };
        let wide = RuinVoxelBox3d {
            first: [u32::MAX; 3],
            size: [u32::MAX; 3],
        };
        for (corners, count) in [
            (past, CORNERS),
            (wide, CORNERS),
            (ALL, CORNERS - 1),
            (RuinVoxelBox3d::default(), 0),
        ] {
            assert_eq!(
                ruin_voxels_write(ground, corners, depths.as_ptr(), null(), count),
                RUIN_ERROR_RANGE
            );
        }
        assert_eq!(ruin_voxels_write(ground, ALL, null(), null(), CORNERS), RUIN_ERROR_NULL);
        assert_eq!(ruin_voxels_dig(ground, v(0.0, 0.0, 0.0), 0.0), RUIN_ERROR_RANGE);
        assert_eq!(
            ruin_voxels_dig(ground, v(f32::INFINITY, 0.0, 0.0), 1.0),
            RUIN_ERROR_RANGE
        );
        assert_eq!(
            ruin_voxels_smooth(ground, v(0.0, 0.0, 0.0), 1.0, f32::NAN),
            RUIN_ERROR_RANGE
        );
        assert_eq!(
            ruin_voxels_at(ground, v(99.0, 0.0, 0.0), null_mut(), null_mut()),
            RUIN_ERROR_RANGE
        );
        assert_eq!(ruin_view3d_voxels(doc, null_mut(), HERE, 1.0), RUIN_ERROR_NULL);
        assert!(ruin_voxels_model(null_mut()).is_null());
        ruin_voxels_free(ground);
        ruin_voxels_free(null_mut());
        ruin_mesh3d_free(good);
        ruin_mesh3d_free(null_mut());
        ruin_model3d_free(empty);
        ruin_model3d_free(null_mut());
        ruin_document_free(doc);
    }
}

#[test]
fn a_grid_is_not_seen_through_solids_unless_asked() {
    let shot = |hidden: Option<f32>, grid: bool| {
        let (doc, a) = open();
        // SAFETY: the document is live until it's freed below.
        unsafe {
            assert_eq!(ruin_view3d_begin(doc, a), RUIN_OK);
            if let Some(share) = hidden {
                assert_eq!(ruin_view3d_hidden_lines(doc, share), RUIN_OK);
            }
            let block = filled(GREEN, 0);
            assert_eq!(ruin_view3d_style(doc, block), RUIN_OK);
            let (size, square) = (v(6.0, 3.0, 6.0), v(0.0, 0.0, 0.0));
            assert_eq!(
                ruin_view3d_block(doc, v(0.0, 1.5, 0.0), size, square, square, 0.0),
                RUIN_OK
            );
            let line = RuinStyle3d {
                stroke_on: true,
                stroke: 0xff00_00ff,
                width: RuinLength3d {
                    value: 2.0,
                    unit: RUIN_LENGTH3D_PX,
                },
                ..RuinStyle3d::default()
            };
            assert_eq!(ruin_view3d_style(doc, line), RUIN_OK);
            // Under the block, and no wider than it, so all of it is hidden.
            if grid {
                let (from, u, w) = (v(-2.0, 0.0, -2.0), v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0));
                assert_eq!(ruin_view3d_grid(doc, from, u, w, 4, 4), RUIN_OK);
            }
            assert_eq!(ruin_view3d_end(doc), RUIN_CHANGED);
            let out = pixels(doc);
            ruin_document_free(doc);
            out
        }
    };
    let bare = shot(None, false);
    same(&shot(None, true), &bare);
    assert_ne!(
        shot(Some(RUIN_HIDDEN_LINES), true),
        bare,
        "a share that's set is a grid's too"
    );
}
