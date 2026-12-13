//! Short clips of the frames each scene draws, so a person can see what a test does: `--clips DIR` runs every
//! scene's frames, untimed, and writes an animated WebP per scene and library.
//!
//! Each library draws as it does in its timed frames. Sprig's frames are drawn by its CPU renderer, from the
//! document the frame updated. Dear ImGui's and egui's are drawn from the vertices, indices, clip rectangles
//! and font textures their frames produced, by the small rasterizer here, which does what their wgpu
//! renderers' shaders do: color times texture, blended over what's under it. The completed-frame suite's
//! clips (`--software --clips`) are each library's own renderer's pixels instead.
//!
//! Frames are piped to `ffmpeg`, which must be on the path; no clock is read.

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

use dear_imgui_rs::render::{DrawCmd, DrawData};

/// The widest a clip is: wider frames are scaled down to it.
const CLIP_WIDTH: u32 = 1024;

static RECORDING: AtomicBool = AtomicBool::new(false);

/// Whether frames are being recorded: false in every timed run.
#[inline]
pub fn recording() -> bool {
    RECORDING.load(Ordering::Relaxed)
}

/// An animated WebP being written: raw RGBA frames of one size, piped to `ffmpeg`.
pub struct Clip {
    child: Child,
    stdin: Option<ChildStdin>,
    size: (u32, u32),
    path: PathBuf,
    frame: Vec<u8>,
    frames: usize,
}

impl Clip {
    /// Starts a clip of `size` pixels at `fps` frames a second, written to `path`.
    pub fn start(path: &Path, size: (u32, u32), fps: u32) -> Clip {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).expect("the clip's directory is made");
        }
        let width = size.0.min(CLIP_WIDTH);
        let mut child = Command::new("ffmpeg")
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-y",
                "-f",
                "rawvideo",
                "-pix_fmt",
                "rgba",
            ])
            .args([
                "-s",
                &format!("{}x{}", size.0, size.1),
                "-r",
                &fps.to_string(),
                "-i",
                "-",
            ])
            .args(["-vf", &format!("scale={width}:-2:flags=lanczos")])
            .args([
                "-c:v",
                "libwebp_anim",
                "-lossless",
                "0",
                "-quality",
                "70",
                "-compression_level",
                "6",
            ])
            .args(["-loop", "0"])
            .arg(path)
            .stdin(Stdio::piped())
            .spawn()
            .expect("--clips needs ffmpeg (built with libwebp) on the path");
        let stdin = child.stdin.take();
        Clip {
            child,
            stdin,
            size,
            path: path.to_owned(),
            frame: vec![0; (size.0 * size.1 * 4) as usize],
            frames: 0,
        }
    }

    /// Adds a frame of `width` by `height` RGBA pixels: its top left corner, on white where it's smaller.
    pub fn push(&mut self, pixels: &[u8], width: u32, height: u32) {
        let (w, h) = (self.size.0 as usize, self.size.1 as usize);
        self.frame.fill(255);
        let (cw, ch) = ((width as usize).min(w), (height as usize).min(h));
        for y in 0..ch {
            let src = &pixels[y * width as usize * 4..][..cw * 4];
            self.frame[y * w * 4..][..cw * 4].copy_from_slice(src);
        }
        // Clips are opaque, as every library's frame is.
        for p in self.frame.as_chunks_mut::<4>().0 {
            p[3] = 255;
        }
        self.stdin
            .as_mut()
            .expect("an open clip")
            .write_all(&self.frame)
            .expect("ffmpeg takes the frame");
        self.frames += 1;
    }

    /// Finishes the file; returns how many frames it has.
    pub fn finish(mut self) -> usize {
        drop(self.stdin.take());
        let status = self.child.wait().expect("ffmpeg runs");
        assert!(status.success(), "ffmpeg failed writing {}", self.path.display());
        self.frames
    }
}

/// A texture the rasterizer samples: RGBA, as uploaded.
struct Texture {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

impl Texture {
    /// Bilinear, clamped to the edge, as both libraries' samplers are.
    fn sample(&self, u: f32, v: f32) -> [f32; 4] {
        let x = (u * self.width as f32 - 0.5).clamp(0.0, (self.width - 1) as f32);
        let y = (v * self.height as f32 - 0.5).clamp(0.0, (self.height - 1) as f32);
        let (x0, y0) = (x.floor() as usize, y.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(self.width - 1), (y0 + 1).min(self.height - 1));
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let at = |x: usize, y: usize, c: usize| f32::from(self.pixels[(y * self.width + x) * 4 + c]) / 255.0;
        std::array::from_fn(|c| {
            let top = at(x0, y0, c) * (1.0 - fx) + at(x1, y0, c) * fx;
            let bottom = at(x0, y1, c) * (1.0 - fx) + at(x1, y1, c) * fx;
            top * (1.0 - fy) + bottom * fy
        })
    }
}

/// A vertex as the rasterizer takes it: position in pixels, texture coordinates, and color.
#[derive(Clone, Copy)]
struct Vert {
    pos: [f32; 2],
    uv: [f32; 2],
    color: [u8; 4],
}

/// The frame being drawn: RGBA, on white.
struct Canvas {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

impl Canvas {
    fn clear(&mut self) {
        self.pixels.fill(255);
    }

    /// Draws a triangle in `clip` (left, top, right, bottom): each pixel whose center is in it gets the color
    /// times the texture, blended over what's there. `straight` colors (Dear ImGui's) are blended by their
    /// alpha; premultiplied ones (egui's) are added over what shows through.
    fn triangle(&mut self, v: [Vert; 3], clip: [f32; 4], texture: &Texture, straight: bool) {
        let [a, b, c] = v.map(|v| v.pos);
        let area = edge(a, b, c);
        if area.abs() < 1e-9 {
            return;
        }
        let lo = |i: usize, bound: f32| [a[i], b[i], c[i]].into_iter().fold(f32::INFINITY, f32::min).max(bound);
        let hi = |i: usize, bound: f32| {
            [a[i], b[i], c[i]]
                .into_iter()
                .fold(f32::NEG_INFINITY, f32::max)
                .min(bound)
        };
        let x0 = lo(0, clip[0].round().max(0.0)).floor().max(0.0) as usize;
        let y0 = lo(1, clip[1].round().max(0.0)).floor().max(0.0) as usize;
        let x1 = (hi(0, clip[2].round().min(self.width as f32)).ceil().max(0.0) as usize).min(self.width);
        let y1 = (hi(1, clip[3].round().min(self.height as f32)).ceil().max(0.0) as usize).min(self.height);
        for y in y0..y1 {
            for x in x0..x1 {
                let p = [x as f32 + 0.5, y as f32 + 0.5];
                let w0 = edge(b, c, p) / area;
                let w1 = edge(c, a, p) / area;
                let w2 = 1.0 - w0 - w1;
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                    continue;
                }
                let mix = |f: &dyn Fn(&Vert) -> f32| w0 * f(&v[0]) + w1 * f(&v[1]) + w2 * f(&v[2]);
                let t = texture.sample(mix(&|v| v.uv[0]), mix(&|v| v.uv[1]));
                let mut color: [f32; 4] = std::array::from_fn(|i| mix(&|v| f32::from(v.color[i]) / 255.0) * t[i]);
                if straight {
                    for i in 0..3 {
                        color[i] *= color[3];
                    }
                }
                let px = &mut self.pixels[(y * self.width + x) * 4..][..4];
                for i in 0..3 {
                    let under = f32::from(px[i]) / 255.0;
                    px[i] = ((color[i] + under * (1.0 - color[3])).clamp(0.0, 1.0) * 255.0).round() as u8;
                }
            }
        }
    }
}

fn edge(a: [f32; 2], b: [f32; 2], p: [f32; 2]) -> f32 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

/// What a clip of the preparation scenes keeps between frames.
struct Recorder {
    clip: Clip,
    canvas: Canvas,
    sprig: sprig::paint::cpu::Renderer,
    egui: HashMap<egui::TextureId, Texture>,
    imgui: Option<Texture>,
}

thread_local! {
    static RECORDER: RefCell<Option<Recorder>> = const { RefCell::new(None) };
}

/// Starts recording the frames of a preparation scene into `path`: the top left `size` pixels of each.
pub fn begin(path: &Path, size: (u32, u32), fps: u32) {
    let mut sprig = sprig::paint::cpu::Renderer::new();
    // The whole page is drawn and the clip keeps its top left: slower than drawing only that (`set_view`), but
    // untimed, and it builds against earlier releases too, which is how they're measured.
    sprig.set_backdrop(sprig::style::values::Color::WHITE);
    RECORDER.with_borrow_mut(|r| {
        *r = Some(Recorder {
            clip: Clip::start(path, size, fps),
            canvas: Canvas {
                width: size.0 as usize,
                height: size.1 as usize,
                pixels: vec![255; (size.0 * size.1 * 4) as usize],
            },
            sprig,
            egui: HashMap::new(),
            imgui: None,
        });
    });
    RECORDING.store(true, Ordering::Relaxed);
}

/// Finishes the clip; returns how many frames it has.
pub fn end() -> usize {
    RECORDING.store(false, Ordering::Relaxed);
    RECORDER.with_borrow_mut(Option::take).map_or(0, |r| r.clip.finish())
}

/// Adds the last frame drawn to the clip. Called after each of a scene's frames, outside it.
pub fn commit() {
    RECORDER.with_borrow_mut(|r| {
        let Some(r) = r else { return };
        r.clip
            .push(&r.canvas.pixels, r.canvas.width as u32, r.canvas.height as u32);
    });
}

/// Draws the document's current frame, as the frame just updated it.
pub fn sprig(doc: &mut sprig::Document) {
    RECORDER.with_borrow_mut(|r| {
        let Some(r) = r else { return };
        let Some((frame, engine)) = doc.current_with_engine() else {
            return;
        };
        let image = r.sprig.render(&frame.display_list, engine, None);
        let (w, h) = (
            (image.width as usize).min(r.canvas.width),
            (image.height as usize).min(r.canvas.height),
        );
        r.canvas.clear();
        for y in 0..h {
            r.canvas.pixels[y * r.canvas.width * 4..][..w * 4]
                .copy_from_slice(&image.pixels[y * image.width as usize * 4..][..w * 4]);
        }
    });
}

/// Keeps the texture changes of an egui frame, as its renderer applies them.
pub fn egui_textures(delta: &egui::TexturesDelta) {
    RECORDER.with_borrow_mut(|r| {
        let Some(r) = r else { return };
        for (&id, deltas) in &delta.set {
            for d in deltas {
                let egui::ImageData::Color(image) = &d.image;
                let [w, h] = image.size;
                let pixels = image.as_raw();
                match d.pos {
                    None => {
                        r.egui.insert(
                            id,
                            Texture {
                                width: w,
                                height: h,
                                pixels: pixels.to_vec(),
                            },
                        );
                    }
                    Some([x, y]) => {
                        let Some(t) = r.egui.get_mut(&id) else { continue };
                        for row in 0..h {
                            t.pixels[((y + row) * t.width + x) * 4..][..w * 4]
                                .copy_from_slice(&pixels[row * w * 4..][..w * 4]);
                        }
                    }
                }
            }
        }
    });
}

/// Draws an egui frame's meshes.
pub fn egui(primitives: &[egui::ClippedPrimitive]) {
    RECORDER.with_borrow_mut(|r| {
        let Some(r) = r else { return };
        r.canvas.clear();
        for p in primitives {
            let egui::epaint::Primitive::Mesh(mesh) = &p.primitive else {
                continue;
            };
            let Some(texture) = r.egui.get(&mesh.texture_id) else {
                continue;
            };
            let clip = [
                p.clip_rect.min.x,
                p.clip_rect.min.y,
                p.clip_rect.max.x,
                p.clip_rect.max.y,
            ];
            for t in mesh.indices.as_chunks::<3>().0 {
                let v: [Vert; 3] = std::array::from_fn(|k| {
                    let v = &mesh.vertices[t[k] as usize];
                    Vert {
                        pos: [v.pos.x, v.pos.y],
                        uv: [v.uv.x, v.uv.y],
                        color: v.color.to_array(),
                    }
                });
                r.canvas.triangle(v, clip, texture, false);
            }
        }
    });
}

/// Keeps Dear ImGui's font atlas, as its renderer uploads it: `texel` bytes a pixel (4 for RGBA, 1 for alpha).
pub fn imgui_font(width: u32, height: u32, texel: u32, pixels: &[u8]) {
    RECORDER.with_borrow_mut(|r| {
        let Some(r) = r else { return };
        let pixels = match texel {
            4 => pixels.to_vec(),
            1 => pixels.iter().flat_map(|&a| [255, 255, 255, a]).collect(),
            _ => panic!("a font atlas of {texel}-byte texels"),
        };
        r.imgui = Some(Texture {
            width: width as usize,
            height: height as usize,
            pixels,
        });
    });
}

/// Draws a Dear ImGui frame's draw data.
pub fn imgui(data: &DrawData) {
    RECORDER.with_borrow_mut(|r| {
        let Some(r) = r else { return };
        r.canvas.clear();
        let Some(texture) = &r.imgui else { return };
        let [ox, oy] = data.display_pos();
        for list in data.draw_lists() {
            let (vertices, indices) = (list.vtx_buffer(), list.idx_buffer());
            for cmd in list.commands() {
                let DrawCmd::Elements { count, cmd_params } = cmd else {
                    continue;
                };
                let c = cmd_params.clip_rect;
                let clip = [c[0] - ox, c[1] - oy, c[2] - ox, c[3] - oy];
                let idx = &indices[cmd_params.idx_offset..][..count];
                for t in idx.as_chunks::<3>().0 {
                    let v: [Vert; 3] = std::array::from_fn(|k| {
                        let v = &vertices[cmd_params.vtx_offset + t[k] as usize];
                        Vert {
                            pos: [v.pos[0] - ox, v.pos[1] - oy],
                            uv: v.uv,
                            color: v.col.to_le_bytes(),
                        }
                    });
                    r.canvas.triangle(v, clip, texture, true);
                }
            }
        }
    });
}
