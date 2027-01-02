//! Carries out what the Unity package asked of the graphics card (UnityStandIn.cs writes it down), with wgpu, and checks the
//! pictures it says to expect. `ruin-unity-player trace folder-of-shaders [folder-for-pictures]`; run.py runs it.

mod shader;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use shader::{Kind, Stage};

/// The bytes of a trace.
struct Reader(std::vec::IntoIter<u8>);

impl Reader {
    fn u8(&mut self) -> u8 {
        self.0.next().expect("the trace ends too soon")
    }
    fn i32(&mut self) -> i32 {
        i32::from_le_bytes(std::array::from_fn(|_| self.u8()))
    }
    fn u32(&mut self) -> u32 {
        self.i32() as u32
    }
    fn f32(&mut self) -> f32 {
        f32::from_bits(self.u32())
    }
    fn bytes(&mut self) -> Vec<u8> {
        let len = self.u32() as usize;
        self.0.by_ref().take(len).collect()
    }
    fn name(&mut self) -> String {
        String::from_utf8(self.bytes()).expect("a name")
    }
}

struct Buffer {
    buffer: wgpu::Buffer,
    /// The bytes of an index, or 0.
    index: u32,
    raw: bool,
}

/// What it holds of color and depth: one or both.
struct Texture {
    color: Option<wgpu::Texture>,
    depth: Option<wgpu::Texture>,
}

impl Texture {
    fn color(&self) -> &wgpu::Texture {
        self.color.as_ref().expect("a texture with colors")
    }
}

/// A line of shaders.txt: a shader's pass, and a keyword of its fragment stage.
struct Pass {
    blend: Option<wgpu::BlendState>,
    /// Whether what's nearer shows, or what's farther, or neither.
    test: String,
    write: bool,
    colors: wgpu::ColorWrites,
    vertex: Stage,
    fragment: Stage,
}

struct Player {
    device: wgpu::Device,
    queue: wgpu::Queue,
    passes: HashMap<(String, i32, String), Pass>,
    pipelines: HashMap<String, wgpu::RenderPipeline>,
    buffers: HashMap<u32, Buffer>,
    textures: HashMap<u32, Texture>,
    values: HashMap<String, Vec<u8>>,
    buffers_bound: HashMap<String, u32>,
    /// Each one's texture, and whether it's the depth of it that's read.
    textures_bound: HashMap<String, (u32, bool)>,
    target: (u32, u32),
    /// The rectangle of the target to draw in, when it isn't all of it: x, y, width, height.
    viewport: Option<[f32; 4]>,
    draws: usize,
}

const RGBA8: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

impl Player {
    fn new(folder: &Path) -> Option<Player> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = block_on(instance.request_adapter(&Default::default())).ok()?;
        println!("  drawing on {}", adapter.get_info().name);
        let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            required_features: wgpu::Features::PASSTHROUGH_SHADERS,
            required_limits: adapter.limits(),
            // SAFETY: the shaders passed through are dxc's, and their bindings are checked.
            experimental_features: unsafe { wgpu::ExperimentalFeatures::enabled() },
            ..Default::default()
        }))
        .ok()?;
        let list = std::fs::read_to_string(folder.join("shaders.txt")).expect("shaders.txt");
        let passes = list
            .lines()
            .map(|line| {
                let parts: Vec<&str> = line.split('|').collect();
                let [
                    shader,
                    pass,
                    keyword,
                    blend,
                    test,
                    write,
                    mask,
                    vertex,
                    vs,
                    fragment,
                    fs,
                ] = parts[..]
                else {
                    panic!("{line}");
                };
                let pass_ = Pass {
                    blend: match blend {
                        "One Zero" => None,
                        "One OneMinusSrcAlpha" => Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                        _ => panic!("blends {blend}"),
                    },
                    test: test.to_owned(),
                    write: write == "On",
                    colors: match mask {
                        "RGBA" => wgpu::ColorWrites::ALL,
                        "0" => wgpu::ColorWrites::empty(),
                        _ => panic!("writes {mask}"),
                    },
                    vertex: Stage::new(&device, &folder.join(vertex), vs, 0),
                    fragment: Stage::new(&device, &folder.join(fragment), fs, 1),
                };
                let pass = pass.parse().expect("a pass's number");
                ((shader.to_owned(), pass, keyword.to_owned()), pass_)
            })
            .collect();
        Some(Player {
            device,
            queue,
            passes,
            pipelines: HashMap::new(),
            buffers: HashMap::new(),
            textures: HashMap::new(),
            values: HashMap::new(),
            buffers_bound: HashMap::new(),
            textures_bound: HashMap::new(),
            target: (0, 0),
            viewport: None,
            draws: 0,
        })
    }

    fn make_texture(&mut self, from: &mut Reader) {
        use wgpu::TextureUsages as Use;
        let id = from.u32();
        let size = wgpu::Extent3d {
            width: from.u32(),
            height: from.u32(),
            depth_or_array_layers: from.u32(),
        };
        let format = match from.i32() {
            0 => Some(RGBA8),
            1 => Some(wgpu::TextureFormat::R8Unorm),
            2 => Some(wgpu::TextureFormat::R32Float),
            3 => None,
            f => panic!("no format {f} here"),
        };
        let samples = from.u32();
        let make = |format, usage| {
            self.device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size,
                mip_level_count: 1,
                sample_count: samples,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
                texture_binding_view_dimension: None,
            })
        };
        let copies = if samples == 1 {
            Use::COPY_SRC | Use::COPY_DST
        } else {
            Use::empty()
        };
        let read = Use::RENDER_ATTACHMENT | Use::TEXTURE_BINDING;
        let color = format.map(|f| make(f, read | copies));
        let depth = (from.u8() == 1).then(|| make(DEPTH, read));
        self.textures.insert(id, Texture { color, depth });
    }

    /// A render pass on the target, cleared to what's given or keeping what it holds.
    fn pass(
        &self,
        color: Option<wgpu::Color>,
        depth: Option<f32>,
        resolve: Option<u32>,
        draw: impl FnOnce(&mut wgpu::RenderPass<'_>),
    ) {
        fn ops<T: Default>(clear: Option<T>) -> wgpu::Operations<T> {
            wgpu::Operations {
                load: clear.map_or(wgpu::LoadOp::Load, wgpu::LoadOp::Clear),
                store: wgpu::StoreOp::Store,
            }
        }
        let on = &self.textures[&self.target.0];
        let view = on.color.as_ref().map(|c| {
            c.create_view(&wgpu::TextureViewDescriptor {
                base_array_layer: self.target.1,
                array_layer_count: Some(1),
                dimension: Some(wgpu::TextureViewDimension::D2),
                ..Default::default()
            })
        });
        let resolved = resolve.map(|id| self.textures[&id].color().create_view(&Default::default()));
        let attached = view.as_ref().map(|view| {
            Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: resolved.as_ref(),
                ops: ops(color),
            })
        });
        let depth_view = on.depth.as_ref().map(|d| d.create_view(&Default::default()));
        let mut encoder = self.device.create_command_encoder(&Default::default());
        draw(&mut encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: attached.as_slice(),
            depth_stencil_attachment: depth_view.as_ref().map(|view| wgpu::RenderPassDepthStencilAttachment {
                view,
                depth_ops: Some(ops(depth)),
                stencil_ops: None,
            }),
            ..Default::default()
        }));
        self.queue.submit([encoder.finish()]);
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
                    Kind::Sampler(name) => unreachable!("the package's shaders have no samplers: {name}"),
                },
                count: None,
            })
            .collect();
        self.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &entries,
        })
    }

    fn bind(&self, stage: &Stage) -> wgpu::BindGroup {
        enum Held {
            Buffer(wgpu::Buffer),
            View(wgpu::TextureView),
        }
        fn of<T: Copy>(bound: &HashMap<String, T>, name: &str) -> T {
            *(bound.get(name)).unwrap_or_else(|| panic!("nothing is bound to {name}"))
        }
        let held: Vec<Held> = stage
            .vars
            .iter()
            .map(|var| match var {
                Kind::Values { size, members } => {
                    let mut bytes = vec![0; (*size as usize).next_multiple_of(16)];
                    for (name, at, size) in members {
                        // One that was never set is 0, as in Unity: a pass has some it doesn't use.
                        let Some(value) = self.values.get(name) else { continue };
                        let n = value.len().min(*size as usize);
                        bytes[*at as usize..][..n].copy_from_slice(&value[..n]);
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
                Kind::Buffer(name) => {
                    let b = &self.buffers[&of(&self.buffers_bound, name)];
                    assert!(b.raw, "a shader reads {name}, whose buffer isn't made for that");
                    Held::Buffer(b.buffer.clone())
                }
                Kind::Texture(name, dimension) => {
                    let (id, depth) = of(&self.textures_bound, name);
                    let from = &self.textures[&id];
                    let texture = if depth {
                        from.depth.as_ref().expect("a texture with depth")
                    } else {
                        from.color()
                    };
                    Held::View(texture.create_view(&wgpu::TextureViewDescriptor {
                        dimension: Some(*dimension),
                        ..Default::default()
                    }))
                }
                Kind::Sampler(name) => unreachable!("the package's shaders have no samplers: {name}"),
            })
            .collect();
        let entries: Vec<_> = (0..)
            .zip(&held)
            .map(|(binding, h)| wgpu::BindGroupEntry {
                binding,
                resource: match h {
                    Held::Buffer(b) => b.as_entire_binding(),
                    Held::View(v) => wgpu::BindingResource::TextureView(v),
                },
            })
            .collect();
        self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.layout(stage),
            entries: &entries,
        })
    }

    fn draw(&mut self, from: &mut Reader) {
        let (shader, pass, keyword) = (from.name(), from.i32(), from.name());
        let (indices, count, instances, reversed) = (from.u32(), from.u32(), from.u32(), from.u8() == 1);
        let on = &self.textures[&self.target.0];
        let any = (on.color.as_ref().or(on.depth.as_ref())).expect("something to draw into");
        let (format, samples, depth) = (
            on.color.as_ref().map(|c| c.format()),
            any.sample_count(),
            on.depth.is_some(),
        );
        let key = format!("{shader} {pass} {keyword} {format:?} {samples} {depth} {reversed}");
        // The other passes of a material have none of its keywords.
        let found = (self.passes.get(&(shader.clone(), pass, keyword)))
            .or_else(|| self.passes.get(&(shader, pass, String::new())))
            .unwrap_or_else(|| panic!("no pass {key}"));
        if !self.pipelines.contains_key(&key) {
            let made = self.pipeline(found, format, samples, depth, reversed);
            self.pipelines.insert(key.clone(), made);
        }
        let groups = [self.bind(&found.vertex), self.bind(&found.fragment)];
        self.pass(None, None, None, |rp| {
            rp.set_pipeline(&self.pipelines[&key]);
            rp.set_bind_group(0, &groups[0], &[]);
            rp.set_bind_group(1, &groups[1], &[]);
            if let Some([x, y, width, height]) = self.viewport {
                rp.set_viewport(x, y, width, height, 0.0, 1.0);
            }
            if indices == 0 {
                rp.draw(0..count, 0..instances);
            } else {
                let b = &self.buffers[&indices];
                let format = match b.index {
                    2 => wgpu::IndexFormat::Uint16,
                    4 => wgpu::IndexFormat::Uint32,
                    _ => panic!("that's no buffer of indices"),
                };
                assert!(
                    u64::from(count * b.index) <= b.buffer.size(),
                    "more indices than there are"
                );
                rp.set_index_buffer(b.buffer.slice(..), format);
                rp.draw_indexed(0..count, 0, 0..instances);
            }
        });
        self.draws += 1;
    }

    fn pipeline(
        &self,
        pass: &Pass,
        format: Option<wgpu::TextureFormat>,
        samples: u32,
        depth: bool,
        reversed: bool,
    ) -> wgpu::RenderPipeline {
        use wgpu::CompareFunction as Test;
        // ShaderLab's "less" is nearer whichever way depth goes.
        let test = match (&*pass.test, reversed) {
            ("Less", false) | ("Greater", true) => Test::Less,
            ("Less", true) | ("Greater", false) => Test::Greater,
            ("Always", _) => Test::Always,
            (t, _) => panic!("tests {t}"),
        };
        let target = format.map(|format| {
            Some(wgpu::ColorTargetState {
                format,
                blend: pass.blend,
                write_mask: pass.colors,
            })
        });
        let layouts = [self.layout(&pass.vertex), self.layout(&pass.fragment)];
        let layout = self.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layouts[0]), Some(&layouts[1])],
            immediate_size: 0,
        });
        self.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &pass.vertex.module,
                entry_point: Some(&pass.vertex.entry),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: depth.then(|| wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(pass.write),
                depth_compare: Some(test),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: samples,
                ..Default::default()
            },
            fragment: Some(wgpu::FragmentState {
                module: &pass.fragment.module,
                entry_point: Some(&pass.fragment.entry),
                compilation_options: Default::default(),
                targets: target.as_slice(),
            }),
            multiview_mask: None,
            cache: None,
        })
    }

    fn copy(&self, from: &mut Reader) {
        let mut side = || {
            let (id, layer) = (from.u32(), from.u32());
            wgpu::TexelCopyTextureInfo {
                texture: self.textures[&id].color(),
                mip_level: 0,
                origin: wgpu::Origin3d { x: 0, y: 0, z: layer },
                aspect: wgpu::TextureAspect::All,
            }
        };
        let (a, b) = (side(), side());
        let size = wgpu::Extent3d {
            depth_or_array_layers: 1,
            ..a.texture.size()
        };
        assert_eq!((size.width, size.height), (b.texture.width(), b.texture.height()));
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_texture(a, b, size);
        self.queue.submit([encoder.finish()]);
    }

    fn read(&self, id: u32) -> (Vec<u8>, u32) {
        let texture = self.textures[&id].color();
        let (width, height) = (texture.width(), texture.height());
        let row = (width * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(row * height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let layout = wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(row),
            rows_per_image: None,
        };
        let to = wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout,
        };
        encoder.copy_texture_to_buffer(texture.as_image_copy(), to, texture.size());
        self.queue.submit([encoder.finish()]);
        let (done, wait) = mpsc::channel();
        buffer.map_async(wgpu::MapMode::Read, .., move |r| done.send(r).expect("someone waits"));
        (self.device.poll(wgpu::PollType::wait_indefinitely())).expect("the GPU finishes");
        wait.recv().expect("an answer").expect("the buffer maps");
        let mapped = buffer.get_mapped_range(..).expect("mapped");
        let rows = mapped.chunks(row as usize);
        (rows.flat_map(|r| &r[..width as usize * 4]).copied().collect(), width)
    }

    /// Whether the texture is as the CPU drew it.
    fn expect(&mut self, from: &mut Reader, out: Option<&Path>) -> bool {
        let (id, what, share, want) = (from.u32(), from.name(), from.f32(), from.bytes());
        let (drawn, width) = self.read(id);
        assert_eq!(drawn.len(), want.len());
        let pixels = drawn.chunks(4).zip(want.chunks(4));
        let worst = |(a, b): (&[u8], &[u8])| a.iter().zip(b).map(|(a, b)| a.abs_diff(*b)).max().unwrap_or(0);
        let past = pixels.clone().filter(|p| worst(*p) > 3).count() as f32 / (want.len() / 4) as f32;
        let mean = pixels.map(|p| f64::from(worst(p))).sum::<f64>() / (want.len() / 4) as f64;
        let good = past <= share && mean < 1.5;
        println!(
            "  {} {what}: {} draws, {:.2}% of pixels differ, by {mean:.2} of 255 over all",
            if good { "ok  " } else { "FAIL" },
            std::mem::take(&mut self.draws),
            past * 100.0,
        );
        if let Some(dir) = out {
            std::fs::create_dir_all(dir).expect("a folder for the pictures");
            for (which, pixels) in [("unity", &drawn), ("cpu", &want)] {
                let name: String = (what.chars().map(|c| if c.is_alphanumeric() { c } else { '-' })).collect();
                let file = std::fs::File::create(dir.join(format!("{name}-{which}.png"))).expect("a picture");
                let mut png = png::Encoder::new(file, width, want.len() as u32 / 4 / width);
                png.set_color(png::ColorType::Rgba);
                (png.write_header().and_then(|mut w| w.write_image_data(pixels))).expect("the picture is written");
            }
        }
        good
    }

    /// Whether one texel is the color it should be.
    fn expect_at(&self, from: &mut Reader) -> bool {
        let (id, what, x, y, want) = (from.u32(), from.name(), from.u32(), from.u32(), from.bytes());
        let (drawn, width) = self.read(id);
        let at = (y * width + x) as usize * 4;
        let good = drawn[at..at + 4].iter().zip(&want).all(|(a, b)| a.abs_diff(*b) <= 3);
        println!(
            "  {} {what}: {:?}, for {want:?}",
            if good { "ok  " } else { "FAIL" },
            &drawn[at..at + 4]
        );
        good
    }

    fn play(&mut self, mut from: Reader, out: Option<&Path>) -> bool {
        let mut good = true;
        loop {
            match from.u8() {
                0 => return good,
                1 => {
                    let id = from.u32();
                    let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                        label: None,
                        size: u64::from(from.u32().next_multiple_of(4)),
                        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                        mapped_at_creation: false,
                    });
                    let (index, raw) = (from.u32(), from.u8() == 1);
                    self.buffers.insert(id, Buffer { buffer, index, raw });
                }
                2 => {
                    let (id, at, mut data) = (from.u32(), from.u32(), from.bytes());
                    data.resize(data.len().next_multiple_of(4), 0);
                    self.queue.write_buffer(&self.buffers[&id].buffer, u64::from(at), &data);
                }
                3 => self.make_texture(&mut from),
                4 => {
                    let (id, data) = (from.u32(), from.bytes());
                    let t = self.textures[&id].color();
                    let layout = wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(t.width() * 4),
                        rows_per_image: None,
                    };
                    self.queue.write_texture(t.as_image_copy(), &data, layout, t.size());
                }
                5 => {
                    self.target = (from.u32(), from.u32());
                    self.viewport = None;
                    if from.u8() == 0 {
                        // What a target holds when nothing asked to keep it: anything.
                        let pink = wgpu::Color {
                            r: 1.0,
                            g: 0.0,
                            b: 1.0,
                            a: 1.0,
                        };
                        self.pass(Some(pink), Some(0.5), None, |_| {});
                    }
                }
                6 => {
                    let (depth, color, to) = (from.u8() == 1, from.u8() == 1, from.f32());
                    self.pass(
                        color.then_some(wgpu::Color::TRANSPARENT),
                        depth.then_some(to),
                        None,
                        |_| {},
                    );
                }
                7 => {
                    let name = from.name();
                    self.values.insert(name, from.bytes());
                }
                8 => {
                    let name = from.name();
                    self.buffers_bound.insert(name, from.u32());
                }
                9 => {
                    let name = from.name();
                    self.textures_bound.insert(name, (from.u32(), from.u8() == 1));
                }
                10 => self.draw(&mut from),
                11 => self.copy(&mut from),
                12 => {
                    let (samples, into) = (from.u32(), from.u32());
                    let kept = std::mem::replace(&mut self.target, (samples, 0));
                    self.pass(None, None, Some(into), |_| {});
                    self.target = kept;
                }
                13 => good &= self.expect(&mut from, out),
                14 => self.viewport = Some(std::array::from_fn(|_| from.f32())),
                15 => good &= self.expect_at(&mut from),
                op => panic!("no such thing to do: {op}"),
            }
        }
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

fn main() {
    let mut args = std::env::args_os().skip(1).map(PathBuf::from);
    let (Some(trace), Some(shaders)) = (args.next(), args.next()) else {
        panic!("ruin-unity-player trace folder-of-shaders [folder-for-pictures]");
    };
    let Some(mut player) = Player::new(&shaders) else {
        println!("  no GPU: nothing is checked");
        return;
    };
    let trace = Reader(std::fs::read(trace).expect("a trace").into_iter());
    if !player.play(trace, args.next().as_deref()) {
        std::process::exit(1);
    }
}
