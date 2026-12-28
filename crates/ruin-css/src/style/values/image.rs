//! Images: gradients, files by their address, and `image-set()`s, which have one for each density of screen.
use super::Gradient;
use std::sync::Arc;

/// One `background-image` layer: a gradient, or an image by its address.
#[derive(Clone, Debug, PartialEq)]
pub enum BgImage {
    Gradient(Gradient),
    /// The image a `url()` names, which a document loads by that name as it loads an `img`'s `src`. One that
    /// isn't loaded draws nothing.
    Url(Arc<str>),
    /// An `image-set()`. A computed style has one only of the picture picked from it, where that's of a density other
    /// than 1, or of none, where no picture can be shown ([`BgImage::picked`]).
    Set(Arc<[ImageOption]>),
}

/// One of the images an `image-set()` picks from.
#[derive(Clone, Debug, PartialEq)]
pub struct ImageOption {
    /// A gradient or a file, never another set.
    pub image: BgImage,
    /// The screen it's for, in output pixels per CSS pixel, which it has as many of its own pixels for. 0 for one that
    /// is never drawn.
    pub density: f32,
    /// Whether it's of a type Ruin reads, or doesn't say its type.
    pub readable: bool,
}

impl ImageOption {
    /// The densities an option keeps, past any screen's: a picture drawn at another would have no size, or no end.
    const DENSITIES: (f32, f32) = (1e-4, 1e4);

    /// `image` for a screen of `density`, which draws nothing where it's 0 or less.
    pub fn new(image: BgImage, density: f32, readable: bool) -> Self {
        let (least, most) = Self::DENSITIES;
        Self {
            image,
            density: if density > 0.0 { density.clamp(least, most) } else { 0.0 },
            readable,
        }
    }
}

impl BgImage {
    /// The image a screen of `density` output pixels per CSS pixel shows: what an `image-set()` has for it, and any
    /// other image itself. Of a set's images that Ruin reads, that's the one of the lowest density that's enough for the
    /// screen, or the highest where none is, and the first of those with the same.
    #[must_use]
    pub fn picked(&self, density: f32) -> BgImage {
        let Self::Set(options) = self else {
            return self.clone();
        };
        let mut best: Option<&ImageOption> = None;
        for o in options.iter().filter(|o| o.readable) {
            let better = best.is_none_or(|b| {
                if b.density < density {
                    o.density > b.density
                } else {
                    o.density < b.density && o.density >= density
                }
            });
            if better {
                best = Some(o);
            }
        }
        match best {
            Some(o) if o.density > 0.0 => match &o.image {
                BgImage::Url(src) if src.is_empty() => Self::Set(Arc::from([])),
                BgImage::Url(_) if o.density != 1.0 => Self::Set(Arc::from([o.clone()])),
                image => image.clone(),
            },
            _ => Self::Set(Arc::from([])),
        }
    }

    /// The address of the image file it draws and that picture's own pixels per CSS pixel, if it's a file: of a set,
    /// only of one that's been picked from.
    pub fn picture(&self) -> Option<(&str, f32)> {
        match self {
            Self::Gradient(_) => None,
            Self::Url(src) => Some((src, 1.0)),
            Self::Set(options) => match &**options {
                [
                    ImageOption {
                        image: Self::Url(src),
                        density,
                        ..
                    },
                ] => Some((src, *density)),
                _ => None,
            },
        }
    }

    /// Calls `f` with the address of every image file it can show, on one screen or another.
    pub fn each_file(&self, f: &mut dyn FnMut(&str)) {
        match self {
            Self::Gradient(_) => {}
            Self::Url(src) => f(src),
            Self::Set(options) => {
                for o in options.iter().filter(|o| o.readable && o.density > 0.0) {
                    if let Self::Url(src) = &o.image
                        && !src.is_empty()
                    {
                        f(src);
                    }
                }
            }
        }
    }
}
