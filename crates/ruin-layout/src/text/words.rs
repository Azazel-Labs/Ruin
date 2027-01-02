//! How wide a text's widest word is: its min-content width.

use super::*;

/// Whether [`widest_word`] can tell the min-content width of text in `runs`: they break into lines alike, with no
/// edges between them.
pub fn breaks_as_one(runs: &[TextRun]) -> bool {
    let breaking = runs.first().map(|r| r.spacing.breaking);
    runs.iter()
        .all(|r| Some(r.spacing.breaking) == breaking && r.edges == [0.0; 2])
}

/// Whether lines of `text` break anywhere before its end, when they break after its spaces and nowhere else unless its
/// words do: `None` when that isn't sure. It is of a label's letters and digits, and of a number's point, comma, colon
/// or percent sign after one of those.
pub(super) fn breaks_at_spaces(text: &[u8]) -> Option<bool> {
    let (mut before, mut breaks) = (0u8, false);
    for &b in text {
        let letter = b.is_ascii_alphanumeric();
        if !letter && b != b' ' && !(before.is_ascii_alphanumeric() && b".,:%".contains(&b)) {
            return None;
        }
        breaks |= before == b' ' && b != b' ';
        before = b;
    }
    Some(breaks)
}

/// Whether `text` in `runs` is surely one word, as wide wherever its lines may break.
pub fn one_word(text: &[u8], runs: &[TextRun]) -> bool {
    runs.iter()
        .all(|r| LineBreaking::from(r.spacing.breaking).words != WordBreaking::BreakAll)
        && breaks_at_spaces(text) == Some(false)
}

/// The widest run of glyphs between places a line may break, on any line of `p`: `text` in `runs`, laid out
/// unwrapped. Its widest word, as wide as the line breaking measures it, less the spaces it ends with, which is its
/// min-content width when the runs [break alike](breaks_as_one). None for text partly from right to left, whose words
/// aren't in order.
pub fn widest_word(text: &str, runs: &[TextRun], p: &Paragraph) -> Option<f32> {
    let rules = runs.first().map(|r| r.spacing.breaking).unwrap_or_default();
    let breaking = LineBreaking::from(rules);
    let bytes = text.as_bytes();
    if breaking.words != WordBreaking::BreakAll
        && let Some(breaks) = breaks_at_spaces(bytes)
    {
        // One word: it's as wide as the whole text.
        return if breaks {
            widest_between_spaces(bytes, p)
        } else {
            Some(p.content_width)
        };
    }
    // Match the spans that push_spans keeps together.
    let joins = thai::joins(text, rules);
    let mut breaks = line_breaks(text, breaking)
        .filter(|&(at, _)| {
            joins.binary_search(&at).is_err()
                && (!rules.is_manual()
                    || !text[..at].chars().next_back().is_some_and(spacing::unspaced)
                    || !text[at..].chars().next().is_some_and(spacing::unspaced))
        })
        .peekable();
    if breaks.peek().is_none_or(|&(at, _)| at == text.len()) {
        return Some(p.content_width);
    }
    let mut widest = 0.0f32;
    let mut last = 0;
    for line in &p.lines {
        // The word up to its last character that isn't a space, and the spaces since.
        let (mut word, mut spaces) = (0.0, 0.0);
        for g in &p.glyphs[line.glyphs.clone()] {
            let at = g.cluster as usize;
            if at < last {
                return None;
            }
            last = at;
            while let Some((b, letters)) = breaks.next_if(|&(b, _)| b <= at) {
                if b == at || !letters {
                    widest = widest.max(word);
                    (word, spaces) = (0.0, 0.0);
                }
            }
            if matches!(bytes.get(at), Some(b' ' | b'\t')) {
                spaces += g.advance;
            } else {
                word += spaces + g.advance;
                spaces = 0.0;
            }
        }
        widest = widest.max(word);
    }
    Some(widest)
}

/// [`widest_word`], of text that breaks [after its spaces](breaks_at_spaces) and nowhere else: a label's, most often.
fn widest_between_spaces(text: &[u8], p: &Paragraph) -> Option<f32> {
    let mut widest = 0.0f32;
    let mut last = 0;
    for line in &p.lines {
        let (mut word, mut spaces) = (0.0, 0.0);
        for g in &p.glyphs[line.glyphs.clone()] {
            let at = g.cluster as usize;
            if at < last {
                return None;
            }
            last = at;
            if text.get(at) == Some(&b' ') {
                spaces += g.advance;
                continue;
            }
            // A word's first letter, or one more of the same.
            if at > 0 && text.get(at - 1) == Some(&b' ') && at < text.len() {
                widest = widest.max(word);
                (word, spaces) = (0.0, 0.0);
            }
            word += spaces + g.advance;
            spaces = 0.0;
        }
        widest = widest.max(word);
    }
    Some(widest)
}

/// The widest cluster (a character with its marks, or a ligature) on any line of `p`, laid out unwrapped from
/// `text`, spaces aside: the min-content width of text whose words may break anywhere.
pub fn widest_cluster(text: &str, p: &Paragraph) -> f32 {
    let bytes = text.as_bytes();
    let mut widest = 0.0f32;
    for line in &p.lines {
        let (mut at, mut width) = (u32::MAX, 0.0f32);
        for g in &p.glyphs[line.glyphs.clone()] {
            if g.cluster != at {
                widest = widest.max(width);
                (at, width) = (g.cluster, 0.0);
            }
            if !matches!(bytes.get(g.cluster as usize), Some(b' ' | b'\t')) {
                width += g.advance;
            }
        }
        widest = widest.max(width);
    }
    widest
}
