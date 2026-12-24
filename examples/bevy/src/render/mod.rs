//! Drawing pages in Bevy's render world, with [`ruin::gpu::Renderer`] on Bevy's device.
//!
//! Each frame the main world hands over what changed of each page (a [`FrameDelta`]), which is applied to a copy kept
//! here (a [`Mirror`]), so the game's next frame goes on while this one is drawn. A page is drawn into a texture of its
//! own, again only when it changed, and that goes over its camera's picture, after the camera's post-processing. The
//! last page goes over it in the pass that writes the picture to the window, in place of Bevy's own (`upscaling`).

mod composite;

use bevy::camera::{CameraOutputMode, CompositingSpace, MsaaWriteback};
use bevy::core_pipeline::schedule::{Core2d, Core2dSystems, Core3d, Core3dSystems};
use bevy::core_pipeline::upscaling::upscaling;
use bevy::ecs::entity::EntityHashMap;
use bevy::platform::cell::SyncCell;
use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::render::camera::ExtractedCamera;
use bevy::render::renderer::{RenderAdapter, RenderContext, RenderDevice, RenderQueue, ViewQuery};
use bevy::render::sync_world::MainEntity;
use bevy::render::view::{ExtractedView, ResolvedCompositingSpace, ViewTarget};
use bevy::render::{ExtractSchedule, MainWorld, Render, RenderStartup, RenderSystems};
use bevy::tasks::futures::check_ready;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use ruin::gpu::Renderer;
use ruin::paint::Blend;
use ruin::render::PassItem;
use ruin::{FrameDelta, Mirror};

use crate::page::RuinPage;
use composite::{Composite, Dest, Pass, Step, Target};

/// What pages are drawn in. An sRGB format is one the GPU blends in linear light.
fn format(blend: Blend) -> wgpu::TextureFormat {
    match blend {
        Blend::Srgb => wgpu::TextureFormat::Rgba8Unorm,
        Blend::Linear => wgpu::TextureFormat::Rgba8UnormSrgb,
    }
}

/// What a page that reads an HDR camera's picture is drawn in: the scene goes through its texture, so that holds what's
/// brighter than white.
const DEEP_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

/// The storage buffers Ruin's shader reads in one stage: WebGL2 has none.
const STORAGE_BUFFERS: u32 = 4;

/// When pages are drawn, in the `Core2d` and `Core3d` schedules: after post-processing (and Bevy's own UI, with the
/// `bevy_ui` feature), before the camera's picture goes to its target.
///
/// The camera's last page and its picture go to the target together, here, and Bevy's `upscaling` then does nothing. So a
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
struct Pages(SyncCell<EntityHashMap<Page>>);

impl Default for Pages {
    fn default() -> Pages {
        Pages(SyncCell::new(EntityHashMap::default()))
    }
}

#[derive(Default)]
struct Page {
    /// The last change, not applied yet when `pending`.
    delta: FrameDelta,
    pending: bool,
    mirror: Mirror,
    generation: u64,
    /// The renderer has to take the mirror's whole list: it's new, or missed a change.
    stale: bool,
    /// The fonts aren't the last document's.
    forget: bool,
    shown: bool,
    camera: Option<Entity>,
    order: i32,
    /// The viewport, in the camera's picture.
    rect: URect,
    animating: bool,
    renderer: Option<Renderer>,
    target: Option<Target>,
    /// Its renderer and texture are [`DEEP_FORMAT`]'s.
    deep: bool,
    /// Its texture isn't what the renderer would draw now.
    dirty: bool,
}

/// What drawing pages needs to know of this frame's cameras, by their main world entities.
#[derive(Resource, Default)]
struct Cameras(EntityHashMap<CameraFacts>);

struct CameraFacts {
    /// Its picture holds colors brighter than white.
    hdr: bool,
    /// Nothing drawn later shows what it leaves in its picture ([`shows_last`]).
    last: bool,
}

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

/// What pages share on the device.
#[derive(Resource)]
struct Gpu {
    /// How pages blend.
    blend: Blend,
    first: SyncCell<First>,
    /// The first of [`DEEP_FORMAT`]'s renderers, made once a page needs one.
    first_deep: SyncCell<First>,
    composite: Option<Composite>,
}

impl Gpu {
    fn new(blend: Blend) -> Gpu {
        Gpu {
            blend,
            first: SyncCell::new(First::None),
            first_deep: SyncCell::new(First::None),
            composite: None,
        }
    }
}

/// The first renderer of a format, which the pages' are siblings of. It compiles Ruin's shaders, which takes seconds
/// with some drivers, so it's made on another thread, and pages show once it's done.
enum First {
    None,
    Making(Task<Renderer>),
    Made(Box<Renderer>),
    /// The device can't run Ruin's shader.
    Unsupported,
}

impl Gpu {
    /// What a page is drawn in, for a [`Page::deep`] one or not.
    fn format(&self, deep: bool) -> wgpu::TextureFormat {
        if deep { DEEP_FORMAT } else { format(self.blend) }
    }

    /// A renderer for a page, for [`DEEP_FORMAT`] when it's `deep`: none while the shaders compile.
    fn renderer(&mut self, deep: bool, device: &RenderDevice, adapter: &RenderAdapter) -> Option<Renderer> {
        let (format, blend) = (self.format(deep), self.blend);
        let first = match deep {
            true => self.first_deep.get(),
            false => self.first.get(),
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
            let samples = ruin::gpu::samples3d_supported(adapter, device.wgpu_device());
            let device = device.wgpu_device().clone();
            *first = First::Making(AsyncComputeTaskPool::get().spawn(async move {
                let start = Instant::now();
                let renderer = Renderer::with_blend(&device, format, blend);
                let seconds = start.elapsed().as_secs_f32();
                info!("Ruin's shaders compiled for {format:?} in {seconds:.1} s");
                renderer.set_samples3d_supported(samples);
                renderer
            }));
        }
        if let First::Making(task) = first
            && let Some(renderer) = check_ready(task)
        {
            *first = First::Made(Box::new(renderer));
        }
        match first {
            First::Made(renderer) => Some(renderer.sibling()),
            _ => None,
        }
    }
}

/// Bevy has a new device, at the start or after losing one: what was on the last goes, and pages are drawn anew from
/// their mirrors.
fn forget_device(mut gpu: ResMut<Gpu>, mut pages: ResMut<Pages>) {
    *gpu = Gpu::new(gpu.blend);
    for page in pages.0.get().values_mut() {
        page.renderer = None;
        page.target = None;
    }
}

type PageQuery = QueryState<(Entity, &'static mut RuinPage)>;

/// Takes each page's change from the main world, and gives it the last one's buffers to fill.
fn extract(mut main: ResMut<MainWorld>, mut pages: ResMut<Pages>, mut query: Local<Option<PageQuery>>) {
    let query = query.get_or_insert_with(|| main.query::<(Entity, &mut RuinPage)>());
    let pages = pages.0.get();
    let mut seen = Vec::new();
    for (entity, mut source) in query.iter_mut(&mut main) {
        let order = source.order;
        let Some(live) = source.live_mut() else { continue };
        seen.push(entity);
        let page = pages.entry(entity).or_default();
        page.order = order;
        page.shown = live.place.is_some();
        page.camera = live.place.map(|p| p.camera);
        if let Some(place) = live.place {
            page.rect = place.rect;
        }
        // Once more after the last of an animation, for where it ended.
        page.dirty |= page.animating || live.animating;
        page.animating = live.animating;
        if !std::mem::take(&mut live.waiting) {
            continue;
        }
        // A frame that wasn't drawn (Bevy skips them while it gets a new device) still changed the list.
        if std::mem::take(&mut page.pending) {
            page.mirror.apply(&page.delta);
            page.stale = true;
        }
        std::mem::swap(&mut live.delta, &mut page.delta);
        page.pending = true;
        if page.generation != live.generation {
            page.generation = live.generation;
            page.forget = true;
        }
    }
    pages.retain(|entity, _| seen.contains(entity));
}

/// Uploads what changed.
fn prepare(
    views: Query<(&MainEntity, &ExtractedCamera, &ExtractedView)>,
    mut cameras: ResMut<Cameras>,
    mut pages: ResMut<Pages>,
    mut gpu: ResMut<Gpu>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    adapter: Res<RenderAdapter>,
) {
    cameras.0.clear();
    cameras.0.extend(views.iter().map(|(entity, camera, view)| {
        let facts = CameraFacts {
            hdr: holds_hdr(view.target_format),
            last: shows_last(camera, views.iter().map(|(_, c, _)| c)),
        };
        (entity.id(), facts)
    }));
    let wgpu_device = device.wgpu_device();
    for page in pages.0.get().values_mut() {
        let pending = std::mem::take(&mut page.pending);
        let canvas = page.mirror.list.canvas;
        if pending {
            page.mirror.apply(&page.delta);
        }
        if page.renderer.is_none() {
            page.renderer = gpu.renderer(false, &device, &adapter);
            page.deep = false;
            page.stale = true;
        }
        let Some(renderer) = &mut page.renderer else { continue };
        let Mirror { list, glyphs } = &mut page.mirror;
        if std::mem::take(&mut page.forget) {
            renderer.forget_glyphs();
            page.stale = true;
        }
        if page.stale || (pending && page.delta.is_full()) {
            renderer.prepare(wgpu_device, &queue, list, glyphs);
            page.stale = false;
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
        if !page.shown {
            continue;
        }
        // A page that has read an HDR picture stays deep on that camera, so glass that comes and goes (on hover, say)
        // doesn't start it over. Until the shaders have compiled for that format too, it's drawn as it was.
        let hdr = page.camera.and_then(|c| cameras.0.get(&c)).is_some_and(|c| c.hdr);
        let deep = hdr && (page.deep || reads_under(renderer));
        if deep != page.deep
            && let Some(mut other) = gpu.renderer(deep, &device, &adapter)
        {
            other.prepare(wgpu_device, &queue, list, glyphs);
            *renderer = other;
            page.deep = deep;
            page.target = None;
        }
        let (size, origin) = (page.rect.size(), page.rect.min);
        let (size, origin) = ((size.x, size.y), (origin.x, origin.y));
        let kept = page
            .target
            .as_ref()
            .is_some_and(|t| t.size == size && t.origin == origin);
        if !kept {
            let format = gpu.format(page.deep);
            let composite = gpu.composite.get_or_insert_with(|| Composite::new(wgpu_device));
            page.target = Some(composite.target(wgpu_device, format, size, origin));
            renderer.set_view(size, (0.0, 0.0));
            page.dirty = true;
        }
    }
}

type CameraView = (
    &'static ViewTarget,
    &'static MainEntity,
    Option<&'static ResolvedCompositingSpace>,
    &'static mut ExtractedCamera,
);

/// Draws a camera's pages over its picture, from the lowest up, and the last one over it on the camera's target.
fn draw(
    view: ViewQuery<CameraView>,
    clear: Res<ClearColor>,
    cameras: Res<Cameras>,
    mut pages: ResMut<Pages>,
    mut gpu: ResMut<Gpu>,
    mut context: RenderContext,
) {
    let (picture, entity, space, mut camera) = view.into_inner();
    let space = ResolvedCompositingSpace::space(space);
    let pages = pages.0.get();
    let mut shown: Vec<(i32, Entity)> = pages
        .iter()
        .filter(|(_, p)| p.shown && p.camera == Some(entity.id()) && p.renderer.is_some() && p.target.is_some())
        .map(|(page, p)| (p.order, *page))
        .collect();
    shown.sort_unstable();
    let Some(composite) = &mut gpu.composite else { return };
    let last = cameras.0.get(&entity.id()).is_some_and(|c| c.last);
    let device = context.render_device().clone();
    for (k, (_, page)) in shown.iter().enumerate() {
        let Some(page) = pages.get_mut(page) else { continue };
        let (Some(renderer), Some(target)) = (&mut page.renderer, &page.target) else {
            continue;
        };
        let dirty = std::mem::take(&mut page.dirty);
        let encoder = context.command_encoder();
        let step = draw_page(
            device.wgpu_device(),
            encoder,
            composite,
            (renderer, target),
            dirty,
            picture,
            space,
        );
        let output = match last && k + 1 == shown.len() {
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
            step,
            picture: from,
            space,
            mix: renderer.blend(),
            into,
        };
        composite.draw(device.wgpu_device(), encoder, target, pass);
        if written {
            // Bevy's pass from the picture to the target, `upscaling`, leaves out a camera that skips its output. The
            // next frame's camera comes from the main world again.
            camera.output_mode = CameraOutputMode::Skip;
        }
    }
}

/// Draws a page into its texture, if that isn't what it shows, and gives how it goes over the picture.
fn draw_page(
    device: &wgpu::Device,
    encoder: &mut wgpu::CommandEncoder,
    composite: &mut Composite,
    (renderer, target): (&mut Renderer, &Target),
    dirty: bool,
    picture: &ViewTarget,
    space: Option<CompositingSpace>,
) -> Step {
    if reads_under(renderer) {
        let under = Pass {
            step: Step::Under,
            picture: picture.main_texture_view(),
            space,
            mix: renderer.blend(),
            // It's written as the page mixes, whatever this says.
            into: Dest::whole(&target.view, target.format, None),
        };
        composite.draw(device, encoder, target, under);
        renderer.set_backdrop(None);
        renderer.render(encoder, &target.view);
        return Step::Instead;
    }
    if dirty {
        renderer.set_backdrop(Some(wgpu::Color::TRANSPARENT));
        renderer.render(encoder, &target.view);
    }
    Step::Over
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
