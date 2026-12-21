//! Engine textures share the paint shader's image binding and sampling rules.
use super::*;

pub(crate) struct ExternalTexture {
    pub(crate) key: u64,
    /// The texture, when the renderer made it (a 3D view's, or an image's reference) rather than the host.
    pub(crate) owned: Option<wgpu::Texture>,
    pub(crate) view: wgpu::TextureView,
    pub(crate) bind: wgpu::BindGroup,
}

/// The label of the binding images keyed `key` draw with, and the debug group of their draws.
pub(crate) fn bind_label(key: u64) -> String {
    format!("ruin image texture {key:#x}")
}

/// Whether `texture` is one [`Renderer::set_texture`] binds: 2D, single-layer, single-sampled RGBA8 or BGRA8
/// unorm with `TEXTURE_BINDING` usage. Its size is checked against the images using it when it's bound.
pub fn check_texture(t: &wgpu::Texture) -> Result<(), &'static str> {
    if t.dimension() != wgpu::TextureDimension::D2
        || t.depth_or_array_layers() != 1
        || t.sample_count() != 1
        || !matches!(
            t.format(),
            wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Bgra8Unorm
        )
        || !t.usage().contains(wgpu::TextureUsages::TEXTURE_BINDING)
    {
        return Err("texture needs single-sample 2D RGBA8/BGRA8 unorm and TEXTURE_BINDING usage");
    }
    Ok(())
}

impl Renderer {
    /// Binds a host texture to an [`ruin::paint::image::Image::external`] key. `None` restores its CPU
    /// reference (transparent if absent). The renderer holds a texture handle until replaced or removed.
    /// Textures must be 2D, single-layer, single-sampled RGBA8/BGRA8 unorm with TEXTURE_BINDING usage and
    /// premultiplied, sRGB-encoded colors. Their dimensions must match every image using the key.
    /// Host writes must be submitted before Ruin samples it; do not sample the current render target.
    /// Changing its contents requires no document update or prepare. Rebinding works between renders too.
    /// For a resize, use a new key for the new source and texture, prepare the changed document, then remove
    /// the old key. This lets frames still in flight retain their original texture and dimensions.
    pub fn set_texture(
        &mut self,
        queue: &wgpu::Queue,
        key: u64,
        texture: Option<wgpu::Texture>,
    ) -> Result<(), &'static str> {
        if key == 0 {
            return Err("a texture key must be nonzero");
        }
        if let Some(t) = &texture {
            check_texture(t)?;
            if self.core.passes().iter().flat_map(|p| &p.items).any(|item| {
                matches!(item, PassItem::Image(image, _) if image.texture_key() == Some(key) && image.size() != (t.width(), t.height()))
            }) { return Err("texture dimensions do not match the image"); }
        }
        match texture {
            Some(t) => {
                self.textures.insert(key, t);
            }
            None => {
                self.textures.remove(&key);
            }
        }
        self.retire_external(|_, t| t.key != key);
        self.sync_external(&self.device.clone(), queue);
        Ok(())
    }

    pub(crate) fn sync_external(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        profiling::scope!("ruin host images");
        let images: std::collections::BTreeMap<_, _> = self
            .core
            .passes()
            .iter()
            .flat_map(|p| &p.items)
            .filter_map(|item| match item {
                PassItem::Image(image, _) => Some((image.id(), image.clone())),
                _ => None,
            })
            .collect();
        self.retire_external(|id, _| images.contains_key(&id));
        let mut encoder3d = None;
        for (id, image) in &images {
            if let Some(r) = crate::render::render3d_of(image) {
                self.views3d.keep(r.key());
            }
            if self.external.contains_key(id) {
                continue;
            }
            let id = *id;
            let key = image.texture_key().expect("external image");
            let (width, height) = image.size();
            // A host texture of another size (the image was resized before its new texture came) isn't bound:
            // the image shows its reference until a texture of its size is.
            let host = self
                .textures
                .get(&key)
                .filter(|t| (t.width(), t.height()) == (width, height));
            let view3d = crate::render::render3d_of(image)
                .filter(|_| !self.textures.contains_key(&key))
                .and_then(|r| Some((r, crate::render::frame3d_job(r)?)));
            let (texture, owned) = if let Some(texture) = host {
                (texture.clone(), false)
            } else if let Some((r, job)) = view3d.filter(|(_, job)| job.size == (width, height)) {
                // A 3D view: drawn here from the geometry kept for it, not uploaded from the CPU.
                let name = format!("3D view {key:#x} ({width}x{height})");
                // Timed with the next frame drawn, apart from its time (see GpuPass::View3d).
                if let Some(timer) = &mut self.timer {
                    timer.begin_frame(device);
                }
                let writes = (self.timer.as_ref()).and_then(|tm| tm.pass_writes(GpuPass::View3d, &name));
                let shared = self.shared.view3d.get_or_init(|| view3d::Shared3d::new(device, queue));
                let encoder = encoder3d.get_or_insert_with(|| {
                    device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("ruin 3D") })
                });
                let supported = self.shared.samples3d.load(std::sync::atomic::Ordering::Relaxed);
                let texture = self.views3d.draw(
                    device,
                    queue,
                    shared,
                    encoder,
                    (r.key(), &name, writes),
                    r,
                    &job,
                    supported,
                    &mut self.retired,
                );
                (texture, true)
            } else {
                let texture = device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("ruin external image reference"),
                    size: wgpu::Extent3d {
                        width,
                        height,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::Rgba8Unorm,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                    view_formats: &[],
                });
                queue.write_texture(
                    texture.as_image_copy(),
                    image.rgba(0),
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(width * 4),
                        rows_per_image: Some(height),
                    },
                    texture.size(),
                );
                (texture, true)
            };
            let view = texture.create_view(&wgpu::TextureViewDescriptor {
                mip_level_count: Some(1),
                ..Default::default()
            });
            let bind = self.paint_bind(device, &view, &bind_label(key));
            let owned = owned.then_some(texture);
            self.external.insert(id, ExternalTexture { key, owned, view, bind });
        }
        let drew = encoder3d.is_some();
        if let Some(encoder) = encoder3d {
            queue.submit([encoder.finish()]);
        }
        self.views3d.sweep(drew, &mut self.retired);
    }
}
