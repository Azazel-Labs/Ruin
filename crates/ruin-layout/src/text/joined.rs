//! Shaping text as one across the ends of inline elements that leave its letters as they are, as CSS has it: a pair is
//! kerned, a ligature made and a letter shaped for those around it however many elements they're in.

use super::*;

/// Whether `next`, right after `span`, is shaped as more of it: only their styles, such as their colors, differ.
fn goes_on(span: &Span, next: &Span) -> bool {
    span.range.end == next.range.start
        && span.fonts == next.fonts
        && span.size == next.size
        && span.letter_spacing == next.letter_spacing
        && span.inline_box.is_none()
        && next.inline_box.is_none()
        && span.edges[1] == 0.0
        && next.edges[0] == 0.0
        && span.nowrap == next.nowrap
        && span.vertical_align == next.vertical_align
        && span.line_height == next.line_height
        && span.line_box == next.line_box
        && span.spaces == next.spaces
        && span.breaking == next.breaking
        && span.language == next.language
}

/// Joins those of `spans` that are shaped as one. Returns whether any were, whose glyphs then have the first one's style
/// until [`restyle`] gives them their own.
pub(super) fn join_spans(runs: &[TextRun], spans: &mut Vec<Span>) -> bool {
    // Letters that stand in a vertical line are set run by run.
    if spans.len() < 2 || runs.iter().any(|r| r.spacing.standing != Standing::Along) {
        return false;
    }
    let before = spans.len();
    spans.dedup_by(|next, span| {
        let one = goes_on(span, next);
        if one {
            span.range.end = next.range.end;
            span.edges[1] = next.edges[1];
        }
        one
    });
    spans.len() < before
}

/// Gives each of `glyphs` the style of the run its first character is in.
pub(super) fn restyle(runs: &[TextRun], glyphs: &mut [Glyph]) {
    let mut k = 0;
    for g in glyphs {
        let at = g.cluster as usize;
        if !runs[k].range.contains(&at) {
            // They follow the text, but for its right-to-left parts.
            let i = runs.partition_point(|r| r.range.end <= at);
            if !runs.get(i).is_some_and(|r| r.range.contains(&at)) {
                continue;
            }
            k = i;
        }
        g.style = runs[k].style;
    }
}
