//! A text field's text for AccessKit, which wants a node for each run of it: a line, or a part of a long one.

use accesskit as ak;

use super::super::{AccessLine, AccessText};
use crate::dom::NodeId;

/// The most characters in a run: AccessKit counts the places of its words in a byte.
const RUN: usize = 200;

/// The id of run `i` of `field`'s text. Its top bit is one that no node of the page's has, as that's in a count of how
/// often a node's place was used again.
fn run_id(field: NodeId, i: usize) -> ak::NodeId {
    ak::NodeId(1 << 63 | (field.to_bits() & 0xffff_ffff) << 31 | i as u64 & 0x7fff_ffff)
}

/// How many runs a line is in.
fn runs_of(line: &AccessLine) -> usize {
    line.text.chars().count().div_ceil(RUN).max(1)
}

/// A node for each run of `field`'s text.
pub(super) fn runs(field: NodeId, text: &AccessText) -> Vec<(ak::NodeId, ak::Node)> {
    let mut out = Vec::new();
    for line in &text.lines {
        let chars: Vec<char> = line.text.chars().collect();
        let count = runs_of(line);
        for part in 0..count {
            let from = part * RUN;
            let run = &chars[from.min(chars.len())..(from + RUN).min(chars.len())];
            let mut k = ak::Node::new(ak::Role::TextRun);
            k.set_value(run.iter().collect::<String>());
            k.set_character_lengths(run.iter().map(|c| c.len_utf8() as u8).collect::<Vec<_>>());
            // A word starts where the arrow keys, with Ctrl, have one, and what's after it, up to the next, is its own.
            let wordy = |c: char| c.is_alphanumeric() || c == '_';
            let starts = (0..run.len()).filter(|&i| {
                let before = (from + i).checked_sub(1).map(|b| chars[b]);
                wordy(run[i]) && !before.is_some_and(wordy)
            });
            k.set_word_starts(starts.map(|i| i as u8).collect::<Vec<_>>());
            if let Some(b) = line.bounds {
                let edges = line.edges.get(from..=from + run.len());
                let (left, right) = edges.map_or((0.0, b.w), |e| (e[0], e[run.len()]));
                let x = f64::from(b.x);
                k.set_bounds(ak::Rect::new(
                    x + f64::from(left),
                    f64::from(b.y),
                    x + f64::from(right),
                    f64::from(b.bottom()),
                ));
                if let Some(e) = edges {
                    k.set_text_direction(ak::TextDirection::LeftToRight);
                    k.set_character_positions(e[..run.len()].iter().map(|x| x - left).collect::<Vec<_>>());
                    k.set_character_widths(e.windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>());
                }
            }
            let id = out.len();
            if part > 0 {
                k.set_previous_on_line(run_id(field, id - 1));
            }
            if part + 1 < count {
                k.set_next_on_line(run_id(field, id + 1));
            }
            out.push((run_id(field, id), k));
        }
    }
    out
}

/// Tells the field's own node, `k`, of its runs and of the user's selection in them.
pub(super) fn describe(k: &mut ak::Node, field: NodeId, text: &AccessText) {
    let count: usize = text.lines.iter().map(runs_of).sum();
    for i in 0..count {
        k.push_child(run_id(field, i));
    }
    let at = |(line, character): (usize, usize)| {
        let before: usize = text.lines[..line].iter().map(runs_of).sum();
        // A line's end is its last run's.
        let part = (character / RUN).min(runs_of(&text.lines[line]) - 1);
        ak::TextPosition {
            node: run_id(field, before + part),
            character_index: character - part * RUN,
        }
    };
    if let Some([anchor, caret]) = text.selection {
        k.set_text_selection(ak::TextSelection {
            anchor: at(anchor),
            focus: at(caret),
        });
    }
}

/// The lines and characters that `to`, places in the runs of `field`'s text, stand for.
pub(super) fn place(field: NodeId, text: &AccessText, to: &ak::TextSelection) -> Option<[(usize, usize); 2]> {
    let of = |p: &ak::TextPosition| {
        let mut i = (p.node.0 & 0x7fff_ffff) as usize;
        if p.node != run_id(field, i) {
            return None;
        }
        for (at, line) in text.lines.iter().enumerate() {
            let runs = runs_of(line);
            if i < runs {
                return Some((at, i * RUN + p.character_index));
            }
            i -= runs;
        }
        None
    };
    Some([of(&to.anchor)?, of(&to.focus)?])
}
