use std::sync::Arc;

use ruin_wgpu::{block_on, wgpu};

#[derive(Clone)]
pub(super) struct Device {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub description: String,
    /// The adapter's fields for environment.txt, one per line: what the history keys a hardware setup by.
    pub environment: String,
    /// What the adapter's "GPU" time is, by its device type: `cpu-rasterizer` (lavapipe, WARP: CPU threads
    /// drawing), `discrete-gpu`, `integrated-gpu`, `virtual-gpu` or `gpu`. Charts keep each kind apart.
    pub gpu_kind: &'static str,
    /// Whether Ruin binds many pictures' textures at once on it, and draws them together.
    pub many_pictures: bool,
    /// With `--stages`, where the adapter can: timestamps around each frame's command buffer.
    timer: Option<Arc<Timer>>,
}

/// Two timestamps, before and after a frame's command buffer, resolved and copied where they can be read.
struct Timer {
    set: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    read: wgpu::Buffer,
    /// Nanoseconds per timestamp tick.
    period: f32,
}

impl Device {
    /// A device on the hardware or software adapter; with `timestamps`, one that times each frame's GPU work,
    /// if the adapter can. With `many_pictures`, it has what Ruin asks for to draw many pictures at once, as the device a
    /// Ruin window makes has, if the adapter and this version of Ruin can.
    pub fn new(software: bool, timestamps: bool, many_pictures: bool) -> Self {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            force_fallback_adapter: software,
            ..Default::default()
        }))
        .expect("requested adapter unavailable; --software --library ruin-cpu needs no graphics device");
        let info = adapter.get_info();
        assert_eq!(
            info.device_type == wgpu::DeviceType::Cpu,
            software,
            "adapter class does not match requested experiment: {info:?}"
        );
        let description = format!(
            "{} / {:?} / {:?} / {} / {}",
            info.name, info.backend, info.device_type, info.driver, info.driver_info
        );
        let environment = format!(
            "device: {}\ndevice type: {:?}\nbackend: {:?}\ndriver: {}\ndriver info: {}\nvendor id: {:#06x}\ndevice id: {:#06x}\n",
            info.name, info.device_type, info.backend, info.driver, info.driver_info, info.vendor, info.device
        );
        let gpu_kind = match info.device_type {
            wgpu::DeviceType::Cpu => "cpu-rasterizer",
            wgpu::DeviceType::DiscreteGpu => "discrete-gpu",
            wgpu::DeviceType::IntegratedGpu => "integrated-gpu",
            wgpu::DeviceType::VirtualGpu => "virtual-gpu",
            wgpu::DeviceType::Other => "gpu",
        };
        let timed = wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS;
        let timestamps = timestamps && adapter.features().contains(timed);
        let (pictures, limits) = pictures(&adapter, many_pictures);
        let timed = if timestamps { timed } else { wgpu::Features::empty() };
        let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("completed UI benchmark"),
            required_features: timed | pictures,
            required_limits: limits,
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
            memory_hints: wgpu::MemoryHints::MemoryUsage,
            trace: wgpu::Trace::Off,
        }))
        .expect("benchmark device");
        let timer = timestamps.then(|| {
            let buffer = |usage, label| {
                device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some(label),
                    size: 16,
                    usage,
                    mapped_at_creation: false,
                })
            };
            Arc::new(Timer {
                set: device.create_query_set(&wgpu::QuerySetDescriptor {
                    label: Some("frame timestamps"),
                    ty: wgpu::QueryType::Timestamp,
                    count: 2,
                }),
                resolve: buffer(
                    wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
                    "frame timestamps resolved",
                ),
                read: buffer(
                    wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                    "frame timestamps read",
                ),
                period: queue.get_timestamp_period(),
            })
        });
        Self {
            device,
            queue,
            description,
            environment,
            gpu_kind,
            many_pictures: !pictures.is_empty(),
            timer,
        }
    }

    /// Submits a frame's commands and waits for the GPU to finish them; with a timer, between two timestamps.
    pub fn finish(&self, encoder: wgpu::CommandEncoder) {
        match &self.timer {
            Some(t) => {
                let mut before = self.device.create_command_encoder(&Default::default());
                before.write_timestamp(&t.set, 0);
                let mut after = self.device.create_command_encoder(&Default::default());
                after.write_timestamp(&t.set, 1);
                after.resolve_query_set(&t.set, 0..2, &t.resolve, 0);
                after.copy_buffer_to_buffer(&t.resolve, 0, &t.read, 0, 16);
                self.queue.submit([before.finish(), encoder.finish(), after.finish()]);
            }
            None => {
                self.queue.submit([encoder.finish()]);
            }
        }
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("frame completion");
    }

    /// The GPU's time for the last frame submitted, in µs, when it's timed. Reads it back: call it outside the
    /// time measured.
    pub fn gpu_us(&self) -> Option<f64> {
        let t = self.timer.as_ref()?;
        let slice = t.read.slice(..);
        slice.map_async(wgpu::MapMode::Read, |r| r.expect("timestamp readback"));
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("timestamp readback");
        let ticks: [u64; 2] = {
            let data = slice.get_mapped_range().expect("mapped timestamps");
            bytemuck::pod_read_unaligned(&data[..16])
        };
        t.read.unmap();
        Some(ticks[1].saturating_sub(ticks[0]) as f64 * f64::from(t.period) / 1000.0)
    }
}

/// The features and limits to ask `adapter` for, with what Ruin draws many pictures at once by if `many`: no features when
/// the adapter or this version of Ruin can't.
fn pictures(adapter: &wgpu::Adapter, many: bool) -> (wgpu::Features, wgpu::Limits) {
    #[cfg(ruin_bindless)]
    {
        let arrays = wgpu::Features::TEXTURE_BINDING_ARRAY
            | wgpu::Features::SAMPLED_TEXTURE_AND_STORAGE_BUFFER_ARRAY_NON_UNIFORM_INDEXING;
        let limits = ruin_wgpu::wanted_limits(adapter);
        if many
            && ruin_wgpu::wanted_features(adapter).contains(arrays)
            && limits.max_binding_array_elements_per_shader_stage >= ruin::render::TEXTURES_AT_ONCE
        {
            return (arrays, limits);
        }
    }
    let _ = many;
    (
        wgpu::Features::empty(),
        wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
    )
}

pub(super) struct Target {
    pub gpu: Device,
    texture: Option<wgpu::Texture>,
}

impl Target {
    pub fn new(gpu: &Device) -> Self {
        Self {
            gpu: gpu.clone(),
            texture: None,
        }
    }

    pub fn view(&mut self, size: [u32; 2]) -> wgpu::TextureView {
        if self
            .texture
            .as_ref()
            .is_none_or(|t| t.width() != size[0] || t.height() != size[1])
        {
            self.texture = Some(self.gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("UI benchmark target"),
                size: wgpu::Extent3d {
                    width: size[0],
                    height: size[1],
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::COPY_SRC
                    | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            }));
        }
        self.texture.as_ref().unwrap().create_view(&Default::default())
    }

    pub fn capture(&self) -> ruin::Image {
        let texture = self.texture.as_ref().expect("a frame was drawn");
        let (width, height) = (texture.width(), texture.height());
        let stride = (width * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("UI benchmark capture"),
            size: u64::from(stride) * u64::from(height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(stride),
                    rows_per_image: Some(height),
                },
            },
            texture.size(),
        );
        self.gpu.finish(encoder);
        buffer
            .slice(..)
            .map_async(wgpu::MapMode::Read, |r| r.expect("readback mapping"));
        self.gpu
            .device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("readback completion");
        let data = buffer.slice(..).get_mapped_range().expect("mapped readback");
        let pixels = data
            .chunks_exact(stride as usize)
            .flat_map(|row| row[..width as usize * 4].iter().copied())
            .collect();
        ruin::Image { width, height, pixels }
    }
}
