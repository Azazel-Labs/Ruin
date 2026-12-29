//! Pages in the world: each drawn straight into the picture of every 3D camera that sees it, before bloom and tonemapping.

use bevy::camera::visibility::RenderLayers;
use bevy::camera::{Camera3d, CompositingSpace, MainPassResolutionOverride};
use bevy::core_pipeline::schedule::{Core3d, Core3dSystems};
use bevy::platform::collections::HashMap;
use bevy::platform::time::Instant;
use bevy::prelude::*;
use bevy::render::renderer::{RenderAdapter, RenderContext, RenderDevice, ViewQuery};
use bevy::render::sync_world::MainEntity;
use bevy::render::view::{ExtractedView, ResolvedCompositingSpace, ViewDepthStencilTexture, ViewTarget};
use bevy::render::{Render, RenderSystems};
use bevy::tasks::futures::check_ready;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use ruin::gpu::{Renderer, WorldPipelines, WorldScene};
use ruin::render::{Bend, SceneDepth, WorldView};

use super::{Gpu, Kind, Pages, holds_hdr};
use crate::panel::{RuinPanel, clip_from_local};

/// When pages in the world are drawn, in the `Core3d` schedule: after temporal anti-aliasing, which would smear them, and
/// before motion blur, bloom and tonemapping.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DrawPanels;

/// Where a page stands this frame.
#[derive(Clone)]
pub(super) struct Panel {
    pub panel: RuinPanel,
    pub at: GlobalTransform,
    pub bend: Bend,
    /// The page's clock, in seconds.
    pub time: f32,
    pub layers: RenderLayers,
    /// The only camera that sees it.
    pub camera: Option<Entity>,
}

/// What draws pages into pictures of each format that a camera has.
#[derive(Default)]
pub(super) struct Worlds(HashMap<wgpu::TextureFormat, World>);

enum World {
    Making(Task<WorldPipelines>),
    Made(Box<WorldPipelines>),
    /// Its colors aren't linear light, which has been said.
    Unsupported,
}

pub(super) fn build(render: &mut SubApp) {
    let order = DrawPanels
        .after(Core3dSystems::EarlyPostProcess)
        .after(Core3dSystems::MainPass)
        .before(Core3dSystems::PostProcess);
    render
        .configure_sets(Core3d, order)
        .add_systems(Core3d, draw.in_set(DrawPanels))
        .add_systems(Render, read_depth.in_set(RenderSystems::PrepareViews));
}

/// Cameras' depth can be read while there are panels for it to hide.
fn read_depth(mut cameras: Query<&mut Camera3d>, mut pages: ResMut<Pages>) {
    if pages.0.get().values().any(|p| p.panel.is_some()) {
        for mut camera in &mut cameras {
            camera.depth_texture_usages.0 |= wgpu::TextureUsages::TEXTURE_BINDING.bits();
        }
    }
}

/// Whether pictures of `format` hold linear light, which panels blend in.
fn holds_light(format: wgpu::TextureFormat) -> bool {
    holds_hdr(format) || format.is_srgb()
}

/// Starts compiling what draws pages into pictures of `formats`, and takes what's done. It's on another thread, beside Ruin's
/// other shaders, and pages show once it's done.
pub(super) fn compile(
    gpu: &mut Gpu,
    formats: impl Iterator<Item = wgpu::TextureFormat>,
    device: &RenderDevice,
    adapter: &RenderAdapter,
) {
    for format in formats {
        if gpu.worlds.0.contains_key(&format) {
            continue;
        }
        let world = if holds_light(format) {
            let Some(renderer) = gpu.first(Kind::World, device, adapter).map(Renderer::sibling) else {
                return;
            };
            World::Making(AsyncComputeTaskPool::get().spawn(async move {
                let start = Instant::now();
                let pipelines = WorldPipelines::new(&renderer, format);
                let seconds = start.elapsed().as_secs_f32();
                info!("Ruin's shaders for pages in the world compiled for {format:?} in {seconds:.1} s");
                pipelines
            }))
        } else {
            warn!(
                "Ruin can't draw pages in the world for a camera whose picture is {format:?}: give it `Hdr`, or an sRGB target"
            );
            World::Unsupported
        };
        gpu.worlds.0.insert(format, world);
    }
    for world in gpu.worlds.0.values_mut() {
        if let World::Making(task) = world
            && let Some(made) = check_ready(task)
        {
            *world = World::Made(Box::new(made));
        }
    }
}

type CameraView = (
    &'static ViewTarget,
    &'static ExtractedView,
    Option<&'static ViewDepthStencilTexture>,
    &'static MainEntity,
    Option<&'static ResolvedCompositingSpace>,
    Option<&'static RenderLayers>,
    Option<&'static MainPassResolutionOverride>,
);

/// Draws what a camera sees of the pages in the world into its picture, from the farthest.
fn draw(view: ViewQuery<CameraView>, mut pages: ResMut<Pages>, gpu: Res<Gpu>, mut context: RenderContext) {
    let (picture, camera, depth, entity, space, layers, main_pass) = view.into_inner();
    let format = picture.main_texture_format();
    // A picture brighter than white is light until it's tonemapped, whichever space the camera composites in.
    let light = holds_hdr(format)
        || matches!(
            ResolvedCompositingSpace::space(space),
            None | Some(CompositingSpace::Linear)
        );
    let (Some(World::Made(pipelines)), Some(depth), true) = (gpu.worlds.0.get(&format), depth, light) else {
        return;
    };
    if !depth.texture().usage().contains(wgpu::TextureUsages::TEXTURE_BINDING) {
        return;
    }
    let everywhere = RenderLayers::default();
    let layers = layers.unwrap_or(&everywhere);
    let eye = camera.world_from_view.translation();
    let mut seen: Vec<_> = (pages.0.get().iter_mut())
        .filter_map(|(&(page, _), p)| {
            let panel = p.panel.as_ref()?;
            let ours = panel.camera.is_none_or(|c| c == entity.id()) && panel.layers.intersects(layers);
            if !ours || p.kind != Kind::World || p.waits() {
                return None;
            }
            let renderer = p.renderer.as_mut()?;
            let view = see(panel, camera, main_pass.map(|m| m.0))?;
            let far = eye.distance_squared(panel.at.translation());
            Some((p.order, far, page, renderer, view))
        })
        .collect();
    if seen.is_empty() {
        return;
    }
    seen.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)).then(a.2.cmp(&b.2)));
    let depth = depth.texture().create_view(&wgpu::TextureViewDescriptor {
        label: Some("ruin scene depth"),
        aspect: wgpu::TextureAspect::DepthOnly,
        ..default()
    });
    let scene = WorldScene {
        color: picture.main_texture_view(),
        depth: &depth,
    };
    let encoder = context.command_encoder();
    for (.., renderer, view) in seen {
        renderer.render_in_world(encoder, pipelines, scene, &view);
    }
}

/// `standing` as `camera` sees it, or `None` when it's outside of its view. `main_pass` is the size the scene was drawn at, when
/// that's not its picture's: the depth is as big.
fn see(standing: &Panel, camera: &ExtractedView, main_pass: Option<UVec2>) -> Option<WorldView> {
    let Panel { panel, at, .. } = standing;
    let page = panel.size * panel.resolution;
    let unit = panel.width / page.x;
    let clip = camera.clip_from_view;
    // The page's y goes down, and out of it is toward its reader.
    let clip_from_page =
        clip_from_local(clip, &camera.world_from_view, at) * Mat4::from_scale(Vec3::new(unit, -unit, unit));
    // A depth d is one's over the distance along the view, times one number of the projection's, less another.
    let (a, b) = (clip.z_axis.z, clip.w_axis.z);
    if clip.w_axis.w != 0.0 || b == 0.0 || !in_view(clip_from_page, page) {
        return None;
    }
    let [x, y, w, h] = camera.viewport.as_vec4().to_array();
    let depth = main_pass.map_or([x, y, w, h], |m| [x, y, m.x as f32, m.y as f32]);
    let depth = SceneDepth {
        view: depth,
        decode: [1.0 / b, a / b],
    };
    Some(WorldView {
        scale: panel.resolution,
        bend: standing.bend,
        near: b / (1.0 + a),
        brightness: panel.brightness,
        opacity: panel.opacity,
        ghost: panel.ghost,
        fade: panel.fade,
        scan_lines: panel.scan_lines,
        time: standing.time,
        behind: panel.behind,
        pointer: panel.pointer,
        ..WorldView::new(clip_from_page.to_cols_array_2d(), [x, y, w, h], page.to_array(), depth)
    })
}

/// Whether some of a box around a page, however it's bent, and around what it lifts, by up to its own size, may be in view.
fn in_view(clip_from_page: Mat4, page: Vec2) -> bool {
    let half = (page / 2.0).extend(page.max_element());
    let corners: [Vec4; 8] = std::array::from_fn(|i| {
        let side = |bit: usize| if i & bit == 0 { -1.0 } else { 1.0 };
        clip_from_page * (half * Vec3::new(side(1), side(2), side(4))).extend(1.0)
    });
    let outside: [fn(&Vec4) -> bool; 5] = [
        |c| c.x < -c.w,
        |c| c.x > c.w,
        |c| c.y < -c.w,
        |c| c.y > c.w,
        |c| c.w <= 0.0,
    ];
    !outside.iter().any(|out| corners.iter().all(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn camera(at: Transform) -> ExtractedView {
        ExtractedView {
            retained_view_entity: bevy::render::view::RetainedViewEntity::new(
                MainEntity::from(Entity::PLACEHOLDER),
                None,
                0,
            ),
            clip_from_view: bevy::math::proj::perspective_infinite_reverse(1.0, 2.0, 0.1),
            world_from_view: at.into(),
            clip_from_world: None,
            target_format: wgpu::TextureFormat::Rgba16Float,
            viewport: UVec4::new(0, 0, 200, 100),
            color_grading: default(),
            invert_culling: false,
        }
    }

    #[test]
    fn a_camera_sees_what_is_in_front_of_it() {
        let standing = Panel {
            panel: RuinPanel::default(),
            at: Transform::from_xyz(0.0, 1.0, 0.0).into(),
            bend: Bend::FLAT,
            time: 0.0,
            layers: default(),
            camera: None,
        };
        let front = Transform::from_xyz(0.0, 1.0, 2.0);
        let view = see(&standing, &camera(front), None).expect("it's right there");
        assert!((view.near - 0.1).abs() < 1e-6);
        // Something as far away as the panel, by the projection's own depth.
        let depth = 0.1 / 2.0;
        let far = 1.0 / (depth * view.depth.decode[0] + view.depth.decode[1]);
        assert!((far - 2.0).abs() < 1e-5, "{far}");
        let page = view.panel_to_clip;
        assert!((page[3][3] - 2.0).abs() < 1e-5, "its middle is 2 away: {page:?}");
        assert!(
            page[0][0] > 0.0 && page[1][1] < 0.0,
            "right is right, and its y goes down"
        );
        assert!(view.record().is_some());
        let away = front.looking_to(Vec3::Z, Vec3::Y);
        assert!(see(&standing, &camera(away), None).is_none());
        let aside = Transform::from_xyz(40.0, 1.0, 2.0);
        assert!(see(&standing, &camera(aside), None).is_none());
    }
}
