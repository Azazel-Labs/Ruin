//! What a backend would draw: the writes replayed into plain memory, and each call's vertices and instances read out of it.

use super::*;
use crate::document::view3d::{Camera, Draw3d, Mesh, Model3d, Px, Stroke, Voxel, Voxels, World};
use crate::document::{Document, Viewport};
use crate::style::values::Color;

const PAGE: &str = "<body style='margin:0'><div id='a' style='width:200px;height:150px'></div><div id='b' style='width:100px;height:90px'></div></body>";
const VIEW: Viewport = Viewport {
    width: 240.0,
    height: 260.0,
    auto_height: false,
};

/// A backend's buffers, in memory.
#[derive(Default)]
struct Replay {
    buffers: HashMap<u32, Vec<u8>>,
}

/// What a run of calls alike draws: every vertex an index names, and every instance.
#[derive(Debug, PartialEq)]
struct Drawn {
    pipeline: Pipeline3d,
    uniforms: [f32; UNIFORM_FLOATS],
    vertices: Vec<u8>,
    instances: Vec<u8>,
}

/// The bytes a vertex and an instance of `pipeline` take.
fn strides(pipeline: Pipeline3d) -> (u64, u64) {
    match pipeline {
        Pipeline3d::Block | Pipeline3d::FadedBlock => (CUBE_VERTEX_STRIDE, BLOCK_STRIDE),
        Pipeline3d::Round | Pipeline3d::FadedRound => (CAPSULE_VERTEX_STRIDE, ROUND_STRIDE),
        Pipeline3d::Mesh | Pipeline3d::FadedMesh => (MESH_STRIDE, 0),
        Pipeline3d::Flat | Pipeline3d::Hidden => (FLAT_STRIDE, 0),
    }
}

impl Replay {
    /// Does what a backend does, and returns what each view's pass draws, and the bytes written into buffers.
    fn draw(&mut self, passes: &mut Passes3d) -> (Vec<Vec<Drawn>>, usize) {
        let mut written = 0;
        for id in passes.drops() {
            self.buffers.remove(id);
        }
        for w in passes.writes() {
            let buffer = self.buffers.entry(w.buffer).or_insert_with(|| vec![0; w.size as usize]);
            assert_eq!(buffer.len() as u64, w.size, "a buffer changed size");
            assert!(w.offset.is_multiple_of(4) && w.bytes.len().is_multiple_of(4));
            buffer[w.offset as usize..][..w.bytes.len()].copy_from_slice(w.bytes);
            written += w.bytes.len();
        }
        let drawn = passes.passes().iter().map(|p| self.pass(passes, p)).collect();
        passes.clear();
        (drawn, written)
    }

    fn pass(&self, passes: &Passes3d, pass: &Pass3d) -> Vec<Drawn> {
        let mut out: Vec<Drawn> = Vec::new();
        for c in &passes.calls()[pass.calls.clone()] {
            let (vertex, instance) = strides(c.pipeline);
            let part = |(id, offset): (u32, u64), at: u64, len: u64| {
                &self.buffers[&id][(offset + at) as usize..(offset + at + len) as usize]
            };
            let indices = part(
                (c.indices, 0),
                u64::from(c.first_index) * 4,
                u64::from(c.index_count) * 4,
            );
            let vertices = (indices.as_chunks::<4>().0.iter())
                .flat_map(|i| part(c.vertices, u64::from(u32::from_le_bytes(*i)) * vertex, vertex))
                .copied()
                .collect::<Vec<u8>>();
            assert_eq!(c.instances.is_some(), instance > 0);
            let instances = (c.instances).map_or(&[][..], |at| part(at, 0, u64::from(c.instance_count) * instance));
            let uniforms = passes.uniforms()[c.uniforms as usize];
            match out.last_mut() {
                // Triangles kept in other places than a fresh view's may take other runs.
                Some(l) if l.pipeline == c.pipeline && l.uniforms == uniforms && instance == 0 => {
                    l.vertices.extend(vertices);
                }
                _ => out.push(Drawn {
                    pipeline: c.pipeline,
                    uniforms,
                    vertices,
                    instances: instances.to_vec(),
                }),
            }
        }
        out
    }
}

/// What `doc` draws in a core made for this frame alone.
fn fresh(doc: &mut Document) -> Vec<Vec<Drawn>> {
    let (mut core, mut passes) = (RenderCore::new(4096), Passes3d::new());
    prepare(doc, &mut core);
    passes.update(&core, core.texture_writes());
    Replay::default().draw(&mut passes).0
}

fn prepare(doc: &mut Document, core: &mut RenderCore) {
    doc.update(VIEW);
    let (frame, engine) = doc.current_with_engine().unwrap();
    let list = frame.display_list.scaled(1.0);
    core.prepare(&list, engine);
}

fn house(d: &mut Draw3d<'_>) {
    d.fill(Color::WHITE).block([0.0, 0.5, 0.0], [1.0, 1.0, 1.0]);
    d.fill(Color::from_hex(0xf4a259)).sphere([0.0, 1.4, 0.0], World(0.4));
    d.stroke(Stroke::px(2.0).color(Color::WHITE).hidden(0.3))
        .ring([0.0, 0.1, 0.0], World(1.2));
}

struct Scene {
    hill: Arc<Mesh>,
    house: Model3d,
    ground: Voxels,
}

impl Scene {
    fn new() -> Scene {
        let points = vec![[-9.0, 0.0, -9.0], [9.0, 1.0, -9.0], [9.0, 0.0, 9.0], [-9.0, 2.0, 9.0]];
        let mut ground = Voxels::new([12, 8, 12], 1.0).at([-6.0, -4.0, -6.0]);
        ground.fill(|[_, y, _]| Voxel::new(0.2 - y, Color::from_hex(0x5a7f3c)));
        Scene {
            hill: Arc::new(Mesh::new(points, vec![[0, 1, 2], [0, 2, 3]])),
            house: Model3d::record(house),
            ground,
        }
    }

    /// Frame `i`: more or fewer of everything, and a house that fades.
    fn draw(&self, d: &mut Draw3d<'_>, i: usize) {
        for k in 0..(i * 5) % 7 {
            let x = k as f32 - 3.0;
            d.fill(Color::from_hex(0x3dd6c6)).sphere([x, 1.0, i as f32], World(0.3));
            d.stroke(Stroke::px(1.0).color(Color::WHITE))
                .ring([x, 0.0, 0.0], Px(9.0 + i as f32));
        }
        if i != 3 {
            d.mesh(&self.hill);
        }
        d.voxels(&self.ground);
        for k in 0..=i % 3 {
            let opacity = if k == 1 { 0.5 } else { 1.0 };
            d.model(&self.house).at([k as f32 * 3.0, 0.0, 2.0]).fade(opacity);
        }
        d.fill(Color::WHITE).disc([0.0, 3.0, 0.0], Px(6.0)).facing_camera();
    }
}

/// Views changed frame after frame, in buffers kept from one to the next, draw what buffers made for the frame do.
#[test]
fn buffers_kept_draw_what_fresh_ones_do() {
    let mut doc = Document::from_html("passes3d", PAGE);
    doc.update(VIEW);
    let [a, b] = ["a", "b"].map(|id| doc.element_by_id(id).unwrap());
    let mut scene = Scene::new();
    let (mut core, mut passes, mut replay) = (RenderCore::new(4096), Passes3d::new(), Replay::default());
    let mut kinds = HashSet::new();
    for i in 0..8 {
        if i % 2 == 1 {
            scene.ground.dig([i as f32 - 4.0, 0.0, 0.0], 1.4);
        }
        doc.set_camera3d(a, Camera::orbit([0.0; 3], 20.0 + 9.0 * i as f32, 35.0, 18.0));
        doc.set_camera3d(b, Camera::orbit([0.0; 3], 80.0, 50.0, 12.0));
        doc.draw3d(a, |d| scene.draw(d, i));
        doc.draw3d(b, |d| scene.draw(d, i / 2));
        prepare(&mut doc, &mut core);
        passes.update(&core, core.texture_writes());
        // Twice before it's drawn is as good as once.
        passes.update(&core, core.texture_writes());
        let (kept, _) = replay.draw(&mut passes);
        core.clear_writes();
        kinds.extend(kept.iter().flatten().map(|d| d.pipeline));
        let made = fresh(&mut doc);
        // A view that didn't change isn't drawn again.
        assert!(!kept.is_empty() && kept.len() <= made.len(), "frame {i}");
        for k in &kept {
            assert!(
                made.contains(k),
                "frame {i}: a view draws something else than a fresh one"
            );
        }
    }
    for kind in [
        Pipeline3d::Block,
        Pipeline3d::Round,
        Pipeline3d::Mesh,
        Pipeline3d::FadedBlock,
        Pipeline3d::FadedRound,
        Pipeline3d::Flat,
        Pipeline3d::Hidden,
    ] {
        assert!(kinds.contains(&kind), "nothing drew {kind:?}");
    }
    // Once the views are gone, so is all but the unit meshes.
    for v in [a, b] {
        doc.remove(v).unwrap();
    }
    prepare(&mut doc, &mut core);
    passes.update(&core, core.texture_writes());
    assert!(replay.draw(&mut passes).0.is_empty());
    let units = passes.capsules.iter().flatten().count() + usize::from(passes.cube.is_some());
    assert_eq!(replay.buffers.len(), units * 2);
}

/// A faded model is drawn clear first, a hair farther than it is, so that its own shapes hide each other.
#[test]
fn a_faded_model_leaves_its_depth_before_its_colors() {
    let mut doc = Document::from_html("passes3d-faded", PAGE);
    doc.update(VIEW);
    let a = doc.element_by_id("a").unwrap();
    let house = Model3d::record(house);
    doc.set_camera3d(a, Camera::orbit([0.0; 3], 20.0, 35.0, 18.0));
    doc.draw3d(a, |d| {
        d.model(&house).fade(0.5);
        d.model(&house).at([3.0, 0.0, 0.0]);
    });
    let drawn = fresh(&mut doc).remove(0);
    let solids: Vec<_> = (drawn.iter())
        .filter(|d| !matches!(d.pipeline, Pipeline3d::Flat | Pipeline3d::Hidden))
        .map(|d| (d.pipeline, d.uniforms[OPACITY]))
        .collect();
    assert_eq!(
        solids,
        [
            (Pipeline3d::Block, 1.0),
            (Pipeline3d::Round, 1.0),
            (Pipeline3d::FadedBlock, 0.0),
            (Pipeline3d::FadedRound, 0.0),
            (Pipeline3d::FadedBlock, 0.5),
            (Pipeline3d::FadedRound, 0.5),
        ]
    );
    let near = |k: usize| drawn[k].uniforms[NEAR];
    assert!(near(2) < near(4) && near(2) > near(4) * 0.999);
}

/// A camera that moves writes uniforms alone, not a byte of geometry.
#[test]
fn a_camera_that_moves_writes_no_buffer() {
    let mut doc = Document::from_html("passes3d-camera", PAGE);
    doc.update(VIEW);
    let a = doc.element_by_id("a").unwrap();
    let scene = Scene::new();
    let (mut core, mut passes, mut replay) = (RenderCore::new(4096), Passes3d::new(), Replay::default());
    doc.set_camera3d(a, Camera::orbit([0.0; 3], 20.0, 35.0, 18.0));
    doc.draw3d(a, |d| scene.draw(d, 2));
    let mut wrote = Vec::new();
    for i in 0..3 {
        doc.set_camera3d(a, Camera::orbit([0.0; 3], 20.0 + i as f32, 35.0, 18.0));
        prepare(&mut doc, &mut core);
        passes.update(&core, core.texture_writes());
        let (drawn, bytes) = replay.draw(&mut passes);
        core.clear_writes();
        assert_eq!(drawn.len(), 1, "frame {i}");
        wrote.push(bytes);
    }
    assert!(wrote[0] > 10_000, "{wrote:?}");
    assert_eq!(wrote[1..], [0, 0]);
}

/// A frame that writes as much as the last does it in the room the last one had, and a scene's first frame doesn't keep
/// what it needed.
#[test]
fn room_for_writes_is_kept_while_frames_need_it() {
    let mut passes = Passes3d::new();
    let mut frame = |bytes: usize| {
        passes.pending.bytes.resize(bytes, 0);
        passes.clear();
        passes.pending.bytes.capacity()
    };
    let room = frame(9 << 20);
    assert!(room >= 9 << 20);
    assert_eq!([frame(9 << 20), frame(8 << 20)], [room; 2]);
    assert!((SCRATCH..4 * SCRATCH).contains(&frame(100)));
}
