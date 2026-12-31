//! SVG files shown as images: an `img`'s `src` or a `url()` that names one is drawn as the shapes it is.
//!
//! The file is drawn once, as a page of its own holding only its `svg` at its natural size, by Ruin's own SVG
//! painting; what that draws becomes a [`Picture`], replayed in each box that shows it. As a browser does with
//! an SVG used as an image, the page's style sheets don't reach it, and it loads nothing itself.

use std::sync::Arc;

use crate::paint::Picture;
use crate::style::NaturalSize;

use crate::document::{Document, Origin, Viewport};

/// Whether `bytes` are an SVG file: text whose first element (after an XML declaration, comments and a
/// doctype) is `svg`.
pub(crate) fn is_svg(bytes: &[u8]) -> bool {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let Ok(text) = std::str::from_utf8(&bytes[..bytes.len().min(4096)]).or_else(|e| {
        // A cut in the middle of a character, at the end of what's looked at.
        std::str::from_utf8(&bytes[..e.valid_up_to()])
    }) else {
        return false;
    };
    svg_start(text).is_some()
}

/// Where `text`'s `svg` element starts, if it's the first element.
fn svg_start(text: &str) -> Option<usize> {
    let mut at = 0;
    loop {
        let rest = &text[at..];
        let skipped = rest.len() - rest.trim_start().len();
        at += skipped;
        let rest = &text[at..];
        if rest.starts_with("<svg") {
            return Some(at);
        }
        let end = if rest.starts_with("<?") {
            rest.find("?>")? + 2
        } else if rest.starts_with("<!--") {
            rest.find("-->")? + 3
        } else if rest.starts_with("<!") {
            // A doctype, with an internal subset in brackets perhaps.
            match (rest.find('['), rest.find('>')) {
                (Some(open), Some(close)) if open < close => rest.find("]>")? + 2,
                (_, Some(close)) => close + 1,
                _ => return None,
            }
        } else {
            return None;
        };
        at += end;
    }
}

/// A length in an `svg`'s `width` or `height`, in CSS pixels: `None` for a percentage, `auto` or anything else
/// that isn't an absolute size.
fn length(value: &str) -> Option<f32> {
    let value = value.trim();
    let split = value
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E')))
        .unwrap_or(value.len());
    // An exponent's `e` is a unit's (`em`, `ex`) when letters follow it.
    let split = match value[..split].rfind(['e', 'E']) {
        Some(e) if value[e..].starts_with("em") || value[e..].starts_with("ex") => e,
        _ => split,
    };
    let (number, unit) = value.split_at(split);
    let n: f32 = number.parse().ok()?;
    let px = match unit.trim() {
        "" | "px" => 1.0,
        "pt" => 96.0 / 72.0,
        "pc" => 16.0,
        "in" => 96.0,
        "cm" => 96.0 / 2.54,
        "mm" => 96.0 / 25.4,
        "q" | "Q" => 96.0 / 101.6,
        "em" => 16.0,
        "ex" => 8.0,
        _ => return None,
    };
    let v = n * px;
    (v.is_finite() && v > 0.0).then_some(v)
}

/// A `viewBox`'s width and height, when it has four numbers and they're positive.
fn view_box(value: &str) -> Option<(f32, f32)> {
    let numbers: Vec<f32> = value
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|s| !s.is_empty())
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    match numbers[..] {
        [_, _, w, h] if w > 0.0 && h > 0.0 && w.is_finite() && h.is_finite() => Some((w, h)),
        _ => None,
    }
}

/// The natural size of an svg with `width`, `height` and `viewBox` attributes: what they say, in proportion to
/// the view box where one's missing, and with neither, the view box fitted in 300 by 150 (CSS's default size
/// for a replaced element), or 300 by 150 itself.
fn natural_size(width: Option<f32>, height: Option<f32>, view: Option<(f32, f32)>) -> (f32, f32) {
    match (width, height, view) {
        (Some(w), Some(h), _) => (w, h),
        (Some(w), None, Some((vw, vh))) => (w, w * vh / vw),
        (None, Some(h), Some((vw, vh))) => (h * vw / vh, h),
        (Some(w), None, None) => (w, 150.0),
        (None, Some(h), None) => (300.0, h),
        (None, None, Some((vw, vh))) => {
            let s = (300.0 / vw).min(150.0 / vh);
            (vw * s, vh * s)
        }
        (None, None, None) => (300.0, 150.0),
    }
}

/// The picture the SVG file `text` (from `src`, for its warnings) draws.
pub(crate) fn picture(src: &str, text: &str) -> Result<Picture, crate::image::Error> {
    let start = svg_start(text).ok_or(crate::image::Error::Malformed(
        "an SVG file without an svg element".into(),
    ))?;
    let html = format!("<html><body>{}</body></html>", &text[start..]);
    let mut doc = Document::from_html(src, &html);
    let svg = doc.atoms.svg();
    let root = doc.tree.root();
    let node = doc
        .tree
        .descendants(root)
        .find(|&n| doc.tree.element(n).is_some_and(|e| Some(e.tag) == svg))
        .ok_or(crate::image::Error::Malformed(
            "an SVG file without an svg element".into(),
        ))?;
    // The parser keeps attribute names in lowercase.
    let view = doc.attr(node, "viewbox").and_then(view_box);
    let (width, height) = (
        doc.attr(node, "width").and_then(length),
        doc.attr(node, "height").and_then(length),
    );
    let (w, h) = natural_size(width, height, view);
    let uniform = view.is_some()
        && doc
            .attr(node, "preserveaspectratio")
            .is_none_or(|v| !v.trim().starts_with("none"));
    let css = format!(
        "html, body {{ margin: 0; padding: 0 }}\n\
         body > svg {{ display: block !important; width: {w}px !important; height: {h}px !important }}"
    );
    doc.set_stylesheet_with_origin("<svg-image>", &css, Origin::UserAgent);
    let frame = doc.frame(Viewport {
        width: w,
        height: h,
        auto_height: false,
    });
    let mut warnings: Vec<String> = (doc.diagnostics().iter().chain(&frame.diagnostics))
        .map(|d| format!("{} ({})", d.message, d.code))
        .collect();
    warnings.dedup();
    let mut picture = Picture::from_list(&frame.display_list, doc.engine_mut(), (w, h), warnings);
    picture.uniform = uniform;
    picture.natural = match (width, height) {
        (Some(w), Some(h)) => NaturalSize::of(w, h),
        _ => NaturalSize {
            width,
            height,
            ratio: view.map(|(vw, vh)| vw / vh),
        },
    };
    Ok(picture)
}

impl Document {
    /// Shows the SVG file `text` where `src` is named, as [`Document::set_image`] shows an image.
    pub(crate) fn set_picture(&mut self, src: &str, picture: Arc<Picture>) {
        if self.media.sources.remove(src).is_some() {
            self.films.keep(self.media.sources.values());
        }
        self.media.pictures.insert(src.to_string(), picture);
        self.find_shown();
        self.repaint_backgrounds(src);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn svg_files_are_told_apart() {
        assert!(is_svg(b"<svg xmlns='http://www.w3.org/2000/svg'/>"));
        assert!(is_svg(
            b"\xEF\xBB\xBF<?xml version=\"1.0\"?>\n<!-- made by hand -->\n<!DOCTYPE svg PUBLIC \"-//W3C//DTD SVG 1.1//EN\" \"x\">\n<svg>"
        ));
        assert!(is_svg(b"<!DOCTYPE svg [ <!ENTITY a \"b\"> ]><svg>"));
        assert!(!is_svg(b"<html><svg>"));
        assert!(!is_svg(b"\x89PNG\r\n"));
    }

    #[test]
    fn sizes_come_from_attributes_or_the_view_box() {
        assert_eq!(length("24"), Some(24.0));
        assert_eq!(length("12pt"), Some(16.0));
        assert_eq!(length("1in"), Some(96.0));
        assert_eq!(length("2em"), Some(32.0));
        assert_eq!(length("1e1px"), Some(10.0));
        assert_eq!(length("100%"), None);
        assert_eq!(view_box("0 0 20,10"), Some((20.0, 10.0)));
        assert_eq!(view_box("0 0 0 10"), None);
        assert_eq!(natural_size(Some(40.0), None, Some((20.0, 10.0))), (40.0, 20.0));
        assert_eq!(natural_size(None, None, Some((10.0, 10.0))), (150.0, 150.0));
        assert_eq!(natural_size(None, None, None), (300.0, 150.0));
    }
}
