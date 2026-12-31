//! How an element shows its images: `object-fit`, `image-rendering` and `image-orientation`; and its box,
//! `-ruin-box-rendering`.

use super::ComputedStyle;

/// `object-fit`: how an image fills its element's content box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ObjectFit {
    /// Stretched to the box.
    #[default]
    Fill,
    /// As big as fits whole, keeping its shape.
    Contain,
    /// As small as covers the box, keeping its shape; what's past the box is cut.
    Cover,
    /// At its own size.
    None,
    /// At its own size, or as `contain` when that's smaller (`scale-down`, or `contain scale-down`).
    ScaleDown,
    /// At its own size, or as `cover` when that's smaller (`cover scale-down`).
    CoverScaleDown,
}

/// `image-rendering` (inherited): how an image drawn at another size than its own is scaled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageRendering {
    /// Blended between its pixels (`auto`, `smooth`, `high-quality`, and the old `optimizeQuality`).
    #[default]
    Auto,
    /// Each drawn pixel the color of the image pixel it's in, never blended, at any size (`crisp-edges`, and the
    /// old `optimizeSpeed`).
    CrispEdges,
    /// For pixel art: drawn bigger, each pixel a square of its color, made as big as a whole number of pixels
    /// fits along each axis and blended only at the edges between squares to take up the rest, so the squares
    /// stay one size; drawn smaller, blended as `auto` is.
    Pixelated,
}

/// `-ruin-box-rendering` (inherited): whether the edges of an element's box are drawn where layout has them, or on whole
/// pixels of the screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BoxRendering {
    /// Where layout has them, however far into a pixel: a box moves smoothly, and an edge inside a pixel is soft (`auto`).
    #[default]
    Auto,
    /// Each at the pixel's edge nearest to it, so that all are sharp (`crisp-edges`).
    CrispEdges,
}

/// `image-orientation` (inherited): whether an image is shown turned upright by the orientation its file records
/// (EXIF's), or as the file stores its pixels. It applies to every image an element shows: its `img`, its
/// background and border images and its list marker.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageOrientation {
    /// Turned upright (`from-image`): the image's natural size is the turned one.
    #[default]
    FromImage,
    /// As stored (`none`).
    None,
}

impl BoxRendering {
    /// What [`ComputedStyle::crisp_edges`] is on a screen of `density` device pixels per CSS pixel: 0 for one drawn as
    /// vectors, which has no pixels.
    pub(crate) fn at(self, density: f32) -> f32 {
        match self {
            BoxRendering::CrispEdges if density.is_finite() => density.max(0.0),
            _ => 0.0,
        }
    }
}

impl ComputedStyle {
    /// `width`, of a border or an outline, as wide as it's drawn: with crisp edges, whole device pixels, rounded down, but
    /// at least one of a line that has a width.
    #[inline]
    pub fn whole_line(&self, width: f32) -> f32 {
        let s = self.crisp_edges;
        if s <= 0.0 || width <= 0.0 {
            return width;
        }
        // One laid out as whole pixels may be a rounding short of them.
        (width * s + 1e-3).floor().max(1.0) / s
    }

    /// A device pixel in CSS pixels, with crisp edges: as far as an edge may be moved to where it's drawn. 0 without.
    #[inline]
    pub fn pixel(&self) -> f32 {
        if self.crisp_edges > 0.0 {
            1.0 / self.crisp_edges
        } else {
            0.0
        }
    }

    /// `at`, where an edge of a box is, moved to where it's drawn: with crisp edges, the nearest edge of a device pixel.
    #[inline]
    pub fn whole_edge(&self, at: f32) -> f32 {
        let s = self.crisp_edges;
        if s <= 0.0 { at } else { (at * s + 0.5).floor() / s }
    }
}
