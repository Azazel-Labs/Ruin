use sprig_wgpu::{block_on, wgpu};

#[derive(Clone)]
pub(super) struct Device {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub description: String,
}

impl Device {
    pub fn new(software: bool) -> Self {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            force_fallback_adapter: software,
            ..Default::default()
        }))
        .expect("requested adapter unavailable; --software --library sprig-cpu needs no graphics device");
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
        let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("completed UI benchmark"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::downlevel_defaults().using_resolution(adapter.limits()),
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
            memory_hints: wgpu::MemoryHints::MemoryUsage,
            trace: wgpu::Trace::Off,
        }))
        .expect("benchmark device");
        Self {
            device,
            queue,
            description,
        }
    }

    pub fn finish(&self, encoder: wgpu::CommandEncoder) {
        self.queue.submit([encoder.finish()]);
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("frame completion");
    }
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

    pub fn capture(&self) -> sprig::Image {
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
        sprig::Image { width, height, pixels }
    }
}
