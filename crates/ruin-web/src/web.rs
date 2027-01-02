//! The browser side: the playground makes a [`Playground`] on its canvas with [`playground`] (in the page) or
//! [`playground_offscreen`] (in a worker the canvas was handed to), sends it [`crate::protocol::Message`]s, and
//! draws a frame each display frame. A second canvas, laid over the pane, shows the inspector when it's open
//! (see [`crate::inspector`]).

use ruin::reflector::PageUpdate;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
#[cfg(not(feature = "webgl"))]
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

use ruin::gpu::{HdrOutput, wgpu};
use wasm_bindgen::prelude::*;
use web_sys::{HtmlCanvasElement, OffscreenCanvas};

use crate::protocol::Message;
use crate::start::Held;
use crate::{CPU_MAX_SIDE, Canvas, GpuTime, Screen, Session, draw_on_cpu, drawn_json, inspector_json};

/// Where the GPU is put once its shaders have compiled, or why there's none.
type Starting = Rc<RefCell<Option<Result<Gpu, String>>>>;

/// The frames in a row the canvas may have nothing to draw into before drawing fails: a second's worth.
const MISSED_FRAMES: u32 = 60;

/// What draws where the GPU does: this build's one way.
const RENDERER: &str = if WEBGL { "webgl2" } else { "webgpu" };

/// Whether that's WebGL 2, for browsers without WebGPU, rather than WebGPU.
const WEBGL: bool = cfg!(feature = "webgl");

/// The most frames submitted with WebGL that the GPU hasn't said it finished. It says so a frame late, so a GPU that keeps
/// up has one or two.
const MOST_WAITING: u32 = 3;

/// What the GPU is given to give back (see [`Playground::ask_gpu`]).
#[cfg(not(feature = "webgl"))]
const SIGN_OF_LIFE: [u8; 4] = *b"ruin";

/// Ruin on the playground's canvas.
#[wasm_bindgen]
pub struct Playground {
    /// What draws with WebGPU, or why the CPU does.
    gpu: Result<Gpu, String>,
    /// The GPU while its shaders compile, there once they have: the CPU draws till then.
    starting: Option<Starting>,
    /// The browser took the device away (see [`Playground::gpu_lost`]), be it while the shaders compile.
    lost: Arc<AtomicBool>,
    held: Held,
    session: Session,
    /// The last CPU drawing, RGBA, row by row.
    pixels: Vec<u8>,
    /// The inspector's last CPU drawing, straight-alpha RGBA, row by row.
    overlay_pixels: Vec<u8>,
    /// Its drawing is taken out of the canvas (see [`Playground::hand_over`]).
    hand_over: bool,
}

/// The message of the panic that stopped this module, if one did.
static PANIC: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// What panicked, where, if anything did: a panic stops the module, after which every call into a
/// [`Playground`] fails with wasm-bindgen's own message, so the page asks here what went wrong.
#[wasm_bindgen]
pub fn last_panic() -> Option<String> {
    PANIC.lock().ok()?.clone()
}

/// Makes a [`Playground`] that draws into `canvas`, a canvas in the page, with WebGPU, or on the CPU where the
/// browser has no WebGPU (see [`Playground::renderer`]); with WebGPU, the inspector draws into `overlay`, a
/// canvas over the pane. A build with the feature `webgl` draws with WebGL 2 in WebGPU's place, and the inspector on
/// the CPU.
///
/// `hdr` keeps colors brighter than white: `true` where the screen shows them (`dynamic-range: high`, which a worker
/// can't ask), `false` where they only glow. Left out, the page is clipped at white, as in most browsers.
#[wasm_bindgen]
pub fn playground(canvas: HtmlCanvasElement, overlay: HtmlCanvasElement, hdr: Option<bool>) -> Playground {
    Playground::open(Target::Element(canvas), Target::Element(overlay), hdr)
}

/// Makes a [`Playground`] that draws into `canvas`, an offscreen canvas a worker was handed: the page's canvas
/// shows what's drawn into it. The inspector draws into `overlay` the same way, and `hdr` is as for [`playground`].
#[wasm_bindgen]
pub fn playground_offscreen(canvas: OffscreenCanvas, overlay: OffscreenCanvas, hdr: Option<bool>) -> Playground {
    Playground::open(Target::Offscreen(canvas), Target::Offscreen(overlay), hdr)
}

impl Playground {
    fn open(target: Target, overlay: Target, hdr: Option<bool>) -> Playground {
        std::panic::set_hook(Box::new(|info| {
            let message = info.to_string();
            web_sys::console::error_1(&message.as_str().into());
            if let Ok(mut last) = PANIC.lock() {
                last.get_or_insert(message);
            }
        }));
        let starting = Starting::default();
        let started = starting.clone();
        let lost = Arc::new(AtomicBool::new(false));
        let flag = lost.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let gpu = Gpu::open(target, overlay, hdr, flag).await;
            *started.borrow_mut() = Some(gpu);
        });
        Playground {
            gpu: Err("the GPU's shaders are compiling".into()),
            starting: Some(starting),
            lost,
            held: Held::default(),
            session: Session::new(),
            pixels: Vec::new(),
            overlay_pixels: Vec::new(),
            hand_over: false,
        }
    }

    /// Hands the page to the GPU once its shaders have compiled and no pointer is down.
    fn take_over(&mut self) {
        let compiled = self.starting.as_ref().is_some_and(|s| s.borrow().is_some());
        if self.held.any() || !compiled {
            return;
        }
        let Some(gpu) = self.starting.take().and_then(|s| s.borrow_mut().take()) else {
            return;
        };
        self.gpu = gpu;
        if self.gpu.is_ok() {
            // It has no list yet, so its first upload is the whole page.
            self.pixels = Vec::new();
            self.overlay_pixels = Vec::new();
            if let Some(page) = &mut self.session.page {
                page.end_cpu();
            }
        }
    }
}

#[wasm_bindgen]
impl Playground {
    /// What draws: `webgpu` or `webgl2` into the canvas, or `wasm`, the CPU, into [`Playground::pixels`].
    pub fn renderer(&self) -> String {
        if self.gpu.is_ok() { RENDERER } else { "wasm" }.into()
    }

    /// Why it draws on the CPU, if it does.
    pub fn cpu_reason(&self) -> Option<String> {
        self.gpu.as_ref().err().cloned()
    }

    /// Whether the CPU draws only until the GPU's shaders have compiled.
    pub fn compiling(&self) -> bool {
        self.starting.is_some()
    }

    /// Has the GPU draw the page whole, not only what shows of it in the pane, for a host that takes each drawing out
    /// of the canvas and shows it somewhere of its own, and `changed` say whether it drew.
    pub fn hand_over(&mut self) {
        self.hand_over = true;
    }

    /// Has the GPU draw the next frame though nothing changed since the last, as it does no other: the browser may
    /// have cleared the canvas.
    pub fn redraw(&mut self) {
        if let Ok(gpu) = &mut self.gpu {
            gpu.stale = true;
        }
    }

    /// Whether what the GPU drew is there to show. Not from its first frame on: a page may have the browser compile
    /// more shaders for that one, and its canvas is empty until it's drawn.
    pub fn gpu_shows(&self) -> bool {
        self.gpu.as_ref().is_ok_and(|gpu| gpu.shows.load(Ordering::Relaxed))
    }

    /// Whether the browser took the GPU device away: a phone's browser does when the tab is put away for a while, a
    /// desktop's when its GPU process restarts. Nothing drawn after that shows, so the page loads Ruin afresh.
    pub fn gpu_lost(&self) -> bool {
        #[cfg(feature = "webgl")]
        if let Ok(gpu) = &self.gpu
            && gpu.context_lost()
        {
            return true;
        }
        self.lost.load(Ordering::Relaxed)
    }

    /// Takes the GPU device away as the browser does, to try what the page does then.
    pub fn lose_gpu(&self) {
        if let Ok(gpu) = &self.gpu {
            #[cfg(feature = "webgl")]
            if let Some(ext) = crate::ahead_gl::call(&gpu.context, "getExtension", &["WEBGL_lose_context".into()]) {
                crate::ahead_gl::call(&ext, "loseContext", &[]);
            }
            #[cfg(not(feature = "webgl"))]
            gpu.device.destroy();
        }
    }

    /// Asks the GPU for a sign of life, for [`Playground::gpu_answer`] to tell: a browser may lose it with a tab put
    /// away and not say so. False when the CPU draws.
    #[cfg(not(feature = "webgl"))]
    pub fn ask_gpu(&mut self) -> bool {
        let Ok(gpu) = &mut self.gpu else { return false };
        // What's written has to come back: a browser that lost the GPU may still call any work done.
        let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ruin sign of life"),
            size: 4,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        gpu.queue.write_buffer(&buffer, 0, &SIGN_OF_LIFE);
        let mapped = Arc::new(OnceLock::new());
        let answer = mapped.clone();
        buffer.map_async(wgpu::MapMode::Read, .., move |r| {
            let _ = answer.set(r.is_ok());
        });
        gpu.asked = Some((buffer, mapped));
        true
    }

    /// Asks the GPU for a sign of life: false when the CPU draws. A WebGL canvas knows at any time.
    #[cfg(feature = "webgl")]
    pub fn ask_gpu(&mut self) -> bool {
        self.gpu.is_ok()
    }

    /// Whether the GPU is there.
    #[cfg(feature = "webgl")]
    pub fn gpu_answer(&self) -> Option<bool> {
        self.gpu.as_ref().ok().map(|gpu| !gpu.context_lost())
    }

    /// Whether the GPU answered [`Playground::ask_gpu`]: `None` until it does, false when it's gone.
    #[cfg(not(feature = "webgl"))]
    pub fn gpu_answer(&self) -> Option<bool> {
        let (buffer, mapped) = self.gpu.as_ref().ok()?.asked.as_ref()?;
        let came_back = || buffer.get_mapped_range(..).is_ok_and(|bytes| bytes[..] == SIGN_OF_LIFE);
        mapped.get().map(|mapped| *mapped && came_back())
    }

    /// Adds `data`, a font file, for characters no font a page chose nor the built-in Inter has, to this page and
    /// every page loaded after it: the browser's installed fonts can't be read, so a script the page uses that
    /// Inter lacks (Arabic, Hebrew) needs one. False if it isn't a font.
    pub fn add_fallback_font(&mut self, data: Vec<u8>) -> bool {
        self.session.add_fallback_font(data)
    }

    /// The files the page newly names, by the addresses it calls them, for the host to fetch (see
    /// [`Session::files_to_fetch`]).
    pub fn files_to_fetch(&mut self) -> Vec<String> {
        self.session.files_to_fetch()
    }

    /// Gives the page the file it calls `src`.
    pub fn file_fetched(&mut self, src: &str, bytes: Vec<u8>) {
        self.session.file_fetched(src, Ok(bytes));
    }

    /// Tells the page the file it calls `src` couldn't be had, and `why`.
    pub fn file_failed(&mut self, src: &str, why: String) {
        self.session.file_fetched(src, Err(why));
    }

    /// Takes a message, encoded (see [`crate::protocol`]), at `time` seconds on the page's clock, and answers as
    /// [`Session::message`] does, with an empty string for no answer. Fails on a message that doesn't read.
    pub fn message(&mut self, message: &str, time: f64) -> Result<String, String> {
        let m = Message::decode(message)?;
        self.held.note(&m);
        let reply = self.session.message(&m, time);
        // A new page: what's drawn of the one before is let go.
        if matches!(m, Message::Load { .. })
            && let Ok(gpu) = &mut self.gpu
        {
            gpu.screen.forget();
        }
        Ok(reply.unwrap_or_default())
    }

    /// Brings the page up to date at `time` seconds, laid out in the pane the last `size` message gave, and draws
    /// it. Returns what it drew, as JSON (see [`drawn_json`]): with WebGPU it's in the canvas, sized to it, and
    /// on the CPU in [`Playground::pixels`]. With WebGPU it says what the GPU took for the newest frame it
    /// finished, too (see [`GpuTime`]).
    ///
    /// The CPU draws until the GPU's shaders have compiled (see [`Playground::compiling`]).
    pub fn draw(&mut self, time: f64) -> Result<String, String> {
        self.take_over();
        let pane = self.session.pane;
        let (width, height, scale) = (pane.width, pane.height, pane.scale);
        let page = self.session.page.as_mut().ok_or("no page loaded")?;
        let start = now();
        page.doc
            .set_media_resolution(ruin::MediaResolution::dppx(scale).ok_or("scale must be positive and finite")?);
        // The CPU clips at white, so the page is told of more only once the GPU draws it.
        page.doc.set_media_screen(ruin::document::MediaScreen {
            high_dynamic_range: self.gpu.as_ref().is_ok_and(|gpu| gpu.hdr.is_some()),
            ..page.doc.media_screen()
        });
        let damage = self.session.update(time).ok_or("no page loaded")?;
        // Where the update moved the view to, too.
        let scroll = self.session.scroll.1;
        let Session { page, inspector, .. } = &mut self.session;
        let page = page.as_mut().ok_or("no page loaded")?;
        // The page can't read a clock in here: the frame history (and the inspector's recorder) gets the update's
        // time from this one.
        page.doc
            .note_update_time(std::time::Duration::from_secs_f64((now() - start).max(0.0) / 1e3));
        let mut changed = !matches!(damage, ruin::Damage::None);
        let page_changed = changed;
        let size = page.doc.current().map_or((width, height), |f| f.layout.size);
        let layout_ms = now() - start;
        let start = now();
        let (canvas, renderer) = match &mut self.gpu {
            Ok(gpu) => {
                // What shows of it: a page many screens tall would fill a phone's memory, and be drawn for nobody. (The
                // CPU draws it whole, once: it would take longer to draw what shows again for each frame it scrolls.)
                let canvas = if self.hand_over {
                    Canvas::new(width, size, height, scale, gpu.max_side)
                } else {
                    Canvas::pane(width, size, height, scroll, scale, gpu.max_side)
                };
                gpu.screen.upload(&gpu.device, &gpu.queue, page, damage, canvas.scale);
                // A page that moves differs each frame, and so does the frame after it stops.
                let moves = page.doc.moves() || page.canvases().is_some();
                gpu.stale |=
                    changed || moves || gpu.top != canvas.top || gpu.page.size() != (canvas.width, canvas.height);
                // A canvas keeps what it shows until it's drawn into again.
                let drew = gpu.stale && gpu.present(&canvas, page.canvases(), time)?;
                gpu.stale = moves || (gpu.stale && !drew);
                if self.hand_over {
                    changed = drew;
                }
                (canvas, RENDERER)
            }
            Err(_) => {
                let canvas = Canvas::new(width, size, height, scale, CPU_MAX_SIDE);
                changed |= page.cpu_behind(&damage, canvas.scale);
                // A frame that changed nothing leaves the last pixels as they are, for the page not to copy them.
                if changed && let Some(image) = draw_on_cpu(page, &canvas, &damage) {
                    self.pixels.clone_from(&image.pixels);
                }
                (canvas, "wasm")
            }
        };
        // The perf overlay and the inspector, after the page's update, over the pane: in the overlay canvas with
        // WebGPU, else in `overlay_pixels`: a WebGL context draws into its own canvas alone.
        let mut overlay_error = None;
        let drawn = self.gpu.as_ref().ok().and_then(|gpu| gpu.screen.drawn());
        let perf = inspector.update_perf(&mut page.doc, pane, drawn);
        let drawn = self.gpu.as_ref().ok().and_then(|gpu| gpu.screen.drawn());
        let panel = inspector.update(&mut page.doc, PageUpdate::when(page_changed), pane, drawn);
        let overlay = if perf.is_none() && panel.is_none() {
            if let Ok(gpu) = &mut self.gpu {
                gpu.overlay_screens = [None, None];
            }
            None
        } else {
            match &mut self.gpu {
                Ok(gpu) if !WEBGL => {
                    let canvas = Canvas::new(width, (width, height), height, scale, gpu.max_side);
                    let (perf_doc, open) = inspector.overlays_mut();
                    let perf = perf
                        .zip(perf_doc)
                        .map(|((damage, fresh), doc)| Layer { doc, fresh, damage });
                    let panel = panel.zip(open).map(|(damage, open)| {
                        let fresh = std::mem::take(&mut open.fresh);
                        Layer {
                            doc: &mut open.doc,
                            fresh,
                            damage,
                        }
                    });
                    // An overlay that can't draw says why, and the page goes on drawing.
                    if let Err(e) = gpu.draw_overlays([perf, panel], &canvas) {
                        overlay_error = Some(e);
                    }
                    Some((canvas, true))
                }
                _ => {
                    let canvas = Canvas::new(width, (width, height), height, scale, CPU_MAX_SIDE);
                    let changed = draw_overlays_on_cpu(inspector, perf, panel, &canvas, &mut self.overlay_pixels);
                    Some((canvas, changed))
                }
            }
        };
        let overlay = inspector_json(
            overlay.as_ref().map(|(c, changed)| (c, *changed)),
            overlay_error.as_deref(),
            inspector,
        );
        let draw_ms = now() - start;
        let gpu = self.gpu.as_mut().ok().and_then(Gpu::time);
        page.report_timing(layout_ms, draw_ms, gpu);
        Ok(drawn_json(
            &canvas,
            renderer,
            PageUpdate::when(changed),
            layout_ms,
            draw_ms,
            gpu,
            page,
            &overlay,
        ))
    }

    /// What changed for screen readers since it was last asked, as JSON for `ruin_access.js`, or an empty string (see
    /// [`Session::access_changes`]). Asked after each [`Playground::draw`].
    pub fn access_changes(&mut self) -> String {
        self.session.access_changes(now() / 1e3).unwrap_or_default()
    }

    /// The last CPU drawing, RGBA, row by row.
    pub fn pixels(&self) -> Vec<u8> {
        self.pixels.clone()
    }

    /// The inspector's last CPU drawing, straight-alpha RGBA, row by row, at the size the drawing's `inspector`
    /// says.
    pub fn overlay_pixels(&self) -> Vec<u8> {
        self.overlay_pixels.clone()
    }
}

#[wasm_bindgen]
extern "C" {
    /// Milliseconds on the clock of the page or the worker this runs in: both have `performance`.
    #[wasm_bindgen(js_namespace = performance)]
    fn now() -> f64;
}

/// The canvas drawn into: one in the page, or one handed to a worker.
enum Target {
    Element(HtmlCanvasElement),
    Offscreen(OffscreenCanvas),
}

impl Target {
    fn size(&self) -> (u32, u32) {
        match self {
            Target::Element(c) => (c.width(), c.height()),
            Target::Offscreen(c) => (c.width(), c.height()),
        }
    }

    fn set_size(&self, (width, height): (u32, u32)) {
        match self {
            Target::Element(c) => {
                c.set_width(width);
                c.set_height(height);
            }
            Target::Offscreen(c) => {
                c.set_width(width);
                c.set_height(height);
            }
        }
    }

    /// Its WebGL 2 context: the one wgpu draws with, once it has.
    #[cfg(feature = "webgl")]
    fn context(&self) -> Option<JsValue> {
        let context = match self {
            Target::Element(c) => c.get_context("webgl2"),
            Target::Offscreen(c) => c.get_context("webgl2"),
        };
        context.ok().flatten().map(JsValue::from)
    }

    fn surface(&self) -> wgpu::SurfaceTarget<'static> {
        match self {
            Target::Element(c) => wgpu::SurfaceTarget::Canvas(c.clone()),
            Target::Offscreen(c) => wgpu::SurfaceTarget::OffscreenCanvas(c.clone()),
        }
    }
}

/// A canvas the GPU draws into, configured at its size.
struct Surface {
    canvas: Target,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    /// The frames in a row the canvas had nothing to draw into: a few are skipped (a phone's browser busy with a
    /// gesture of its own, the canvas resized under it), a run of them is an error.
    missed: u32,
}

impl Surface {
    fn size(&self) -> (u32, u32) {
        (self.config.width, self.config.height)
    }

    /// Sizes the canvas to `size` and gives what to draw into next: `None` to skip a frame the canvas has nothing
    /// for.
    fn texture(&mut self, device: &wgpu::Device, size: (u32, u32)) -> Result<Option<wgpu::SurfaceTexture>, String> {
        if size != (self.config.width, self.config.height) {
            self.canvas.set_size(size);
            (self.config.width, self.config.height) = size;
            self.surface.configure(device, &self.config);
        }
        let texture = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            // Configured again, it's tried once more.
            _ => {
                self.surface.configure(device, &self.config);
                match self.surface.get_current_texture() {
                    wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
                    _ => {
                        self.missed += 1;
                        if self.missed < MISSED_FRAMES {
                            return Ok(None);
                        }
                        return Err("the canvas has nothing to draw into".into());
                    }
                }
            }
        };
        self.missed = 0;
        Ok(Some(texture))
    }
}

struct Gpu {
    page: Surface,
    /// The page's canvas's.
    #[cfg(feature = "webgl")]
    context: JsValue,
    device: wgpu::Device,
    queue: wgpu::Queue,
    /// The format Ruin draws in: the surface's, without sRGB encoding.
    view_format: wgpu::TextureFormat,
    /// Where the page keeps colors past white: what brings them to the canvas.
    hdr: Option<HdrOutput>,
    screen: Screen,
    /// The inspector's canvas, or why there's none.
    overlay: Result<Surface, String>,
    /// What draws the perf overlay and the inspector into it while they're shown: the page's pipelines,
    /// see-through around them.
    overlay_screens: [Option<Screen>; 2],
    /// The largest canvas side the device draws.
    max_side: u32,
    /// Whether its first frame was submitted, and whether the GPU has finished it.
    submitted: bool,
    shows: Arc<AtomicBool>,
    /// The frames submitted with WebGL that the GPU hasn't finished, as far as it said when it was last asked.
    waiting: Arc<AtomicU32>,
    /// Whether what's in the canvas isn't the page as it is.
    stale: bool,
    /// The page's row at the top of what's in the canvas ([`Canvas::top`]).
    top: u32,
    /// Frames are timed on the GPU with timestamp queries ([`ruin::gpu::Renderer::set_gpu_timing`]).
    timestamps: bool,
    /// Without them, the milliseconds from submitting the last frame finished to the GPU saying it's done, as
    /// `f64` bits; NaN before the first.
    latency: Arc<AtomicU64>,
    /// What [`Playground::ask_gpu`] asked last: the buffer, and whether it could be mapped, once that's known.
    #[cfg(not(feature = "webgl"))]
    asked: Option<(wgpu::Buffer, Arc<OnceLock<bool>>)>,
}

impl Gpu {
    async fn open(canvas: Target, overlay: Target, hdr: Option<bool>, lost: Arc<AtomicBool>) -> Result<Gpu, String> {
        if !WEBGL && !wgpu::util::is_browser_webgpu_supported().await {
            return Err("this browser has no WebGPU".into());
        }
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = if WEBGL {
            wgpu::Backends::GL
        } else {
            wgpu::Backends::BROWSER_WEBGPU
        };
        let instance = wgpu::Instance::new(desc);
        let surface = instance
            .create_surface(canvas.surface())
            .map_err(|e| format!("no {} canvas: {e}", if WEBGL { "WebGL 2" } else { "WebGPU" }))?;
        #[cfg(feature = "webgl")]
        let context = canvas.context().ok_or("the canvas has no WebGL 2 context")?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .map_err(|e| format!("no GPU adapter: {e}"))?;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("ruin"),
                // Timestamps where the browser has them, to time frames on the GPU, and BC textures, so
                // block-compressed pictures stay compressed.
                required_features: adapter.features()
                    & (wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TEXTURE_COMPRESSION_BC),
                required_limits: ruin::gpu::wanted_limits(&adapter),
                memory_hints: wgpu::MemoryHints::MemoryUsage,
                ..Default::default()
            })
            .await
            .map_err(|e| format!("no GPU device: {e}"))?;
        device.set_device_lost_callback(move |reason, message| {
            web_sys::console::warn_1(&format!("Ruin's GPU device was lost ({reason:?}): {message}").into());
            lost.store(true, Ordering::Relaxed);
        });
        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| matches!(f, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Rgba8Unorm))
            .or_else(|| caps.formats.first().copied())
            .ok_or("the canvas has no formats")?;
        // Past white, a canvas is a float one, for the browser to show as bright as the screen gets.
        let floats = caps.color_spaces(HdrOutput::PAGE_FORMAT);
        let bright = hdr == Some(true) && floats.contains(wgpu::SurfaceColorSpaces::EXTENDED_SRGB);
        let format = if bright { HdrOutput::PAGE_FORMAT } else { format };
        let view_format = format.remove_srgb_suffix();
        let config = wgpu::SurfaceConfiguration {
            // Copies out too, so a backdrop filter blurs what's under it; and in, so the frame kept from the last
            // is copied in rather than drawn whole. A WebGPU canvas takes both, though wgpu reports only
            // RENDER_ATTACHMENT for one (and passes what's asked on to the browser). A WebGL one takes neither, and the
            // renderer does without.
            usage: if WEBGL {
                wgpu::TextureUsages::RENDER_ATTACHMENT
            } else {
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST
            },
            format,
            width: canvas.size().0.max(1),
            height: canvas.size().1.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 2,
            // Where the page leaves its canvas see-through, the checks behind it show.
            alpha_mode: if caps.alpha_modes.contains(&wgpu::CompositeAlphaMode::PreMultiplied) {
                wgpu::CompositeAlphaMode::PreMultiplied
            } else {
                caps.alpha_modes
                    .first()
                    .copied()
                    .unwrap_or(wgpu::CompositeAlphaMode::Auto)
            },
            view_formats: if view_format == format {
                Vec::new()
            } else {
                vec![view_format]
            },
            color_space: if bright {
                wgpu::SurfaceColorSpace::ExtendedSrgb
            } else {
                wgpu::SurfaceColorSpace::Auto
            },
        };
        surface.configure(&device, &config);
        // The inspector's canvas, on the same device, in the same format; see-through around the panel, so the
        // page shows under it. A WebGL device draws into its own canvas alone, so there the CPU draws the inspector.
        #[cfg(feature = "webgl")]
        let overlay = {
            drop(overlay);
            Err("the CPU draws it".into())
        };
        #[cfg(not(feature = "webgl"))]
        let overlay = match instance.create_surface(overlay.surface()) {
            Ok(surface) if config.alpha_mode == wgpu::CompositeAlphaMode::PreMultiplied => {
                let config = wgpu::SurfaceConfiguration {
                    width: overlay.size().0.max(1),
                    height: overlay.size().1.max(1),
                    ..config.clone()
                };
                surface.configure(&device, &config);
                Ok(Surface {
                    canvas: overlay,
                    surface,
                    config,
                    missed: 0,
                })
            }
            Ok(_) => Err(
                "the browser's WebGPU canvas can't be see-through, so the inspector can't show over the page".into(),
            ),
            Err(e) => Err(format!("no WebGPU canvas for the inspector: {e}")),
        };
        // The CPU draws the page until every pipeline is compiled.
        let make = || match hdr {
            Some(_) => {
                let mut output = HdrOutput::new(&device, view_format);
                if bright {
                    output.set_display(crate::BROWSER_HDR);
                }
                (Screen::hdr(&device), Some(output))
            }
            None => (Screen::new(&device, view_format), None),
        };
        #[cfg(feature = "webgl")]
        let (mut screen, hdr) = crate::ahead_gl::compiled_ahead(&context, make).await;
        #[cfg(not(feature = "webgl"))]
        let (mut screen, hdr) = crate::ahead::compiled_ahead(&device, make).await;
        // The page's frame is kept, and drawn again only where it changes.
        screen.renderer.set_retained(true);
        let timestamps = !screen.renderer.set_gpu_timing(&queue, true).failed();
        let max_side = device.limits().max_texture_dimension_2d;
        Ok(Gpu {
            page: Surface {
                canvas,
                surface,
                config,
                missed: 0,
            },
            #[cfg(feature = "webgl")]
            context,
            device,
            queue,
            view_format,
            hdr,
            screen,
            overlay,
            overlay_screens: [None, None],
            max_side,
            submitted: false,
            shows: Arc::default(),
            waiting: Arc::default(),
            stale: true,
            top: 0,
            timestamps,
            latency: Arc::new(AtomicU64::new(f64::NAN.to_bits())),
            #[cfg(not(feature = "webgl"))]
            asked: None,
        })
    }

    #[cfg(feature = "webgl")]
    fn context_lost(&self) -> bool {
        crate::ahead_gl::call(&self.context, "isContextLost", &[]).is_none_or(|lost| lost.is_truthy())
    }

    /// What the GPU took for the newest frame it finished: by timestamps where the browser has them, else from
    /// submitting it to done.
    fn time(&mut self) -> Option<GpuTime> {
        if self.timestamps {
            return self.screen.renderer.gpu_time().map(GpuTime::Busy);
        }
        let ms = f64::from_bits(self.latency.load(Ordering::Relaxed));
        (!ms.is_nan()).then_some(GpuTime::Latency(ms))
    }

    /// Sizes the canvas to `canvas` and draws what's uploaded into it, the page's canvases by `canvases` as they
    /// are at `time`. Returns whether what it drew shows: its first frame doesn't yet.
    fn present(
        &mut self,
        canvas: &Canvas,
        canvases: Option<&dyn crate::samples::Canvases>,
        time: f64,
    ) -> Result<bool, String> {
        // WebGL says what's done when it's asked, WebGPU by itself.
        if WEBGL {
            let _ = self.device.poll(wgpu::PollType::Poll);
        }
        // The frames after the first wait for it, rather than queue up behind the shaders it compiles.
        let shows = self.shows.load(Ordering::Relaxed);
        // A browser may take any number of WebGL's frames, however far behind its GPU is: past a few, this one waits.
        if (self.submitted && !shows) || (WEBGL && self.waiting.load(Ordering::Relaxed) >= MOST_WAITING) {
            return Ok(false);
        }
        let size = (canvas.width, canvas.height);
        self.screen.renderer.set_view(size, (0.0, canvas.top as f32));
        self.top = canvas.top;
        let Some(texture) = self.page.texture(&self.device, size)? else {
            return Ok(false);
        };
        let shown = texture.texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(self.view_format),
            ..Default::default()
        });
        // Past white, the page is drawn into a texture of its own, which is then brought to the canvas.
        let target = match &mut self.hdr {
            Some(hdr) => hdr.page(&self.device, size).clone(),
            None => shown.clone(),
        };
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("ruin web frame"),
        });
        match canvases {
            Some(canvases) => {
                let (device, queue, scale) = (&self.device, &self.queue, canvas.scale);
                self.screen
                    .renderer
                    .render_with(&mut encoder, &target, |draw, encoder| {
                        let canvas = crate::samples::CanvasDraw {
                            device,
                            queue,
                            draw,
                            time,
                            scale,
                        };
                        canvases.draw(&canvas, encoder);
                    });
            }
            None => self.screen.renderer.render(&mut encoder, &target),
        }
        if let Some(hdr) = &mut self.hdr {
            // A canvas may hold anything.
            let light = ruin::gpu::Light::when(canvases.is_some() || self.screen.renderer.has_light());
            hdr.render(&self.device, &self.queue, &mut encoder, &shown, light);
        }
        self.queue.submit([encoder.finish()]);
        if !self.submitted {
            self.submitted = true;
            let shows = self.shows.clone();
            self.queue
                .on_submitted_work_done(move || shows.store(true, Ordering::Relaxed));
        }
        // Asked once a frame, WebGL would say a frame late: that's no time to show, but tells how many frames wait.
        if WEBGL {
            self.waiting.fetch_add(1, Ordering::Relaxed);
            let waiting = self.waiting.clone();
            self.queue.on_submitted_work_done(move || {
                waiting.fetch_sub(1, Ordering::Relaxed);
            });
        } else if !self.timestamps {
            let (submitted, latency) = (now(), self.latency.clone());
            self.queue.on_submitted_work_done(move || {
                latency.store((now() - submitted).to_bits(), Ordering::Relaxed);
            });
        }
        self.queue.present(texture);
        Ok(shows)
    }

    /// Uploads what changed of each overlay's document shown (the perf overlay's, then the inspector's, over it)
    /// and draws them into the overlay canvas, sized to `canvas`.
    fn draw_overlays(&mut self, layers: [Option<Layer<'_>>; 2], canvas: &Canvas) -> Result<(), String> {
        let overlay = match &mut self.overlay {
            Ok(overlay) => overlay,
            Err(e) => {
                for layer in layers.into_iter().flatten() {
                    layer.doc.give_back_damage(layer.damage);
                }
                return Err(e.clone());
            }
        };
        let size = (canvas.width, canvas.height);
        let mut cleared = false;
        for (layer, slot) in layers.into_iter().zip(&mut self.overlay_screens) {
            let Some(Layer { doc, fresh, damage }) = layer else {
                *slot = None;
                continue;
            };
            if fresh || slot.is_none() {
                *slot = Some(self.screen.overlay());
            }
            let screen = slot.as_mut().expect("just made");
            let damage = if fresh {
                doc.give_back_damage(damage);
                ruin::Damage::Full
            } else {
                damage
            };
            screen.upload_document(&self.device, &self.queue, doc, damage, canvas.scale);
            screen.renderer.set_view(size, (0.0, 0.0));
            // The first drawn clears the canvas to see-through; the next draws over it.
            screen
                .renderer
                .set_backdrop((!cleared).then_some(wgpu::Color::TRANSPARENT));
            cleared = true;
        }
        let Some(texture) = overlay.texture(&self.device, size)? else {
            return Ok(());
        };
        let target = texture.texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(self.view_format),
            ..Default::default()
        });
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        for screen in self.overlay_screens.iter_mut().flatten() {
            screen.renderer.render(&mut encoder, &target);
        }
        self.queue.submit([encoder.finish()]);
        self.queue.present(texture);
        Ok(())
    }
}

/// An overlay's document to draw over the page: what its update changed, and whether it's new, to draw afresh.
struct Layer<'a> {
    doc: &'a mut ruin::Document,
    fresh: bool,
    damage: ruin::Damage,
}

/// Draws the perf overlay's document (when `perf` has its update) and the inspector's over it (`panel`) on the
/// CPU into `pixels`, straight-alpha RGBA. Returns whether the pixels changed.
fn draw_overlays_on_cpu(
    inspector: &mut crate::inspector::Inspector,
    perf: Option<(ruin::Damage, bool)>,
    panel: Option<ruin::Damage>,
    canvas: &Canvas,
    pixels: &mut Vec<u8>,
) -> bool {
    let mut behind = false;
    if let Some((damage, fresh)) = &perf
        && let Some((doc, cpu)) = inspector.perf_on_cpu()
    {
        if *fresh {
            cpu.forget();
        }
        behind |= cpu.behind(doc, damage, canvas.scale);
    }
    if let (Some(damage), Some(open)) = (&panel, inspector.open()) {
        behind |= open.fresh || open.cpu_behind(damage, canvas.scale);
    }
    // Both are drawn again when either changed, for the one over the other.
    if behind {
        pixels.clear();
        if let Some((damage, _)) = &perf
            && let Some((doc, cpu)) = inspector.perf_on_cpu()
            && let Some(image) = cpu.draw(doc, canvas, damage)
        {
            pixels.extend_from_slice(&image.pixels);
        }
        if let Some(damage) = &panel
            && let Some(open) = inspector.open_mut()
            && let Some(image) = open.draw_on_cpu(canvas, damage)
        {
            if pixels.len() == image.pixels.len() {
                over(pixels, &image.pixels);
            } else {
                pixels.clone_from(&image.pixels);
            }
        }
    }
    if let Some(open) = inspector.open_mut() {
        open.fresh = false;
        if let Some(damage) = panel {
            open.doc.give_back_damage(damage);
        }
    }
    if let (Some((damage, _)), Some(doc)) = (perf, inspector.perf.document_mut()) {
        doc.give_back_damage(damage);
    }
    behind
}

/// Straight-alpha RGBA `top` over `under`, in place.
fn over(under: &mut [u8], top: &[u8]) {
    for (u, t) in under.as_chunks_mut::<4>().0.iter_mut().zip(top.as_chunks::<4>().0) {
        let (ta, ua) = (f32::from(t[3]) / 255.0, f32::from(u[3]) / 255.0);
        let a = ta + ua * (1.0 - ta);
        if a <= 0.0 {
            *u = [0; 4];
            continue;
        }
        for c in 0..3 {
            let v = (f32::from(t[c]) * ta + f32::from(u[c]) * ua * (1.0 - ta)) / a;
            u[c] = v.round() as u8;
        }
        u[3] = (a * 255.0).round() as u8;
    }
}
