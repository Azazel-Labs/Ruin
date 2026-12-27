//! Text too small to read on the screen a page is for: `ruin check --deck` asks for a Steam Deck's.

use std::collections::HashMap;

use crate::document::{Diagnostic, Document, NodeId};
use crate::paint::vector::{Projective, concat_projective, project, projective_of};
use crate::paint::{Cmd, GlyphPos};

/// A Steam Deck's screen, in pixels.
pub const DECK_SCREEN: (f32, f32) = (1280.0, 800.0);
/// How high the smallest letters may be there: Valve's Deck Verified program asks that no character be under 9 pixels
/// high, and suggests 12.
pub const DECK_TEXT_HEIGHT: f32 = 9.0;

/// An element's smallest text.
struct Small {
    /// How high its capitals are drawn, in pixels.
    height: f32,
    font_size: f32,
}

impl Document {
    /// Warnings (`small-text`) for the elements whose text is drawn with capitals under `least` CSS pixels high, to the
    /// nearest pixel, in the live frame, once each: through every transform and scale it's drawn with, wherever its size
    /// comes from. A capital is about 0.73 of Inter's `font-size` high, so 12px text has capitals of 9 pixels. Text not on the screen
    /// (scrolled far away, or hidden) isn't judged: put the page in each state to check.
    ///
    /// For a Steam Deck, update the page at [`DECK_SCREEN`] and ask for [`DECK_TEXT_HEIGHT`].
    pub fn small_text_lints(&mut self, least: f32) -> Vec<Diagnostic> {
        let owners = self.command_owners();
        let Some((frame, _)) = self.current.as_ref() else {
            return Vec::new();
        };
        let list = &frame.display_list;
        let mut through: Vec<Projective> = Vec::new();
        let mut found: HashMap<NodeId, Small> = HashMap::new();
        let mut order = Vec::new();
        for (k, cmd) in list.cmds.iter().enumerate() {
            let mut push = |m: Projective| {
                let m = through.last().map_or(m, |outer| concat_projective(outer, &m));
                through.push(m);
            };
            match cmd {
                Cmd::PushTransform(t) => push(projective_of(t)),
                Cmd::PushProjection(m) => push(*m),
                Cmd::PopTransform | Cmd::PopProjection => _ = through.pop(),
                // Not a shadow's blurred copy, nor what a page hides by its color.
                &Cmd::Glyphs {
                    font,
                    size,
                    color,
                    blur,
                    origin,
                    glyphs,
                    ..
                } if blur == 0.0 && color.a > 0.0 => {
                    let Some(&GlyphPos { x, y, .. }) = list.glyphs[glyphs.range()].first() else {
                        continue;
                    };
                    let Some(owner) = owners.get(k).copied().flatten() else {
                        continue;
                    };
                    let capital = self.engine.font_edges(font).cap_height * size;
                    let (foot, head) = ([origin[0] + x, origin[1] + y], [origin[0] + x, origin[1] + y - capital]);
                    let height = match through.last() {
                        Some(m) => match (project(m, foot), project(m, head)) {
                            (Some(a), Some(b)) => (a[0] - b[0]).hypot(a[1] - b[1]),
                            _ => continue,
                        },
                        None => capital,
                    };
                    // Scaled away to nothing, it's hidden, not small.
                    if height < 0.5 {
                        continue;
                    }
                    // As the page has it, whatever `size-adjust` or `font-size-adjust` makes of it.
                    let own = frame.styles.get(owner).map(|s| self.engine.choose_for(s).font);
                    let font_size = size / own.map_or(1.0, |f| self.engine.drawn(f).1);
                    let new = Small { height, font_size };
                    match found.entry(owner) {
                        std::collections::hash_map::Entry::Vacant(e) => {
                            order.push(owner);
                            e.insert(new);
                        }
                        std::collections::hash_map::Entry::Occupied(mut e) if height < e.get().height => {
                            e.insert(new);
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        let mut out: Vec<Diagnostic> = Vec::new();
        for node in order {
            let small = &found[&node];
            if small.height.round() >= least {
                continue;
            }
            // What a script or the page's styles made is told of at what holds it.
            let Some((source, span)) = std::iter::once(node)
                .chain(self.tree.ancestors(node))
                .find_map(|n| Some((self.tree.node(n).source?, self.tree.node(n).span)))
            else {
                continue;
            };
            let message = format!(
                "this text's capitals are {:.1}px high, under {least}px (its `font-size` is {}px)",
                small.height,
                (small.font_size * 10.0).round() / 10.0
            );
            let need = (small.font_size * (least - 0.5) / small.height * 2.0).ceil() / 2.0;
            if !out.iter().any(|d| d.span == span && d.source == source) {
                let d = Diagnostic::warning("small-text", source, span, message);
                out.push(d.with_help(format!("a `font-size` of {need}px is enough here")));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::Viewport;

    fn lints(html: &str) -> Vec<String> {
        let mut doc = Document::from_html("t.html", html);
        doc.update(Viewport {
            width: DECK_SCREEN.0,
            height: DECK_SCREEN.1,
            auto_height: false,
        });
        let found = doc.small_text_lints(DECK_TEXT_HEIGHT);
        found
            .into_iter()
            .map(|d| format!("{} {}", d.message, d.help.unwrap_or_default()))
            .collect()
    }

    #[test]
    fn text_with_low_capitals_is_a_warning() {
        let found = lints(
            "<p style='font-size: 11px'>Small <b>and</b> bold</p><p style='font-size: 12px'>Enough</p>\
             <p style='font-size: 5px; color: transparent'>Hidden</p><p style='font-size: 11px'>   </p>",
        );
        assert_eq!(
            found,
            [
                "this text's capitals are 8.0px high, under 9px (its `font-size` is 11px) \
                 a `font-size` of 12px is enough here"
            ]
        );
    }

    #[test]
    fn a_transform_counts() {
        assert_eq!(lints("<p style='font-size: 16px; scale: 0.5'>Halved</p>").len(), 1);
        assert_eq!(
            lints("<p style='font-size: 8px; scale: 2'>Doubled</p>"),
            [] as [&str; 0]
        );
        assert_eq!(
            lints("<p style='font-size: 16px; rotate: 90deg'>On its side</p>"),
            [] as [&str; 0]
        );
        assert_eq!(lints("<p style='font-size: 16px; scale: 0'>Gone</p>"), [] as [&str; 0]);
    }
}
