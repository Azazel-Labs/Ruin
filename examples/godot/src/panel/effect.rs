//! What draws the panels: a compositor effect on each 3D world that has some, after the scene's transparent things and before
//! its glow and tonemapping, for every camera that sees it.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use godot::classes::compositor_effect::EffectCallbackType;
use godot::classes::rendering_device::DataFormat;
use godot::classes::rendering_server::ViewportMsaa;
use godot::classes::{
    Compositor, CompositorEffect, ICompositorEffect, Node3D, ProjectSettings, RenderData, RenderSceneBuffersRd,
    RenderingServer, WorldEnvironment,
};
use godot::prelude::*;

use super::{Camera, RuinPanel3D, panels, stored};
use crate::gpu::samples::Depths;
use crate::gpu::world::Scene;

/// Draws the panels of one world.
#[derive(GodotClass)]
#[class(base = CompositorEffect, internal)]
pub struct RuinPanelsEffect {
    scenario: Rid,
    /// The scene's depth without MSAA, where the renderer doesn't make it.
    depths: Depths,
    base: Base<CompositorEffect>,
}

/// Whether Godot draws with its Mobile renderer.
fn mobile() -> bool {
    let method = RenderingServer::singleton().get_current_rendering_method();
    method == "mobile"
}

#[godot_api]
impl ICompositorEffect for RuinPanelsEffect {
    fn init(base: Base<CompositorEffect>) -> RuinPanelsEffect {
        let mut effect = base.to_init_gd();
        effect.set_effect_callback_type(EffectCallbackType::POST_TRANSPARENT);
        effect.set_access_resolved_color(true);
        effect.set_access_resolved_depth(!mobile());
        RuinPanelsEffect {
            scenario: Rid::Invalid,
            depths: Depths::default(),
            base,
        }
    }

    fn render_callback(&mut self, _kind: i32, data: Option<Gd<RenderData>>) {
        let Some(data) = data else { return };
        let buffers = data.get_render_scene_buffers();
        let Some(buffers) = buffers.and_then(|b| b.try_cast::<RenderSceneBuffersRd>().ok()) else {
            return;
        };
        let (Some(scene), Some(mut rd)) = (
            data.get_render_scene_data(),
            RenderingServer::singleton().get_rendering_device(),
        ) else {
            return;
        };
        let place = scene.get_cam_transform();
        let away = |panel: &Gd<RuinPanel3D>| (panel.get_global_position() - place.origin).length();
        let mut there: Vec<_> = panels()
            .into_iter()
            .filter(|p| scenario_of(p.upcast_ref()) == Some(self.scenario))
            .map(|p| (away(&p), p))
            .collect();
        if there.is_empty() {
            return;
        }
        // The nearest is drawn last, over the others.
        there.sort_by(|a, b| b.0.total_cmp(&a.0));
        let size = buffers.get_internal_size();
        let samples = mobile() && buffers.get_msaa_3d() != ViewportMsaa::DISABLED;
        for eye in 0..buffers.get_view_count() {
            let mut into = Scene {
                color: buffers.get_color_layer(eye),
                depth: buffers.get_depth_layer_ex(eye).msaa(samples).done(),
            };
            if !into.color.is_valid() || !into.depth.is_valid() {
                continue;
            }
            if samples {
                match self.depths.of(&mut rd, into.depth) {
                    Ok(Some(depth)) => into.depth = depth,
                    Ok(None) => continue,
                    Err(e) => {
                        godot_warn!("Ruin can't draw pages in the world with MSAA: {e}");
                        self.base_mut().set_enabled(false);
                        return;
                    }
                }
            }
            let projection = scene.get_view_projection(eye).cols.map(|c| [c.x, c.y, c.z, c.w]);
            // An orthogonal camera sees none.
            let Some(projection) = stored(projection) else {
                continue;
            };
            let format = rd.texture_get_format(into.color).map(|f| f.get_format());
            let camera = Camera {
                place,
                projection,
                size: [size.x as f32, size.y as f32],
                // The Mobile renderer holds light up to 2 in a texture that ends at 1.
                white: match format {
                    Some(DataFormat::A2B10G10R10_UNORM_PACK32) => 0.5,
                    _ => 1.0,
                },
            };
            for (_, panel) in &mut there {
                panel.bind_mut().draw(&camera, into);
            }
        }
    }
}

#[derive(Clone)]
struct Attached {
    effect: Gd<RuinPanelsEffect>,
    /// Has the effect alone, for a world without a compositor.
    compositor: Gd<Compositor>,
}

thread_local! {
    /// By the world's scenario. Empty by the time Godot quits, as each goes with the last of its panels.
    static ATTACHED: RefCell<BTreeMap<u64, Attached>> = const { RefCell::new(BTreeMap::new()) };
    static WARNED: Cell<bool> = const { Cell::new(false) };
}

fn scenario_of(node: &Node3D) -> Option<Rid> {
    node.get_world_3d().map(|world| world.get_scenario())
}

/// Why no panel can be drawn, when none can.
fn trouble() -> Option<&'static str> {
    if RenderingServer::singleton().get_rendering_device().is_none() {
        return Some("they need the Forward+ or Mobile renderer");
    }
    let threads = ProjectSettings::singleton().get_setting("rendering/driver/threads/thread_model");
    let separate = threads.try_to::<i64>().is_ok_and(|model| model == 2);
    separate.then_some("Project Settings > Rendering > Driver > Threads > Thread Model must not be Separate")
}

/// Has the cameras that see `panel`'s world draw it. It's asked each frame, as a game may set another compositor.
pub fn attach(panel: &Gd<Node3D>) {
    let (Some(scenario), Some(viewport)) = (scenario_of(panel), panel.get_viewport()) else {
        return;
    };
    if WARNED.get() {
        return;
    }
    let attached = ATTACHED.with(|attached| match attached.borrow_mut().entry(scenario.to_u64()) {
        Entry::Occupied(attached) => Some(attached.get().clone()),
        Entry::Vacant(place) => {
            if let Some(trouble) = trouble() {
                WARNED.set(true);
                godot_warn!("Ruin can't draw pages in the world: {trouble}");
                return None;
            }
            let mut effect = RuinPanelsEffect::new_gd();
            effect.bind_mut().scenario = scenario;
            let mut compositor = Compositor::new_gd();
            add(&mut compositor, &effect);
            Some(place.insert(Attached { effect, compositor }).clone())
        }
    });
    let Some(Attached {
        effect,
        compositor: ours,
    }) = attached
    else {
        return;
    };
    // Godot has the world's own in a group of this name, and of two the first counts.
    let group = format!("_world_compositor_{}", scenario.to_u64());
    let first = panel.get_tree().get_first_node_in_group(&group);
    let worlds = first
        .and_then(|node| node.try_cast::<WorldEnvironment>().ok())
        .and_then(|node| node.get_compositor());
    match worlds {
        Some(mut compositor) => add(&mut compositor, &effect),
        None => RenderingServer::singleton().scenario_set_compositor(scenario, ours.get_rid()),
    }
    // A camera's takes the place of the world's.
    if let Some(mut compositor) = viewport.get_camera_3d().and_then(|camera| camera.get_compositor()) {
        add(&mut compositor, &effect);
    }
}

/// Puts `effect` at the end of `compositor`'s, unless it has it.
fn add(compositor: &mut Gd<Compositor>, effect: &Gd<RuinPanelsEffect>) {
    let effect = effect.clone().upcast::<CompositorEffect>();
    let mut effects = compositor.get_compositor_effects();
    if !effects.contains(&effect) {
        effects.push(&effect);
        compositor.set_compositor_effects(&effects);
    }
}

/// Lets go of what draws the world of `scenario`, once it has no panel.
pub fn leave(scenario: Rid) {
    if panels().iter().any(|p| scenario_of(p.upcast_ref()) == Some(scenario)) {
        return;
    }
    let Some(gone) = ATTACHED.with(|attached| attached.borrow_mut().remove(&scenario.to_u64())) else {
        return;
    };
    // A compositor of the game's keeps the effect, which draws nothing with no panel there.
    let mut effect = gone.effect.clone();
    effect.set_enabled(false);
    if let Some(mut rd) = RenderingServer::singleton().get_rendering_device() {
        effect.bind_mut().depths.free(&mut rd);
    }
}
