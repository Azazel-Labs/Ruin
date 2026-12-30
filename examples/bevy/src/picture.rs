//! Bevy's images as pictures on a page: a camera's render target, a video, any 2D image. The page draws from the image's
//! texture as it is, never a copy, so what changes in it shows without the page being laid out again.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use bevy::prelude::*;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use ruin::Document;
use ruin::image::Texels;

/// A Bevy image for [`crate::RuinPage::set_image`]: a `Handle<Image>`, or one with more said about it.
#[derive(Clone, Debug)]
pub struct PageImage {
    pub image: Handle<Image>,
    /// Whether the alpha of a render target counts, its colors multiplied by it as a camera with a see-through clear color
    /// leaves them. An image that nothing is drawn into has the alpha it was loaded with, whatever this says.
    pub transparent: bool,
}

impl From<Handle<Image>> for PageImage {
    fn from(image: Handle<Image>) -> PageImage {
        PageImage {
            image,
            transparent: false,
        }
    }
}

/// What a texture is, as the page is told.
type Shape = (UVec2, Texels);

/// The images a game gave a page.
#[derive(Default)]
pub(crate) struct Pictures {
    given: Vec<Given>,
    /// Those taken back, which the document isn't told of yet.
    gone: Vec<String>,
    /// The document that was told of them.
    generation: u64,
}

struct Given {
    src: String,
    from: PageImage,
    /// What the page's image was made for, and its key, a new one for each shape.
    told: Option<(Shape, u64)>,
}

/// An image a page may draw from, for the renderer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bound {
    pub key: u64,
    pub image: AssetId<Image>,
    /// The GPU draws into it, so it may be another picture each frame.
    pub live: bool,
}

/// Whether a texture of `usage` is one the GPU writes to.
fn live(usage: TextureUsages) -> bool {
    usage.intersects(TextureUsages::RENDER_ATTACHMENT | TextureUsages::STORAGE_BINDING)
}

fn shape(image: &Image, transparent: bool) -> Shape {
    let t = &image.texture_descriptor;
    let drawn = live(t.usage);
    let texels = Texels {
        levels: t.mip_level_count,
        linear: t.format.is_srgb() || t.format == TextureFormat::Rgba16Float,
        straight: !drawn,
        opaque: drawn && !transparent,
    };
    (UVec2::new(t.size.width, t.size.height), texels)
}

impl Pictures {
    pub fn set(&mut self, src: &str, from: PageImage) {
        self.gone.retain(|s| s != src);
        self.given.retain(|g| g.src != src);
        self.given.push(Given {
            src: src.to_string(),
            from,
            told: None,
        });
    }

    pub fn remove(&mut self, src: &str) {
        let had = self.given.len();
        self.given.retain(|g| g.src != src);
        if self.given.len() < had {
            self.gone.push(src.to_string());
        }
    }

    /// Tells `doc`, the page's document of number `generation`, of the images that are new, gone or another size.
    pub fn tell(&mut self, doc: &mut Document, generation: u64, images: Option<&Assets<Image>>) {
        static KEYS: AtomicU64 = AtomicU64::new(1);
        for src in self.gone.drain(..) {
            doc.remove_image(&src);
        }
        let anew = std::mem::replace(&mut self.generation, generation) != generation;
        for g in &mut self.given {
            let Some(image) = images.and_then(|i| i.get(&g.from.image)) else {
                continue;
            };
            let shape = shape(image, g.from.transparent);
            if !anew && g.told.is_some_and(|(told, _)| told == shape) {
                continue;
            }
            let key = KEYS.fetch_add(1, Ordering::Relaxed);
            g.told = Some((shape, key));
            match ruin::image::Image::external(shape.0.x, shape.0.y, key) {
                Ok(image) => _ = doc.set_image(&g.src, Arc::new(image.with_texels(shape.1))),
                Err(e) => error!("The image for {} can't be on a page: {e}", g.src),
            }
        }
    }

    /// Lists them in `out` for the renderer.
    pub fn list(&self, images: Option<&Assets<Image>>, out: &mut Vec<Bound>) {
        out.clear();
        out.extend(self.given.iter().filter_map(|g| {
            Some(Bound {
                key: g.told?.1,
                image: g.from.image.id(),
                live: live(images?.get(&g.from.image)?.texture_descriptor.usage),
            })
        }));
    }
}
