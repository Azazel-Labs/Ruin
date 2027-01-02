//! Pictures' textures: one for each picture too big for the image atlas, the host's own, and 3D views', all drawn from
//! beside the atlas, by the ids the core gives them ([`RenderCore::texture_writes`]).
use crate::Change;
use std::borrow::Cow;
use std::sync::Arc;

use super::*;
use ruin::paint::image::{Format, Image, Texels};

/// A picture to fill: its id, its host's key, the blocks it's made of, and the image with the mip level of it.
type Fill = (u32, Option<u64>, Option<Format>, Arc<Image>, u32);

/// Whether `texture` is one [`Renderer::set_texture`] binds: 2D, single-layer, single-sampled, with `TEXTURE_BINDING`
/// usage, and RGBA8, BGRA8, RGB10A2, RGBA16 float or BC1, 2, 3 or 7. Its size, and how the images using it say it's read,
/// are checked when it's bound.
pub fn check_texture(t: &wgpu::Texture) -> Result<(), &'static str> {
    if t.dimension() != wgpu::TextureDimension::D2
        || t.depth_or_array_layers() != 1
        || t.sample_count() != 1
        || linear(t.format()).is_none()
        || !t.usage().contains(wgpu::TextureUsages::TEXTURE_BINDING)
    {
        return Err(
            "texture needs a single-sample 2D RGBA8, BGRA8, RGB10A2, RGBA16 float or BC format and TEXTURE_BINDING usage",
        );
    }
    Ok(())
}

/// Whether what's read from a texture of `format` is linear light, for one [`Renderer::set_texture`] takes.
fn linear(format: wgpu::TextureFormat) -> Option<bool> {
    use wgpu::TextureFormat as F;
    match format.remove_srgb_suffix() {
        F::Rgba16Float => Some(true),
        F::Rgba8Unorm | F::Bgra8Unorm | F::Rgb10a2Unorm => Some(is_srgb(format)),
        F::Bc1RgbaUnorm | F::Bc2RgbaUnorm | F::Bc3RgbaUnorm | F::Bc7RgbaUnorm => Some(is_srgb(format)),
        _ => None,
    }
}

/// An image that draws host texture `texture`, once it's given to [`Renderer::set_texture`] for `key`: with its size and
/// mip levels, and its colors taken as linear light when its format says so (an sRGB one, or a float) and as multiplied
/// by their alpha. [`Image::with_texels`] says otherwise, or that it's opaque.
pub fn texture_image(texture: &wgpu::Texture, key: u64) -> Result<Image, &'static str> {
    check_texture(texture)?;
    let image = Image::external(texture.width(), texture.height(), key).map_err(|_| "no such key or size")?;
    Ok(image.with_texels(Texels {
        levels: texture.mip_level_count(),
        linear: linear(texture.format()) == Some(true),
        ..Texels::default()
    }))
}

/// Whether `image`, a host texture's, says of `t` what it is: its size, no more levels than it has, and what its colors
/// are.
fn suits(image: &Image, t: &wgpu::Texture) -> bool {
    image.size() == (t.width(), t.height())
        && image.levels() <= t.mip_level_count()
        && linear(t.format()) == Some(image.texels().linear)
}

/// Level `level` of the reference of a host texture's image, as the texture it stands in for would hold it
/// ([`Image::with_texels`]), and the format to write it to.
fn reference(image: &Image, level: u32) -> (Cow<'_, [u8]>, wgpu::TextureFormat) {
    let (t, mut px) = (image.texels(), image.pixels(level));
    if t.linear || t.straight {
        for p in px.to_mut().as_chunks_mut::<4>().0 {
            let a = f32::from(p[3]) / 255.0;
            for c in &mut p[..3] {
                let straight = (f32::from(*c) / 255.0 / a.max(1e-6)).min(1.0);
                let held = match t.straight {
                    true => straight,
                    // Multiplied in linear light, which the GPU gives back from the sRGB format.
                    false => {
                        let light = Blend::Linear.ink([straight, 0.0, 0.0, 1.0])[0] * a;
                        if light <= 0.003_130_8 {
                            12.92 * light
                        } else {
                            1.055 * light.powf(1.0 / 2.4) - 0.055
                        }
                    }
                };
                *c = (held * 255.0 + 0.5) as u8;
            }
        }
    }
    let format = match t.linear {
        true => wgpu::TextureFormat::Rgba8UnormSrgb,
        false => wgpu::TextureFormat::Rgba8Unorm,
    };
    (px, format)
}

/// The format of a texture of `f`'s blocks, their colors as they are.
fn block_format(f: Format) -> wgpu::TextureFormat {
    match f {
        Format::Bc1 | Format::Bc1Opaque => wgpu::TextureFormat::Bc1RgbaUnorm,
        Format::Bc2 => wgpu::TextureFormat::Bc2RgbaUnorm,
        Format::Bc3 => wgpu::TextureFormat::Bc3RgbaUnorm,
        Format::Bc4 => wgpu::TextureFormat::Bc4RUnorm,
        Format::Bc5 => wgpu::TextureFormat::Bc5RgUnorm,
        Format::Bc6h => wgpu::TextureFormat::Bc6hRgbUfloat,
        Format::Bc7 => wgpu::TextureFormat::Bc7RgbaUnorm,
    }
}

impl Renderer {
    /// Binds a host texture to an [`ruin::paint::image::Image::external`] key. `None` restores its CPU
    /// reference (transparent if absent). The renderer holds a texture handle until replaced or removed.
    /// Textures must be ones [`check_texture`] takes, and what every image using the key says they are: its size, its mip
    /// levels, and linear light or not ([`Image::with_texels`]). [`texture_image`] makes the image that does.
    /// Host writes must be submitted before Ruin samples it; do not sample the current render target.
    /// Changing its contents requires no document update or prepare. Rebinding works between renders too.
    /// For a resize, use a new key for the new source and texture, prepare the changed document, then remove
    /// the old key. This lets frames still in flight retain their original texture and dimensions.
    pub fn set_texture(
        &mut self,
        queue: &wgpu::Queue,
        key: u64,
        texture: Option<wgpu::Texture>,
    ) -> Change<&'static str> {
        if key == 0 {
            return Change::Failed("a texture key must be nonzero");
        }
        if let Some(t) = &texture {
            if let Err(why) = check_texture(t) {
                return Change::Failed(why);
            }
            let mut images = (self.core.textures())
                .filter(|p| p.key == Some(key))
                .filter_map(|p| p.image);
            if images.any(|image| !suits(image, t)) {
                return Change::Failed(
                    "the texture's size, mip levels or linear light aren't the image's: see texture_image",
                );
            }
        }
        let change = Change::when(texture.is_some() || self.textures.contains_key(&key));
        match texture {
            Some(t) => {
                self.textures.insert(key, t);
            }
            None => {
                self.textures.remove(&key);
            }
        }
        self.refill(queue, key);
        change
    }

    /// Has what draws from the texture whose key is `key`, a host's or a 3D view's, draw from the one it is now.
    pub(crate) fn refill(&mut self, queue: &wgpu::Queue, key: u64) {
        let again = (self.core.textures())
            .filter(|p| p.key == Some(key))
            .filter_map(|p| Some((p.id, p.key, None, p.image?.clone(), p.level)))
            .collect();
        self.fill_pictures(&self.device.clone(), queue, again);
    }

    /// Brings the pictures' textures up to the core's: lets go of those nothing draws any more, and makes and fills
    /// the new ones.
    pub(crate) fn sync_pictures(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        for id in self.core.texture_drops() {
            if let Some(t) = self.pictures.remove(&self.core, *id) {
                self.retired.texture(t);
            }
        }
        let fills: Vec<Fill> = (self.core.texture_writes())
            .map(|w| (w.id, w.key, w.format, w.image.clone(), w.level))
            .collect();
        if !fills.is_empty() || !self.core.texture_drops().is_empty() {
            self.fill_pictures(device, queue, fills);
        }
    }

    /// Makes each of `fills` the texture its picture draws from: the host's, a 3D view drawn here, or its pixels.
    fn fill_pictures(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, fills: Vec<Fill>) {
        profiling::scope!("ruin pictures");
        // The host's own textures are drawn from as they are, even for a 3D view.
        let mine = (fills.iter())
            .filter(|(_, key, ..)| key.is_none_or(|key| !self.textures.contains_key(&key)))
            .map(|(id, key, format, image, level)| {
                let (width, height) = image.level_size(*level);
                crate::render::TextureWrite {
                    id: *id,
                    width,
                    height,
                    format: *format,
                    // Only 3D views are looked for here, which have none.
                    light: false,
                    key: *key,
                    image,
                    level: *level,
                }
            });
        let (mut encoder3d, mut drew) = (None, false);
        self.views3d.update(
            (device, queue),
            &self.shared.view3d,
            &self.core,
            mine,
            &mut encoder3d,
            &mut self.retired,
        );
        for (id, key, format, image, level) in fills {
            let (width, height) = image.level_size(level);
            // A host texture of another size (the image was resized before its new texture came) isn't bound:
            // the image shows its reference until a texture of its size is.
            let given = key.and_then(|key| self.textures.get(&key));
            let host = given.filter(|t| suits(&image, t));
            let pass = self.views3d.pass(id);
            // Of the one level it has when it's this renderer's own.
            let view_of = |texture: &wgpu::Texture, level| {
                texture.create_view(&wgpu::TextureViewDescriptor {
                    base_mip_level: level,
                    mip_level_count: Some(1),
                    ..Default::default()
                })
            };
            let (view, owned) = if let Some(texture) = host {
                (view_of(texture, level), None)
            } else if let Some(pass) = pass.as_ref().filter(|p| self.views3d.in_scene(p.key)) {
                // One over a game's scene, drawn each time the page is, once the scene's depth is ([`ViewDepth`]).
                let shared = (self.shared.view3d).get_or_init(|| view3d::Shared3d::new(device));
                let texture = view3d::Views3d::texture(device, pass, &mut self.retired);
                self.views3d
                    .keep((device, queue), shared, pass, &texture, &mut self.retired);
                (view_of(&texture, 0), Some(texture))
            } else if let Some(pass) = pass {
                // A 3D view: drawn here from the geometry kept for it, not uploaded from the CPU.
                let name = format!("3D view {:#x} ({width}x{height})", key.unwrap_or_default());
                // Timed with the next frame drawn, apart from its time (see GpuPass::View3d).
                if let Some(timer) = &mut self.timer {
                    timer.begin_frame(device);
                }
                let writes = (self.timer.as_ref()).and_then(|tm| tm.pass_writes(GpuPass::View3d, &name));
                let shared = (self.shared.view3d).get_or_init(|| view3d::Shared3d::new(device));
                let encoder = encoder3d.get_or_insert_with(|| view3d::encoder3d(device));
                let supported = self.shared.samples3d.load(std::sync::atomic::Ordering::Relaxed);
                let texture = view3d::Views3d::texture(device, &pass, &mut self.retired);
                let view = view_of(&texture, 0);
                self.views3d
                    .draw((device, shared), encoder, &pass, &view, (&name, writes), supported);
                drew = true;
                (view, Some(texture))
            } else {
                // One brighter than white keeps its light, when this renderer draws it.
                let halves = key.is_none() && format.is_none() && self.is_hdr();
                let light = halves.then(|| image.light(level)).flatten();
                // Whole blocks, for a picture made of them.
                let (size, texel, row, rows) = match format {
                    _ if light.is_some() => ((width, height), wgpu::TextureFormat::Rgba16Float, width * 8, height),
                    Some(f) => (
                        (width.next_multiple_of(4), height.next_multiple_of(4)),
                        block_format(f),
                        width.div_ceil(4) * f.block_bytes() as u32,
                        height.div_ceil(4),
                    ),
                    None => ((width, height), wgpu::TextureFormat::Rgba8Unorm, width * 4, height),
                };
                // A host's image whose texture isn't there is read as it says that one is, so it's written so.
                let (bytes, texel) = match format {
                    _ if light.is_some() => (light.unwrap_or_default(), texel),
                    Some(_) => (image.blocks_at(level).unwrap_or_default().into(), texel),
                    None if key.is_some() => reference(&image, level),
                    None => (image.pixels(level), texel),
                };
                let desc = texture_desc(
                    "ruin picture",
                    size,
                    texel,
                    wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                );
                let texture = self.retired.picture_texture(device, &desc);
                queue.write_texture(
                    texture.as_image_copy(),
                    &bytes,
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(row),
                        rows_per_image: Some(rows),
                    },
                    texture.size(),
                );
                (view_of(&texture, 0), Some(texture))
            };
            let (binding, core) = (&self.shared.pictures, &self.core);
            let was = self.pictures.insert(device, binding, core, (id, key), (owned, view));
            if let Some(t) = was {
                self.retired.texture(t);
            }
        }
        self.pictures.bind_pages(device, &self.shared.pictures);
        if let Some(encoder) = encoder3d {
            queue.submit([encoder.finish()]);
        }
        self.views3d.finish(drew, &mut self.retired);
    }

    /// Brings the image atlas up to the core's, once something draws an icon: one replaced starts empty, and the core
    /// sends every icon drawn again. Returns whether it was replaced.
    pub(crate) fn sync_image_atlas(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) -> bool {
        let size = self.core.image_atlas_size();
        let writes = self.core.image_writes().next().is_some();
        let empty = self.core.image_stats().atlas_bytes == 0;
        let replace = match &self.images {
            Some(t) => t.size != size || empty,
            None => writes,
        };
        if replace {
            let new = writes.then(|| AtlasTexture::images(device, size));
            if let Some(old) = std::mem::replace(&mut self.images, new) {
                self.retired.texture(old.texture);
            }
        }
        if let Some(images) = &self.images {
            for w in self.core.image_writes() {
                queue.write_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: &images.texture,
                        mip_level: 0,
                        origin: wgpu::Origin3d { x: w.x, y: w.y, z: 0 },
                        aspect: wgpu::TextureAspect::All,
                    },
                    w.pixels,
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(w.width * 4),
                        rows_per_image: Some(w.height),
                    },
                    wgpu::Extent3d {
                        width: w.width,
                        height: w.height,
                        depth_or_array_layers: 1,
                    },
                );
            }
        }
        replace
    }
}
