//! Drawing pages in Bevy's render world, with [`ruin::gpu::Renderer`] on Bevy's device.
//!
//! Each frame the main world hands over what changed of each page (a [`FrameDelta`]), which is applied to a copy kept
//! here (a [`Mirror`]), so the game's next frame goes on while this one is drawn. A camera's pages are drawn into one
//! texture, from the lowest up, again only when one of them changed, and that goes over the camera's picture, after its
//! post-processing, in the pass that writes the picture to the window, in place of Bevy's own (`upscaling`).
//!
//! A page on a panel is drawn into the picture itself, before that ([`world`]).

mod composite;
mod world;

use bevy::camera::visibility::RenderLayers;
use bevy::camera::{CameraOutputMode, MsaaWriteback};
use bevy::core_pipeline::schedule::{Core2d, Core2dSystems, Core3d, Core3dSystems};
use bevy::core_pipeline::upscaling::upscaling;
use bevy::ecs::entity::EntityHashMap;
use bevy::ecs::system::SystemParam;
use bevy::platform::cell::SyncCell;
use bevy::platform::collections::HashMap;
#[cfg(not(target_arch = "wasm32"))]
use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::render::camera::ExtractedCamera;
use bevy::render::render_asset::{ExtractedAssets, RenderAssets};
use bevy::render::renderer::{RenderAdapter, RenderContext, RenderDevice, RenderQueue, ViewQuery};
use bevy::render::sync_world::MainEntity;
use bevy::render::texture::GpuImage;
use bevy::render::view::{ExtractedView, ResolvedCompositingSpace, ViewTarget};
use bevy::render::{ExtractSchedule, MainWorld, Render, RenderStartup, RenderSystems};
use ruin::document::RenderNote;
use ruin::gpu::Renderer;
use ruin::paint::Blend;
use ruin::render::PassItem;
use ruin::{Change, FrameDelta, Mirror};

use crate::page::{Drawn, Place, RuinPage};
use crate::panel::RuinPanel;
use crate::picture::Bound;
use composite::{Composite, Dest, Pass, Step, Target};
pub use world::DrawPanels;
use world::{Panel, Worlds};

/// What pages are drawn in. An sRGB format is one the GPU blends in linear light.
fn format(blend: Blend) -> wgpu::TextureFormat {
    match blend {
        Blend::Srgb => wgpu::TextureFormat::Rgba8Unorm,
        Blend::Linear => wgpu::TextureFormat::Rgba8UnormSrgb,
    }
}

/// What pages are drawn in when one of them reads an HDR camera's picture: the scene goes through their texture, so that holds what's
/// brighter than white.
const DEEP_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

/// The storage buffers Ruin's shader reads in one stage: WebGL2 has none.
const STORAGE_BUFFERS: u32 = 4;

/// When pages are drawn, in the `Core2d` and `Core3d` schedules: after post-processing (and Bevy's own UI, with the
/// `bevy_ui` feature), before the camera's picture goes to its target.
///
/// The camera's pages and its picture go to the target together, here, and Bevy's `upscaling` then does nothing. So a
/// pass that draws into the camera's picture has to come before this set: after it, what it draws may not be seen.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DrawPages;

pub(crate) fn build(render: &mut SubApp, blend: Blend) {
    render
        .init_resource::<Pages>()
        .insert_resource(Gpu::new(blend))
        .init_resource::<Cameras>()
        .add_systems(ExtractSchedule, extract)
        .add_systems(RenderStartup, forget_device)
        .add_systems(Render, prepare.in_set(RenderSystems::PrepareResources))
        .configure_sets(Core2d, DrawPages.after(Core2dSystems::PostProcess).before(upscaling))
        .configure_sets(Core3d, DrawPages.after(Core3dSystems::PostProcess).before(upscaling))
        .add_systems(Core2d, draw.in_set(DrawPages))
        .add_systems(Core3d, draw.in_set(DrawPages));
    world::build(render);
    #[cfg(feature = "bevy_ui")]
    {
        use bevy::ui_render::ui_pass;
        render
            .configure_sets(Core2d, DrawPages.after(ui_pass))
            .configure_sets(Core3d, DrawPages.after(ui_pass));
    }
}

/// The render world's pages, by their main world entities.
///
/// A [`Renderer`] is `Send` and not `Sync`, so they're only ever reached through `&mut`.
#[derive(Resource)]
struct Pages(SyncCell<HashMap<Key, Page>>);

/// A page's entity, and whether this is its inspector's panel rather than the page.
type Key = (Entity, bool);

impl Default for Pages {
    fn default() -> Pages {
        Pages(SyncCell::new(HashMap::default()))
    }
}

#[derive(Default)]
struct Page {
    /// The last change, not applied yet when `pending`.
    delta: FrameDelta,
    pending: bool,
    mirror: Mirror,
    generation: u64,
    /// The number of the update the last change is from, when the page is to hear what the renderer did with it, and that.
    frame: Option<u64>,
    note: Option<(u64, RenderNote)>,
    /// The renderer has to take the mirror's whole list: it's new, or missed a change.
    stale: bool,
    /// The renderer has a list, and the shaders for it: the mirror's, or the last one before a change that needs a shader
    /// that's still compiling.
    draws: bool,
    /// The fonts aren't the last document's.
    forget: bool,
    shown: bool,
    camera: Option<Entity>,
    order: i32,
    /// The viewport, in the camera's picture.
    rect: URect,
    moves: bool,
    /// The game's images on it, and the textures of them its renderer has, by their keys.
    images: Vec<Bound>,
    bound: HashMap<u64, wgpu::Texture>,
    renderer: Option<Renderer>,
    /// What its renderer is made for.
    kind: Kind,
    /// Where it stands, when it's in the world and shown.
    panel: Option<Panel>,
    /// Its camera's texture doesn't have what the renderer would draw now.
    dirty: bool,
}

/// This frame's cameras, by their main world entities.
#[derive(Resource, Default)]
struct Cameras(EntityHashMap<CameraPages>);

/// A camera's pages, and the texture they share: they cover the same viewport, and blend with each other as they do with
/// the scene.
#[derive(Default)]
struct CameraPages {
    /// Its picture holds colors brighter than white.
    hdr: bool,
    /// Nothing drawn later shows what it leaves in its picture ([`shows_last`]).
    last: bool,
    /// The pages shown, from the lowest up: by their order, and inspectors' panels over them all.
    shown: Vec<Shown>,
    /// One of them reads what's under it, so the scene goes into the texture first and all of them are drawn every frame.
    glass: bool,
    /// The texture and the pages' renderers are [`DEEP_FORMAT`]'s.
    deep: bool,
    target: Option<Target>,
    /// The pages the texture has.
    drawn: Vec<Shown>,
}

/// A page a camera shows, and what it goes by among the others: whether it's an inspector's panel, and its order.
type Shown = (bool, i32, Entity);

/// Whether no camera drawn after `camera` shows what's in the part of the picture `camera` draws. Cameras of one target
/// may share the picture: one that draws over another's has to find its pages there.
fn shows_last<'a>(camera: &ExtractedCamera, mut all: impl Iterator<Item = &'a ExtractedCamera>) -> bool {
    let part = |c: &ExtractedCamera| match &c.viewport {
        Some(v) => URect::from_corners(v.physical_position, v.physical_position + v.physical_size),
        None => URect::from_corners(UVec2::ZERO, UVec2::MAX),
    };
    all.all(|c| {
        // A camera that clears starts from an empty picture. With MSAA, one without a viewport starts from what the
        // cameras before it left all the same, unless told otherwise.
        let clears = c.viewport.is_some()
            && !matches!(c.clear_color, ClearColorConfig::None)
            && !matches!(c.msaa_writeback, MsaaWriteback::Always);
        c.target != camera.target
            || c.sorted_camera_index_for_target <= camera.sorted_camera_index_for_target
            || clears
            || part(camera).intersect(part(c)).is_empty()
    })
}

/// Whether a texture of `format` holds colors brighter than white.
fn holds_hdr(format: wgpu::TextureFormat) -> bool {
    use wgpu::TextureFormat::{Rg11b10Ufloat, Rgba16Float, Rgba32Float};
    matches!(format, Rgba16Float | Rgba32Float | Rg11b10Ufloat)
}

/// Whether the page `renderer` draws reads what's under it, the game's picture: `backdrop-filter` and `mix-blend-mode` on
/// the page itself do.
fn reads_under(renderer: &Renderer) -> bool {
    let root = renderer.core().passes().first();
    root.is_some_and(|p| p.items.iter().any(|i| matches!(i, PassItem::Backdrop(_))))
}

/// What a renderer draws in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Kind {
    /// The plugin's own blending, in 8 bits.
    #[default]
    Page,
    /// The same, in [`DEEP_FORMAT`].
    Deep,
    /// A page in the world, whose own passes blend in sRGB whatever the plugin says.
    World,
}

/// What pages share on the device.
#[derive(Resource)]
struct Gpu {
    /// How pages blend.
    blend: Blend,
    first: SyncCell<First>,
    /// The first of [`DEEP_FORMAT`]'s renderers, made once a page needs one.
    first_deep: SyncCell<First>,
    /// The first for pages in the world, when it isn't `first`.
    first_world: SyncCell<First>,
    composite: Option<Composite>,
    /// What draws pages into cameras' pictures.
    worlds: Worlds,
}

impl Gpu {
    fn new(blend: Blend) -> Gpu {
        Gpu {
            blend,
            first: SyncCell::new(First::None),
            first_deep: SyncCell::new(First::None),
            first_world: SyncCell::new(First::None),
            composite: None,
            worlds: Worlds::default(),
        }
    }
}

/// The first renderer of a format, which the pages' are siblings of. It compiles Ruin's shaders on another thread, which
/// takes seconds with some drivers, and each page shows once those it needs are done ([`Page::draws`]).
enum First {
    None,
    Made(Box<Renderer>),
    /// The device can't run Ruin's shader.
    Unsupported,
}

impl Gpu {
    /// What a page is drawn in, for a [`Page::deep`] one or not.
    fn format(&self, deep: bool) -> wgpu::TextureFormat {
        if deep { DEEP_FORMAT } else { format(self.blend) }
    }

    /// The first of the renderers of a kind, for a page's to be a sibling of: none on a device that can't run them.
    fn first(&mut self, kind: Kind, device: &RenderDevice, adapter: &RenderAdapter) -> Option<&Renderer> {
        let (format, blend) = match kind {
            Kind::World => (format(Blend::Srgb), Blend::Srgb),
            _ => (self.format(kind == Kind::Deep), self.blend),
        };
        let first = match kind {
            Kind::Deep => self.first_deep.get(),
            Kind::World if self.blend != Blend::Srgb => self.first_world.get(),
            Kind::Page | Kind::World => self.first.get(),
        };
        if let First::None = first {
            let limit = device.limits().max_storage_buffers_per_shader_stage;
            if limit < STORAGE_BUFFERS {
                error!(
                    "Ruin pages can't be drawn: they need {STORAGE_BUFFERS} storage buffers in a shader, and this device \
                     has {limit} (WebGL2 has none; use WebGPU)"
                );
                *first = First::Unsupported;
                return None;
            }
            let renderer = compiling(device.wgpu_device(), format, blend);
            renderer.set_samples3d_supported(ruin::gpu::samples3d_supported(adapter, device.wgpu_device()));
            *first = First::Made(Box::new(renderer));
        }
        match first {
            First::Made(renderer) => Some(renderer),
            _ => None,
        }
    }
}

/// Held by a test, Ruin's biggest shaders don't start to compile: what a page does until they're done is then there to
/// see, however fast the driver is.
#[doc(hidden)]
#[cfg(not(target_arch = "wasm32"))]
pub static HOLD_SHADERS: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// A renderer whose shaders compile on another thread, which logs how long that took.
#[cfg(not(target_arch = "wasm32"))]
fn compiling(device: &wgpu::Device, format: wgpu::TextureFormat, blend: Blend) -> Renderer {
    let start = Instant::now();
    // On OpenGL they compile once a page asks for them, and this hears nothing of it.
    let told = device.adapter_info().backend != wgpu::Backend::Gl;
    let first = std::cell::Cell::new(true);
    Renderer::with_blend_in_background(device, format, blend, move || {
        let seconds = start.elapsed().as_secs_f32();
        match first.replace(false) {
            _ if !told => {}
            true => {
                info!("Ruin's shaders for most pages compiled for {format:?} in {seconds:.1} s");
                // The biggest are next on this thread.
                drop(HOLD_SHADERS.lock());
            }
            false => info!("All of Ruin's shaders compiled for {format:?} in {seconds:.1} s"),
        }
    })
}

/// A browser compiles them on a thread of its own, whoever asks.
#[cfg(target_arch = "wasm32")]
fn compiling(device: &wgpu::Device, format: wgpu::TextureFormat, blend: Blend) -> Renderer {
    Renderer::with_blend(device, format, blend)
}

/// Bevy has a new device, at the start or after losing one: what was on the last goes, and pages are drawn anew from
/// their mirrors.
fn forget_device(mut gpu: ResMut<Gpu>, mut cameras: ResMut<Cameras>, mut pages: ResMut<Pages>) {
    *gpu = Gpu::new(gpu.blend);
    cameras.0.clear();
    for page in pages.0.get().values_mut() {
        page.drop_renderer();
    }
}

type PageQuery = QueryState<(
    Entity,
    &'static mut RuinPage,
    Option<(
        &'static RuinPanel,
        &'static GlobalTransform,
        Option<&'static RenderLayers>,
    )>,
)>;

/// Takes each page's change from the main world, and gives it the last one's buffers to fill.
fn extract(mut main: ResMut<MainWorld>, mut pages: ResMut<Pages>, mut query: Local<Option<PageQuery>>) {
    let query = query.get_or_insert_with(|| PageQuery::new(&mut main));
    let pages = pages.0.get();
    let mut seen = Vec::new();
    for (entity, mut source, on) in query.iter_mut(&mut main) {
        let (order, camera) = (source.order, source.camera);
        let Some(live) = source.live_mut() else { continue };
        seen.push((entity, false));
        let page = pages.entry((entity, false)).or_default();
        page.take(&mut live.drawn, live.place, order);
        page.panel = (on.zip(live.bent)).map(|((panel, at, layers), bend)| Panel {
            panel: *panel,
            at: *at,
            bend,
            time: (live.doc.time() % 1000.0) as f32,
            layers: layers.cloned().unwrap_or_default(),
            camera,
        });
        // It's drawn into the picture, not over it.
        page.shown &= on.is_none();
        if let Some(panel) = &mut live.panel {
            seen.push((entity, true));
            let page = pages.entry((entity, true)).or_default();
            page.take(panel, live.place, order);
        }
    }
    pages.retain(|key, _| seen.contains(key));
}

impl Page {
    /// Leaves its renderer, and what was given to that.
    fn drop_renderer(&mut self) {
        self.renderer = None;
        self.draws = false;
        self.stale = true;
        self.bound.clear();
    }

    /// Whether its renderer can draw the page as it is now with no wait for a shader.
    fn ready(&self) -> bool {
        (self.renderer.as_ref()).is_some_and(|r| r.ready_for(&self.mirror.list))
    }

    /// Takes the last change of a document shown at `place`.
    fn take(&mut self, drawn: &mut Drawn, place: Option<Place>, order: i32) {
        self.order = order;
        self.shown = place.is_some();
        self.camera = place.map(|p| p.camera);
        if let Some(place) = place {
            self.rect = place.rect;
        }
        // Once more after the last of an animation, for where it ended.
        self.dirty |= self.moves || drawn.moves;
        self.moves = drawn.moves;
        self.images.clone_from(&drawn.images);
        if let Some(note) = self.note.take() {
            drawn.noted = Some(note);
        }
        if !std::mem::take(&mut drawn.waiting) {
            return;
        }
        // A frame that wasn't drawn (Bevy skips them while it gets a new device) still changed the list.
        if std::mem::take(&mut self.pending) {
            self.mirror.apply(&self.delta);
            self.stale = true;
        }
        std::mem::swap(&mut drawn.delta, &mut self.delta);
        self.frame = drawn.frame.take();
        self.pending = true;
        if self.generation != drawn.generation {
            self.generation = drawn.generation;
            self.forget = true;
        }
    }

    /// Gives the renderer the textures of the game's images, those that are there. Before the renderer takes the page's
    /// change, so what's new in it draws from them at once. One that still draws the page as it was keeps what that has.
    fn bind_images(&mut self, textures: &Textures, queue: &RenderQueue) {
        let ready = self.ready();
        let Some(renderer) = &mut self.renderer else { return };
        let images = &self.images;
        self.bound.retain(|key, _| {
            let kept = !ready || images.iter().any(|b| b.key == *key);
            if !kept {
                // Taking one back can't fail.
                let _ = renderer.set_texture(queue, *key, None);
            }
            kept
        });
        for b in images {
            let Some(image) = textures.images.as_ref().and_then(|i| i.get(b.image)) else {
                continue;
            };
            let texture: &wgpu::Texture = &image.texture;
            if self.bound.get(&b.key) == Some(texture) {
                continue;
            }
            if let Change::Failed(e) = renderer.set_texture(queue, b.key, Some(texture.clone())) {
                error!("An image can't be on a Ruin page: {e}");
            }
            self.bound.insert(b.key, texture.clone());
            self.dirty = true;
        }
    }

    /// Whether it draws an image of the game's that may have changed since the last frame.
    fn shows_change(&self, textures: &Textures) -> bool {
        let changed = |b: &Bound| b.live || (textures.changed.as_ref()).is_some_and(|c| c.modified.contains(&b.image));
        if !self.images.iter().any(changed) {
            return false;
        }
        let Some(renderer) = &self.renderer else { return false };
        let core = renderer.core();
        let ids: Vec<u32> = (core.textures())
            .filter(|t| (self.images.iter()).any(|b| Some(b.key) == t.key && changed(b)))
            .map(|t| t.id)
            .collect();
        core.image_sources().any(|(_, id)| ids.contains(&id))
    }
}

/// Bevy's images on the GPU, and which of them changed this frame.
#[derive(SystemParam)]
struct Textures<'w> {
    images: Option<Res<'w, RenderAssets<GpuImage>>>,
    changed: Option<Res<'w, ExtractedAssets<GpuImage>>>,
}

/// Uploads what changed.
fn prepare(
    views: Query<(&MainEntity, &ExtractedCamera, &ExtractedView)>,
    mut cameras: ResMut<Cameras>,
    mut pages: ResMut<Pages>,
    mut gpu: ResMut<Gpu>,
    (device, queue, adapter): (Res<RenderDevice>, Res<RenderQueue>, Res<RenderAdapter>),
    textures: Textures,
) {
    cameras
        .0
        .retain(|camera, _| views.iter().any(|(entity, ..)| entity.id() == *camera));
    for (entity, camera, view) in &views {
        let known = cameras.0.entry(entity.id()).or_default();
        known.hdr = holds_hdr(view.target_format);
        known.last = shows_last(camera, views.iter().map(|(_, c, _)| c));
        known.shown.clear();
        known.glass = false;
    }
    let wgpu_device = device.wgpu_device();
    let pages = pages.0.get();
    for ((entity, panel), page) in pages.iter_mut() {
        let pending = std::mem::take(&mut page.pending);
        let canvas = page.mirror.list.canvas;
        if pending {
            page.mirror.apply(&page.delta);
        }
        let kind = match page.panel {
            Some(_) => Kind::World,
            // Its panel was taken off, or it's hidden.
            None if page.kind == Kind::World && page.shown => Kind::Page,
            None => page.kind,
        };
        if page.renderer.is_none() || (page.kind == Kind::World) != (kind == Kind::World) {
            let first = if kind == Kind::World { kind } else { Kind::Page };
            page.drop_renderer();
            page.renderer = gpu.first(first, &device, &adapter).map(Renderer::sibling);
            page.kind = first;
        }
        page.bind_images(&textures, &queue);
        let ready = page.ready();
        let Some(renderer) = &mut page.renderer else { continue };
        let Mirror { list, glyphs } = &mut page.mirror;
        if ready && std::mem::take(&mut page.forget) {
            renderer.forget_glyphs();
            page.stale = true;
        }
        if !ready {
            // It needs a shader that's still compiling. Its renderer doesn't hear of that until it can draw it: a page
            // that shows stays as it was, over a scene that goes on, and a new one shows then.
            page.stale = true;
        } else if page.stale || (pending && page.delta.is_full()) {
            renderer.prepare(wgpu_device, &queue, list, glyphs);
            page.stale = false;
            page.draws = true;
            page.dirty = true;
        } else if pending {
            if let Some(edit) = page.delta.splice() {
                renderer.splice(wgpu_device, &queue, list, edit, glyphs);
                page.dirty = true;
            } else if !page.delta.ranges().is_empty() || list.canvas != canvas {
                renderer.patch(wgpu_device, &queue, list, page.delta.ranges(), glyphs);
                page.dirty = true;
            } else {
                renderer.set_time(page.delta.time());
            }
        }
        if ready && let Some(frame) = page.frame.take() {
            page.note = Some((frame, renderer.core().last_update().note()));
        }
        if !page.shown || !page.draws {
            continue;
        }
        page.dirty |= page.shows_change(&textures);
        let Some(renderer) = &page.renderer else { continue };
        if let Some(camera) = page.camera.and_then(|c| cameras.0.get_mut(&c)) {
            camera.shown.push((*panel, page.order, *entity));
            camera.glass |= reads_under(renderer);
        }
    }
    if pages.values().any(|p| p.panel.is_some()) {
        let formats = views.iter().map(|(.., view)| view.target_format);
        world::compile(&mut gpu, formats, &device, &adapter);
    }
    for camera in cameras.0.values_mut() {
        share_texture(camera, pages, &mut gpu, &device, &queue, &adapter, &textures);
    }
}

/// Makes `camera`'s texture and its pages' renderers ones that go together.
fn share_texture(
    camera: &mut CameraPages,
    pages: &mut HashMap<Key, Page>,
    gpu: &mut Gpu,
    device: &RenderDevice,
    queue: &RenderQueue,
    adapter: &RenderAdapter,
    textures: &Textures,
) {
    camera.shown.sort_unstable();
    // The camera's viewport, which every page of it covers.
    let rect = camera
        .shown
        .first()
        .and_then(|&(panel, _, p)| pages.get(&(p, panel)))
        .map(|p| p.rect);
    let Some(rect) = rect else {
        camera.target = None;
        camera.deep = false;
        return;
    };
    // Pages that have read an HDR picture stay deep, so glass that comes and goes (on hover, say) doesn't start them over.
    // Until the shaders have compiled for that format too, they're drawn as they were.
    let deep = camera.hdr && (camera.deep || camera.glass);
    camera.deep = deep
        && gpu.first(Kind::Deep, device, adapter).is_some_and(|first| {
            let page = |&(panel, _, entity): &Shown| pages.get(&(entity, panel));
            camera.deep || (camera.shown.iter().filter_map(page)).all(|p| first.ready_for(&p.mirror.list))
        });
    let (size, origin) = (rect.size(), rect.min);
    let (size, origin) = ((size.x, size.y), (origin.x, origin.y));
    for &(panel, _, entity) in &camera.shown {
        let Some(page) = pages.get_mut(&(entity, panel)) else {
            continue;
        };
        let kind = if camera.deep { Kind::Deep } else { Kind::Page };
        if page.kind != kind
            && let Some(first) = gpu.first(kind, device, adapter)
        {
            page.drop_renderer();
            page.renderer = Some(first.sibling());
            page.kind = kind;
            page.bind_images(textures, queue);
            // If not, it's back once it is.
            if page.ready()
                && let Some(renderer) = &mut page.renderer
            {
                let Mirror { list, glyphs } = &mut page.mirror;
                renderer.prepare(device.wgpu_device(), queue, list, glyphs);
                page.stale = false;
                page.draws = true;
            }
            page.dirty = true;
        }
        if let Some(renderer) = &mut page.renderer {
            renderer.set_view(size, (0.0, 0.0));
        }
    }
    let draws = |&(panel, _, entity): &Shown| pages.get(&(entity, panel)).is_some_and(|p| p.draws);
    camera.shown.retain(draws);
    if camera.shown.is_empty() {
        camera.target = None;
        return;
    }
    let format = gpu.format(camera.deep);
    let kept = camera
        .target
        .as_ref()
        .is_some_and(|t| t.size == size && t.origin == origin && t.format == format);
    if !kept {
        let wgpu_device = device.wgpu_device();
        let composite = gpu.composite.get_or_insert_with(|| Composite::new(wgpu_device));
        camera.target = Some(composite.target(wgpu_device, format, size, origin));
        camera.drawn.clear();
    }
}

type CameraView = (
    &'static ViewTarget,
    &'static MainEntity,
    Option<&'static ResolvedCompositingSpace>,
    &'static mut ExtractedCamera,
);

/// Draws a camera's pages over its picture, on the camera's target when nothing later draws over that.
fn draw(
    view: ViewQuery<CameraView>,
    clear: Res<ClearColor>,
    mut cameras: ResMut<Cameras>,
    mut pages: ResMut<Pages>,
    mut gpu: ResMut<Gpu>,
    mut context: RenderContext,
) {
    let (picture, entity, space, mut camera) = view.into_inner();
    let space = ResolvedCompositingSpace::space(space);
    let mix = gpu.blend;
    let (Some(shared), Some(composite)) = (cameras.0.get_mut(&entity.id()), &mut gpu.composite) else {
        return;
    };
    let Some(target) = &shared.target else { return };
    let device = context.render_device().clone();
    let device = device.wgpu_device();
    let encoder = context.command_encoder();
    let pages = pages.0.get();
    let mut stale = shared.glass || shared.drawn != shared.shown;
    for &(panel, _, page) in &shared.shown {
        stale |= (pages.get_mut(&(page, panel))).is_some_and(|p| std::mem::take(&mut p.dirty));
    }
    if stale {
        if shared.glass {
            let under = Pass {
                step: Step::Under,
                picture: picture.main_texture_view(),
                space,
                mix,
                // It's written as the pages mix, whatever this says.
                into: Dest::whole(&target.view, target.format, None),
            };
            composite.draw(device, encoder, target, under);
        }
        // The first page clears the texture, unless the scene is in it, and each of the others is drawn over what's there.
        let mut backdrop = (!shared.glass).then_some(wgpu::Color::TRANSPARENT);
        for &(panel, _, page) in &shared.shown {
            let page = pages.get_mut(&(page, panel));
            if let Some(renderer) = page.and_then(|p| p.renderer.as_mut()) {
                renderer.set_backdrop(backdrop.take());
                renderer.render(encoder, &target.view);
            }
        }
        shared.drawn.clone_from(&shared.shown);
    }
    let output = match shared.last {
        true => output(picture, &camera, clear.0),
        false => None,
    };
    let written = output.is_some();
    let (from, into) = match output {
        Some(into) => (picture.main_texture_view(), into),
        None => {
            let write = picture.post_process_write();
            let into = Dest::whole(write.destination, picture.main_texture_format(), space);
            (write.source, into)
        }
    };
    let pass = Pass {
        step: if shared.glass { Step::Instead } else { Step::Over },
        picture: from,
        space,
        mix,
        into,
    };
    composite.draw(device, encoder, target, pass);
    if written {
        // Bevy's pass from the picture to the target, `upscaling`, leaves out a camera that skips its output. The next
        // frame's camera comes from the main world again.
        camera.output_mode = CameraOutputMode::Skip;
    }
}

/// Where `camera`'s picture goes when it's done, written as Bevy's `upscaling` writes it: none for a camera that skips it,
/// or whose window has nothing to draw on this frame.
fn output<'a>(picture: &'a ViewTarget, camera: &ExtractedCamera, clear: Color) -> Option<Dest<'a>> {
    let CameraOutputMode::Write {
        blend_state,
        clear_color,
    } = camera.output_mode
    else {
        return None;
    };
    let format = picture.out_texture_view_format()?;
    let clear = match clear_color {
        ClearColorConfig::Default => Some(clear),
        ClearColorConfig::Custom(color) => Some(color),
        ClearColorConfig::None => None,
    };
    // Cameras after the first on a target go over what's there, unless they say how.
    let over = (camera.sorted_camera_index_for_target > 0).then_some(wgpu::BlendState::ALPHA_BLENDING);
    Some(Dest {
        attachment: picture.out_texture_color_attachment(clear.map(LinearRgba::from))?,
        format,
        space: None,
        blend: blend_state.or(over),
        scissor: camera.viewport.as_ref().map(|v| {
            let (at, size) = (v.physical_position, v.physical_size);
            [at.x, at.y, size.x, size.y]
        }),
    })
}
