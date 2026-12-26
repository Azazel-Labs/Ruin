//! The window's icon, as [`Options::icon`](crate::window::Options::icon) takes it.

/// A window's icon: `width` by `height` pixels, RGBA, 8 bits each, row by row from the top.
#[derive(Clone, PartialEq, Eq)]
pub struct Icon {
    pub rgba: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

impl std::fmt::Debug for Icon {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Icon({}x{})", self.width, self.height)
    }
}
