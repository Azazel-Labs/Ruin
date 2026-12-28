//! The images that floats' `shape-outside` names: lines go around what's opaque of them.

use std::sync::{Arc, PoisonError, RwLock};

use super::*;
use crate::layout::{ImageRows, OpaqueRows};
use crate::style::values::{BgImage, Color, LengthCtx};

/// The document's loaded images, as [`Media`] finds them by their addresses: layout reads them where paint does. The
/// document's own layout and those of fresh frames beside it share one.
#[derive(Default)]
pub(crate) struct ShapeImages(RwLock<Media>);

impl std::fmt::Debug for ShapeImages {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ShapeImages")
    }
}

impl ShapeImages {
    /// Takes in what `media` now has at `src`.
    pub(crate) fn follow(&self, media: &Media, src: &str) {
        let mut own = self.0.write().unwrap_or_else(PoisonError::into_inner);
        match media.sources.get(src) {
            Some(image) => drop(own.sources.insert(src.to_string(), Arc::clone(image))),
            None => drop(own.sources.remove(src)),
        }
        match media.pictures.get(src) {
            Some(picture) => drop(own.pictures.insert(src.to_string(), Arc::clone(picture))),
            None => drop(own.pictures.remove(src)),
        }
    }
}

impl OpaqueRows for ShapeImages {
    fn rows(
        &self,
        image: &BgImage,
        size: [f32; 2],
        current: Color,
        ctx: &LengthCtx,
        threshold: f32,
    ) -> Option<ImageRows> {
        match image {
            BgImage::Gradient(g) => crate::paint::gradient_rows(g, size, current, ctx, threshold),
            image => {
                let (src, _) = image.picture()?;
                let sprite = (self.0.read().unwrap_or_else(PoisonError::into_inner)).upright_sprite(src)?;
                crate::paint::sprite_rows(&sprite, size, threshold)
            }
        }
    }
}
