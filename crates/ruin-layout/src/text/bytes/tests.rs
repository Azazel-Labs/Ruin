
use super::*;

/// A font in the program is what shapes text, and no copy of it.
#[test]
fn a_built_in_font_is_not_copied() {
    let bytes = FontBytes::BuiltIn(crate::text::INTER);
    assert!(std::ptr::eq(bytes.shared().as_ptr(), crate::text::INTER.as_ptr()));
}
