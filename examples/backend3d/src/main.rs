//! Ruin's 3D views drawn on a GPU by an engine of its own, which knows Ruin by its C API alone. It draws a small village
//! with ground to dig, frame after frame, and checks each against the pixels the C API draws on the CPU.
//!
//! `cargo run --manifest-path examples/backend3d/Cargo.toml -- out-dir` writes both pictures of each frame there, as PPM.
//! Without a GPU it says so and passes.

mod gpu;

use std::ptr::{null, null_mut};

use gpu::{Backend, Cost, list};
use ruin_capi::{document::*, ffi::*, models3d::*, passes3d::*, render::*, scenes3d::*, views3d::*, voxels3d::*};

const SIZE: (u32, u32) = (800, 500);
const PAGE: &str =
    "<body style='margin:0;background:#9cc4e4'><div id=stage style='width:800px;height:500px'></div></body>";
const CELLS: [u32; 3] = [64, 20, 64];
const SQUARE: RuinVec3 = v(0.0, 0.0, 0.0);

const fn v(x: f32, y: f32, z: f32) -> RuinVec3 {
    RuinVec3 { x, y, z }
}

const fn world(value: f32) -> RuinLength3d {
    RuinLength3d {
        value,
        unit: RUIN_LENGTH3D_WORLD,
    }
}

fn place(at: RuinVec3, turn: f32, size: f32) -> RuinTransform3d {
    RuinTransform3d {
        translate: at,
        rotate: [0.0, (turn / 2.0).sin(), 0.0, (turn / 2.0).cos()],
        scale: v(size, size, size),
    }
}

fn ok(status: RuinStatus) {
    assert_eq!(status, RUIN_OK, "a call to Ruin failed");
}

fn set(change: RuinChange) {
    assert_ne!(change, RUIN_CHANGE_FAILED, "a call to Ruin that sets something failed");
}

struct Village {
    doc: *mut RuinDocument,
    stage: RuinNode,
    ground: *mut RuinVoxels,
    house: *mut RuinModel3d,
    pond: *mut RuinMesh3d,
}

/// A fill, and an outline where `line` isn't 0 pixels wide.
unsafe fn style(doc: *mut RuinDocument, fill: u32, line: f32) {
    // SAFETY: the style is plain data, and the document live.
    unsafe {
        let mut s: RuinStyle3d = std::mem::zeroed();
        (s.fill_on, s.fill) = (true, fill);
        (s.stroke_on, s.stroke, s.width.value) = (line > 0.0, 0xff20_2830, line);
        ok(ruin_view3d_style(doc, s));
    }
}

impl Village {
    unsafe fn new() -> Village {
        // SAFETY: the arrays are as long as is said, and the document is live.
        unsafe {
            let doc = ruin_document_from_html(RuinStr::of(PAGE));
            let stage = ruin_document_element(doc, RuinStr::of("stage"));
            look(doc, stage, 0.0);

            ok(ruin_model3d_begin(doc, stage));
            style(doc, 0xffb8_d4e4, 0.0);
            ok(ruin_view3d_block(
                doc,
                v(0.0, 0.9, 0.0),
                v(3.0, 1.8, 2.2),
                SQUARE,
                SQUARE,
                0.0,
            ));
            style(doc, 0xff3c_55b4, 1.5);
            ok(ruin_view3d_block(
                doc,
                v(0.0, 2.4, 0.0),
                v(3.5, 1.2, 2.6),
                SQUARE,
                SQUARE,
                1.0,
            ));
            style(doc, 0xff50_b070, 0.0);
            ok(ruin_view3d_sphere(doc, v(2.6, 1.6, 0.4), world(0.9)));
            ok(ruin_view3d_capsule(doc, v(2.6, 0.0, 0.4), v(2.6, 1.2, 0.4), world(0.2)));
            let house = ruin_model3d_end(doc);

            let points = [
                v(4.0, 0.3, 4.0),
                v(11.0, 0.3, 5.0),
                v(10.0, 0.3, 11.0),
                v(3.0, 0.3, 10.0),
            ];
            let indices = [0, 2, 1, 0, 3, 2];
            let pond = ruin_mesh3d_new(&RuinMeshData3d {
                points: points.as_ptr(),
                point_count: points.len(),
                indices: indices.as_ptr(),
                index_count: indices.len(),
                colors: null(),
                normals: null(),
                matte: false,
            });

            let ground = ruin_voxels_new(&RuinVoxelGrid3d {
                cells: CELLS,
                cell: 0.5,
                origin: v(-16.0, -7.0, -16.0),
                walls: true,
            });
            let corners = CELLS.map(|c| c + 1);
            let (mut depths, mut colors) = (Vec::new(), Vec::new());
            for z in 0..corners[2] {
                for y in 0..corners[1] {
                    for x in 0..corners[0] {
                        let at = [x, y, z].map(|c| c as f32 * 0.5);
                        let depth = (at[0] * 0.5).sin() * 0.5 + (at[2] * 0.4).cos() * 0.4 - (at[1] - 7.0);
                        depths.push(depth);
                        colors.push(if depth < 0.6 { 0xff4a_9f6f } else { 0xff3f_6186 });
                    }
                }
            }
            let all = RuinVoxelBox3d {
                first: [0; 3],
                size: corners,
            };
            ok(ruin_voxels_write(
                ground,
                all,
                depths.as_ptr(),
                colors.as_ptr(),
                depths.len(),
            ));
            assert!(!house.is_null() && !pond.is_null() && !ground.is_null());
            Village {
                doc,
                stage,
                ground,
                house,
                pond,
            }
        }
    }

    unsafe fn draw(&self, fade: f32) {
        // SAFETY: all of it is live.
        unsafe {
            let doc = self.doc;
            ok(ruin_view3d_begin(doc, self.stage));
            ok(ruin_view3d_voxels(doc, self.ground, place(SQUARE, 0.0, 1.0), 1.0));
            for (x, z, turn) in [(-9.0, -6.0, 0.4), (0.0, -9.0, 1.2), (8.0, -4.0, 2.6), (-6.0, 6.0, 5.0)] {
                ok(ruin_view3d_model(doc, self.house, place(v(x, 0.3, z), turn, 1.0), 1.0));
            }
            ok(ruin_view3d_model(
                doc,
                self.house,
                place(v(0.0, 0.8, 0.0), 0.0, 1.6),
                fade,
            ));
            style(doc, 0x90d8_a050, 3.0);
            ok(ruin_view3d_mesh(doc, self.pond));
            ok(ruin_view3d_segment(doc, v(-14.0, 1.5, 12.0), v(14.0, 1.5, -12.0)));
            ok(ruin_view3d_text(
                doc,
                v(0.0, 7.0, 0.0),
                RuinStr::of("The village"),
                RuinLength3d {
                    value: 20.0,
                    unit: RUIN_LENGTH3D_PX,
                },
                SQUARE,
                SQUARE,
            ));
            set(ruin_view3d_end(doc));
        }
    }
}

unsafe fn look(doc: *mut RuinDocument, stage: RuinNode, yaw: f32) {
    let camera = RuinCamera {
        eye: v(yaw.sin() * 30.0, 20.0, yaw.cos() * 30.0),
        target: v(0.0, 0.0, 0.0),
        up: v(0.0, 1.0, 0.0),
        fov_deg: 45.0,
        near_plane: 0.5,
        height: 0.0,
    };
    // SAFETY: the caller's document is live.
    unsafe { set(ruin_view3d_set_camera(doc, stage, camera)) }
}

/// A frame of the document in both cores: `gpu`'s drawn by the backend, `cpu`'s pixels as they come. They must be alike.
unsafe fn frame(
    name: &str,
    doc: *mut RuinDocument,
    (gpu, cpu): (*mut RuinCore, *mut RuinCore),
    backend: &mut Backend,
    out: Option<&str>,
) -> Cost {
    // SAFETY: the document and the cores are live, and the writes are read before the cores change.
    unsafe {
        assert_ne!(ruin_document_update(doc, SIZE.0, SIZE.1, 1.0), RUIN_DAMAGE_ERROR);
        ok(ruin_core_update(gpu, doc));
        ok(ruin_core_update(cpu, doc));
        let id = list(gpu, ruin_core_passes3d)[0].texture;
        let cost = backend.draw(gpu);
        let (drawn, width) = backend.read(id);
        let write = list(cpu, ruin_core_texture_writes)[0];
        let want = std::slice::from_raw_parts(write.pixels, write.len);
        assert_eq!((drawn.len(), width), (want.len(), write.width));
        let differ = drawn.iter().zip(want).map(|(a, b)| a.abs_diff(*b));
        let mean = differ.clone().map(f64::from).sum::<f64>() / want.len() as f64;
        let off = differ
            .collect::<Vec<_>>()
            .chunks(4)
            .filter(|p| p.iter().any(|d| *d > 3))
            .count();
        let off = off as f64 / (want.len() / 4) as f64;
        println!(
            "{name}: {:>7} bytes of geometry, {} of uniforms, {} draws, for {} of pixels; {:.2}% of pixels differ, by {mean:.2} of 255 over all",
            cost.buffer_bytes,
            cost.uniform_bytes,
            cost.calls,
            want.len(),
            off * 100.0,
        );
        if let Some(dir) = out {
            for (which, pixels) in [("gpu", &drawn[..]), ("cpu", want)] {
                let mut ppm = format!("P6 {width} {} 255\n", want.len() / 4 / width as usize).into_bytes();
                ppm.extend(pixels.chunks(4).flat_map(|p| &p[..3]));
                std::fs::write(format!("{dir}/{name}-{which}.ppm"), ppm).expect("the picture is written");
            }
        }
        // As Ruin's own GPU tests allow: the two smooth edges each with its own samples.
        assert!(off < 0.06 && mean < 1.5, "{name} isn't what the CPU draws");
        ok(ruin_core_clear_writes(cpu));
        cost
    }
}

fn main() {
    let out = std::env::args().nth(1);
    let Some(mut backend) = Backend::new() else {
        println!("no GPU: nothing to check");
        return;
    };
    // SAFETY: everything made is live until it's freed at the end, once.
    unsafe {
        let village = Village::new();
        let (doc, cores) = (village.doc, (ruin_core_new(8192), ruin_core_new(8192)));
        set(ruin_core_set_draws_3d(cores.0, true));
        village.draw(1.0);
        let mut frame = |name: &str| frame(name, doc, cores, &mut backend, out.as_deref());
        let first = frame("first");
        look(doc, village.stage, 0.3);
        let moved = frame("moved");
        ok(ruin_voxels_dig(village.ground, v(2.0, 0.5, 9.0), 3.0));
        village.draw(1.0);
        let dug = frame("dug");
        village.draw(0.4);
        let faded = frame("faded");
        assert_eq!((moved.buffer_bytes, faded.buffer_bytes), (0, 0));
        assert!(
            dug.buffer_bytes * 2 < first.buffer_bytes,
            "digging wrote most of the ground again"
        );

        ruin_core_free(cores.0);
        ruin_core_free(cores.1);
        ruin_voxels_free(village.ground);
        ruin_mesh3d_free(village.pond);
        ruin_model3d_free(village.house);
        ruin_document_free(doc);
    }
    println!("backend3d: ok");
}
