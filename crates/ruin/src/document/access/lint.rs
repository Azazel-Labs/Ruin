//! Accessibility lints: what a screen reader or a hand can't use on the laid-out page, as warnings with a code and
//! the element's place in its source. `ruin check --access` prints them; they aren't among
//! [`Document::diagnostics`], as a page can be right without them.

use crate::document::{Document, User};
use crate::dom::diag::Diagnostic;
use crate::dom::{NodeId, Tree};
use crate::style::Styles;
use crate::style::values::Color;

use super::{AccessStates, Role};

/// The smallest a pointer target should be, in CSS pixels on each side (WCAG 2.2's minimum target size).
pub const MIN_TARGET: f32 = 24.0;

impl Document {
    /// Warnings for what assistive tools and users can't use, read from the last frame's accessibility tree:
    ///
    /// - `access-unnamed`: a control, image, heading or dialog with no name (no label, text, `alt` or
    ///   `aria-label`).
    /// - `access-contrast`: text whose color is under 4.5:1 against the background behind it (3:1 for large text,
    ///   24px, or 18.66px bold), as WCAG asks. Backgrounds that are images or gradients aren't judged.
    /// - `access-target-size`: a button, tab, menu item or switch, or anything with a widget's `role`, smaller
    ///   than [`MIN_TARGET`] CSS pixels on a side. Links in text, fields, checkboxes and radio buttons are
    ///   sized by the text or the browser's own look, which WCAG leaves out.
    ///
    /// Nodes a script made, with no place in a source, aren't reported.
    pub fn access_lints(&self, user: User) -> Vec<Diagnostic> {
        let tree = self.access_tree(user);
        let mut out = Vec::new();
        let mut contrast_seen = Vec::new();
        for n in tree.iter() {
            if n.role.needs_name() && n.name.trim().is_empty() && !n.states.contains(AccessStates::DISABLED) {
                let help = match n.role {
                    Role::Image => {
                        "give it `alt` text (an `<svg>`, `aria-label`), or `alt=\"\"` (`aria-hidden=\"true\"`) if it's only decoration"
                    }
                    Role::Heading => "give it text, or take the heading away",
                    _ => "give it a `<label>`, text, or `aria-label`",
                };
                self.lint(
                    &mut out,
                    n.node,
                    "access-unnamed",
                    format!("this {} has no name", n.role.name()),
                    help,
                );
            }
            let pressed = matches!(
                n.role,
                Role::Button | Role::Switch | Role::Tab | Role::MenuItem | Role::MenuItemCheckBox | Role::MenuItemRadio
            ) || (n.role.is_control() && n.role != Role::Link && self.attr(n.node, "role").is_some());
            if pressed
                && let Some(b) = n.bounds
                && b.w > 0.0
                && b.h > 0.0
                && (b.w < MIN_TARGET || b.h < MIN_TARGET)
            {
                self.lint(
                    &mut out,
                    n.node,
                    "access-target-size",
                    format!(
                        "this {} is {:.0}x{:.0} px, smaller than {MIN_TARGET:.0}px a side",
                        n.role.name(),
                        b.w,
                        b.h
                    ),
                    "give it more size or padding, so a finger or a shaky hand can hit it",
                );
            }
            if n.role == Role::StaticText
                && let Some(el) = self.tree.node(n.node).parent()
                && !contrast_seen.contains(&el)
                && let Some((ratio, need)) = self.text_contrast(el)
                && ratio < need
            {
                contrast_seen.push(el);
                self.lint(
                    &mut out,
                    el,
                    "access-contrast",
                    format!("this text's contrast is {ratio:.2}:1, under the {need}:1 it needs"),
                    "darken the text or lighten what's behind it (or the other way round)",
                );
            }
        }
        out
    }

    pub(super) fn lint(
        &self,
        out: &mut Vec<Diagnostic>,
        node: NodeId,
        code: &'static str,
        message: String,
        help: &str,
    ) {
        let n = self.tree.node(node);
        let Some(source) = n.source else { return };
        out.push(Diagnostic::warning(code, source, n.span, message).with_help(help));
    }

    /// The contrast of an element's own text against the nearest background behind it that's a plain color,
    /// and the contrast it needs. `None` when that background is an image or there's no frame.
    fn text_contrast(&self, el: NodeId) -> Option<(f32, f32)> {
        let (frame, _) = self.current.as_ref()?;
        let style = frame.styles.get(el)?;
        let large = style.font_size >= 24.0 || (style.font_size >= 18.66 && style.font_weight >= 700);
        let need = if large { 3.0 } else { 4.5 };
        let back = backing(&self.tree, &frame.styles, el)?;
        let text = over(style.color, back);
        Some((contrast(text, back), need))
    }
}

/// The plain color behind what's in `el`: its background over those of the elements it's in, over a white page.
/// `None` when one that shows is an image or a gradient.
pub(crate) fn backing(tree: &Tree, styles: &Styles, el: NodeId) -> Option<Color> {
    // Nearest first, until one's opaque.
    let mut layers = Vec::new();
    let mut at = Some(el);
    while let Some(n) = at {
        if let Some(s) = styles.get(n) {
            if s.background_image.is_some() {
                return None;
            }
            let c = s.background_color.resolve(s.color);
            if c.a > 0.0 {
                layers.push(c);
                if c.a >= 1.0 {
                    break;
                }
            }
        }
        at = tree.node(n).parent();
    }
    let white = Color {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: 1.0,
    };
    Some(layers.iter().rev().fold(white, |back, &c| over(c, back)))
}

/// `top` drawn over the opaque `under`.
pub(crate) fn over(top: Color, under: Color) -> Color {
    let a = top.a.clamp(0.0, 1.0);
    let mix = |t: f32, u: f32| t * a + u * (1.0 - a);
    Color {
        r: mix(top.r, under.r),
        g: mix(top.g, under.g),
        b: mix(top.b, under.b),
        a: 1.0,
    }
}

/// WCAG's contrast ratio of two opaque sRGB colors, 1 to 21.
pub(crate) fn contrast(a: Color, b: Color) -> f32 {
    let lum = |c: Color| {
        let ch = |v: f32| {
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * ch(c.r) + 0.7152 * ch(c.g) + 0.0722 * ch(c.b)
    };
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::Viewport;

    fn lints(html: &str) -> Vec<(&'static str, String)> {
        let mut d = Document::from_html("t.html", html);
        d.update(Viewport {
            width: 400.0,
            height: 300.0,
            auto_height: false,
        });
        d.access_lints(User::FIRST)
            .into_iter()
            .map(|l| (l.code, l.message))
            .collect()
    }

    #[test]
    fn contrast_is_wcags() {
        let black = Color {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 1.0,
        };
        let white = Color {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 1.0,
        };
        assert!((contrast(black, white) - 21.0).abs() < 0.01);
        let grey = Color {
            r: 0.4627,
            g: 0.4627,
            b: 0.4627,
            a: 1.0,
        }; // #767676, the lightest grey that passes
        assert!((contrast(grey, white) - 4.54).abs() < 0.02);
    }

    #[test]
    fn a_page_that_can_be_used_is_clean() {
        let found = lints(
            r#"<body><h1>Settings</h1><label for="n">Name</label><input id="n">
            <img src="x.png" alt="A cat"><button style="padding: 8px 16px">Save</button>
            <p>Read the <a href="/terms">terms</a>.</p></body>"#,
        );
        assert_eq!(found, vec![]);
    }

    #[test]
    fn unnamed_small_and_faint_are_found() {
        let found = lints(
            r#"<body><input id="n"><button style="width: 16px; height: 16px; padding: 0"></button>
            <p style="color: #bbb">faint</p><div style="background: #222"><p style="color: #444">dark</p></div>
            <p style="color: #bbb; font-size: 30px">large and faint</p></body>"#,
        );
        let codes: Vec<_> = found.iter().map(|(c, _)| *c).collect();
        assert_eq!(codes.iter().filter(|c| **c == "access-unnamed").count(), 2, "{found:?}");
        assert!(codes.contains(&"access-target-size"), "{found:?}");
        assert_eq!(
            codes.iter().filter(|c| **c == "access-contrast").count(),
            3,
            "{found:?}"
        );
    }
}
