//! A font's file, held or in the program itself.

use std::ops::Deref;
use std::sync::{Arc, OnceLock};

/// The file a face is read from.
#[derive(Clone)]
pub(super) enum FontBytes {
    Held(Arc<Vec<u8>>),
    BuiltIn(&'static BuiltIn),
}

/// A font that's part of the program, and a copy of it for what shapes text, which takes bytes of its own: made the first
/// time that has the font, so not of the italic one where no text is.
///
/// DEBT(until Glyphux's `ShapingFont` can read a font from the program's own bytes): the copy, 300 KB.
pub(super) struct BuiltIn {
    bytes: &'static [u8],
    copy: OnceLock<Arc<Vec<u8>>>,
}

impl BuiltIn {
    pub const fn new(bytes: &'static [u8]) -> BuiltIn {
        BuiltIn {
            bytes,
            copy: OnceLock::new(),
        }
    }
}

impl FontBytes {
    /// The bytes for what shapes text, the same ones each time.
    pub fn shared(&self) -> Arc<Vec<u8>> {
        match self {
            FontBytes::Held(bytes) => bytes.clone(),
            FontBytes::BuiltIn(font) => font.copy.get_or_init(|| Arc::new(font.bytes.to_vec())).clone(),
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
            FontBytes::BuiltIn(font) => font.bytes,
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

    /// A built-in font is read where it is in the program, and copied once, when it's asked for.
    #[test]
    fn a_built_in_font_is_copied_when_asked_for() {
        static FONT: BuiltIn = BuiltIn::new(b"a font");
        let bytes = FontBytes::BuiltIn(&FONT);
        assert_eq!(&bytes[..], b"a font");
        assert!(FONT.copy.get().is_none(), "copied to be read");
        let shared = bytes.shared();
        assert_eq!(&shared[..], b"a font");
        assert!(Arc::ptr_eq(&shared, &bytes.clone().shared()));
    }
}
