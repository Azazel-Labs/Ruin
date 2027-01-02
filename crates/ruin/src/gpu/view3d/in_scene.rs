//! 3D views laid over a game's scene, as a level editor's handles are over its viewport: drawn with the scene's own depth,
//! which fades what it hides, each time the page is drawn, as that depth is another each frame.

use super::{Drawing, Shading3d, Shared3d, UNIFORMS_STEP, Views3d, spaced, uniform_buffer};
use crate::Change;
use crate::gpu::release::Retired;
use crate::gpu::{GpuPass, Renderer, timing};
use crate::packed::{Packed, joined};
use crate::render::{Call3d, Pass3d, RenderCore, SceneDepth, VIEW3D_SCENE_FLOATS, parts};

/// The depth of the scene that a 3D view is laid over ([`Renderer::set_view3d_depth`]).
#[derive(Clone, Debug, PartialEq)]
pub struct ViewDepth {
    /// A view of the scene's depth, of one sample a pixel or several, with `TEXTURE_BINDING` usage: of its depth alone,
    /// where it has a stencil too.
    pub depth: wgpu::TextureView,
    /// Where the 3D view's content box is in it, in its texels, and what its values mean. It may be smaller or bigger than
    /// the page's pixels, as a scene drawn at another resolution is.
    pub scene: SceneDepth,
    /// How much still shows of what the scene hides, from 0, for none of it, to 1.
    pub hidden: f32,
}

/// What every renderer on a device shares for views over a scene.
pub(super) struct Shared {
    layout: wgpu::BindGroupLayout,
    shading: Shading3d,
    /// The depth texture not used, of one sample and of four.
    no_depth: [wgpu::TextureView; 2],
}

const UNIFORMS_SIZE: u64 = (VIEW3D_SCENE_FLOATS * 4) as u64;

impl Shared {
    fn new(device: &wgpu::Device, shared: &Shared3d) -> Shared {
        let views = &shared.layout;
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        };
        let depth = |multisampled| wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Depth,
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ruin 3D over a scene"),
            entries: &[
                entry(
                    0,
                    wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(UNIFORMS_SIZE),
                    },
                ),
                entry(1, depth(false)),
                entry(2, depth(true)),
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ruin 3D over a scene"),
            bind_group_layouts: &[Some(views), Some(&layout)],
            immediate_size: 0,
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ruin 3D over a scene"),
            source: wgpu::ShaderSource::Wgsl(joined(&[parts::VIEW3D, Packed::plain("\n"), parts::VIEW3D_SCENE]).into()),
        });
        let (hidden_layout, hidden) = match &shared.far.layouts {
            Some(far) => (far.hidden(device, views, &layout), "fs_hidden_in_scene"),
            None => (pipeline_layout.clone(), "fs_flat_in_scene"),
        };
        let fragments = ["fs_lit_in_scene", "fs_flat_in_scene", hidden];
        Shared {
            layout,
            shading: Shading3d::new(module, [pipeline_layout, hidden_layout], fragments),
            no_depth: crate::gpu::no_depth(device),
        }
    }

    fn bind(&self, device: &wgpu::Device, uniforms: &wgpu::Buffer, depth: &wgpu::TextureView) -> wgpu::BindGroup {
        let [one, many] = &self.no_depth;
        let (one, many) = match depth.texture().sample_count() {
            1 => (depth, many),
            _ => (one, depth),
        };
        let entry = |binding, resource| wgpu::BindGroupEntry { binding, resource };
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ruin 3D over a scene"),
            layout: &self.layout,
            entries: &[
                entry(0, uniforms.as_entire_binding()),
                entry(1, wgpu::BindingResource::TextureView(one)),
                entry(2, wgpu::BindingResource::TextureView(many)),
            ],
        })
    }
}

/// A view over a scene: the scene's depth as it was last given, and what draws the view.
pub(super) struct InScene {
    given: ViewDepth,
    uniforms: wgpu::Buffer,
    bind: wgpu::BindGroup,
    drawn: Option<Drawn>,
}

/// What draws a view, kept until it changes.
struct Drawn {
    pass: Pass3d,
    /// Its draws, the uniforms they name counted from the view's first.
    calls: Vec<Call3d>,
    /// Those that say where its solids end, likewise.
    far: Vec<Call3d>,
    uniforms: wgpu::Buffer,
    bind: wgpu::BindGroup,
    texture: wgpu::TextureView,
}

impl Views3d {
    /// Whether the view whose key is `key` is over a scene.
    pub(crate) fn in_scene(&self, key: u64) -> bool {
        self.in_scene.contains_key(&key)
    }

    /// The depth of the scene that view `key` is over.
    fn scene_depth(&self, key: u64) -> Option<&ViewDepth> {
        self.in_scene.get(&key).map(|v| &v.given)
    }

    /// Takes in the scene that view `key` is over from here on, or that it's over none. Returns whether that's news: it
    /// has to be filled again then.
    fn lay_over(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        shared: &Shared3d,
        key: u64,
        given: Option<ViewDepth>,
        retired: &mut Retired,
    ) -> bool {
        let Some(given) = given else {
            let was = self.in_scene.remove(&key);
            let news = was.is_some();
            if let Some(was) = was {
                retired.buffer(was.uniforms);
                if let Some(d) = was.drawn {
                    retired.buffer(d.uniforms);
                }
            }
            return news;
        };
        let samples = given.depth.texture().sample_count();
        let record = given.scene.view3d_uniforms(samples, given.hidden);
        let shared = shared.in_scene.get_or_init(|| Shared::new(device, shared));
        if let Some(held) = self.in_scene.get_mut(&key) {
            if (held.given.scene, held.given.hidden) != (given.scene, given.hidden)
                || held.given.depth.texture().sample_count() != samples
            {
                queue.write_buffer(&held.uniforms, 0, bytemuck::cast_slice(&record));
            }
            if held.given.depth != given.depth {
                held.bind = shared.bind(device, &held.uniforms, &given.depth);
            }
            held.given = given;
            return false;
        }
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ruin 3D over a scene"),
            size: UNIFORMS_SIZE,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&uniforms, 0, bytemuck::cast_slice(&record));
        let bind = shared.bind(device, &uniforms, &given.depth);
        self.in_scene.insert(
            key,
            InScene {
                given,
                uniforms,
                bind,
                drawn: None,
            },
        );
        true
    }

    /// Keeps `pass`, one of [`Views3d::pass`] and a view over a scene, to be drawn into `texture` by
    /// [`Views3d::draw_in_scenes`].
    pub(crate) fn keep(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        shared: &Shared3d,
        pass: &Pass3d,
        texture: &wgpu::Texture,
        retired: &mut Retired,
    ) {
        let Some(view) = self.in_scene.get_mut(&pass.key) else {
            return;
        };
        let mut calls = self.passes.calls()[pass.calls.clone()].to_vec();
        let first = calls.iter().map(|c| c.uniforms).min().unwrap_or(0);
        let end = calls.iter().map(|c| c.uniforms + 1).max().unwrap_or(first);
        let mut far = self.passes.far_calls(pass).to_vec();
        for c in calls.iter_mut().chain(&mut far) {
            c.uniforms -= first;
        }
        let bytes = &mut self.bytes;
        spaced(&self.passes.uniforms()[first as usize..end as usize], bytes);
        let held = view.drawn.take().map(|d| (d.uniforms, d.bind));
        let (uniforms, bind) = match held {
            Some((b, bind)) if b.size() >= bytes.len() as u64 => (b, bind),
            old => {
                if let Some((b, _)) = old {
                    retired.buffer(b);
                }
                let made = uniform_buffer(device, u64::from(end - first).next_power_of_two());
                let bind = shared.bind(device, &made);
                (made, bind)
            }
        };
        debug_assert!(bytes.len().is_multiple_of(UNIFORMS_STEP as usize));
        queue.write_buffer(&uniforms, 0, bytes);
        self.kept = true;
        view.drawn = Some(Drawn {
            pass: pass.clone(),
            calls,
            far,
            uniforms,
            bind,
            texture: texture.create_view(&Default::default()),
        });
    }

    /// Forgets how to draw the views over a scene that `core` no longer draws.
    pub(super) fn sweep_in_scene(&mut self, core: &RenderCore, retired: &mut Retired) {
        for (key, view) in &mut self.in_scene {
            if view.drawn.is_some()
                && !core.textures().any(|t| t.key == Some(*key))
                && let Some(d) = view.drawn.take()
            {
                retired.buffer(d.uniforms);
            }
        }
    }

    /// Draws the views over a scene into their textures, before the page that `encoder` draws samples them.
    pub(crate) fn draw_in_scenes(
        &mut self,
        device: &wgpu::Device,
        shared: Option<&Shared3d>,
        encoder: &mut wgpu::CommandEncoder,
        timer: Option<&timing::GpuTimer>,
        supported: u32,
    ) {
        let Some((shared, scenes)) = shared.and_then(|s| Some((s, s.in_scene.get()?))) else {
            return;
        };
        for (key, view) in &self.in_scene {
            let Some(d) = &view.drawn else { continue };
            let (width, height) = d.pass.size;
            let name = format!("3D view {key:#x} over a scene ({width}x{height})");
            let writes = timer.and_then(|tm| tm.pass_writes(GpuPass::View3d, &name));
            let drawing = Drawing {
                pass: &d.pass,
                calls: &d.calls,
                far: &d.far,
                uniforms: &d.bind,
                shared,
                shading: &scenes.shading,
                scene: Some(&view.bind),
            };
            let (buffers, targets) = (&self.buffers, &mut self.targets);
            drawing.record(
                device,
                encoder,
                buffers,
                targets,
                &d.texture,
                (&name, writes),
                supported,
            );
        }
    }
}

impl Renderer {
    /// Lays the 3D view whose key is `view` (`Document::view3d_key`) over a scene the host draws, as a level editor's
    /// handles are over its viewport, so that `depth` fades what the scene hides. What's drawn on top
    /// ([`Draw3d::on_top`](crate::paint::view3d::Draw3d::on_top)) still shows whole. The view's camera has to be the one
    /// the scene is drawn with. `None` has it over none again.
    ///
    /// Such a view is drawn each time the page is, with the encoder the page is drawn with, so the scene's depth has to be
    /// drawn before that: earlier in the same encoder will do. Its texture is only read. Call it again when the texture is
    /// another one or the view is elsewhere in it, and again with `None` to have it let go of.
    ///
    /// It fails for a texture that isn't a depth texture shaders can read, and on OpenGL, whose shaders can't look one up.
    pub fn set_view3d_depth(
        &mut self,
        queue: &wgpu::Queue,
        view: u64,
        depth: Option<ViewDepth>,
    ) -> Change<&'static str> {
        if let Some(given) = &depth {
            let texture = given.depth.texture();
            if self.backend == wgpu::Backend::Gl {
                return Change::Failed("a scene's depth can't be read on OpenGL");
            }
            if !texture.format().has_depth_aspect()
                || !texture.usage().contains(wgpu::TextureUsages::TEXTURE_BINDING)
                || texture.dimension() != wgpu::TextureDimension::D2
            {
                return Change::Failed("a scene's depth needs a 2D depth format and TEXTURE_BINDING usage");
            }
        }
        if self.views3d.scene_depth(view) == depth.as_ref() {
            return Change::Unchanged;
        }
        let device = self.device.clone();
        let shared = (self.shared.view3d).get_or_init(|| Shared3d::new(&device));
        let news = (self.views3d).lay_over((&device, queue), shared, view, depth, &mut self.retired);
        if news {
            self.refill(queue, view);
        }
        Change::Changed
    }
}
