//! Drawing pages in Bevy's render world, with [`ruin::gpu::Renderer`] on Bevy's device.
//!
//! Each frame the main world hands over what changed of each page (a [`FrameDelta`]), which is applied to a copy kept
//! here (a [`Mirror`]), so the game's next frame goes on while this one is drawn. A page is drawn into a texture of its
//! own, again only when it changed, and that goes over its camera's picture, after the camera's post-processing.

mod composite;

use bevy::camera::CompositingSpace;
use bevy::core_pipeline::schedule::{Core2d, Core2dSystems, Core3d, Core3dSystems};
use bevy::core_pipeline::upscaling::upscaling;
use bevy::ecs::entity::EntityHashMap;
use bevy::platform::cell::SyncCell;
use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::render::renderer::{RenderAdapter, RenderContext, RenderDevice, RenderQueue, ViewQuery};
use bevy::render::sync_world::MainEntity;
use bevy::render::view::{ResolvedCompositingSpace, ViewTarget};
use bevy::render::{ExtractSchedule, MainWorld, Render, RenderStartup, RenderSystems};
use bevy::tasks::futures::check_ready;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use ruin::gpu::Renderer;
use ruin::render::PassItem;
use ruin::{FrameDelta, Mirror};

use crate::page::RuinPage;
use composite::{Composite, Pass, Step, Target};

/// What pages are drawn in. Ruin blends in sRGB, so it isn't an sRGB format.
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// The storage buffers Ruin's shader reads in one stage: WebGL2 has none.
const STORAGE_BUFFERS: u32 = 4;

/// When pages are drawn, in the `Core2d` and `Core3d` schedules: after post-processing (and Bevy's own UI, with the
/// `bevy_ui` feature), before the camera's picture goes to its target.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DrawPages;

pub(crate) fn build(render: &mut SubApp) {
    render
        .init_resource::<Pages>()
        .init_resource::<Gpu>()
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
    /// Its texture isn't what the renderer would draw now.
    dirty: bool,
}

/// What pages share on the device.
#[derive(Resource)]
struct Gpu {
    first: SyncCell<First>,
    composite: Option<Composite>,
}

impl Default for Gpu {
    fn default() -> Gpu {
        Gpu {
            first: SyncCell::new(First::None),
            composite: None,
        }
    }
}

/// The first renderer, which the pages' are siblings of. It compiles Ruin's shaders, which takes seconds with some
/// drivers, so it's made on another thread, and pages show once it's done.
enum First {
    None,
    Making(Task<Renderer>),
    Made(Box<Renderer>),
    /// The device can't run Ruin's shader.
    Unsupported,
}

impl Gpu {
    fn renderer(&mut self, device: &RenderDevice, adapter: &RenderAdapter) -> Option<Renderer> {
        let first = self.first.get();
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
                let renderer = Renderer::new(&device, FORMAT);
                info!("Ruin's shaders compiled in {:.1} s", start.elapsed().as_secs_f32());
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
    *gpu = Gpu::default();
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
    mut pages: ResMut<Pages>,
    mut gpu: ResMut<Gpu>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    adapter: Res<RenderAdapter>,
) {
    let wgpu_device = device.wgpu_device();
    for page in pages.0.get().values_mut() {
        let pending = std::mem::take(&mut page.pending);
        let canvas = page.mirror.list.canvas;
        if pending {
            page.mirror.apply(&page.delta);
        }
        if page.renderer.is_none() {
            page.renderer = gpu.renderer(&device, &adapter);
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
        let (size, origin) = (page.rect.size(), page.rect.min);
        let (size, origin) = ((size.x, size.y), (origin.x, origin.y));
        let kept = page
            .target
            .as_ref()
            .is_some_and(|t| t.size == size && t.origin == origin);
        if !kept {
            let composite = gpu.composite.get_or_insert_with(|| Composite::new(wgpu_device));
            page.target = Some(composite.target(wgpu_device, size, origin));
            renderer.set_view(size, (0.0, 0.0));
            page.dirty = true;
        }
    }
}

/// Draws a camera's pages over its picture, from the lowest up.
fn draw(
    view: ViewQuery<(&ViewTarget, &MainEntity, Option<&ResolvedCompositingSpace>)>,
    mut pages: ResMut<Pages>,
    mut gpu: ResMut<Gpu>,
    mut context: RenderContext,
) {
    let (picture, camera, space) = view.into_inner();
    let space = ResolvedCompositingSpace::space(space);
    let pages = pages.0.get();
    let mut shown: Vec<(i32, Entity)> = pages
        .iter()
        .filter(|(_, p)| p.shown && p.camera == Some(camera.id()))
        .map(|(entity, p)| (p.order, *entity))
        .collect();
    shown.sort_unstable();
    let Some(composite) = &mut gpu.composite else { return };
    let device = context.render_device().clone();
    for (_, entity) in shown {
        if let Some(page) = pages.get_mut(&entity) {
            let encoder = context.command_encoder();
            draw_page(device.wgpu_device(), encoder, composite, page, picture, space);
        }
    }
}

fn draw_page(
    device: &wgpu::Device,
    encoder: &mut wgpu::CommandEncoder,
    composite: &mut Composite,
    page: &mut Page,
    picture: &ViewTarget,
    space: Option<CompositingSpace>,
) {
    let (Some(renderer), Some(target)) = (&mut page.renderer, &page.target) else {
        return;
    };
    let dirty = std::mem::take(&mut page.dirty);
    // `backdrop-filter` and `mix-blend-mode` on the page itself read what's under it: the game's picture.
    let root = renderer.core().passes().first();
    let reads_under = root.is_some_and(|p| p.items.iter().any(|i| matches!(i, PassItem::Backdrop(_))));
    if reads_under {
        let under = Pass {
            step: Step::Under,
            picture: picture.main_texture_view(),
            space,
            into: &target.view,
            format: FORMAT,
        };
        composite.draw(device, encoder, target, under);
        renderer.set_backdrop(None);
        renderer.render(encoder, &target.view);
    } else if dirty {
        renderer.set_backdrop(Some(wgpu::Color::TRANSPARENT));
        renderer.render(encoder, &target.view);
    }
    let write = picture.post_process_write();
    let page = Pass {
        step: if reads_under { Step::Instead } else { Step::Over },
        picture: write.source,
        space,
        into: write.destination,
        format: picture.main_texture_format(),
    };
    composite.draw(device, encoder, target, page);
}
