//! Axes a page's `font-variation-settings` name that none of its fonts have, so that they do nothing. `ruin check` warns
//! of them.

use crate::document::{Document, Viewport};
use crate::dom::diag::Diagnostic;
use crate::dom::{NodeId, NodeKind, SourceId, Span};
use crate::style::Origin;
use crate::style::computed::FontVariations;
use crate::style::props::{Decl, FontControl};

/// An axis text asks for, and what there is of it.
struct Asked {
    settings: FontVariations,
    tag: [u8; 4],
    /// Whether a font of any text with the settings has it.
    there: bool,
    /// The first text's element, and the axes its fonts have.
    node: NodeId,
    axes: Vec<([u8; 4], [f32; 2])>,
}

impl Document {
    /// Warnings (`unknown-font-axis`) for the axes `font-variation-settings` names that no font has of the text it's for,
    /// once for each declaration, on the page laid out for `viewport`.
    ///
    /// Text in a family whose `@font-face` files aren't loaded isn't judged. For a check, not for each frame: it lays the
    /// page out.
    pub fn font_axis_lints(&mut self, viewport: Viewport) -> Vec<Diagnostic> {
        let frame = self.frame(viewport);
        let mut asked: Vec<Asked> = Vec::new();
        for node in self.tree.descendants(self.tree.root()) {
            let NodeKind::Text(text) = &self.tree.node(node).kind else {
                continue;
            };
            let parent = self.tree.node(node).parent().filter(|_| !text.trim().is_empty());
            let Some((node, style)) = parent.and_then(|p| Some((p, frame.styles.get(p)?))) else {
                continue;
            };
            let settings = &style.font_controls().variations;
            let Some(tags) = settings.as_deref() else { continue };
            let waits = |f: &std::sync::Arc<str>| {
                let mut rules = self.sheets.iter().flat_map(|s| &s.font_faces);
                rules.any(|r| r.family.eq_ignore_ascii_case(f.trim()))
                    && !self.engine.has_family(std::slice::from_ref(f))
            };
            if style.font_family.iter().any(waits) {
                continue;
            }
            let axes = self.engine.list_axes(style);
            for &(tag, _) in tags {
                let there = axes.iter().any(|a| a.0 == tag);
                match asked.iter_mut().find(|a| a.tag == tag && a.settings == *settings) {
                    Some(a) => a.there |= there,
                    None => asked.push(Asked {
                        settings: settings.clone(),
                        tag,
                        there,
                        node,
                        axes: axes.clone(),
                    }),
                }
            }
        }
        asked.retain(|a| !a.there);
        if asked.is_empty() {
            return Vec::new();
        }

        // Where each is said: the last declaration of the same settings, or else the element.
        let mut said: Vec<(FontVariations, SourceId, Span)> = Vec::new();
        let mut read = |d: &Decl, source, span| {
            if let Decl::FontControl(FontControl::Variations(v)) = d {
                said.push((v.clone(), source, span));
            }
        };
        for sheet in self.sheets.iter().filter(|s| s.origin != Origin::UserAgent) {
            for d in sheet.rules.iter().flat_map(|r| r.declarations.iter()) {
                read(&d.decl, sheet.source, d.span);
            }
        }
        let mut out: Vec<Diagnostic> = Vec::new();
        for a in asked {
            let declared = said.iter().rev().find(|(v, ..)| *v == a.settings);
            let of_node = || {
                std::iter::once(a.node)
                    .chain(self.tree.ancestors(a.node))
                    .find_map(|n| Some((self.tree.node(n).source?, self.tree.node(n).span)))
            };
            let Some((source, span)) = declared.map(|&(_, source, span)| (source, span)).or_else(of_node) else {
                continue;
            };
            let name = |tag: [u8; 4]| String::from_utf8_lossy(&tag).into_owned();
            let message = format!("no font of this text has an axis `{}`, so it does nothing", name(a.tag));
            let axes: Vec<String> = (a.axes.iter())
                .map(|&(tag, [min, max])| format!("`{}` ({min} to {max})", name(tag)))
                .collect();
            let near = (a.axes.iter()).find(|(tag, _)| tag.eq_ignore_ascii_case(&a.tag));
            let help = match (near, &axes[..]) {
                (Some((tag, _)), _) => format!("did you mean `{}`? The case of an axis's name counts", name(*tag)),
                (None, []) => "its fonts have no axes: load a variable font with `@font-face`".to_owned(),
                (None, axes) => format!("there's {}", axes.join(", ")),
            };
            out.push(Diagnostic::warning("unknown-font-axis", source, span, message).with_help(help));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lints(html: &str) -> Vec<String> {
        let mut doc = Document::from_html("t.html", html);
        doc.load_fonts_with(|name| match name {
            "axes.ttf" => Ok(include_bytes!("../../fonts/axes/Axes.ttf").to_vec()),
            _ => Err("it isn't here".into()),
        });
        let found = doc.font_axis_lints(Viewport {
            width: 400.0,
            height: 300.0,
            auto_height: false,
        });
        found
            .into_iter()
            .map(|d| {
                assert_eq!(d.code, "unknown-font-axis");
                let at = &html[d.span.start as usize..d.span.end as usize];
                format!("{at} | {} | {}", d.message, d.help.unwrap_or_default())
            })
            .collect()
    }

    const FACES: &str = "@font-face{font-family:F;src:url(axes.ttf)}@font-face{font-family:Lost;src:url(lost.ttf)}";

    #[test]
    fn an_axis_no_font_of_the_text_has_is_a_warning_where_its_said() {
        let found = lints(&format!(
            "<style>{FACES}p{{font-family:F;font-variation-settings:'TALL' 50,'GRAD' 2}}</style><p>One</p><p>Two</p>"
        ));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0]
                .starts_with("font-variation-settings:'TALL' 50,'GRAD' 2 | no font of this text has an axis `GRAD`")
        );
        assert!(found[0].contains("`TALL` (0 to 100)"), "{found:?}");
        // One of an element's own is told of there.
        let found = lints("<p style=\"font-variation-settings:'WGHT' 700\">One</p>");
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("did you mean `wght`?"), "{found:?}");
    }

    #[test]
    fn an_axis_some_font_of_its_text_has_is_not() {
        for body in [
            // Inherited by text in another font, or for the characters of a later one.
            "<main style=\"font-variation-settings:'TALL' 50\"><p>Inter</p><p style='font-family:F'>One</p></main>",
            "<p style=\"font-family:Inter,F;font-variation-settings:'TALL' 50\">One</p>",
            // No text, or a font that isn't loaded, which has a diagnostic of its own.
            "<p style=\"font-variation-settings:'TALL' 50\"> </p>",
            "<p style=\"font-family:Lost;font-variation-settings:'TALL' 50\">One</p>",
        ] {
            assert_eq!(
                lints(&format!("<style>{FACES}</style>{body}")),
                [] as [&str; 0],
                "{body}"
            );
        }
    }
}
