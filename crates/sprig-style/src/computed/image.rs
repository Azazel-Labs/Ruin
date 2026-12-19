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
    /// At its own size, or as `contain` when that's smaller.
    ScaleDown,
}

/// `image-rendering`: how an image drawn bigger than it is fills the pixels between its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageRendering {
    /// Blended between its pixels.
    #[default]
    Auto,
    /// Each pixel a square of its color (`pixelated`, or `crisp-edges`): for pixel art. Drawn smaller, it's
    /// blended as `auto` is.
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
