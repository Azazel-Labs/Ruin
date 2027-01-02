//! Where the edges of inline elements (padding, border and margin) go in text that's read both ways.
//!
//! The line breaker puts an edge beside the letter it's next to in the text: on that letter's left in a stretch
//! that reads from the left, and on its right in one that reads from the right. CSS puts it at an end of all the element
//! has on that line, whichever letter bidirectional reordering put there: its left edge before the leftmost and its right
//! edge after the rightmost. The two are one place unless text goes both ways, so lines break the same, and are as wide.

use unicode_bidi::{BidiClass, BidiInfo, Level};

use super::*;
use crate::text::{Glyph, paragraph_id};

/// The edges of an inline element, or a `text-indent`, which is the start edge of all that's on its line.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Side {
    /// Its bytes in the text.
    pub(crate) range: Range<usize>,
    /// The byte the run with its start edge ([`TextRun::edges`]) starts at, and the one the run with its end edge ends
    /// at: those of `range`, or of controls beside it.
    pub(crate) at: [usize; 2],
    /// How wide its start and end edges are.
    pub(crate) edges: [f32; 2],
    /// How much of the block's width they are beside that: a fraction.
    pub(crate) of_width: [f32; 2],
    /// Whether it starts at the right.
    pub(crate) rtl: bool,
}

/// Whether some of `text` may be read from the right in a block that's read from the left.
pub(crate) fn may_turn(text: &str) -> bool {
    use BidiClass::{AL, AN, R, RLE, RLI, RLO};
    !text.is_ascii()
        && text
            .chars()
            .any(|c| matches!(unicode_bidi::bidi_class(c), R | AL | AN | RLE | RLI | RLO))
}

/// `text-indent: by` of a block that's read from the right if `rtl`, as a side for each line of `text` it's on (see
/// [`spacing::indent`]).
pub(crate) fn indents(text: &str, by: f32, first: bool, each: bool, rtl: bool, out: &mut Vec<Side>) {
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let range = at..at + line.len();
        if if at == 0 { first } else { each } {
            out.push(Side {
                at: [range.start, usize::MAX],
                range: range.clone(),
                edges: [by, 0.0],
                of_width: [0.0; 2],
                rtl,
            });
        }
        at = range.end;
    }
}

/// `p`, the paragraph of `text` with `runs`, with the edges of `sides` where CSS has them: a paragraph of its own if
/// that isn't where they are.
pub(crate) fn place(p: Arc<Paragraph>, text: &str, runs: &[TextRun], base_rtl: bool, sides: &[Side]) -> Arc<Paragraph> {
    let bidi = BidiInfo::new(text, Some(if base_rtl { Level::rtl() } else { Level::ltr() }));
    let mut out: Option<Paragraph> = None;
    // How much wider the gap before each of a line's glyphs gets.
    let mut gaps: Vec<f32> = Vec::new();
    for line in p.lines.iter() {
        let glyphs = &p.glyphs[line.glyphs.clone()];
        let Some(para) = bidi.paragraphs.iter().find(|b| b.range.contains(&line.range.start)) else {
            continue;
        };
        let mut visual = None;
        gaps.clear();
        gaps.resize(glyphs.len(), 0.0);
        let mut moved = false;
        for s in sides {
            let last = ends_at(text, &s.range);
            for end in [false, true] {
                let width = s.edges[usize::from(end)];
                // Its first byte, or its last.
                let own = if end { last - 1 } else { s.range.start };
                if width == 0.0 || !line.range.contains(&own) {
                    continue;
                }
                let at = s.at[usize::from(end)];
                let run = runs
                    .iter()
                    .find(|r| at == if end { r.range.end } else { r.range.start });
                let Some(run) = run.filter(|r| !r.range.is_empty()) else {
                    continue;
                };
                let (levels, turned) = visual.get_or_insert_with(|| {
                    bidi.visual_runs(para, line.range.start..line.range.end.min(para.range.end))
                });
                // The part of that run the line breaker put it beside, all of it read one way.
                let byte = if end { at - 1 } else { at };
                let Some(part) = turned.iter().find(|r| r.contains(&byte)) else {
                    continue;
                };
                let piece = part.start.max(run.range.start)..part.end.min(run.range.end);
                let rtl = levels.get(part.start).is_some_and(Level::is_rtl);
                let left = end == rtl;
                // One of nothing but controls has a place and no width.
                let was = outermost(glyphs, &piece, left).or_else(|| {
                    let at = glyphs.iter().position(|g| piece.contains(&(g.cluster as usize)))?;
                    Some(at + usize::from(!left))
                });
                let now = outermost(glyphs, &(s.range.start..last), end == s.rtl);
                if let (Some(was), Some(now)) = (was, now)
                    && was != now
                {
                    moved = true;
                    // A gap after the last glyph moves none.
                    if let Some(g) = gaps.get_mut(was) {
                        *g -= width;
                    }
                    if let Some(g) = gaps.get_mut(now) {
                        *g += width;
                    }
                }
            }
        }
        if !moved {
            continue;
        }
        let out = out.get_or_insert_with(|| Paragraph {
            id: paragraph_id(),
            ..Paragraph::clone(&p)
        });
        let mut by = 0.0;
        for (g, gap) in out.glyphs[line.glyphs.clone()].iter_mut().zip(&gaps) {
            by += gap;
            g.x += by;
        }
    }
    out.map_or(p, Arc::new)
}

/// The index in `glyphs`, a line's, of the leftmost of bytes `range` (or the one past the rightmost).
fn outermost(glyphs: &[Glyph], range: &Range<usize>, left: bool) -> Option<usize> {
    let mut pieces = crate::text::pieces(glyphs, range);
    if left {
        pieces.next().map(|p| p.start)
    } else {
        pieces.last().map(|p| p.end)
    }
}
