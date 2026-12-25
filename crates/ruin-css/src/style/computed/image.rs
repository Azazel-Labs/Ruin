//! How an element shows its images: `object-fit`, `image-rendering` and `image-orientation`.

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
