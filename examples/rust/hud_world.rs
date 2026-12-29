//! Emberfall's world, drawn by the game as a game draws its own: the HUD's page has a `canvas` under everything
//! (`#world`), and the host hands it to [`World`] each frame. On the GPU it's one full-screen pass of a shader of
//! the game's own (`hud_world.wgsl`), one fragment a pixel, between Ruin's passes; on the CPU it's the same math
//! in Rust, so both draw the same. Ruin draws only the HUD over it.
//!
//! The world is a function of the time, the canvas's size, how many embers the stress level asks for and when
//! the rift was last hit, which the app sets ([`World::set_embers`], [`World::hit`]); the host may draw it on a
//! thread of its own.

use std::f32::consts::{FRAC_1_SQRT_2, SQRT_2, TAU};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use super::{CanvasDraw, Canvases, HostSlot, Image, wgpu};

const SHADER: &str = include_str!("hud_world.wgsl");

/// Lanes of embers along their path, this many CSS pixels wide.
const LANE: f32 = 16.0;
/// Places for embers in a lane, at most: the hash of a place is `lane * 64 + place`.
const PLACES: u32 = 64;

/// The world, for the host to draw in the page's canvas.
pub struct World {
    embers: AtomicU32,
    /// The page times the rift and the player were last hit at, as `f64` bits.
    hit_at: AtomicU64,
    hurt_at: AtomicU64,
    gpu: Mutex<Option<Gpu>>,
    cpu: Mutex<Cpu>,
}

/// The pipeline, made for the target's format when first drawn.
struct Gpu {
    format: wgpu::TextureFormat,
    pipeline: wgpu::RenderPipeline,
    buffer: wgpu::Buffer,
    bind: wgpu::BindGroup,
}

/// What the CPU keeps between frames: the part of the world that doesn't move, for the region it was drawn for.
#[derive(Default)]
struct Cpu {
    key: Option<[u32; 9]>,
    /// Each pixel's color before the stars, the aura, the embers and the vignette, and how much of the stars
    /// shows through what's over them.
    still: Vec<[f32; 4]>,
    /// A frame's light, then color, as it's made.
    work: Vec<[f32; 3]>,
}

impl World {
    pub fn new(embers: usize) -> World {
        World {
            embers: AtomicU32::new(embers as u32),
            hit_at: AtomicU64::new(f64::NEG_INFINITY.to_bits()),
            hurt_at: AtomicU64::new(f64::NEG_INFINITY.to_bits()),
            gpu: Mutex::new(None),
            cpu: Mutex::new(Cpu::default()),
        }
    }

    /// How many embers rise from the floor.
    pub fn set_embers(&self, embers: usize) {
        self.embers.store(embers as u32, Ordering::Relaxed);
    }

    /// The rift's been hit at page time `time`: it flashes.
    pub fn hit(&self, time: f64) {
        self.hit_at.store(time.to_bits(), Ordering::Relaxed);
    }

    /// The player's been hit at page time `time`: the screen's edges flash red.
    pub fn hurt(&self, time: f64) {
        self.hurt_at.store(time.to_bits(), Ordering::Relaxed);
    }

    /// The uniform: the canvas's box in target pixels, its size in CSS pixels with the scale and time, the
    /// embers' lanes, places a lane and the chance a place has one, and the seconds since the rift and the
    /// player were hit.
    #[rustfmt::skip]
    fn uniform(&self, rect: [f32; 4], scale: f32, time: f64) -> [f32; 16] {
        let size = [rect[2] / scale, rect[3] / scale];
        let [lanes, per, chance] = ember_lanes(self.embers.load(Ordering::Relaxed), size[0]);
        let since = |at: &AtomicU64| (time - f64::from_bits(at.load(Ordering::Relaxed))).min(1e6) as f32;
        let (hit, hurt) = (since(&self.hit_at), since(&self.hurt_at));
        // The shader's `World`, a vec4 a row.
        [
            rect[0], rect[1], rect[2], rect[3],
            size[0], size[1], scale, time as f32,
            lanes, per, chance, hit,
            hurt, 0.0, 0.0, 0.0,
        ]
    }
}

/// The embers' lanes for `n` of them on a page `width` wide: how many lanes, how many places a lane, and the
/// chance each place has one.
fn ember_lanes(n: u32, width: f32) -> [f32; 3] {
    let lanes = (1.05 * width / LANE).ceil().max(1.0);
    let per = (n as f32 / lanes).ceil().min(PLACES as f32);
    let chance = if per > 0.0 { n as f32 / (lanes * per) } else { 0.0 };
    [lanes, per, chance]
}

impl Canvases for World {
    fn draw(&self, gpu: &CanvasDraw<'_>, encoder: &mut wgpu::CommandEncoder) {
        let draw = gpu.draw;
        let format = draw.target.texture().format();
        let mut state = self.gpu.lock().unwrap_or_else(|e| e.into_inner());
        if state.as_ref().is_none_or(|s| s.format != format) {
            *state = Some(Gpu::new(gpu.device, format));
        }
        let state = state.as_ref().expect("just made");
        let u = self.uniform(draw.rect, gpu.scale, gpu.time);
        gpu.queue.write_buffer(&state.buffer, 0, &f32s_bytes(&u));
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("emberfall world"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: draw.target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        let [x, y, w, h] = draw.scissor;
        pass.set_scissor_rect(x, y, w, h);
        pass.set_pipeline(&state.pipeline);
        pass.set_bind_group(0, &state.bind, &[]);
        pass.draw(0..3, 0..1);
    }

    fn paint(&self, slot: &HostSlot, time: f64, scale: f32) -> Option<Image> {
        let r = slot.shape.rect;
        let u = self.uniform([r.x, r.y, r.w, r.h], scale, time);
        let mut cpu = self.cpu.lock().unwrap_or_else(|e| e.into_inner());
        Some(cpu.paint(slot.region, &u))
    }

    fn gpu_lost(&self) -> bool {
        *self.gpu.lock().unwrap_or_else(|e| e.into_inner()) = None;
        true
    }
}

fn f32s_bytes(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|f| f.to_le_bytes()).collect()
}

impl Gpu {
    fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Gpu {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("emberfall world"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("emberfall world"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("emberfall world"),
            size: 64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("emberfall world"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("emberfall world"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("emberfall world"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        Gpu {
            format,
            pipeline,
            buffer,
            bind,
        }
    }
}

impl Cpu {
    /// The world over `region` (device pixels: x, y, width, height) for uniform `u`, as the shader draws it.
    fn paint(&mut self, region: (u32, u32, u32, u32), u: &[f32; 16]) -> Image {
        let (x0, y0, w, h) = region;
        let n = (w * h) as usize;
        let [rx, ry, _, _, sw, sh, s, t, lanes, per, chance, hit, hurt, ..] = *u;
        let size = [sw, sh];
        let at = |x: u32, y: u32| [(x as f32 + 0.5 - rx) / s, (y as f32 + 0.5 - ry) / s];
        let [a, b, c, d, e] = [rx, ry, sw, sh, s].map(f32::to_bits);
        let key = [x0, y0, w, h, a, b, c, d, e];
        if self.key != Some(key) {
            self.key = Some(key);
            self.still.clear();
            let columns: Vec<Column> = (x0..x0 + w).map(|x| Column::of(at(x, y0)[0], size)).collect();
            for y in y0..y0 + h {
                let row = Row::of(at(x0, y)[1], size, s);
                self.still.extend(columns.iter().map(|column| {
                    let (c, through) = still(column, &row, size, s);
                    [c[0], c[1], c[2], through]
                }));
            }
        }
        self.work.clear();
        self.work.resize(n, [0.0; 3]);
        // A pixel of the region, by CSS position: the device pixels within `reach` of `c`.
        let around = |c: [f32; 2], reach: f32| {
            let lo = |v: f32, r0: f32, origin: u32, len: u32| {
                ((((v - reach) * s + r0 - 0.5).floor().max(origin as f32)) as u32).min(origin + len)
            };
            let hi = |v: f32, r0: f32, origin: u32, len: u32| {
                ((((v + reach) * s + r0 + 0.5).ceil().max(origin as f32)) as u32).min(origin + len)
            };
            (
                lo(c[0], rx, x0, w)..hi(c[0], rx, x0, w),
                lo(c[1], ry, y0, h)..hi(c[1], ry, y0, h),
            )
        };
        // The stars, each within 6 pixels of its own, in its cell.
        let q0 = at(x0, y0);
        let q1 = at(x0 + w, y0 + h);
        let (cx0, cy0) = ((q0[0] / 34.0).floor() as i32, (q0[1] / 34.0).floor() as i32);
        let (cx1, cy1) = ((q1[0] / 34.0).floor() as i32, (q1[1] / 34.0).floor() as i32);
        for cy in cy0..=cy1 {
            for cx in cx0..=cx1 {
                let Some(star) = Star::of(cx, cy) else { continue };
                let (xs, ys) = around(star.at, 6.0);
                for y in ys {
                    for x in xs.clone() {
                        let q = at(x, y);
                        let i = ((y - y0) * w + (x - x0)) as usize;
                        let light = star.light(q, size, s, t);
                        let through = self.still[i][3];
                        let l = &mut self.work[i];
                        for k in 0..3 {
                            l[k] += through * light[k];
                        }
                    }
                }
            }
        }
        // Then the still world under them, and the rift and its aura over both, where they reach.
        for (l, st) in self.work.iter_mut().zip(&self.still) {
            *l = [st[0] + l[0], st[1] + l[1], st[2] + l[2]];
        }
        let (xs, ys) = around([0.5 * sw, 0.36 * sh], AURA);
        for y in ys {
            for x in xs.clone() {
                let i = ((y - y0) * w + (x - x0)) as usize;
                let q = at(x, y);
                let c = over(self.work[i], aura(q, size, t));
                self.work[i] = over(c, rift(q, size, s, t, hit));
            }
        }
        // The embers, added.
        let per = per as u32;
        for lane in 0..lanes as u32 {
            for k in 0..per {
                let Some(e) = Ember::of(lane, k, chance, size, t) else {
                    continue;
                };
                let (xs, ys) = around(e.at, e.reach());
                for y in ys {
                    for x in xs.clone() {
                        let q = at(x, y);
                        if q[1] < size[1] - 548.0 {
                            continue;
                        }
                        let light = e.light(q, s);
                        let l = &mut self.work[((y - y0) * w + (x - x0)) as usize];
                        for k in 0..3 {
                            l[k] += light[k];
                        }
                    }
                }
            }
        }
        // And the vignette over all, and the flash when the player's hit.
        let mut pixels = Vec::with_capacity(n * 4);
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                let q = at(x, y);
                let c = over(self.work[((y - y0) * w + (x - x0)) as usize], vignette(q, size));
                let c = over(c, hurt_flash(q, size, hurt));
                for v in c {
                    pixels.push((v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
                }
                pixels.push(255);
            }
        }
        Image {
            width: w,
            height: h,
            pixels,
        }
    }
}

type V3 = [f32; 3];
type V4 = [f32; 4];

const fn rgb(r: f32, g: f32, b: f32) -> V3 {
    [r / 255.0, g / 255.0, b / 255.0]
}

fn mix3(a: V3, b: V3, t: f32) -> V3 {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn mix4(a: V4, b: V4, t: f32) -> V4 {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
        a[3] + (b[3] - a[3]) * t,
    ]
}

fn clamp01(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = clamp01((x - e0) / (e1 - e0));
    t * t * (3.0 - 2.0 * t)
}

fn length(v: [f32; 2]) -> f32 {
    (v[0] * v[0] + v[1] * v[1]).sqrt()
}

/// WGSL's `sign`: 0 at 0.
fn sign(x: f32) -> f32 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        0.0
    }
}

fn over(under: V3, top: V4) -> V3 {
    let k = 1.0 - top[3];
    [top[0] + under[0] * k, top[1] + under[1] * k, top[2] + under[2] * k]
}

fn pm(c: V3, a: f32) -> V4 {
    [c[0] * a, c[1] * a, c[2] * a, a]
}

/// What the pixels of a row share of the still world, which the shader works out for each.
struct Row {
    y: f32,
    sky: V3,
    /// How far down from the haze's middle, and whether the haze is there.
    haze: (f32, f32),
    /// The far ridge's color, then the near one's, where they are.
    ridges: [Option<V3>; 2],
    floor: Option<Floor>,
    glow: V4,
}

/// What the pixels of a column share.
struct Column {
    x: f32,
    haze: f32,
    ridges: [Edge; 2],
}

impl Row {
    fn of(at: f32, size: [f32; 2], s: f32) -> Row {
        let h = size[1];
        let y = at / h;
        let mut sky = rgb(6.0, 8.0, 24.0);
        sky = mix3(sky, rgb(18.0, 20.0, 51.0), clamp01(y / 0.26));
        sky = mix3(sky, rgb(44.0, 29.0, 79.0), clamp01((y - 0.26) / 0.18));
        sky = mix3(sky, rgb(107.0, 47.0, 92.0), clamp01((y - 0.44) / 0.1));
        sky = mix3(sky, rgb(196.0, 87.0, 78.0), clamp01((y - 0.54) / 0.06));
        sky = mix3(sky, rgb(58.0, 26.0, 51.0), clamp01((y - 0.6) / 0.002));
        sky = mix3(sky, rgb(18.0, 16.0, 31.0), clamp01((y - 0.602) / 0.118));
        sky = mix3(sky, rgb(7.0, 6.0, 13.0), clamp01((y - 0.72) / 0.28));
        let g = (at - 0.59 * h) / (0.22 * h);
        let mut glow = mix4(
            pm(rgb(255.0, 120.0, 120.0), 0.4),
            pm(rgb(120.0, 40.0, 90.0), 0.12),
            clamp01(g / 0.3),
        );
        glow = mix4(glow, [0.0; 4], clamp01((g - 0.3) / 0.7));
        let k = clamp01((at - 0.59 * h) * s + 0.5) * if g < 1.0 { 1.0 } else { 0.0 };
        Row {
            y: at,
            sky,
            haze: ((at - 0.66 * h) / (0.26 * h), if at < 0.66 * h { 1.0 } else { 0.0 }),
            ridges: [&FAR, &NEAR].map(|ridge| ridge.color(at, size)),
            floor: Floor::of(at, size, s),
            glow: glow.map(|v| v * k),
        }
    }
}

impl Column {
    fn of(x: f32, size: [f32; 2]) -> Column {
        Column {
            x,
            haze: (x - 0.5 * size[0]) / (0.5 * size[0]),
            ridges: [&FAR, &NEAR].map(|ridge| ridge.edge(x, size)),
        }
    }
}

fn still(column: &Column, row: &Row, size: [f32; 2], s: f32) -> (V3, f32) {
    let (w, h) = (size[0], size[1]);
    let q = [column.x, row.y];
    let mut c = row.sky;
    let mut through = 1.0;
    let m = [0.71 * w + 48.0, 0.15 * h + 48.0];
    let d = length([q[0] - m[0], q[1] - m[1]]);
    if d < 400.0 {
        let far = pm(rgb(255.0, 120.0, 150.0), 0.12 * blurred(d, 108.0, 80.0));
        c = over(c, far);
        let near = pm(rgb(255.0, 170.0, 140.0), 0.25 * blurred(d, 66.0, 30.0));
        c = over(c, near);
        through *= (1.0 - far[3]) * (1.0 - near[3]);
        let disc = clamp01((48.0 - d) * s + 0.5);
        if disc > 0.0 {
            let lit = length([q[0] - (m[0] - 11.52), q[1] - (m[1] - 13.44)]) / 85.54;
            let mut moon = rgb(255.0, 246.0, 232.0);
            moon = mix3(moon, rgb(255.0, 217.0, 176.0), clamp01(lit / 0.45));
            moon = mix3(moon, rgb(231.0, 154.0, 131.0), clamp01((lit - 0.45) / 0.3));
            moon = mix3(moon, rgb(176.0, 96.0, 122.0), clamp01((lit - 0.75) / 0.25));
            c = over(c, pm(moon, disc));
            through *= 1.0 - disc;
        }
    }
    let (down, there) = row.haze;
    let hz = length([column.haze, down]);
    let haze = pm(rgb(255.0, 110.0, 90.0), 0.45 * (1.0 - hz).max(0.0) * there);
    c = over(c, haze);
    through *= 1.0 - haze[3];
    for (edge, color) in column.ridges.iter().zip(row.ridges) {
        if let Some(color) = color {
            let cover = clamp01((q[1] - edge.y) / edge.steep * s + 0.5);
            c = over(c, pm(color, cover));
            through *= 1.0 - cover;
        }
    }
    if let Some(floor) = &row.floor {
        let fl = floor.at(q[0], size, s);
        c = over(c, fl);
        through *= 1.0 - fl[3];
    }
    c = over(c, row.glow);
    through *= 1.0 - row.glow[3];
    (c, through)
}

fn erf(x: f32) -> f32 {
    let x2 = x * x;
    let k = 0.147 * x2;
    sign(x) * (1.0 - (-x2 * (1.2732395 + k) / (1.0 + k)).exp()).sqrt()
}

fn blurred(d: f32, r: f32, blur: f32) -> f32 {
    0.5 - 0.5 * erf((d - r) / (blur * FRAC_1_SQRT_2))
}

/// A ridge of hills: its corners, in hundredths of its box, its colors at the top and at the bottom, and how high it is.
struct Ridge {
    xs: [f32; 16],
    ys: [f32; 16],
    top: V3,
    bottom: V3,
    height: f32,
}

/// Where a ridge's edge is in a column, and how much longer than a step across a step along it is.
struct Edge {
    y: f32,
    steep: f32,
}

const FAR: Ridge = Ridge {
    xs: [
        0.0, 6.0, 12.0, 19.0, 26.0, 33.0, 40.0, 47.0, 53.0, 60.0, 67.0, 74.0, 81.0, 88.0, 95.0, 100.0,
    ],
    ys: [
        70.0, 48.0, 60.0, 30.0, 52.0, 40.0, 58.0, 36.0, 55.0, 22.0, 50.0, 38.0, 58.0, 34.0, 54.0, 44.0,
    ],
    top: rgb(74.0, 42.0, 92.0),
    bottom: rgb(42.0, 24.0, 56.0),
    height: 0.2,
};
const NEAR: Ridge = Ridge {
    xs: [
        0.0, 8.0, 15.0, 23.0, 30.0, 38.0, 46.0, 54.0, 62.0, 70.0, 78.0, 86.0, 93.0, 100.0, 100.0, 100.0,
    ],
    ys: [
        40.0, 62.0, 30.0, 56.0, 44.0, 70.0, 50.0, 72.0, 40.0, 64.0, 36.0, 60.0, 46.0, 66.0, 66.0, 66.0,
    ],
    top: rgb(34.0, 20.0, 46.0),
    bottom: rgb(19.0, 12.0, 28.0),
    height: 0.13,
};

impl Ridge {
    /// Its color in the row at `y`, if it's in there.
    fn color(&self, y: f32, size: [f32; 2]) -> Option<V3> {
        let (y0, b) = ((0.6 - self.height) * size[1], self.height * size[1]);
        if y < y0 + 0.2 * b - 2.0 || y >= 0.6 * size[1] + 1.0 {
            return None;
        }
        Some(mix3(self.top, self.bottom, clamp01((y - y0) / b)))
    }

    /// Its edge in the column at `x`.
    fn edge(&self, x: f32, size: [f32; 2]) -> Edge {
        let (xs, ys) = (&self.xs, &self.ys);
        let x0 = -0.02 * size[0];
        let bw = 1.04 * size[0];
        let (y0, b) = ((0.6 - self.height) * size[1], self.height * size[1]);
        let px = (x - x0) / bw * 100.0;
        let mut edge = ys[15];
        let mut slope = 0.0;
        for i in 0..15 {
            if px >= xs[i] && px < xs[i + 1] {
                let f = (px - xs[i]) / (xs[i + 1] - xs[i]);
                edge = ys[i] + (ys[i + 1] - ys[i]) * f;
                slope = (ys[i + 1] - ys[i]) * b / ((xs[i + 1] - xs[i]) * bw);
            }
        }
        Edge {
            y: y0 + edge * b / 100.0,
            steep: (1.0 + slope * slope).sqrt(),
        }
    }
}

fn lines(x: f32, width: f32) -> f32 {
    let w = width.max(0.001);
    (ruled(x + 0.5 * w) - ruled(x - 0.5 * w)) / w
}

fn ruled(x: f32) -> f32 {
    let n = (x / 60.0).floor();
    2.0 * n + (x - 60.0 * n - 58.0).clamp(0.0, 2.0)
}

/// The floor, tilted away, in a row: how much of the row it covers, its color with the lines across, and what the lines
/// along it are made of.
struct Floor {
    cover: f32,
    color: V3,
    near: f32,
    dv: f32,
}

/// The sine of the floor's tilt, and how far the eye is from it.
const TILT: f32 = 0.89879405;
const EYE: f32 = 420.0;

impl Floor {
    fn of(at: f32, size: [f32; 2], s: f32) -> Option<Floor> {
        let horizon = 0.6 * size[1];
        let cover = clamp01((at - horizon) * s + 0.5);
        if cover <= 0.0 {
            return None;
        }
        let (d, cs, sn) = (EYE, 0.43837115, TILT);
        let y = (at - horizon).max(0.0);
        let k = d * cs + y * sn;
        let v = y * d / k;
        let dv = d * d * cs / (k * k);
        let depth = 0.8 * size[1];
        let c = mix3(rgb(42.0, 18.0, 54.0), rgb(12.0, 8.0, 20.0), clamp01(v / depth / 0.7));
        Some(Floor {
            cover,
            color: over(c, pm(rgb(255.0, 120.0, 170.0), 0.24 * lines(depth - v, dv / s))),
            near: d - v * sn,
            dv,
        })
    }

    fn at(&self, x: f32, size: [f32; 2], s: f32) -> V4 {
        let (d, sn) = (EYE, TILT);
        let x = x - 0.5 * size[0];
        let u = x * self.near / d;
        let du = (self.near / d).abs() + (x * sn / d * self.dv).abs();
        let along = pm(rgb(255.0, 120.0, 170.0), 0.32 * lines(u + 0.9 * size[0], du / s));
        pm(over(self.color, along), self.cover)
    }
}

fn hash(x: u32) -> u32 {
    let h = x.wrapping_mul(747796405).wrapping_add(2891336453);
    let w = ((h >> ((h >> 28) + 4)) ^ h).wrapping_mul(277803737);
    (w >> 22) ^ w
}

fn unit(h: u32) -> f32 {
    (h >> 8) as f32 / 16777216.0
}

/// A cell's star.
struct Star {
    at: [f32; 2],
    b: f32,
    tw: f32,
}

impl Star {
    fn of(cx: i32, cy: i32) -> Option<Star> {
        let h0 = hash(cx as u32 ^ hash((cy as u32).wrapping_add(0x51)));
        let h1 = hash(h0);
        let h2 = hash(h1);
        let h3 = hash(h2);
        let h4 = hash(h3);
        if unit(h0) > 0.8 {
            return None;
        }
        Some(Star {
            at: [
                cx as f32 * 34.0 + 6.0 + 22.0 * unit(h1),
                cy as f32 * 34.0 + 6.0 + 22.0 * unit(h2),
            ],
            b: unit(h3),
            tw: unit(h4),
        })
    }

    fn light(&self, q: [f32; 2], size: [f32; 2], s: f32, t: f32) -> V3 {
        let fade = 1.0 - smoothstep(0.3 * size[1], 0.56 * size[1], q[1]);
        if fade <= 0.0 {
            return [0.0; 3];
        }
        let d = length([q[0] - self.at[0], q[1] - self.at[1]]);
        let b = self.b;
        let bright = 0.3 + 0.7 * b * b;
        let r = 0.5 + 0.8 * b;
        let soft = (1.0 / s).max(0.6);
        let core = clamp01((r + soft - d) / soft);
        let halo = 0.22 * b * b * b * (-d * d / 5.0).exp() * (1.0 - smoothstep(3.0, 6.0, d));
        let tw = self.tw;
        let twinkle = if tw < 0.55 {
            0.62 + 0.38 * (t * (1.3 + 4.0 * tw) + 11.4 * b).sin()
        } else {
            1.0
        };
        let tint = if tw > 0.82 {
            rgb(200.0, 220.0, 255.0)
        } else if tw > 0.7 {
            rgb(255.0, 220.0, 240.0)
        } else {
            [1.0; 3]
        };
        let k = (core * bright + halo) * twinkle * fade;
        tint.map(|v| v * k)
    }
}

fn aura(q: [f32; 2], size: [f32; 2], t: f32) -> V4 {
    let e = breath(t);
    let k = 0.9 + 0.2 * e;
    let d = length([q[0] - 0.5 * size[0], q[1] - 0.36 * size[1]]) / k;
    let mut c = mix4(
        pm(rgb(255.0, 90.0, 160.0), 0.35),
        pm(rgb(140.0, 60.0, 255.0), 0.12),
        clamp01(d / 108.19),
    );
    c = mix4(c, [0.0; 4], clamp01((d - 108.19) / 60.1));
    let o = 0.7 + 0.3 * e;
    c.map(|v| v * o)
}

/// How far the aura reaches from the rift's center, at its widest.
const AURA: f32 = 186.0;

fn rift(q: [f32; 2], size: [f32; 2], s: f32, t: f32, hit: f32) -> V4 {
    let p = [q[0] - 0.5 * size[0], q[1] - 0.36 * size[1]];
    let d = length(p);
    if d > 122.0 {
        return [0.0; 4];
    }
    let a = p[1].atan2(p[0]);
    let u3 = quarter(a - TAU * fract(t / 4.5));
    let c3 = if u3 < 1.0 {
        pm(rgb(255.0, 220.0, 255.0), 0.8)
    } else {
        pm(rgb(160.0, 140.0, 255.0), 0.35)
    };
    let mut c = scale4(c3, band(d, 119.0, 120.0, s));
    let u1 = quarter(a - TAU * fract(t / 7.0));
    let c1 = if u1 >= 3.0 {
        [0.0; 4]
    } else if (1.0..2.0).contains(&u1) {
        pm(rgb(140.0, 120.0, 255.0), 0.5)
    } else {
        pm(rgb(255.0, 140.0, 210.0), 0.75)
    };
    c = over4(c, scale4(c1, band(d, 93.0, 96.0, s)));
    let u2 = quarter(a + TAU * fract(t / 11.0));
    let m = (fract(u2) * 114.668) % 12.0;
    let dash = clamp01(m.min(6.0 - m) * s + 0.5);
    c = over4(c, pm(rgb(255.0, 200.0, 120.0), 0.7 * dash * band(d, 72.0, 74.0, s)));
    let k = 0.94 + 0.12 * ease(fract(t / 3.2) * 2.0);
    let dc = d / k;
    let lit = if hit >= 0.25 || hit < 0.0 {
        1.0
    } else {
        0.4 + 0.6 * (1.0 - (1.0 - hit / 0.25) * (1.0 - hit / 0.25))
    };
    let inside = clamp01((48.0 - dc) * k * s + 0.5);
    let glow = 0.45 * blurred(dc, 58.0, 40.0) * (1.0 - inside);
    c = over4(c, pm(rgb(255.0, 80.0, 180.0), glow * lit));
    let g = dc / 67.88225;
    let mut core = pm(rgb(255.0, 255.0, 255.0), 1.0);
    core = mix4(core, pm(rgb(255.0, 214.0, 240.0), 1.0), clamp01((g - 0.08) / 0.08));
    core = mix4(core, pm(rgb(255.0, 95.0, 180.0), 1.0), clamp01((g - 0.16) / 0.22));
    core = mix4(core, pm(rgb(123.0, 44.0, 255.0), 1.0), clamp01((g - 0.38) / 0.32));
    core = mix4(core, [0.0; 4], clamp01((g - 0.7) / 0.02));
    c = over4(c, scale4(core, inside * lit));
    let e = blink(t);
    let o = [p[0] / 22.0, p[1] / (9.0 * e)];
    let shape = clamp01((1.0 - length(o)) * 9.0 * e * s + 0.5);
    let ge = length(o) / SQRT_2;
    let mut eye = mix4(
        pm(rgb(26.0, 4.0, 32.0), 1.0),
        pm(rgb(255.0, 42.0, 106.0), 1.0),
        clamp01((ge - 0.3) / 0.04),
    );
    eye = mix4(eye, [0.0; 4], clamp01((ge - 0.34) / 0.36));
    over4(c, scale4(eye, shape))
}

fn quarter(a: f32) -> f32 {
    fract((a + 2.3561945) / TAU) * 4.0
}

fn band(d: f32, r0: f32, r1: f32, s: f32) -> f32 {
    clamp01((d - r0) * s + 0.5) * clamp01((r1 - d) * s + 0.5)
}

fn over4(under: V4, top: V4) -> V4 {
    let k = 1.0 - top[3];
    [
        top[0] + under[0] * k,
        top[1] + under[1] * k,
        top[2] + under[2] * k,
        top[3] + under[3] * k,
    ]
}

fn scale4(c: V4, k: f32) -> V4 {
    c.map(|v| v * k)
}

/// WGSL's `fract`.
fn fract(x: f32) -> f32 {
    x - x.floor()
}

fn ease(x: f32) -> f32 {
    let f = if x > 1.0 { 2.0 - x } else { x };
    f * f * (3.0 - 2.0 * f)
}

fn blink(t: f32) -> f32 {
    let f = fract(t / 4.0);
    if (0.44..0.48).contains(&f) {
        return 1.0 - 0.9 * smoothstep(0.0, 1.0, (f - 0.44) / 0.04);
    }
    if (0.48..0.52).contains(&f) {
        return 0.1 + 0.9 * smoothstep(0.0, 1.0, (f - 0.48) / 0.04);
    }
    1.0
}

fn breath(t: f32) -> f32 {
    let p = t / 3.2;
    let mut f = p - p.floor();
    if (p.floor() as i32) & 1 == 1 {
        f = 1.0 - f;
    }
    f * f * (3.0 - 2.0 * f)
}

/// One ember, where it is at the frame's time.
struct Ember {
    at: [f32; 2],
    width: f32,
    f: f32,
}

impl Ember {
    fn of(lane: u32, k: u32, chance: f32, size: [f32; 2], t: f32) -> Option<Ember> {
        let h0 = hash(lane * PLACES + k + 0x9e37);
        if unit(h0) >= chance {
            return None;
        }
        let h1 = hash(h0);
        let h2 = hash(h1);
        let h3 = hash(h2);
        let h4 = hash(h3);
        let width = 2.0 + 3.0 * unit(h2);
        let p = (t + 11.0 * unit(h4)) / (5.0 + 6.0 * unit(h3));
        let f = p - p.floor();
        Some(Ember {
            at: [
                (lane as f32 + unit(h1)) * LANE - 0.05 * size[0] + 60.0 * f,
                size[1] - 0.5 * width - 520.0 * f,
            ],
            width,
            f,
        })
    }

    fn reach(&self) -> f32 {
        let k1 = 1.0 - 0.7 * self.f;
        (0.5 * self.width + 2.0) * k1 + 9.0 * k1
    }

    fn light(&self, q: [f32; 2], s: f32) -> V3 {
        let d = length([q[0] - self.at[0], q[1] - self.at[1]]);
        let f = self.f;
        let k1 = 1.0 - 0.7 * f;
        if d > self.reach() {
            return [0.0; 3];
        }
        let shown = if f < 0.1 {
            f / 0.1
        } else if f < 0.7 {
            1.0 - 0.2 * (f - 0.1) / 0.6
        } else {
            0.8 * (1.0 - f) / 0.3
        };
        let core = clamp01((0.5 * self.width * k1 - d) * s + 0.5);
        let glow = 0.55 * blurred(d, (0.5 * self.width + 2.0) * k1, 6.0 * k1) * (1.0 - core);
        let a = rgb(255.0, 194.0, 122.0);
        let b = rgb(255.0, 130.0, 60.0);
        [
            (a[0] * core + b[0] * glow) * shown,
            (a[1] * core + b[1] * glow) * shown,
            (a[2] * core + b[2] * glow) * shown,
        ]
    }
}

fn hurt_flash(q: [f32; 2], size: [f32; 2], age: f32) -> V4 {
    if !(0.0..0.7).contains(&age) {
        return [0.0; 4];
    }
    let f = 1.0 - age / 0.7;
    let d = length([
        (q[0] - 0.5 * size[0]) / (0.5 * size[0] * SQRT_2),
        (q[1] - 0.5 * size[1]) / (0.5 * size[1] * SQRT_2),
    ]);
    pm(rgb(255.0, 20.0, 50.0), 0.5 * clamp01((d - 0.42) / 0.58) * f * f)
}

fn vignette(q: [f32; 2], size: [f32; 2]) -> V4 {
    let d = length([
        (q[0] - 0.5 * size[0]) / (0.5 * size[0] * SQRT_2),
        (q[1] - 0.48 * size[1]) / (0.52 * size[1] * SQRT_2),
    ]);
    pm(rgb(3.0, 2.0, 10.0), 0.7 * clamp01((d - 0.48) / 0.52))
}
