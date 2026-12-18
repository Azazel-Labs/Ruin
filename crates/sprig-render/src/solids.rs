//! A 3D view's solids drawn on the GPU: the image [`sprig_paint::view3d::solids::Solids::cmd`] draws is an
//! external texture that a backend renders with [`SOLIDS_SHADER`] rather than uploading the pixels the CPU would
//! draw for it. [`solids_job`] gives what that draw needs; a backend that doesn't draw solids uploads the
//! image's pixels ([`sprig_paint::sprig_image::Image::rgba`]), which are the same to rounding.
//!
//! The draw: clear the texture to transparent and a depth target its size to 1 (far), then draw one quad an
//! instance (4 vertices, a triangle strip) with a depth test that keeps the lesser depth, writing color
//! unblended. The texture and depth target are the image's size; the texture is RGBA8 unorm, as an external
//! texture is.

use sprig_paint::sprig_image::Image;
use sprig_paint::view3d::solids::{Block, Solids};

/// The shader that draws solids: entry points `vs` and `fs`, its uniforms at group 0 binding 0.
pub const SOLIDS_SHADER: &str = include_str!("solids.wgsl");

/// The bytes of [`SOLIDS_SHADER`]'s uniforms.
pub const SOLIDS_UNIFORMS_SIZE: u64 = 48;

/// The bytes of a solid's instance: eight `Float32x4` attributes at locations 0 to 7.
pub const SOLID_STRIDE: u64 = 128;

/// The floats of a solid's instance.
const FLOATS: usize = 32;

/// What drawing a view's solids into its image's texture takes.
#[derive(Clone, Debug, PartialEq)]
pub struct SolidsJob {
    /// The texture's size, the image's.
    pub size: (u32, u32),
    /// The uniforms: [`SOLIDS_UNIFORMS_SIZE`] bytes as floats.
    pub uniforms: [f32; 12],
    /// The instances, [`SOLID_STRIDE`] bytes each as floats.
    pub instances: Vec<f32>,
}

impl SolidsJob {
    /// How many solids it draws.
    pub fn count(&self) -> u32 {
        (self.instances.len() / FLOATS) as u32
    }
}

/// What drawing `image`'s solids takes, for an image a 3D view's solids drew.
pub fn solids_job(image: &Image) -> Option<SolidsJob> {
    let solids = Solids::of(image)?;
    let size = image.size();
    let (corner, texel) = solids.texels();
    let uniforms = [
        corner[0],
        corner[1],
        texel[0],
        texel[1],
        solids.center[0],
        solids.center[1],
        size.0 as f32,
        size.1 as f32,
        solids.focal,
        0.0,
        0.0,
        0.0,
    ];
    let mut instances = Vec::with_capacity(solids.items.len() * FLOATS);
    for s in &solids.items {
        let [a, b] = s.ends;
        instances.extend_from_slice(&[a[0], a[1], a[2], s.radius, b[0], b[1], b[2], s.outline]);
        instances.extend_from_slice(&s.color);
        instances.extend_from_slice(&s.outline_color);
        // A block's light's w is 1, and its half sides follow (the first's w its taper); a round solid's are 0.
        let block = s.block.unwrap_or(Block {
            axes: [[0.0; 3]; 3],
            taper: 0.0,
        });
        let kind = if s.block.is_some() { 1.0 } else { 0.0 };
        instances.extend_from_slice(&[s.light[0], s.light[1], s.light[2], kind]);
        for (k, e) in block.axes.iter().enumerate() {
            let w = if k == 0 { block.taper } else { 0.0 };
            instances.extend_from_slice(&[e[0], e[1], e[2], w]);
        }
    }
    Some(SolidsJob {
        size,
        uniforms,
        instances,
    })
}
