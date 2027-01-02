//! Pictures the GPU reads as they are: block-compressed ones stay compressed, and an engine's texture is drawn from
//! whatever its format, and from the mip level that suits its size. Each draws what the CPU does with plain pixels.

use std::sync::Arc;

use ruin::document::{Document, Viewport};
use ruin::gpu::{texture_image, wgpu};
use ruin::image::{Alpha, Format, Image, Texels};

use crate::common::*;

const VIEW: Viewport = Viewport {
    width: 420.0,
    height: 300.0,
    auto_height: false,
};

/// A picture everywhere one can be: an `img` that crops it, with round corners, a repeated background, a mask, and
/// through a filter and a fade; at its size, shrunk to each mip level, and as an icon.
fn page() -> Document {
    Document::from_html(
        "formats.html",
        "<style>
        body { margin: 0; background: #283040 }
        div, img { position: absolute }
        #whole { left: 4px; top: 4px; width: 64px; height: 48px }
        #big { left: 80px; top: 4px; width: 150px; height: 90px; object-fit: cover; border-radius: 14px }
        #half { left: 240px; top: 4px; width: 32px; height: 24px }
        #icon { left: 280px; top: 4px; width: 16px; height: 12px }
        #tiled { left: 4px; top: 110px; width: 150px; height: 70px; background: url(pic) 5px 3px / 40px 30px }
        #mask { left: 170px; top: 110px; width: 64px; height: 48px; background: #ffcc33; mask-image: url(pic) }
        #filter { left: 250px; top: 110px; width: 64px; height: 48px; filter: grayscale(1) blur(2px) }
        #fade { left: 330px; top: 110px; width: 64px; height: 48px; opacity: 0.5; transform: rotate(8deg) }
        </style><body><img id='whole' src='pic'><img id='big' src='pic'><img id='half' src='pic'><img id='icon' src='pic'>
        <div id='tiled'></div><div id='mask'></div><img id='filter' src='pic'><img id='fade' src='pic'></body>",
    )
}

/// Bytes that look random, the same each time.
fn noise(n: usize, mut seed: u32) -> Vec<u8> {
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 24) as u8
    };
    (0..n).map(|_| next()).collect()
}

/// A 64 by 48 picture of `format`, with `levels` mip levels of blocks.
fn blocks(format: Format, levels: u32, premultiplied: bool) -> Image {
    let level = |l: u32| {
        let mut bytes = noise(format.level_bytes(64 >> l, 48 >> l), 7 + l);
        if format == Format::Bc7 {
            // Mode 6, which has one pair of colors with alpha.
            for block in bytes.chunks_mut(16) {
                block[0] = block[0] & 0x80 | 0x40;
            }
        }
        bytes
    };
    Image::from_blocks(
        64,
        48,
        format,
        (0..levels).map(level).collect(),
        Alpha::when(premultiplied),
    )
    .unwrap()
}

#[test]
fn block_compressed_pictures_stay_compressed_and_draw_what_decoding_them_does() {
    let Some(mut gpu) = gpu() else { return };
    let reads = (gpu.device.features()).contains(wgpu::Features::TEXTURE_COMPRESSION_BC);
    for format in [
        Format::Bc1,
        Format::Bc1Opaque,
        Format::Bc2,
        Format::Bc3,
        Format::Bc4,
        Format::Bc5,
        Format::Bc6h,
        Format::Bc7,
    ] {
        let mut doc = page();
        // Down to 16 by 12, which the icon is drawn from.
        doc.set_image("pic", Arc::new(blocks(format, 3, false)));
        // GPUs blend a block's colors with a little more precision than eight bits, or a little less.
        let frame = doc.frame(VIEW);
        let cpu = doc.render(&frame, 1.0);
        let list = frame.display_list.scaled(1.0);
        let drawn = (gpu.renderer).render_image(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        check_within(&format!("{format:?}"), &cpu, &drawn, 1.0, 0.02, Some(1.0));
        let stats = gpu.renderer.image_stats();
        let whole = |l: u32| format.level_bytes(64 >> l, 48 >> l) as u64;
        if reads {
            assert_eq!(stats.atlas_bytes, 0, "{format:?}: none shares the image atlas");
            assert!(stats.bytes <= whole(0) + whole(1) + whole(2), "{format:?}: {stats:?}");
        }
    }
}

#[test]
fn a_block_compressed_picture_without_small_mips_is_decoded_to_be_drawn_small() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = page();
    doc.set_image("pic", Arc::new(blocks(Format::Bc3, 1, true)));
    let frame = doc.frame(VIEW);
    let cpu = doc.render(&frame, 1.0);
    let list = frame.display_list.scaled(1.0);
    let drawn = (gpu.renderer).render_image(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    check_within("one level", &cpu, &drawn, 1.0, 0.02, Some(1.0));
}

/// Half-precision float `v`, from 0 to 1.
fn half(v: f32) -> [u8; 2] {
    let bits = v.to_bits();
    let exponent = (bits >> 23 & 0xff) as i32 - 127;
    let h = match exponent {
        -14.. => ((exponent + 15) as u32) << 10 | (bits >> 13 & 0x3ff),
        _ => (v * 16_777_216.0) as u32,
    };
    (h as u16).to_le_bytes()
}

fn light(v: f32) -> f32 {
    match v <= 0.04045 {
        true => v / 12.92,
        false => ((v + 0.055) / 1.055).powf(2.4),
    }
}

/// How an engine's texture holds a picture.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Holds {
    Plain,
    Bgra,
    Srgb,
    Float,
    Straight,
    /// Opaque, with an alpha that means nothing.
    Opaque,
}

#[test]
fn an_engines_texture_of_any_format_draws_from_the_mip_that_suits_it() {
    let Some(mut gpu) = gpu() else { return };
    let all = [
        Holds::Plain,
        Holds::Bgra,
        Holds::Srgb,
        Holds::Float,
        Holds::Straight,
        Holds::Opaque,
    ];
    // A key each: one's texture can't change its format while a page draws from it.
    for (key, holds) in (9..).zip(all) {
        // sRGB formats are of opaque pictures here: what's half see-through in linear light is the float's test.
        let see_through = !matches!(holds, Holds::Opaque | Holds::Srgb);
        let mut pixels = Vec::new();
        for y in 0..48u32 {
            for x in 0..64u32 {
                let alpha = if see_through { 255 - (x * 2) as u8 } else { 255 };
                pixels.extend_from_slice(&[(x * 4) as u8, (y * 5) as u8, 90, alpha]);
            }
        }
        let plain = Arc::new(Image::from_rgba8(64, 48, pixels).unwrap());
        let format = match holds {
            Holds::Plain | Holds::Straight | Holds::Opaque => wgpu::TextureFormat::Rgba8Unorm,
            Holds::Bgra => wgpu::TextureFormat::Bgra8Unorm,
            Holds::Srgb => wgpu::TextureFormat::Rgba8UnormSrgb,
            Holds::Float => wgpu::TextureFormat::Rgba16Float,
        };
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("engine texture"),
            size: wgpu::Extent3d {
                width: 64,
                height: 48,
                depth_or_array_layers: 1,
            },
            mip_level_count: 3,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        for level in 0..3 {
            let (w, h) = plain.level_size(level);
            let mut bytes = Vec::new();
            for p in plain.rgba(level).as_chunks::<4>().0 {
                let a = f32::from(p[3]) / 255.0;
                let straight = |c: u8| (f32::from(c) / 255.0 / a).min(1.0);
                match holds {
                    Holds::Plain | Holds::Srgb => bytes.extend_from_slice(p),
                    Holds::Bgra => bytes.extend_from_slice(&[p[2], p[1], p[0], p[3]]),
                    Holds::Float => {
                        for c in &p[..3] {
                            bytes.extend_from_slice(&half(light(straight(*c)) * a));
                        }
                        bytes.extend_from_slice(&half(a));
                    }
                    Holds::Straight => {
                        bytes.extend(p[..3].iter().map(|&c| (straight(c) * 255.0).round() as u8));
                        bytes.push(p[3]);
                    }
                    Holds::Opaque => bytes.extend_from_slice(&[p[0], p[1], p[2], 13]),
                }
            }
            gpu.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    mip_level: level,
                    ..texture.as_image_copy()
                },
                &bytes,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bytes.len() as u32 / h),
                    rows_per_image: Some(h),
                },
                wgpu::Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                },
            );
        }
        let engine = texture_image(&texture, key).unwrap();
        let says = engine.texels();
        assert_eq!(
            (says.levels, says.linear),
            (3, matches!(holds, Holds::Srgb | Holds::Float))
        );
        let engine = engine.with_texels(Texels {
            straight: holds == Holds::Straight,
            opaque: holds == Holds::Opaque,
            ..says
        });
        gpu.renderer.set_texture(&gpu.queue, key, Some(texture)).unwrap();
        // The CPU draws the plain picture, and the GPU the engine's texture.
        let mut doc = page();
        doc.set_image("pic", plain);
        let frame = doc.frame(VIEW);
        let cpu = doc.render(&frame, 1.0);
        doc.set_image("pic", Arc::new(engine));
        let list = doc.frame(VIEW).display_list.scaled(1.0);
        let drawn = (gpu.renderer).render_image(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        check(&format!("{holds:?}"), &cpu, &drawn, 1.0);
        let stats = gpu.renderer.image_stats();
        assert_eq!((stats.textures, stats.atlas_bytes), (0, 0), "{holds:?}: nothing copied");
    }
}

#[test]
fn an_engine_texture_that_is_not_what_its_image_says_is_turned_away() {
    let Some(mut gpu) = gpu() else { return };
    let texture = |format, levels| {
        gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("engine texture"),
            size: wgpu::Extent3d {
                width: 64,
                height: 48,
                depth_or_array_layers: 1,
            },
            mip_level_count: levels,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    };
    let srgb = texture(wgpu::TextureFormat::Rgba8UnormSrgb, 1);
    let plain = texture(wgpu::TextureFormat::Rgba8Unorm, 1);
    let depth = texture(wgpu::TextureFormat::R8Unorm, 1);
    let mut doc = page();
    doc.set_image("pic", Arc::new(texture_image(&srgb, 9).unwrap()));
    let list = doc.frame(VIEW).display_list.scaled(1.0);
    (gpu.renderer).prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    assert!(gpu.renderer.set_texture(&gpu.queue, 9, Some(plain)).failed());
    assert!(gpu.renderer.set_texture(&gpu.queue, 9, Some(depth)).failed());
    assert!(gpu.renderer.set_texture(&gpu.queue, 9, Some(srgb)).changed());
}
