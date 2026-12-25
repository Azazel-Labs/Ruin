//! What the window's options say about its page.

use super::Options;
use crate::document::{Document, KeyboardMode, User};

/// Sets a newly read document up as the options say.
pub(super) fn configure(doc: &mut Document, options: &Options) {
    if let Some(preferences) = options.media_preferences {
        doc.set_media_preferences(preferences);
    }
    if options.platform.is_some() {
        doc.set_platform(options.platform);
    }
    if let Some(input) = options.media_input {
        doc.set_media_input(input);
    }
    if options.hdr {
        doc.set_media_screen(crate::document::MediaScreen {
            high_dynamic_range: true,
            ..doc.media_screen()
        });
    }
    doc.set_system_fonts(options.system_fonts);
    for font in &options.fallback_fonts {
        doc.add_fallback_font(font);
    }
    doc.set_effects(options.effects.clone());
    doc.set_layouts(options.layouts.clone());
    if options.on_screen_keyboard {
        doc.set_keyboard_mode(User::FIRST, KeyboardMode::OnScreen);
    }
    doc.set_keyboard_layout(User::FIRST, options.keyboard_layout);
    doc.set_page_scrollbar(true);
}
