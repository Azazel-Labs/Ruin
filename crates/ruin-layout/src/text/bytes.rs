//! A font's file, held or in the program itself.

use std::ops::Deref;
use std::sync::Arc;

use glyphux_gpu::FontData;

/// The file a face is read from. One in the program is read where it is, by what shapes text too, so it takes no memory.
#[derive(Clone)]
pub(super) enum FontBytes {
    Held(Arc<Vec<u8>>),
    BuiltIn(&'static [u8]),
}

impl FontBytes {
    /// The bytes for what shapes text, the same ones each time.
    pub fn shared(&self) -> FontData {
        match self {
            FontBytes::Held(bytes) => bytes.clone().into(),
            FontBytes::BuiltIn(bytes) => (*bytes).into(),
        }
    }

    /// Whether they're `bytes`, and not only the same.
    pub fn are(&self, bytes: &Arc<Vec<u8>>) -> bool {
        matches!(self, FontBytes::Held(held) if Arc::ptr_eq(held, bytes))
    }
}

impl Deref for FontBytes {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        match self {
            FontBytes::Held(bytes) => bytes,
            FontBytes::BuiltIn(bytes) => bytes,
        }
    }
}

impl From<Arc<Vec<u8>>> for FontBytes {
    fn from(bytes: Arc<Vec<u8>>) -> FontBytes {
        FontBytes::Held(bytes)
    }
}

impl std::fmt::Debug for FontBytes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} bytes", self.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A font in the program is what shapes text, and no copy of it.
    #[test]
    fn a_built_in_font_is_not_copied() {
        let bytes = FontBytes::BuiltIn(crate::text::INTER);
        assert!(std::ptr::eq(bytes.shared().as_ptr(), crate::text::INTER.as_ptr()));
    }
}
