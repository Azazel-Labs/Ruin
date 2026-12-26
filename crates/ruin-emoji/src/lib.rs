//! Google's Noto Color Emoji, for the pages of the engine integrations: a game has no installed fonts that Ruin looks among, and
//! an emoji no font has is a box. It adds 5 MB to the game, so each integration has a feature `emoji` to leave it out.

use ruin::Document;
use ruin::text::FallbackFont;
use std::sync::OnceLock;

/// `Noto-COLRv1.ttf`, version 2.057 (Unicode 18), as <https://github.com/googlefonts/noto-emoji> has it at the tag
/// `v2026-09-24-unicode18_0`. Its license is `OFL.txt`.
static NOTO: &[u8] = include_bytes!("../Noto-COLRv1.ttf");

/// Noto Color Emoji, the same for every page.
pub fn font() -> &'static FallbackFont {
    static FONT: OnceLock<FallbackFont> = OnceLock::new();
    FONT.get_or_init(|| FallbackFont::new(NOTO.to_vec()))
}

/// Draws `doc`'s emoji in Noto Color Emoji, but for those a font of the page's own has.
pub fn add_to(doc: &mut Document) {
    doc.add_fallback_font(font());
}

#[cfg(test)]
mod tests {
    use super::*;
    use ruin::document::Viewport;

    const VIEW: Viewport = Viewport {
        width: 320.0,
        height: 60.0,
        auto_height: false,
    };

    /// How many of the page's pixels have a color of their own, and how many are dark, as its text is.
    fn drawn(text: &str, emoji: bool) -> (usize, usize) {
        let html = format!("<body style='margin: 0; background: white; color: black; font-size: 40px'>{text}</body>");
        let mut doc = Document::from_html("emoji.html", &html);
        if emoji {
            add_to(&mut doc);
        }
        let frame = doc.frame(VIEW);
        let image = doc.render(&frame, 1.0);
        let spread = |p: &[u8]| p[..3].iter().max().unwrap() - p[..3].iter().min().unwrap();
        let count = |f: &dyn Fn(&[u8]) -> bool| image.pixels.chunks(4).filter(|p| f(p)).count();
        (count(&|p| spread(p) > 60), count(&|p| p[..3].iter().all(|&v| v < 60)))
    }

    #[test]
    fn emoji_are_in_color_and_plain_text_stays_as_it_was() {
        assert_eq!(drawn("😀", false).0, 0);
        // A face, a flag, a family of people, a skin tone and a keycap.
        for emoji in ["😀", "🇫🇷", "👩‍🚀", "👍🏽", "1️⃣"] {
            let (colored, _) = drawn(emoji, true);
            assert!(colored > 300, "{emoji}: {colored} pixels in color");
        }
        // The font has digits too, for keycaps.
        for plain in ["0123456789", "#*", "©®"] {
            assert_eq!(drawn(plain, true), drawn(plain, false), "{plain}");
        }
    }
}
