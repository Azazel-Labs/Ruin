//! Ruin's GPU renderer, on wgpu (native and WebGPU).
//!
//! A [`Renderer`] draws the draw data of Ruin's render core ([`ruin::render`]) with wgpu: instance records drawn
//! as instanced quads whose fragment shader computes the same analytic coverage as the CPU reference renderer
//! ([`ruin::paint::cpu`]), glyphs from an atlas the CPU reference's rasterizer fills, and opacity layers in
//! textures sized to their content. The core owns no GPU objects; this crate owns the buffers, textures and
//! pipeline, and is the model for a backend on another renderer (an engine's, a console's).
//!
//! A `canvas` element is where the host draws its own content, such as a game view or a forward-rendered
//! model, between Ruin's: [`Renderer::render_with`] stops at each one and hands the host the command encoder
//! and the target, then draws the rest of the page on top. A rectangular canvas is drawn straight into the
//! target, inside a scissor; a rounded one (or one in a rounded clip) gets a texture of its own, which Ruin
//! composites with antialiased corners.
//!
//! Upload happens in [`Renderer::prepare`], which a host calls only when the display list changed; drawing an
//! unchanged frame again is [`Renderer::render`] alone. When only some commands changed in place (a hover, a
//! color), [`Renderer::patch`] rewrites just their instances. Both stage what they write in memory the renderer
//! keeps from frame to frame, and the copies are recorded into the encoder of the next render.
//!
//! The target must be a non-sRGB format (`Rgba8Unorm`, `Bgra8Unorm`): Ruin blends in sRGB, as browsers do, and
//! an sRGB target would convert its colors. A renderer made to blend in linear light instead
//! ([`Renderer::with_blend`]) draws into an sRGB format, or a float one that holds linear light, such as a scene's.

use std::ops::Range;

mod backdrop;
pub(crate) mod capture;
mod external;
mod fx;
mod hdr;
#[cfg(not(target_arch = "wasm32"))]
mod headless;
mod lights;
mod marks;
mod modules;
mod parsed;
mod pipelines;
mod release;
mod retained;
mod view3d;
pub use view3d::{samples3d_supported, wanted_features};
mod timing;
mod uploads;
mod zones;

pub use crate::paint::Blend;
use crate::paint::{DisplayList, NodeId, Splice};
use crate::render::{Buffer, GLOBALS_SIZE, GLOBALS_STRIDE, PassItem, RenderCore, Shading};
use crate::text::GlyphSource;

use fx::FX_GLOBALS_SIZE;
use pipelines::Pipelines;
use std::sync::Arc;
use uploads::{GpuBuffer, Uploads};

pub use crate::render::hdr::{Bloom, Display, Encoding};
pub use crate::render::{ATLAS_BUDGET, ATLAS_PAGE, AtlasStats, IMAGE_BUDGET, ImageStats};
pub use external::{check_texture, texture_image};
pub use hdr::HdrOutput;
#[cfg(all(feature = "window", not(target_arch = "wasm32")))]
pub(crate) use headless::instance;
#[cfg(not(target_arch = "wasm32"))]
pub use headless::{block_on, headless_device, headless_renderer, headless_renderer_blended, headless_renderer_hdr};
pub use release::GpuMemory;
pub use timing::{GpuFrameTime, GpuPass, timing_features};
#[cfg(feature = "wgpu")]
pub use wgpu;
#[cfg(not(feature = "wgpu"))]
pub use wgpu_30 as wgpu;

/// A 2D texture with one layer, one mip level and one sample, for either version of wgpu.
pub(crate) fn texture_desc(
    label: &str,
    (width, height): (u32, u32),
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> wgpu::TextureDescriptor<'_> {
    wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
        #[cfg(feature = "wgpu")]
        texture_binding_view_dimension: None,
    }
}

/// Whether the GPU encodes what's written to `format` as sRGB: a method of each version of wgpu, by another name.
fn is_srgb(format: wgpu::TextureFormat) -> bool {
    format.remove_srgb_suffix() != format
}

/// What [`Renderer::render_with`] calls to draw a canvas.
type HostFn<'a> = dyn FnMut(&HostDraw<'_>, &mut wgpu::CommandEncoder) + 'a;

/// Where the host draws one `canvas`, handed to the callback of [`Renderer::render_with`].
#[derive(Debug)]
pub struct HostDraw<'a> {
    /// The canvas element.
    pub node: NodeId,
    /// What to draw into: the frame's target, an opacity layer's texture, or the canvas's own texture. Its
    /// format is the renderer's, and its contents are premultiplied, so draw with premultiplied alpha, in linear
    /// light when the renderer blends in it ([`Renderer::with_blend`]).
    pub target: &'a wgpu::TextureView,
    /// The target's size in pixels.
    pub target_size: (u32, u32),
    /// The page pixel at the target's top-left corner.
    pub origin: (f32, f32),
    /// The canvas's content box in target pixels: x, y, width, height. Set it as the viewport.
    pub rect: [f32; 4],
    /// Its corner radii, `[top-left, top-right, bottom-right, bottom-left]`: of a corner with two, the shorter. Ruin
    /// rounds the corners when it composites a canvas's own texture, so the host can ignore them.
    pub radii: [f32; 4],
    /// The target pixels the host may change: x, y, width, height. Set it as the scissor: outside it is the
    /// rest of the page.
    pub scissor: [u32; 4],
}

/// A layer texture, reused across frames by any pass it's big enough for: a pass draws into its top-left corner.
struct PoolTexture {
    size: (u32, u32),
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    bind_group: wgpu::BindGroup,
    in_use: bool,
    /// Which texture it is, for the masks' bindings that name it.
    id: u64,
    /// The passes since one last drew into it: one idle for [`POOL_IDLE`] is let go of.
    idle: u32,
    /// For what a mask masks, or a blended layer, drawn into it: it and the mask's texture (or the copy of what's
    /// under the layer), by id, bound together, one for each such texture, kept while it's still drawn with.
    masked: Vec<(u64, wgpu::BindGroup)>,
}

/// The vertices an instance range is drawn with: the shader's ring around a border's or a shadow's hollow inside
/// (`ruin_vertex`), its quad for the rest. Single instances (layers, images) draw their quad, `0..4`.
pub(crate) const RING: Range<u32> = 4..14;

/// Layer textures are made in steps of this many pixels a side, so a layer whose size changes a little each frame
/// (an animated mask's) draws into the same texture.
const POOL_STEP: u32 = 64;

/// The passes a layer texture is kept through unused, so a layer that shows every other frame or so keeps one.
const POOL_IDLE: u32 = 120;
/// How many times a pass's room (in steps) a pooled texture may have and still be given it, so a small layer
/// doesn't clear and keep a page-sized texture.
const POOL_SLACK: u64 = 4;

/// An atlas texture: the glyph atlas (an array, however many layers it has), or the image atlas.
struct AtlasTexture {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    size: u32,
    layers: u32,
}

impl AtlasTexture {
    /// The glyph atlas's, of `layers` layers (see [`AtlasTexture::room`]).
    fn masks(device: &wgpu::Device, size: u32, layers: u32) -> AtlasTexture {
        AtlasTexture::of(
            device,
            size,
            Some(layers),
            "ruin glyph atlas",
            wgpu::TextureFormat::R8Unorm,
        )
    }

    /// The image atlas's.
    fn images(device: &wgpu::Device, size: u32) -> AtlasTexture {
        AtlasTexture::of(device, size, None, "ruin image atlas", wgpu::TextureFormat::Rgba8Unorm)
    }

    /// The layers the glyph atlas's texture has for the core's `layers`. wgpu makes a texture of one layer that isn't
    /// an array, to view as one. OpenGL can't, and takes six, twelve and so on for cubes; drawn with on Metal, which a
    /// browser may run on, such views used up an Intel Mac's graphics memory. There the texture has the next layer too.
    fn room(backend: wgpu::Backend, layers: u32) -> u32 {
        use wgpu::Backend::{BrowserWebGpu, Gl, Metal};
        let array = match layers {
            1 => !matches!(backend, Gl | Metal | BrowserWebGpu),
            _ => backend != Gl || !layers.is_multiple_of(6),
        };
        layers + u32::from(!array)
    }

    /// An array of `array` layers, or one alone.
    fn of(
        device: &wgpu::Device,
        size: u32,
        array: Option<u32>,
        label: &str,
        format: wgpu::TextureFormat,
    ) -> AtlasTexture {
        let layers = array.unwrap_or(1);
        let copied = if array.is_some() {
            // Copied into the bigger one when it grows.
            wgpu::TextureUsages::COPY_SRC
        } else {
            wgpu::TextureUsages::empty()
        };
        let one = texture_desc(
            label,
            (size, size),
            format,
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST | copied,
        );
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            size: wgpu::Extent3d {
                depth_or_array_layers: layers,
                ..one.size
            },
            #[cfg(feature = "wgpu")]
            texture_binding_view_dimension: array.map(|_| wgpu::TextureViewDimension::D2Array),
            ..one
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: array.map(|_| wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });
        AtlasTexture {
            texture,
            view,
            size,
            layers,
        }
    }
}

/// Draws Ruin display lists with wgpu.
pub struct Renderer {
    /// The draw data.
    core: RenderCore,
    /// The compiled pipelines and their layouts, shared with the renderer's siblings.
    shared: Arc<Pipelines>,
    /// Whether the page's parts draw it whatever has compiled ([`Renderer::draw_in_parts`]).
    in_parts: bool,
    /// The target format, which layers and canvas textures share.
    format: wgpu::TextureFormat,
    /// The core's buffers, by [`Buffer`].
    buffers: [GpuBuffer; 9],
    /// The device, kept to grow the effects' buffer when only the time changes.
    device: wgpu::Device,
    /// What the device draws with, kept as asking for it makes a few strings.
    backend: wgpu::Backend,
    /// The effects' uniforms' bind group, for what draws their shapes ([`PassItem::Effect`]).
    fx_bind: Option<wgpu::BindGroup>,
    uploads: Uploads,
    bind0: Option<wgpu::BindGroup>,
    /// Bound at group 1 when nothing samples a layer.
    no_layer: wgpu::BindGroup,
    /// Bound at group 2 until something draws a picture with a texture of its own.
    no_picture: wgpu::BindGroup,
    /// A 1 by 1 texture, for the bindings nothing samples.
    empty: wgpu::Texture,
    empty_view: wgpu::TextureView,
    atlas: AtlasTexture,
    /// The image atlas, made when the first icon is drawn.
    images: Option<AtlasTexture>,
    /// The colors past white, of an HDR renderer ([`Renderer::hdr`]).
    lights: Option<lights::Palette>,
    /// The host's textures, by its keys.
    textures: std::collections::BTreeMap<u64, wgpu::Texture>,
    /// The pictures' textures, by the core's ids ([`RenderCore::textures`]).
    pictures: std::collections::BTreeMap<u32, external::Picture>,
    /// The 3D views drawn, and the geometry kept for them.
    views3d: view3d::Views3d,
    pool: Vec<PoolTexture>,
    /// The id the next pool texture gets.
    pool_ids: u64,
    /// By pass, the pool texture it draws into (none for the root, or a pass that draws nothing).
    pass_textures: Vec<Option<usize>>,
    /// By layer target ([`RenderCore::targets`]), its pool texture.
    target_textures: Vec<usize>,
    /// By layer target, whether its texture holds what its passes drew at the last render, which it keeps while
    /// none of them changed ([`RenderCore::passes_changed`]); and whether one did, this frame.
    kept: Vec<bool>,
    target_changed: Vec<bool>,
    /// By backdrop, whether its passes' textures hold what it drew at a render since they were given out, and the
    /// root target's size and whether it could be copied then: a backdrop the core keeps
    /// ([`RenderCore::backdrops_kept`]) isn't drawn again while those hold.
    backdrops_drawn: Vec<bool>,
    /// The pool textures and second textures (by id) masked composites draw with this frame, kept for its storage.
    masked_used: Vec<(usize, u64)>,
    backdrop_source: Option<(wgpu::Extent3d, bool)>,
    /// An instance range's runs, each with the pipeline that draws it, kept for the next draw.
    runs: Vec<(Range<u32>, Shading)>,
    /// What the root target is cleared to first, if anything (see [`Renderer::set_backdrop`]).
    backdrop: Option<wgpu::Color>,
    /// Times frames on the GPU, when that's on (see [`Renderer::set_gpu_timing`]).
    timer: Option<timing::GpuTimer>,
    /// What its frames' debug groups are called (see [`Renderer::set_debug_name`]), the frames it drew, and
    /// room to write the names of a frame's targets, passes and draws in ([`marks`]).
    debug_name: String,
    frames: u64,
    names: [String; 3],
    /// Whether the frame is kept from render to render (see [`Renderer::set_retained`]), and where.
    retain: bool,
    retained: Option<retained::Retained>,
    /// What it let go of, destroyed when no frame can still draw with it.
    retired: release::Retired,
}

impl Renderer {
    /// A renderer drawing into targets of `format`, which must not be an sRGB format.
    ///
    /// This compiles the paint shader, which takes seconds on some drivers: make further renderers on the same
    /// device and format with [`Renderer::sibling`], which shares the compile.
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Renderer {
        Renderer::with_blend(device, format, Blend::Srgb)
    }

    /// [`Renderer::new`], blending as `blend` says.
    ///
    /// [`Blend::Srgb`] looks as a browser does. [`Blend::Linear`] blends as an engine blends its scene, so a page can be
    /// drawn straight into a scene's texture: `format` must hold linear light then, as an sRGB format does (the GPU
    /// encodes what's written) or a float one. What's half see-through and the edges of text come out lighter, and
    /// blurs are of light; colors, gradients, blend modes and the filters that change colors are what they are in
    /// sRGB. Each is compiled apart.
    pub fn with_blend(device: &wgpu::Device, format: wgpu::TextureFormat, blend: Blend) -> Renderer {
        profiling::scope!("ruin create renderer");
        match blend {
            Blend::Srgb => assert!(
                !is_srgb(format),
                "Ruin blends in sRGB: use a non-sRGB target format or view, or Renderer::with_blend with Blend::Linear"
            ),
            Blend::Linear => assert!(
                holds_light(format),
                "blending in linear light takes an sRGB or a float target format, not {format:?}"
            ),
        }
        Renderer::with_pipelines(device, format, Arc::new(Pipelines::new(device, format, blend, false)))
    }

    /// [`Renderer::with_blend`], drawing colors brighter than white (`color(srgb-linear 4 2 1)`) as they are, rather than
    /// clipped to it: into `format` targets, which must be float ones (`Rgba16Float`).
    ///
    /// With [`Blend::Srgb`] a page looks as it does in 8 bits, and what the target holds is sRGB-encoded, on past 1
    /// along the curve (what wgpu calls `ExtendedSrgb`): [`HdrOutput`] blooms it and makes it what a display takes.
    /// With [`Blend::Linear`] it's linear light, 1 being white, as an engine's HDR scene is, for the engine to bloom and
    /// tone map with the rest.
    pub fn hdr(device: &wgpu::Device, format: wgpu::TextureFormat, blend: Blend) -> Renderer {
        use wgpu::TextureFormat::{Rgba16Float, Rgba32Float};
        profiling::scope!("ruin create renderer");
        assert!(
            matches!(format, Rgba16Float | Rgba32Float),
            "colors brighter than white take a float target format, not {format:?}"
        );
        Renderer::with_pipelines(device, format, Arc::new(Pipelines::new(device, format, blend, true)))
    }

    /// Whether it draws colors brighter than white as they are ([`Renderer::hdr`]).
    pub fn is_hdr(&self) -> bool {
        self.shared.hdr
    }

    /// How it blends.
    pub fn blend(&self) -> Blend {
        self.shared.blend
    }

    /// [`Renderer::new`], compiling the shaders on a thread of its own: it returns at once, takes display lists
    /// ([`Renderer::prepare`]), and waits for the compile when it draws. So look at [`Renderer::ready_for`]
    /// before each draw, and show something else until then, as a window of [`ruin::window`] shows the CPU
    /// renderer's pixels.
    ///
    /// What most pages need compiles first, with smaller shaders in place of the biggest, which come after. `done` is
    /// called on that thread after each, so twice: ask for a frame there.
    ///
    /// On OpenGL, which one thread uses at a time, they compile on the thread that first draws, or asks whether
    /// they're ready, and `done` is called once, before this returns.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn new_in_background(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        done: impl Fn() + Send + 'static,
    ) -> Renderer {
        assert!(
            !is_srgb(format),
            "Ruin blends in sRGB: use a non-sRGB target format or view"
        );
        Renderer::with_pipelines(
            device,
            format,
            Pipelines::in_background(device, format, Blend::Srgb, done),
        )
    }

    /// Whether its shaders are compiled, so drawing doesn't wait for them: always, but for a while after
    /// [`Renderer::new_in_background`], on it and its siblings.
    pub fn ready(&self) -> bool {
        self.shared.ready()
    }

    /// Whether the shaders `list` needs are compiled, so drawing it doesn't wait: sooner than
    /// [`Renderer::ready`], unless it clips to a curved `clip-path`.
    pub fn ready_for(&self, list: &DisplayList) -> bool {
        self.shared.ready_for(list)
    }

    /// Draws pages with the shaders that stand in for the biggest one while it compiles, from here on: for tests that
    /// they draw the same. Takes a renderer made by [`Renderer::new_in_background`], or a sibling of one.
    #[doc(hidden)]
    pub fn draw_in_parts(&mut self) {
        self.in_parts = true;
    }

    /// Another renderer on this one's device and target format, with nothing drawn yet, that reuses its compiled
    /// pipelines: a second view, an overlay, or a fresh frame to check a retained one against. Compiling the
    /// paint shader takes seconds on some drivers (FXC, software Direct3D); this takes none of that.
    pub fn sibling(&self) -> Renderer {
        Renderer::with_pipelines(&self.device, self.format, self.shared.clone())
    }

    /// Builds as `other` would ([`RenderCore::follow`]): for tests that compare a renderer that patched with a
    /// fresh one.
    #[doc(hidden)]
    pub fn follow(&mut self, other: &Renderer) {
        self.core.follow(&other.core);
    }

    /// Lets 3D views be drawn with the sample counts in `supported` (a bit each, 1 << n for n samples; see
    /// [`samples3d_supported`]), for this renderer and its siblings. Without it they're drawn with 1 or 4, which
    /// every device supports; a view asking for another count gets the most supported below it.
    pub fn set_samples3d_supported(&self, supported: u32) {
        self.shared
            .samples3d
            .store(supported | 2, std::sync::atomic::Ordering::Relaxed);
    }

    /// Whether every pipeline is of shaders compiled as the program was built (feature `precompiled`): false while
    /// they're being made.
    #[doc(hidden)]
    pub fn compiled_ahead(&self) -> bool {
        self.ready() && !self.shared.wgsl.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Whether this renderer and `other` draw with the same compiled pipelines: siblings do.
    #[doc(hidden)]
    pub fn shares_pipelines(&self, other: &Renderer) -> bool {
        Arc::ptr_eq(&self.shared, &other.shared)
    }

    fn with_pipelines(device: &wgpu::Device, format: wgpu::TextureFormat, shared: Arc<Pipelines>) -> Renderer {
        let layout1 = &shared.layout1;
        let empty = device.create_texture(&texture_desc(
            "ruin no layer",
            (1, 1),
            format,
            wgpu::TextureUsages::TEXTURE_BINDING,
        ));
        let empty_view = empty.create_view(&wgpu::TextureViewDescriptor::default());
        let no_layer = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ruin no layer"),
            layout: layout1,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&empty_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&empty_view),
                },
            ],
        });
        let mut core = RenderCore::new(device.limits().max_texture_dimension_2d);
        if device.adapter_info().device_type == wgpu::DeviceType::Cpu {
            core.set_plain_run(0);
        }
        let lights = shared.hdr.then(|| {
            core.keep_light(true);
            lights::Palette::new(device, 0)
        });
        core.set_blocks(device.features().contains(wgpu::Features::TEXTURE_COMPRESSION_BC));
        let buffer = |b: Buffer, label, usage| GpuBuffer::new(device, label, usage, core.capacity(b));
        let buffers = [
            buffer(Buffer::Instances, "ruin instances", wgpu::BufferUsages::VERTEX),
            buffer(Buffer::Colors, "ruin colors", wgpu::BufferUsages::VERTEX),
            buffer(Buffer::Colds, "ruin cold records", wgpu::BufferUsages::STORAGE),
            buffer(Buffer::Clips, "ruin clips", wgpu::BufferUsages::STORAGE),
            buffer(Buffer::Stops, "ruin stops", wgpu::BufferUsages::STORAGE),
            buffer(Buffer::Xforms, "ruin transforms", wgpu::BufferUsages::STORAGE),
            buffer(Buffer::Globals, "ruin globals", wgpu::BufferUsages::UNIFORM),
            buffer(Buffer::Effects, "ruin effects", wgpu::BufferUsages::VERTEX),
            buffer(
                Buffer::EffectGlobals,
                "ruin effect globals",
                wgpu::BufferUsages::UNIFORM,
            ),
        ];
        let backend = device.adapter_info().backend;
        Renderer {
            atlas: AtlasTexture::masks(
                device,
                core.atlas_size(),
                AtlasTexture::room(backend, core.atlas_layers()),
            ),
            backend,
            images: None,
            lights,
            textures: Default::default(),
            pictures: Default::default(),
            views3d: view3d::Views3d::new(),
            core,
            format,
            buffers,
            device: device.clone(),
            fx_bind: None,
            uploads: Uploads::new(device),
            bind0: None,
            no_layer,
            no_picture: external::picture_bind(device, &shared, &empty_view, "ruin no picture"),
            empty,
            empty_view,
            shared,
            in_parts: false,
            pool: Vec::new(),
            pool_ids: 0,
            pass_textures: Vec::new(),
            target_textures: Vec::new(),
            kept: Vec::new(),
            target_changed: Vec::new(),
            backdrops_drawn: Vec::new(),
            masked_used: Vec::new(),
            backdrop_source: None,
            runs: Vec::new(),
            backdrop: None,
            timer: None,
            debug_name: "ruin".into(),
            frames: 0,
            names: Default::default(),
            retain: false,
            retained: None,
            retired: Default::default(),
        }
    }

    /// The draw data it draws.
    pub fn core(&self) -> &RenderCore {
        &self.core
    }

    /// Names the debug group each frame it draws is recorded in, which a frame debugger (RenderDoc, PIX) shows
    /// as "`name` frame 12" around the frame's targets, passes and draws: "ruin" at first. A host with several
    /// renderers (a page and an overlay) tells their frames apart by it.
    pub fn set_debug_name(&mut self, name: &str) {
        name.clone_into(&mut self.debug_name);
    }

    /// Caps the bytes the atlas of glyph and path masks may take, and lets its least recently used pages go past
    /// that: see [`RenderCore::set_atlas_budget`].
    pub fn set_atlas_budget(&mut self, bytes: u64) {
        self.core.set_atlas_budget(bytes);
    }

    /// How full the atlas is, and what it has let go of: see [`RenderCore::atlas_stats`].
    pub fn atlas_stats(&self) -> AtlasStats {
        self.core.atlas_stats()
    }

    /// Whether the last page prepared had something left out for want of room in an atlas: see
    /// [`RenderCore::left_out`].
    pub fn left_out(&self) -> bool {
        self.core.left_out()
    }

    /// Caps the bytes of GPU memory pictures may take: see [`RenderCore::set_image_budget`].
    pub fn set_image_budget(&mut self, bytes: u64) {
        self.core.set_image_budget(bytes);
    }

    #[doc(hidden)]
    pub fn set_icon_side(&mut self, side: u32) {
        self.core.set_icon_side(side);
    }

    /// How much GPU memory pictures take: see [`RenderCore::image_stats`].
    pub fn image_stats(&self) -> ImageStats {
        self.core.image_stats()
    }

    /// How full the image atlas is, which icons share: see [`RenderCore::image_atlas_stats`].
    pub fn image_atlas_stats(&self) -> AtlasStats {
        self.core.image_atlas_stats()
    }

    /// What the root target is cleared to before the page is drawn, premultiplied, as wgpu clears: none at
    /// first, so the page draws over what the target holds, an engine's frame say, and shows it where it and its
    /// canvas ([`RenderCore::canvas`]) are see-through. A window with nothing under the page clears it, to white
    /// as a browser does, or to transparent for a window the desktop shows through. Like any clear color of wgpu's,
    /// it's in linear light for a renderer that blends in it ([`Renderer::with_blend`]).
    pub fn set_backdrop(&mut self, backdrop: Option<wgpu::Color>) {
        self.backdrop = backdrop;
        self.core.set_root_clear(backdrop.map(|c| [c.r, c.g, c.b, c.a]));
    }

    /// Caps the texels the layers of a frame may have: see [`RenderCore::set_layer_budget`].
    pub fn set_layer_budget(&mut self, texels: u64) {
        self.core.set_layer_budget(texels);
    }

    /// Uploads a display list (in device pixels: see [`DisplayList::scaled`]) to draw with [`Renderer::render`].
    /// Glyphs not drawn before are rasterized into the atlas from the outlines `engine` gives: the document's
    /// [`TextEngine`](ruin::text::TextEngine), or a [`Glyphs`](ruin::text::Glyphs) of the renderer's own when it draws on
    /// another thread.
    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        list: &DisplayList,
        engine: &mut dyn GlyphSource,
    ) {
        self.core.prepare(list, engine);
        self.sync(device, queue, true);
    }

    /// Updates the commands in `ranges` (indices into `list.cmds`) after they changed in place, with the list's
    /// length and every other command the same (its page size may differ): the display list
    /// [`Renderer::prepare`] last uploaded, patched.
    /// Only their instances are rewritten, in the room each command was given (glyph runs get some to spare, and
    /// unused instances draw nothing). A change that can't be patched (one that needs more instances than that,
    /// or draws outside its layer's texture) falls back to [`Renderer::prepare`]; returns whether it patched.
    pub fn patch(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        list: &DisplayList,
        ranges: &[Range<usize>],
        engine: &mut dyn GlyphSource,
    ) -> bool {
        let patched = self.core.patch(list, ranges, engine);
        self.sync(device, queue, !patched);
        patched
    }

    /// Updates the display list [`Renderer::prepare`] last uploaded after `edit` took commands out of it and put
    /// others in ([`Splice`]): only what was added is built and uploaded. One that
    /// can't be spliced falls back to [`Renderer::prepare`]; returns whether it spliced.
    pub fn splice(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        list: &DisplayList,
        edit: &Splice,
        engine: &mut dyn GlyphSource,
    ) -> bool {
        let spliced = self.core.splice(list, edit, engine);
        self.sync(device, queue, !spliced);
        spliced
    }

    /// Brings the GPU objects up to the core: buffers and the atlas big enough, its writes staged, and (after a
    /// full build, `passes` true) a texture for each pass.
    fn sync(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, passes: bool) {
        profiling::scope!("ruin stage uploads");
        #[cfg(target_arch = "wasm32")]
        if self.uploads.web.queue.is_none() {
            self.uploads.web.queue = Some(queue.clone());
        }
        let mut rebind = self.bind0.is_none();
        let size = self.core.atlas_size();
        let layers = AtlasTexture::room(self.backend, self.core.atlas_layers());
        if (self.atlas.size, self.atlas.layers) != (size, layers) {
            let old = std::mem::replace(&mut self.atlas, AtlasTexture::masks(device, size, layers));
            // One with more layers keeps what's in the others: only new masks are sent.
            if old.size == size && old.layers < layers {
                self.uploads
                    .grow_atlas(device, queue, &old.texture, &self.atlas.texture);
            }
            self.retired.texture(old.texture);
            rebind = true;
        }
        // Small writes go with the buffers' through staging kept from frame to frame; big ones to the queue.
        let staged = self.uploads.write_atlas(&self.core, &self.atlas.texture);
        for w in self.core.atlas_writes().filter(|_| !staged) {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &self.atlas.texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d {
                        x: w.x,
                        y: w.y,
                        z: w.layer,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                w.pixels,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(w.width),
                    rows_per_image: Some(w.height),
                },
                wgpu::Extent3d {
                    width: w.width,
                    height: w.height,
                    depth_or_array_layers: 1,
                },
            );
        }
        rebind |= self.sync_image_atlas(device, queue);
        for (b, gpu) in Buffer::ALL.into_iter().zip(&mut self.buffers) {
            // The instances' and colors' buffers are bound per draw, not in the bind group.
            rebind |= gpu.fit(device, self.core.capacity(b), &mut self.retired)
                && !matches!(b, Buffer::Instances | Buffer::Colors | Buffer::Effects);
        }
        rebind |= self.sync_lights(device, queue);
        if rebind {
            self.bind(device);
        }
        self.sync_pictures(device, queue);
        self.flush();
        if passes {
            self.pass_textures(device);
        }
    }

    /// Stages the core's buffer writes, which fit the buffers as they are.
    fn flush(&mut self) {
        self.uploads.write_all(&self.core);
        self.core.clear_writes();
    }

    /// Gives each layer target a texture from the pool, and each pass the one it draws into.
    fn pass_textures(&mut self, device: &wgpu::Device) {
        profiling::scope!("ruin layer textures");
        // Only here, before any is given out, are textures let go of: the indices given out stay put.
        for t in &mut self.pool {
            t.idle = if t.in_use { 0 } else { t.idle + 1 };
            t.in_use = false;
        }
        let retired = &mut self.retired;
        self.pool.retain(|t| {
            let kept = t.idle < POOL_IDLE;
            if !kept {
                retired.texture(t.texture.clone());
            }
            kept
        });
        let mut targets = std::mem::take(&mut self.target_textures);
        targets.clear();
        for t in 0..self.core.targets().len() {
            let size = self.core.targets()[t];
            targets.push(self.pool_texture(device, size));
        }
        let mut textures = std::mem::take(&mut self.pass_textures);
        textures.clear();
        textures.extend(self.core.passes().iter().enumerate().map(|(i, pass)| {
            let t = pass.target.checked_sub(1).filter(|_| i > 0 && pass.composited);
            t.map(|t| targets[t])
        }));
        self.target_textures = targets;
        // A texture given out holds nothing drawn yet.
        self.backdrops_drawn.clear();
        self.kept.clear();
        self.kept.resize(self.target_textures.len(), false);
        // What a mask masks samples its own texture and the mask's (often the same one, shared): bound together
        // once, and again only when it draws with another mask texture. Without a mask, it's the texture's own
        // binding. A blended layer samples its texture and the copy of what's under it, as a mask's. Bindings no
        // longer drawn with are let go of.
        let mut used = std::mem::take(&mut self.masked_used);
        used.clear();
        for pass in self.core.passes() {
            for item in &pass.items {
                if let PassItem::Masked(content, Some(mask), _) = *item
                    && let (Some(t), Some(m)) = (textures[content], textures[mask])
                {
                    used.push((t, self.pool[m].id));
                }
            }
        }
        for (t, texture) in self.pool.iter_mut().enumerate() {
            texture.masked.retain(|(id, _)| used.contains(&(t, *id)));
        }
        self.masked_used = used;
        for p in 0..self.core.passes().len() {
            for i in 0..self.core.passes()[p].items.len() {
                let PassItem::Masked(content, mask, _) = self.core.passes()[p].items[i] else {
                    continue;
                };
                let Some(t) = textures[content] else { continue };
                let Some(mask) = mask.and_then(|m| textures[m]) else {
                    continue;
                };
                let id = self.pool[mask].id;
                if self.pool[t].masked.iter().any(|(was, _)| *was == id) {
                    continue;
                }
                let label = format!("ruin layer {} masked by layer {id}", self.pool[t].id);
                let bind = self.layer_bind(device, &self.pool[t].view, &self.pool[mask].view, &label);
                self.pool[t].masked.push((id, bind));
            }
        }
        self.pass_textures = textures;
    }

    /// Sets the time transitions are drawn at, in seconds on the document's clock ([`DisplayList::time`]): a
    /// write of four bytes, with nothing else uploaded. A host calls it each frame a transition runs, when the
    /// display list didn't change (prepare and patch take the time from the list).
    pub fn set_time(&mut self, seconds: f64) {
        self.core.set_time(seconds);
        self.move_lights();
        // An effect's frame may draw more shapes than the last: a vertex buffer, in no bind group.
        let effects = &mut self.buffers[Buffer::Effects as usize];
        effects.fit(&self.device, self.core.capacity(Buffer::Effects), &mut self.retired);
        self.flush();
    }

    /// Forgets the glyphs and paths the atlas holds, for a display list whose fonts aren't the last one's (see
    /// [`RenderCore::forget_glyphs`]): after a host reads its page again, say.
    pub fn forget_glyphs(&mut self) {
        self.core.forget_glyphs();
    }

    /// Bytes the last [`Renderer::prepare`] or [`Renderer::patch`] wrote to GPU buffers (not counting glyphs
    /// added to the atlas).
    pub fn uploaded(&self) -> u64 {
        self.core.uploaded()
    }

    /// Makes the bind group of the paint buffers and the atlas again, after a buffer was replaced.
    fn bind(&mut self, device: &wgpu::Device) {
        let images = self.images.as_ref().map_or(&self.empty_view, |t| &t.view);
        self.bind0 = Some(self.paint_bind(device, images));
        self.fx_bind = Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ruin fx"),
            layout: &self.shared.fx_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &self.buffers[Buffer::EffectGlobals as usize].buffer,
                    offset: 0,
                    size: wgpu::BufferSize::new(FX_GLOBALS_SIZE),
                }),
            }],
        }));
    }

    /// The group 0 binding of the paint buffers, the atlas and `images`, the image atlas.
    fn paint_bind(&self, device: &wgpu::Device, images: &wgpu::TextureView) -> wgpu::BindGroup {
        let buffer = |b: Buffer| self.buffers[b as usize].buffer.as_entire_binding();
        let lights = self.lights.as_ref().map_or(&self.empty_view, |p| &p.view);
        let entries = [
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &self.buffers[Buffer::Globals as usize].buffer,
                    offset: 0,
                    size: wgpu::BufferSize::new(GLOBALS_SIZE),
                }),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: buffer(Buffer::Clips),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: buffer(Buffer::Stops),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::TextureView(&self.atlas.view),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: buffer(Buffer::Xforms),
            },
            wgpu::BindGroupEntry {
                binding: 5,
                resource: buffer(Buffer::Colds),
            },
            wgpu::BindGroupEntry {
                binding: 6,
                resource: wgpu::BindingResource::TextureView(images),
            },
            wgpu::BindGroupEntry {
                binding: 7,
                resource: wgpu::BindingResource::TextureView(lights),
            },
        ];
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ruin paint"),
            layout: &self.shared.layout0,
            entries: &entries[..entries.len() - usize::from(self.lights.is_none())],
        })
    }

    /// Sets the size of the target [`Renderer::render`] draws into and the page pixel at its top-left corner.
    /// It's one small write: scrolling and resizing the target don't need a new [`Renderer::prepare`].
    pub fn set_view(&mut self, size: (u32, u32), origin: (f32, f32)) {
        self.core.set_view(size, origin);
        self.flush();
    }

    /// A group 1 binding of a layer texture, and a mask's, called `label`.
    fn layer_bind(
        &self,
        device: &wgpu::Device,
        layer: &wgpu::TextureView,
        mask: &wgpu::TextureView,
        label: &str,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout: &self.shared.layout1,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(layer),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(mask),
                },
            ],
        })
    }

    /// An unused pool texture at least `size`, the smallest there is (within [`POOL_SLACK`]), or a new one a
    /// step bigger on each side.
    fn pool_texture(&mut self, device: &wgpu::Device, size: (u32, u32)) -> usize {
        let step = |n: u32| n.max(1).div_ceil(POOL_STEP) * POOL_STEP;
        let room = |s: (u32, u32)| u64::from(s.0) * u64::from(s.1);
        let size = (step(size.0), step(size.1));
        let fits = self
            .pool
            .iter()
            .enumerate()
            .filter(|(_, t)| !t.in_use && t.size.0 >= size.0 && t.size.1 >= size.1)
            .filter(|(_, t)| room(t.size) <= POOL_SLACK * room(size))
            .min_by_key(|(_, t)| room(t.size))
            .map(|(i, _)| i);
        if let Some(i) = fits {
            self.pool[i].in_use = true;
            return i;
        }
        // Pool textures are shared by the layers that fit them, frame to frame: named by id and size.
        let id = self.pool_ids + 1;
        let label = format!("ruin layer {id} ({}x{})", size.0, size.1);
        let texture = device.create_texture(&texture_desc(
            &label,
            size,
            self.format,
            wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_DST
                | wgpu::TextureUsages::COPY_SRC,
        ));
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = self.layer_bind(device, &view, &self.empty_view, &label);
        self.pool_ids = id;
        self.pool.push(PoolTexture {
            size,
            texture,
            view,
            bind_group,
            in_use: true,
            id,
            idle: 0,
            masked: Vec::new(),
        });
        self.pool.len() - 1
    }

    /// Draws the prepared list into `target`, whose top-left corner shows page pixel (0, 0) unless
    /// [`Renderer::set_view`] moved it. The target is cleared to the page's canvas color first. Canvases show
    /// what's under them; [`Renderer::render_with`] lets the host draw into them.
    pub fn render(&mut self, encoder: &mut wgpu::CommandEncoder, target: &wgpu::TextureView) {
        self.draw(encoder, target, None);
    }

    /// Records what [`Renderer::prepare`], [`Renderer::patch`] and [`Renderer::set_view`] staged into
    /// `encoder`, to land when it's submitted. Rendering does this first; a host that submits uploads apart
    /// from drawing calls it itself.
    pub fn record_uploads(&mut self, encoder: &mut wgpu::CommandEncoder) {
        self.uploads.record(encoder, &self.buffers);
    }

    /// Draws the prepared list into `target` as [`Renderer::render`] does, calling `host` once for each
    /// visible `canvas` to draw its content with the same encoder: what's under the canvas is drawn by then,
    /// and what's over it is drawn after. The host records its own passes (with its own depth buffer, say) and
    /// keeps to [`HostDraw::scissor`]. A rectangular canvas costs a render pass break; a rounded one, a pass
    /// into its own texture (those are called first, before the passes they're composited into).
    pub fn render_with(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        mut host: impl FnMut(&HostDraw<'_>, &mut wgpu::CommandEncoder),
    ) {
        self.draw(encoder, target, Some(&mut host));
    }

    /// Records a frame into `encoder`, in a debug group of its own (see [`marks`]).
    fn draw(&mut self, encoder: &mut wgpu::CommandEncoder, target: &wgpu::TextureView, host: Option<&mut HostFn<'_>>) {
        profiling::scope!("ruin encode frame");
        self.core.set_page_parts(self.in_parts || self.shared.in_parts());
        self.frames += 1;
        let mut names = std::mem::take(&mut self.names);
        let size = target.texture().size();
        encoder.push_debug_group(marks::name(
            &mut names[0],
            format_args!(
                "{} frame {} ({}x{})",
                self.debug_name, self.frames, size.width, size.height
            ),
        ));
        self.draw_frame(encoder, target, host, &mut names);
        encoder.pop_debug_group();
        self.names = names;
    }

    fn draw_frame(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        mut host: Option<&mut HostFn<'_>>,
        names: &mut [String; 3],
    ) {
        let [target_name, pass_name, item_name] = names;
        self.retired.render();
        // The frame's time starts at its uploads, where the device can time them.
        if let Some(timer) = &mut self.timer {
            timer.begin_frame(&self.device);
        }
        if self.uploads.pending() {
            encoder.push_debug_group("uploads");
            let span = (self.timer.as_ref()).and_then(|tm| tm.begin_span(encoder, GpuPass::Uploads, "uploads"));
            self.uploads.record(encoder, &self.buffers);
            if let Some(tm) = &self.timer {
                tm.end_span(encoder, span);
            }
            encoder.pop_debug_group();
        }
        self.uploads.retire_staging(&mut self.retired);
        if self.bind0.is_none() || !self.core.is_prepared() {
            return;
        }
        // The root pass draws into the kept frame, when there is one.
        let mut retained = match self.retained_for(target.texture()) {
            Some(_) => self.retained.take(),
            None => None,
        };
        let Some(bind0) = &self.bind0 else { return };
        // A layer target is drawn again only when a pass drawn into it changed since the last render.
        self.target_changed.clear();
        self.target_changed.extend_from_slice(self.core.targets_changed());
        let root_size = target.texture().size();
        // The kept frame is drawn again only where it changed, each piece over the backdrop; any other, whole.
        // A backdrop of the root pass, kept, is only composited; one not drawn from this frame's texture yet would be
        // copied again in each piece, from what was drawn before.
        let backdrops_drawn = |r: &retained::Retained| {
            let source = (
                r.texture.size(),
                r.texture.usage().contains(wgpu::TextureUsages::COPY_SRC),
            );
            self.core.passes().first().is_none_or(|root| {
                root.items.iter().all(|item| match *item {
                    PassItem::Backdrop(k) => {
                        self.backdrop_source == Some(source) && self.backdrops_drawn.get(k).is_some_and(|&d| d)
                    }
                    _ => true,
                })
            })
        };
        let damage = retained
            .as_ref()
            .filter(|r| r.drawn && backdrops_drawn(r))
            .and_then(|_| self.core.root_damage());
        let pieces = match damage {
            Some(rects) => rects.to_vec(),
            None => vec![[0, 0, root_size.width, root_size.height]],
        };
        let piecewise = damage.is_some();
        // A fill under the rest that covers the root target with one opaque color (an opaque canvas color, a
        // page's background): the target starts as that color, and the fill isn't drawn.
        let cleared = self.core.root_clear((root_size.width, root_size.height));
        let backdrop = cleared
            .map(|(c, _)| clear_color(self.shared.blend, c))
            .or(self.backdrop);
        let skip = cleared.map(|(_, k)| k);
        if piecewise && let (Some(r), Some(color)) = (retained.as_mut(), backdrop) {
            r.fill_with(&self.device, self.format, color);
        }
        let (root_view, root_texture) = match &retained {
            Some(r) => (&r.view, &r.texture),
            None => (target, target.texture()),
        };
        let source = (
            root_texture.size(),
            root_texture.usage().contains(wgpu::TextureUsages::COPY_SRC),
        );
        if self.backdrop_source != Some(source) {
            self.backdrop_source = Some(source);
            self.backdrops_drawn.clear();
        }
        self.backdrops_drawn.resize(self.core.backdrops_kept().len(), false);
        let instances = &self.buffers[Buffer::Instances as usize].buffer;
        let colors = &self.buffers[Buffer::Colors as usize].buffer;
        let effects = &self.buffers[Buffer::Effects as usize].buffer;
        let mut runs = std::mem::take(&mut self.runs);
        // Deeper layers' targets come later: drawing from the last to the first, then the frame, finishes every
        // layer before the pass that composites it. A target is one render pass, whatever shares it.
        for t in (0..=self.target_textures.len()).rev() {
            if let Some(k) = t.checked_sub(1) {
                if self.kept[k] && !self.target_changed[k] {
                    continue;
                }
                self.kept[k] = true;
            }
            let target_size = match t.checked_sub(1) {
                Some(k) => self.core.targets()[k],
                None => (root_size.width, root_size.height),
            };
            // Each render pass into the target is named for it, the second and later (after a backdrop or a
            // canvas breaks it) by their part: a frame debugger lists them with the backdrops between.
            let target_name = marks::target_name(target_name, &self.core, t, target_size);
            let parts = std::cell::Cell::new(0u32);
            // A layer's target starts clear; the root starts as the backdrop, or as it is. The canvas color is an
            // instance of the root pass.
            let (view, first, size) = match t.checked_sub(1) {
                Some(k) => (
                    &self.pool[self.target_textures[k]].view,
                    wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    Some(self.core.targets()[k]),
                ),
                None => (
                    root_view,
                    match piecewise {
                        true => wgpu::LoadOp::Load,
                        false => backdrop.map_or(wgpu::LoadOp::Load, wgpu::LoadOp::Clear),
                    },
                    None,
                ),
            };
            // The picture bound at group 2, which each draw of one binds unless it is already.
            let picture = std::cell::Cell::new(None);
            let show = |rp: &mut wgpu::RenderPass<'static>, id: Option<u32>| {
                if let Some(p) = id.and_then(|id| self.pictures.get(&id))
                    && picture.replace(id) != id
                {
                    rp.set_bind_group(2, &p.bind, &[]);
                }
            };
            let begin = |encoder: &mut wgpu::CommandEncoder, load| {
                let part = parts.get() + 1;
                parts.set(part);
                let name: std::borrow::Cow<'_, str> = match part {
                    1 => target_name.into(),
                    _ => format!("{target_name}, part {part}").into(),
                };
                let mut rp = encoder
                    .begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some(&name),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view,
                            depth_slice: None,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load,
                                store: wgpu::StoreOp::Store,
                            },
                        })],
                        depth_stencil_attachment: None,
                        timestamp_writes: self
                            .timer
                            .as_ref()
                            .and_then(|timer| timer.pass_writes(GpuPass::Target(t), &name)),
                        occlusion_query_set: None,
                        multiview_mask: None,
                    })
                    .forget_lifetime();
                rp.set_pipeline(self.shared.of(Shading::Page));
                // A target draws into the top-left corner of a texture that may be bigger.
                if let Some((w, h)) = size {
                    rp.set_viewport(0.0, 0.0, w.max(1) as f32, h.max(1) as f32, 0.0, 1.0);
                }
                rp.set_bind_group(1, &self.no_layer, &[]);
                rp.set_bind_group(2, &self.no_picture, &[]);
                picture.set(None);
                rp.set_vertex_buffer(0, instances.slice(..));
                rp.set_vertex_buffer(1, colors.slice(..));
                rp
            };
            let mut rp: Option<wgpu::RenderPass<'static>> = None;
            // The pass whose debug group is open in rp, and what ends rp, closing it first.
            let grouped: std::cell::Cell<Option<usize>> = std::cell::Cell::new(None);
            let close = |rp: &mut Option<wgpu::RenderPass<'static>>| {
                if let Some(mut r) = rp.take()
                    && grouped.take().is_some()
                {
                    r.pop_debug_group();
                }
            };
            // The shading of the pipeline bound in rp: a render pass starts page.
            let mut bound = Shading::Page;
            let mut load = first;
            for (i, pass) in self.core.passes().iter().enumerate().rev() {
                let drawn = if i == 0 {
                    t == 0
                } else {
                    // A backdrop's passes draw when the pass under it gets there.
                    t > 0 && pass.composited && !pass.late && pass.target == t
                };
                if !drawn {
                    continue;
                }
                let pieces_drawn = (t == 0 && piecewise).then_some(pieces.len());
                let pass_name = marks::pass_name(pass_name, &self.core, i, pieces_drawn);
                // The root pass draws once for each piece of its target drawn again.
                for &[px, py, pw, ph] in if t == 0 { &pieces[..] } else { &[[0; 4]][..] } {
                    // Each pass draws with its own uniforms, in its own rectangle of the target.
                    let scissor = Some(match t {
                        0 => (px, py, pw, ph),
                        _ => {
                            let (w, h) = pass.size();
                            (pass.offset[0], pass.offset[1], w, h)
                        }
                    });
                    let enter = |rp: &mut wgpu::RenderPass<'static>| {
                        rp.set_bind_group(0, bind0, &[(i as u64 * GLOBALS_STRIDE) as u32]);
                        if let Some((x, y, w, h)) = scissor {
                            rp.set_scissor_rect(x, y, w, h);
                        }
                    };
                    let mut open = |rp: &mut Option<wgpu::RenderPass<'static>>, encoder: &mut wgpu::CommandEncoder| {
                        if rp.is_none() {
                            let mut new = begin(encoder, load);
                            load = wgpu::LoadOp::Load;
                            new.push_debug_group(pass_name);
                            grouped.set(Some(i));
                            enter(&mut new);
                            *rp = Some(new);
                        }
                    };
                    match rp.as_mut() {
                        Some(rp) => {
                            if grouped.get() != Some(i) {
                                if grouped.get().is_some() {
                                    rp.pop_debug_group();
                                }
                                rp.push_debug_group(pass_name);
                                grouped.set(Some(i));
                            }
                            enter(rp)
                        }
                        // The first opens the target, clearing it or loading it.
                        None => {
                            bound = Shading::Page;
                            open(&mut rp, encoder);
                        }
                    }
                    // A piece drawn again starts as the backdrop.
                    if t == 0
                        && piecewise
                        && let Some((fill, fill_bind)) = retained.as_ref().and_then(|r| r.fill())
                        && let Some(rp) = rp.as_mut()
                    {
                        rp.set_pipeline(fill);
                        rp.set_bind_group(0, fill_bind, &[]);
                        rp.draw(0..3, 0..1);
                        rp.set_pipeline(self.shared.of(bound));
                        rp.set_bind_group(1, &self.no_layer, &[]);
                        enter(rp);
                    }
                    // Without what opaque instances drawn later in the pass hide.
                    for item in self.core.draw_items(i) {
                        match &item {
                            PassItem::Instances(range) | PassItem::Textured(_, range) => {
                                let range = match t == 0 && skip == Some(range.start) {
                                    true => range.start + 1..range.end,
                                    false => range.clone(),
                                };
                                if range.is_empty() {
                                    continue;
                                }
                                if rp.is_none() {
                                    bound = Shading::Page;
                                }
                                open(&mut rp, encoder);
                                let rp = rp.as_mut().expect("open");
                                // Long runs of plain items draw with the small shader, paths with theirs; a
                                // piece drawn again, only those that may draw inside it.
                                match t == 0 && piecewise {
                                    true => self.core.root_runs_in(range, [px, py, pw, ph], &mut runs),
                                    false => self.core.runs(range, &mut runs),
                                }
                                if let PassItem::Textured(id, _) = item
                                    && !runs.is_empty()
                                {
                                    show(rp, Some(id));
                                }
                                self.shared.draw_runs(rp, &mut bound, runs.drain(..));
                            }
                            PassItem::Trimmed(k, _) if t == 0 && skip == Some(*k) => {}
                            PassItem::Trimmed(instance, [x, y, w, h]) => {
                                // Only what shows of it: the rest is under opaque draws later in the pass.
                                if rp.is_none() {
                                    bound = Shading::Page;
                                }
                                open(&mut rp, encoder);
                                let rp = rp.as_mut().expect("open");
                                // Inside the piece drawn.
                                let Some((x, y, w, h)) = scissor.and_then(|s| meet((*x, *y, *w, *h), s)) else {
                                    continue;
                                };
                                rp.set_scissor_rect(x, y, w, h);
                                show(rp, self.core.texture_of(*instance));
                                self.core.runs(*instance..*instance + 1, &mut runs);
                                self.shared.draw_runs(rp, &mut bound, runs.drain(..));
                                match scissor {
                                    Some((x, y, w, h)) => rp.set_scissor_rect(x, y, w, h),
                                    None => rp.set_scissor_rect(0, 0, root_size.width, root_size.height),
                                }
                            }
                            PassItem::Layer(child, instance) => {
                                let Some(c) = self.pass_textures[*child] else { continue };
                                if t == 0 && piecewise && !self.core.root_meets(*instance, [px, py, pw, ph]) {
                                    continue;
                                }
                                if rp.is_none() {
                                    bound = Shading::Page;
                                }
                                open(&mut rp, encoder);
                                let rp = rp.as_mut().expect("open");
                                rp.push_debug_group(marks::composite_name(item_name, &self.core, *child, None));
                                self.shared.bind_for(rp, &mut bound, &self.core, *instance);
                                rp.set_bind_group(1, &self.pool[c].bind_group, &[]);
                                rp.draw(0..4, *instance..*instance + 1);
                                rp.set_bind_group(1, &self.no_layer, &[]);
                                rp.pop_debug_group();
                            }
                            PassItem::Masked(content, mask, instance) => {
                                let Some(c) = self.pass_textures[*content] else {
                                    continue;
                                };
                                if t == 0 && piecewise && !self.core.root_meets(*instance, [px, py, pw, ph]) {
                                    continue;
                                }
                                let bind = match mask.and_then(|m| self.pass_textures[m]) {
                                    Some(m) => {
                                        let id = self.pool[m].id;
                                        match self.pool[c].masked.iter().find(|(was, _)| *was == id) {
                                            Some((_, bind)) => bind,
                                            None => continue,
                                        }
                                    }
                                    None => &self.pool[c].bind_group,
                                };
                                if rp.is_none() {
                                    bound = Shading::Page;
                                }
                                open(&mut rp, encoder);
                                let rp = rp.as_mut().expect("open");
                                rp.push_debug_group(marks::composite_name(item_name, &self.core, *content, *mask));
                                self.shared.bind_for(rp, &mut bound, &self.core, *instance);
                                rp.set_bind_group(1, bind, &[]);
                                rp.draw(0..4, *instance..*instance + 1);
                                rp.set_bind_group(1, &self.no_layer, &[]);
                                rp.pop_debug_group();
                            }
                            PassItem::Effect(e) => {
                                let (Some(fx_bind), Some(place)) = (&self.fx_bind, self.core.effect_place(i, *e))
                                else {
                                    continue;
                                };
                                let Some([x, y, w, h]) = keep_to(place.scissor, t, root_size) else {
                                    continue;
                                };
                                if rp.is_none() {
                                    bound = Shading::Page;
                                }
                                open(&mut rp, encoder);
                                let rp = rp.as_mut().expect("open");
                                rp.push_debug_group(marks::name(item_name, format_args!("effect {e}")));
                                rp.set_pipeline(self.shared.fx());
                                rp.set_bind_group(0, fx_bind, &[place.globals as u32]);
                                rp.set_vertex_buffer(0, effects.slice(..));
                                rp.set_scissor_rect(x, y, w, h);
                                rp.draw(0..6, place.instances);
                                // Back to the paint pipeline, with the pass's bindings and rectangle.
                                rp.set_pipeline(self.shared.of(bound));
                                rp.set_bind_group(1, &self.no_layer, &[]);
                                rp.set_vertex_buffer(0, instances.slice(..));
                                rp.set_vertex_buffer(1, colors.slice(..));
                                if scissor.is_none() {
                                    rp.set_scissor_rect(0, 0, root_size.width, root_size.height);
                                }
                                enter(rp);
                                rp.pop_debug_group();
                            }
                            PassItem::Backdrop(k) => {
                                // One whose passes hold what they'd draw is only composited, in the same render pass.
                                if self.backdrops_drawn[*k] && self.core.backdrops_kept()[*k] {
                                    continue;
                                }
                                // What's under it is drawn: the target is open (cleared, if it clears) and closed for
                                // the copy, and opens again over what it holds.
                                open(&mut rp, encoder);
                                close(&mut rp);
                                let source = match t.checked_sub(1) {
                                    Some(k) => &self.pool[self.target_textures[k]].texture,
                                    None => root_texture,
                                };
                                self.draw_backdrop(encoder, bind0, source, i, *k, (&mut runs, item_name));
                                self.backdrops_drawn[*k] = true;
                            }
                            PassItem::Host(h) => {
                                let Some(host) = host.as_mut() else { continue };
                                let Some(place) = self.core.host_place(i, *h) else {
                                    continue;
                                };
                                let Some(scissor) = keep_to(place.scissor, t, root_size) else {
                                    continue;
                                };
                                // The host's passes go between Ruin's.
                                close(&mut rp);
                                let name = marks::name(item_name, format_args!("canvas node {}", place.node.index()));
                                encoder.push_debug_group(name);
                                let span = (self.timer.as_ref())
                                    .and_then(|tm| tm.begin_span(encoder, GpuPass::Canvas(place.node), name));
                                host(
                                    &HostDraw {
                                        node: place.node,
                                        target: view,
                                        target_size: place.target_size,
                                        origin: place.origin,
                                        rect: place.rect,
                                        radii: place.radii,
                                        scissor,
                                    },
                                    encoder,
                                );
                                if let Some(tm) = &self.timer {
                                    tm.end_span(encoder, span);
                                }
                                encoder.pop_debug_group();
                            }
                        }
                    }
                }
            }
            close(&mut rp);
        }
        self.runs = runs;
        // The kept frame, into the target.
        if let Some(r) = &mut retained {
            encoder.push_debug_group("kept frame to target");
            let span =
                (self.timer.as_ref()).and_then(|tm| tm.begin_span(encoder, GpuPass::KeptCopy, "kept frame to target"));
            encoder.copy_texture_to_texture(r.texture.as_image_copy(), target.texture().as_image_copy(), root_size);
            if let Some(tm) = &self.timer {
                tm.end_span(encoder, span);
            }
            encoder.pop_debug_group();
            r.drawn = true;
        }
        self.retained = retained;
        if let Some(timer) = &mut self.timer {
            encoder.push_debug_group("gpu timing");
            timer.end_frame(&self.device, encoder);
            encoder.pop_debug_group();
        }
    }
}

/// Whether targets of `format` hold linear light: the GPU converts what's written to an sRGB one, and a float one has
/// the room for it that 8 bits don't.
fn holds_light(format: wgpu::TextureFormat) -> bool {
    use wgpu::TextureFormat::{Rgba16Float, Rgba32Float};
    is_srgb(format) || matches!(format, Rgba16Float | Rgba32Float)
}

/// Premultiplied sRGB color `c` as wgpu clears a target that blends as `blend` says to it.
fn clear_color(blend: Blend, c: [f64; 4]) -> wgpu::Color {
    let [r, g, b, a] = match blend {
        Blend::Srgb => c,
        Blend::Linear => blend.ink(c.map(|v| v as f32)).map(f64::from),
    };
    wgpu::Color { r, g, b, a }
}

/// Where scissor rectangles `a` and `b` (x, y, width, height) meet, if they do.
fn meet(a: (u32, u32, u32, u32), b: (u32, u32, u32, u32)) -> Option<(u32, u32, u32, u32)> {
    let (x0, y0) = (a.0.max(b.0), a.1.max(b.1));
    let (x1, y1) = ((a.0 + a.2).min(b.0 + b.2), (a.1 + a.3).min(b.1 + b.3));
    (x1 > x0 && y1 > y0).then(|| (x0, y0, x1 - x0, y1 - y0))
}

/// `scissor` kept inside the root target when it's for the root (`target` 0): the root's frame is the list's
/// bounds when no view was set, and they can run past a target smaller than the page. `None` when nothing is left.
fn keep_to(scissor: [u32; 4], target: usize, root: wgpu::Extent3d) -> Option<[u32; 4]> {
    let [x, y, mut w, mut h] = scissor;
    if target == 0 {
        w = w.min(root.width.saturating_sub(x));
        h = h.min(root.height.saturating_sub(y));
    }
    (w > 0 && h > 0).then_some([x, y, w, h])
}
