//! The graphics card as standin/UnrealStandIn.h calls it, by numbers for its buffers and textures, on wgpu.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::{CStr, c_char};
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use crate::shader::{Kind, Stage};

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Pass {
    color: u32,
    slice: u32,
    resolve: u32,
    depth: u32,
    clear: bool,
    clear_depth: bool,
    clear_color: [f32; 4],
}

impl Pass {
    /// The texture whose size and samples are the pass's: the depth when there are no colors.
    fn size_of(&self) -> u32 {
        if self.color != 0 { self.color } else { self.depth }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Attribute {
    stream: u32,
    offset: u32,
    kind: u32,
    stride: u32,
    instance: bool,
}

#[repr(C)]
pub struct Pipeline {
    vertex: *const c_char,
    pixel: *const c_char,
    attributes: *const Attribute,
    attribute_count: u32,
    strip: bool,
    blend: bool,
    depth_write: bool,
    depth_test: u32,
    cull: u32,
}

/// What a stage's parameters hold, by their names.
#[derive(Clone)]
enum Bound {
    Value(Vec<u8>),
    Buffer(u32),
    Texture(u32),
    Sampler,
}

struct Draw {
    pipeline: wgpu::RenderPipeline,
    groups: [wgpu::BindGroup; 2],
    streams: Vec<(u32, wgpu::Buffer, u64)>,
    viewport: [f32; 4],
    /// None draws nothing.
    scissor: Option<[u32; 4]>,
    /// The indices' buffer and the first of them.
    indices: Option<(wgpu::Buffer, u32)>,
    count: u32,
    instances: u32,
}

struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    folder: PathBuf,
    stages: HashMap<String, Stage>,
    pipelines: HashMap<String, wgpu::RenderPipeline>,
    buffers: HashMap<u32, wgpu::Buffer>,
    textures: HashMap<u32, wgpu::Texture>,
    /// The nearest texel, held to the edges.
    sampler: wgpu::Sampler,
    last: u32,
    pass: Option<Pass>,
    draws: Vec<Draw>,
    /// The pipeline set last: its key, and its stages.
    set: Option<(String, [String; 2])>,
    /// What has been given to its two stages since.
    bound: [HashMap<String, Bound>; 2],
    streams: HashMap<u32, (u32, u32)>,
    viewport: [f32; 4],
    scissor: Option<[u32; 4]>,
}

thread_local! {
    static GPU: RefCell<Option<Gpu>> = const { RefCell::new(None) };
}

fn with<R>(f: impl FnOnce(&mut Gpu) -> R) -> R {
    GPU.with_borrow_mut(|gpu| f(gpu.as_mut().expect("it has started")))
}

/// Starts it with the shaders in `folder`, and says what it is: `None` when there is none.
pub fn start(folder: &Path) -> Option<String> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = block_on(instance.request_adapter(&Default::default())).ok()?;
    let blocks = adapter.features() & wgpu::Features::TEXTURE_COMPRESSION_BC;
    let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_features: wgpu::Features::PASSTHROUGH_SHADERS | blocks,
        required_limits: adapter.limits(),
        // SAFETY: the shaders passed through are dxc's, and their bindings are checked.
        experimental_features: unsafe { wgpu::ExperimentalFeatures::enabled() },
        ..Default::default()
    }))
    .ok()?;
    let gpu = Gpu {
        sampler: device.create_sampler(&Default::default()),
        device,
        queue,
        folder: folder.to_owned(),
        stages: HashMap::new(),
        pipelines: HashMap::new(),
        buffers: HashMap::new(),
        textures: HashMap::new(),
        last: 0,
        pass: None,
        draws: Vec::new(),
        set: None,
        bound: Default::default(),
        streams: HashMap::new(),
        viewport: [0.0; 4],
        scissor: None,
    };
    GPU.set(Some(gpu));
    Some(adapter.get_info().name)
}

/// Stops it, and says how many buffers and textures there still are.
pub fn end() -> (usize, usize) {
    let gpu = GPU.take().expect("it has started");
    (gpu.buffers.len(), gpu.textures.len())
}

pub fn reads_blocks() -> bool {
    with(|gpu| gpu.device.features().contains(wgpu::Features::TEXTURE_COMPRESSION_BC))
}

/// The numbers of EPixelFormat, as the stand-in has them.
fn format(number: u32, srgb: bool) -> wgpu::TextureFormat {
    use wgpu::TextureFormat::*;
    match number {
        1 => Rgba8Unorm,
        2 if srgb => Bgra8UnormSrgb,
        2 => Bgra8Unorm,
        3 => R8Unorm,
        4 => Depth32Float,
        5 => Bc1RgbaUnorm,
        6 => Bc2RgbaUnorm,
        7 => Bc3RgbaUnorm,
        8 => Bc4RUnorm,
        9 => Bc5RgUnorm,
        10 => Bc7RgbaUnorm,
        11 => Rgba16Float,
        12 => R32Float,
        13 => Bc6hRgbUfloat,
        n => panic!("no format {n}"),
    }
}

/// What nothing has written yet: pink, and neither near nor far.
const PINK: wgpu::Color = wgpu::Color {
    r: 1.0,
    g: 0.0,
    b: 1.0,
    a: 1.0,
};

/// The entry point of a shader, whose name is its file, that and its variant's number: `RuinPaint-MainPS-3`.
fn entry(name: &str) -> &str {
    name.split('-').nth(1).expect("a file, an entry point and a number")
}

impl Gpu {
    fn id(&mut self) -> u32 {
        self.last += 1;
        self.last
    }

    fn submit(&self, f: impl FnOnce(&mut wgpu::CommandEncoder)) {
        let mut encoder = self.device.create_command_encoder(&Default::default());
        f(&mut encoder);
        self.queue.submit([encoder.finish()]);
    }

    fn view(&self, texture: u32, slice: u32) -> wgpu::TextureView {
        self.textures[&texture].create_view(&wgpu::TextureViewDescriptor {
            base_array_layer: slice,
            array_layer_count: Some(1),
            dimension: Some(wgpu::TextureViewDimension::D2),
            ..Default::default()
        })
    }

    fn stage(&mut self, name: &str, group: u32) {
        if !self.stages.contains_key(name) {
            let entry = entry(name);
            let stage = Stage::new(&self.device, &self.folder.join(format!("{name}.spv")), entry, group);
            self.stages.insert(name.to_owned(), stage);
        }
    }

    fn layout(&self, stage: &Stage) -> wgpu::BindGroupLayout {
        let entries: Vec<_> = (0..)
            .zip(&stage.vars)
            .map(|(binding, var)| wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: match var {
                    Kind::Values { .. } => wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    Kind::Buffer(_) => wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    Kind::Texture(_, dimension) => wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: *dimension,
                        multisampled: false,
                    },
                    Kind::Sampler(_) => wgpu::BindingType::Sampler(wgpu::SamplerBindingType::NonFiltering),
                },
                count: None,
            })
            .collect();
        self.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &entries,
        })
    }

    /// What a stage reads, all of which has to have been given since its pipeline was set.
    fn bind(&self, which: usize, name: &str) -> wgpu::BindGroup {
        enum Held {
            Buffer(wgpu::Buffer),
            View(wgpu::TextureView),
            Sampler,
        }
        let stage = &self.stages[name];
        let given = |v: &String| {
            (self.bound[which].get(v)).unwrap_or_else(|| panic!("{name} wasn't given {v} after its pipeline was set"))
        };
        let held: Vec<Held> = (stage.vars.iter())
            .map(|var| match var {
                Kind::Values { size, members } => {
                    let mut bytes = vec![0; (*size as usize).next_multiple_of(16)];
                    for (member, at, size) in members {
                        let Bound::Value(value) = given(member) else {
                            panic!("{member} isn't a value")
                        };
                        assert_eq!(value.len(), *size as usize, "the size of {name}'s {member}");
                        bytes[*at as usize..][..value.len()].copy_from_slice(value);
                    }
                    let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                        label: None,
                        size: bytes.len() as u64,
                        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                        mapped_at_creation: false,
                    });
                    self.queue.write_buffer(&buffer, 0, &bytes);
                    Held::Buffer(buffer)
                }
                Kind::Buffer(v) => {
                    let Bound::Buffer(id) = given(v) else {
                        panic!("{v} isn't a buffer")
                    };
                    Held::Buffer(self.buffers[id].clone())
                }
                Kind::Texture(v, dimension) => {
                    let Bound::Texture(id) = given(v) else {
                        panic!("{v} isn't a texture")
                    };
                    Held::View(self.textures[id].create_view(&wgpu::TextureViewDescriptor {
                        dimension: Some(*dimension),
                        ..Default::default()
                    }))
                }
                Kind::Sampler(v) => {
                    assert!(matches!(given(v), Bound::Sampler), "{v} isn't a sampler");
                    Held::Sampler
                }
            })
            .collect();
        let entries: Vec<_> = (0..)
            .zip(&held)
            .map(|(binding, h)| wgpu::BindGroupEntry {
                binding,
                resource: match h {
                    Held::Buffer(b) => b.as_entire_binding(),
                    Held::View(v) => wgpu::BindingResource::TextureView(v),
                    Held::Sampler => wgpu::BindingResource::Sampler(&self.sampler),
                },
            })
            .collect();
        self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.layout(stage),
            entries: &entries,
        })
    }

    fn pipeline(&mut self, p: &Pipeline, attributes: &[Attribute], names: [String; 2]) {
        let pass = self.pass.expect("a pipeline is set in a pass");
        self.stage(&names[0], 0);
        self.stage(&names[1], 1);
        let samples = self.textures[&pass.size_of()].sample_count();
        let format = (pass.color != 0).then(|| self.textures[&pass.color].format());
        let (test, cull, depth) = (p.depth_test, p.cull, pass.depth != 0);
        let key = format!(
            "{names:?} {} {} {test} {} {cull} {format:?} {samples} {depth}",
            p.strip, p.blend, p.depth_write
        );
        if !self.pipelines.contains_key(&key) {
            let made = self.make_pipeline(p, attributes, &names, format, samples, depth);
            self.pipelines.insert(key.clone(), made);
        }
        self.set = Some((key, names));
        self.bound = Default::default();
        self.streams.clear();
    }

    fn make_pipeline(
        &self,
        p: &Pipeline,
        attributes: &[Attribute],
        names: &[String; 2],
        format: Option<wgpu::TextureFormat>,
        samples: u32,
        depth: bool,
    ) -> wgpu::RenderPipeline {
        use wgpu::{CompareFunction as Test, VertexFormat as Format};
        let streams = attributes.iter().map(|a| a.stream + 1).max().unwrap_or(0);
        let of: Vec<Vec<wgpu::VertexAttribute>> = (0..streams)
            .map(|stream| {
                let numbered = (0..).zip(attributes).filter(|(_, a)| a.stream == stream);
                let made = numbered.map(|(shader_location, a)| wgpu::VertexAttribute {
                    // The numbers of EVertexElementType, as the stand-in has them.
                    format: match a.kind {
                        0 => Format::Float32x3,
                        1 => Format::Float32x4,
                        2 => Format::Unorm8x4,
                        3 => Format::Snorm8x4,
                        4 => Format::Uint32,
                        n => panic!("no vertex format {n}"),
                    },
                    offset: u64::from(a.offset),
                    shader_location,
                });
                made.collect()
            })
            .collect();
        let buffers: Vec<_> = (0..)
            .zip(&of)
            .map(|(stream, list)| {
                let first = attributes
                    .iter()
                    .find(|a| a.stream == stream)
                    .expect("a stream with attributes");
                let same = |a: &&Attribute| (a.stride, a.instance) == (first.stride, first.instance);
                assert!(
                    attributes.iter().filter(|a| a.stream == stream).all(|a| same(&a)),
                    "a stream has one stride"
                );
                Some(wgpu::VertexBufferLayout {
                    array_stride: u64::from(first.stride),
                    step_mode: if first.instance {
                        wgpu::VertexStepMode::Instance
                    } else {
                        wgpu::VertexStepMode::Vertex
                    },
                    attributes: list,
                })
            })
            .collect();
        let stages = names.each_ref().map(|name| &self.stages[name]);
        let layouts = stages.map(|stage| self.layout(stage));
        let layout = self.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layouts[0]), Some(&layouts[1])],
            immediate_size: 0,
        });
        let entry = |i: usize| Some(stages[i].entry.as_str());
        let target = format.map(|format| wgpu::ColorTargetState {
            format,
            blend: p.blend.then_some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
            write_mask: wgpu::ColorWrites::ALL,
        });
        self.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &stages[0].module,
                entry_point: entry(0),
                compilation_options: Default::default(),
                buffers: &buffers,
            },
            primitive: wgpu::PrimitiveState {
                topology: if p.strip {
                    wgpu::PrimitiveTopology::TriangleStrip
                } else {
                    wgpu::PrimitiveTopology::TriangleList
                },
                // Unreal's front faces wind counterclockwise on the screen, and CM_CW is the state that culls the others.
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: match p.cull {
                    0 => None,
                    1 => Some(wgpu::Face::Back),
                    _ => Some(wgpu::Face::Front),
                },
                ..Default::default()
            },
            depth_stencil: depth.then(|| wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(p.depth_write),
                // The numbers of ECompareFunction, as the stand-in has them.
                depth_compare: Some(match p.depth_test {
                    0 => Test::Less,
                    1 => Test::LessEqual,
                    2 => Test::Greater,
                    3 => Test::GreaterEqual,
                    4 => Test::Equal,
                    5 => Test::NotEqual,
                    6 => Test::Never,
                    _ => Test::Always,
                }),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: samples,
                ..Default::default()
            },
            fragment: Some(wgpu::FragmentState {
                module: &stages[1].module,
                entry_point: entry(1),
                compilation_options: Default::default(),
                targets: if target.is_some() {
                    std::slice::from_ref(&target)
                } else {
                    &[]
                },
            }),
            multiview_mask: None,
            cache: None,
        })
    }

    fn draw(&mut self, indices: Option<(u32, u32)>, count: u32, instances: u32) {
        let (key, names) = self.set.clone().expect("a pipeline is set");
        let draw = Draw {
            pipeline: self.pipelines[&key].clone(),
            groups: [self.bind(0, &names[0]), self.bind(1, &names[1])],
            streams: (self.streams.iter())
                .map(|(stream, (buffer, offset))| (*stream, self.buffers[buffer].clone(), u64::from(*offset)))
                .collect(),
            viewport: self.viewport,
            scissor: self.scissor,
            indices: indices.map(|(buffer, first)| (self.buffers[&buffer].clone(), first)),
            count,
            instances,
        };
        self.draws.push(draw);
    }

    fn end_pass(&mut self) {
        fn ops<T: Default>(clear: Option<T>) -> wgpu::Operations<T> {
            wgpu::Operations {
                load: clear.map_or(wgpu::LoadOp::Load, wgpu::LoadOp::Clear),
                store: wgpu::StoreOp::Store,
            }
        }
        let pass = self.pass.take().expect("a pass");
        let draws = std::mem::take(&mut self.draws);
        self.set = None;
        let color = (pass.color != 0).then(|| self.view(pass.color, pass.slice));
        let resolve = (pass.resolve != 0).then(|| self.view(pass.resolve, 0));
        let depth = (pass.depth != 0).then(|| self.view(pass.depth, 0));
        let size = self.textures[&pass.size_of()].size();
        let [r, g, b, a] = pass.clear_color.map(f64::from);
        let color = color.as_ref().map(|view| wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: resolve.as_ref(),
            ops: ops(pass.clear.then_some(wgpu::Color { r, g, b, a })),
        });
        self.submit(|encoder| {
            let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: if color.is_some() {
                    std::slice::from_ref(&color)
                } else {
                    &[]
                },
                depth_stencil_attachment: depth.as_ref().map(|view| wgpu::RenderPassDepthStencilAttachment {
                    view,
                    depth_ops: Some(ops(pass.clear_depth.then_some(0.0))),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            for d in &draws {
                let [x, y, w, h] = d.scissor.unwrap_or([0, 0, size.width, size.height]);
                assert!(
                    x + w <= size.width && y + h <= size.height,
                    "a scissor goes past what's drawn into"
                );
                rp.set_scissor_rect(x, y, w, h);
                let [x, y, w, h] = d.viewport;
                rp.set_viewport(x, y, w, h, 0.0, 1.0);
                rp.set_pipeline(&d.pipeline);
                rp.set_bind_group(0, &d.groups[0], &[]);
                rp.set_bind_group(1, &d.groups[1], &[]);
                for (stream, buffer, offset) in &d.streams {
                    rp.set_vertex_buffer(*stream, buffer.slice(*offset..));
                }
                match &d.indices {
                    Some((buffer, first)) => {
                        rp.set_index_buffer(buffer.slice(..), wgpu::IndexFormat::Uint32);
                        rp.draw_indexed(*first..first + d.count, 0, 0..d.instances);
                    }
                    None => rp.draw(0..d.count, 0..d.instances),
                }
            }
        });
    }

    fn read(&self, id: u32) -> Vec<u8> {
        let texture = &self.textures[&id];
        let (width, height) = (texture.width(), texture.height());
        let wide = width * texture.format().block_copy_size(None).expect("a size");
        let row = wide.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(row * height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let layout = wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(row),
            rows_per_image: None,
        };
        let to = wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout,
        };
        self.submit(|encoder| encoder.copy_texture_to_buffer(texture.as_image_copy(), to, texture.size()));
        let (done, wait) = mpsc::channel();
        buffer.map_async(wgpu::MapMode::Read, .., move |r| done.send(r).expect("someone waits"));
        (self.device.poll(wgpu::PollType::wait_indefinitely())).expect("the GPU finishes");
        wait.recv().expect("an answer").expect("the buffer maps");
        let mapped = buffer.get_mapped_range(..).expect("mapped");
        let rows = mapped.chunks(row as usize);
        rows.flat_map(|r| &r[..wide as usize]).copied().collect()
    }
}

fn block_on<F: Future>(f: F) -> F::Output {
    let mut f = std::pin::pin!(f);
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    loop {
        if let std::task::Poll::Ready(out) = f.as_mut().poll(&mut cx) {
            return out;
        }
        std::thread::yield_now();
    }
}

// What the C++ calls. SAFETY, for every pointer here: UnrealStandIn.h passes what lasts for the call, of the length it says.

fn name(at: *const c_char) -> String {
    let name = unsafe { CStr::from_ptr(at) };
    name.to_str().expect("a name").to_owned()
}

fn bytes<'a>(data: *const u8, size: usize) -> &'a [u8] {
    unsafe { std::slice::from_raw_parts(data, size) }
}

#[unsafe(no_mangle)]
extern "C" fn standin_buffer(size: u64) -> u32 {
    use wgpu::BufferUsages as Use;
    with(|gpu| {
        let size = size.next_multiple_of(4).max(4);
        let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size,
            usage: Use::STORAGE | Use::VERTEX | Use::INDEX | Use::COPY_SRC | Use::COPY_DST,
            mapped_at_creation: false,
        });
        // What nothing has written yet.
        gpu.queue.write_buffer(&buffer, 0, &vec![0xcd; size as usize]);
        let id = gpu.id();
        gpu.buffers.insert(id, buffer);
        id
    })
}

#[unsafe(no_mangle)]
extern "C" fn standin_buffer_write(buffer: u32, offset: u64, data: *const u8, size: u64) {
    with(|gpu| {
        gpu.queue
            .write_buffer(&gpu.buffers[&buffer], offset, bytes(data, size as usize))
    });
}

#[unsafe(no_mangle)]
extern "C" fn standin_buffer_copy(to: u32, to_offset: u64, from: u32, from_offset: u64, size: u64) {
    with(|gpu| {
        let (from, to) = (&gpu.buffers[&from], &gpu.buffers[&to]);
        gpu.submit(|encoder| encoder.copy_buffer_to_buffer(from, from_offset, to, to_offset, size));
    });
}

#[unsafe(no_mangle)]
extern "C" fn standin_buffer_free(buffer: u32) {
    with(|gpu| gpu.buffers.remove(&buffer));
}

#[unsafe(no_mangle)]
extern "C" fn standin_texture(
    width: u32,
    height: u32,
    layers: u32,
    mips: u32,
    samples: u32,
    number: u32,
    srgb: bool,
    target: bool,
) -> u32 {
    use wgpu::TextureUsages as Use;
    with(|gpu| {
        let format = format(number, srgb);
        let depth = format == wgpu::TextureFormat::Depth32Float;
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: layers,
            },
            mip_level_count: mips,
            sample_count: samples,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: match (target, samples, depth) {
                (_, 2.., _) => Use::RENDER_ATTACHMENT,
                (_, _, true) => Use::RENDER_ATTACHMENT | Use::TEXTURE_BINDING,
                (true, ..) => Use::RENDER_ATTACHMENT | Use::TEXTURE_BINDING | Use::COPY_SRC | Use::COPY_DST,
                _ => Use::TEXTURE_BINDING | Use::COPY_SRC | Use::COPY_DST,
            },
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let id = gpu.id();
        gpu.textures.insert(id, texture);
        if target && !depth {
            for slice in 0..layers {
                let view = gpu.view(id, slice);
                gpu.submit(|encoder| {
                    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: &view,
                            depth_slice: None,
                            resolve_target: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(PINK),
                                store: wgpu::StoreOp::Store,
                            },
                        })],
                        ..Default::default()
                    });
                });
            }
        }
        id
    })
}

#[unsafe(no_mangle)]
extern "C" fn standin_texture_write(
    texture: u32,
    mip_level: u32,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    data: *const u8,
    pitch: u32,
) {
    with(|gpu| {
        let texture = &gpu.textures[&texture];
        let (block, _) = texture.format().block_dimensions();
        let rows = height.div_ceil(block);
        let row = width.div_ceil(block) * texture.format().block_copy_size(None).expect("a size");
        let to = wgpu::TexelCopyTextureInfo {
            texture,
            mip_level,
            origin: wgpu::Origin3d { x, y, z: 0 },
            aspect: wgpu::TextureAspect::All,
        };
        let layout = wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(pitch),
            rows_per_image: None,
        };
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        // The last row may end where its texels do.
        let data = bytes(data, (pitch * (rows - 1) + row) as usize);
        gpu.queue.write_texture(to, data, layout, size);
    });
}

#[unsafe(no_mangle)]
extern "C" fn standin_texture_copy(
    from: u32,
    to: u32,
    from_at: *const [u32; 3],
    to_at: *const [u32; 3],
    size: *const [u32; 3],
) {
    let (from_at, to_at, size) = unsafe { (*from_at, *to_at, *size) };
    with(|gpu| {
        let side = |id: u32, [x, y, z]: [u32; 3]| wgpu::TexelCopyTextureInfo {
            texture: &gpu.textures[&id],
            mip_level: 0,
            origin: wgpu::Origin3d { x, y, z },
            aspect: wgpu::TextureAspect::All,
        };
        let size = wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: size[2],
        };
        gpu.submit(|encoder| encoder.copy_texture_to_texture(side(from, from_at), side(to, to_at), size));
    });
}

#[unsafe(no_mangle)]
extern "C" fn standin_texture_read(texture: u32, into: *mut u8) {
    let read = with(|gpu| gpu.read(texture));
    unsafe { std::slice::from_raw_parts_mut(into, read.len()) }.copy_from_slice(&read);
}

#[unsafe(no_mangle)]
extern "C" fn standin_texture_free(texture: u32) {
    with(|gpu| gpu.textures.remove(&texture));
}

#[unsafe(no_mangle)]
extern "C" fn standin_pass_begin(pass: *const Pass) {
    with(|gpu| {
        assert!(gpu.pass.is_none(), "a pass begins in another");
        gpu.pass = Some(unsafe { *pass });
        gpu.scissor = None;
    });
}

#[unsafe(no_mangle)]
extern "C" fn standin_pass_end() {
    with(Gpu::end_pass);
}

#[unsafe(no_mangle)]
extern "C" fn standin_viewport(x: f32, y: f32, width: f32, height: f32) {
    with(|gpu| {
        gpu.viewport = [x, y, width, height];
        // As in Unreal, where a viewport puts the scissor back to its own.
        gpu.scissor = None;
    });
}

#[unsafe(no_mangle)]
extern "C" fn standin_scissor(enable: bool, x: u32, y: u32, width: u32, height: u32) {
    with(|gpu| gpu.scissor = enable.then_some([x, y, width, height]));
}

#[unsafe(no_mangle)]
extern "C" fn standin_pipeline(pipeline: *const Pipeline) {
    let p = unsafe { &*pipeline };
    let attributes = match p.attribute_count {
        0 => &[],
        n => unsafe { std::slice::from_raw_parts(p.attributes, n as usize) },
    };
    with(|gpu| gpu.pipeline(p, attributes, [name(p.vertex), name(p.pixel)]));
}

#[unsafe(no_mangle)]
extern "C" fn standin_value(pixel: bool, of: *const c_char, data: *const u8, size: u64) {
    let value = Bound::Value(bytes(data, size as usize).to_vec());
    with(|gpu| gpu.bound[usize::from(pixel)].insert(name(of), value));
}

#[unsafe(no_mangle)]
extern "C" fn standin_bind(pixel: bool, of: *const c_char, texture: bool, id: u32) {
    let bound = if texture { Bound::Texture(id) } else { Bound::Buffer(id) };
    with(|gpu| gpu.bound[usize::from(pixel)].insert(name(of), bound));
}

#[unsafe(no_mangle)]
extern "C" fn standin_sampler(pixel: bool, of: *const c_char) {
    with(|gpu| gpu.bound[usize::from(pixel)].insert(name(of), Bound::Sampler));
}

#[unsafe(no_mangle)]
extern "C" fn standin_stream(stream: u32, buffer: u32, offset: u32) {
    with(|gpu| gpu.streams.insert(stream, (buffer, offset)));
}

#[unsafe(no_mangle)]
extern "C" fn standin_draw(vertices: u32, instances: u32) {
    with(|gpu| gpu.draw(None, vertices, instances));
}

#[unsafe(no_mangle)]
extern "C" fn standin_draw_indexed(indices: u32, first: u32, count: u32, instances: u32) {
    with(|gpu| gpu.draw(Some((indices, first)), count, instances));
}
