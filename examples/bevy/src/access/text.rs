//! A text field's text for a screen reader, which AccessKit has it read by nodes of their own: a run is a line, or a part of
//! a long one, and an entity in the field's.

use accesskit as ak;
use bevy::prelude::*;
use ruin::{AccessText, NodeId};

/// The most characters in a run: AccessKit counts the places of its words in a byte.
const LONGEST: usize = 200;

/// On a run's entity: where in its page it is.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Run {
    pub page: Entity,
    pub field: NodeId,
    pub line: usize,
    /// The first of its characters, in its line.
    pub from: usize,
    count: usize,
}

/// The runs of `field`'s text, in order.
pub(super) fn runs(page: Entity, field: NodeId, text: &AccessText) -> Vec<Run> {
    let mut out = Vec::new();
    for (line, l) in text.lines.iter().enumerate() {
        let chars = l.text.chars().count();
        out.extend((0..chars.max(1)).step_by(LONGEST).map(|from| Run {
            page,
            field,
            line,
            from,
            count: (chars - from).min(LONGEST),
        }));
    }
    out
}

/// The run `runs[i]` as AccessKit has it. `ids` are the runs' own.
pub(super) fn node(text: &AccessText, runs: &[Run], i: usize, ids: &[ak::NodeId]) -> ak::Node {
    let run = runs[i];
    let line = &text.lines[run.line];
    let chars: Vec<char> = line.text.chars().collect();
    let end = run.from + run.count;
    let own = &chars[run.from..end];
    let mut k = ak::Node::new(ak::Role::TextRun);
    k.set_value(own.iter().collect::<String>());
    k.set_character_lengths(own.iter().map(|c| c.len_utf8() as u8).collect::<Vec<_>>());
    // A word starts where the arrow keys, with Ctrl, have one.
    let wordy = |c: char| c.is_alphanumeric() || c == '_';
    let starts = (run.from..end).filter(|&i| wordy(chars[i]) && (i == 0 || !wordy(chars[i - 1])));
    k.set_word_starts(starts.map(|i| (i - run.from) as u8).collect::<Vec<_>>());
    if let Some(b) = line.bounds {
        let edges = line.edges.get(run.from..=end);
        let (left, right) = edges.map_or((0.0, b.w), |e| (e[0], e[run.count]));
        k.set_bounds(ak::Rect::new(
            f64::from(b.x + left),
            f64::from(b.y),
            f64::from(b.x + right),
            f64::from(b.y + b.h),
        ));
        // None when they don't run from left to right.
        if let Some(e) = edges {
            k.set_text_direction(ak::TextDirection::LeftToRight);
            k.set_character_positions(e[..run.count].iter().map(|x| x - left).collect::<Vec<_>>());
            k.set_character_widths(e.windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>());
        }
    }
    let same = |j: usize| runs.get(j).is_some_and(|r| r.line == run.line);
    if i > 0 && same(i - 1) {
        k.set_previous_on_line(ids[i - 1]);
    }
    if same(i + 1) {
        k.set_next_on_line(ids[i + 1]);
    }
    k
}

/// Where the user's selection starts and their caret is, in the runs.
pub(super) fn selection(text: &AccessText, runs: &[Run], ids: &[ak::NodeId]) -> Option<ak::TextSelection> {
    let at = |(line, character): (usize, usize)| {
        // A line's end is its last run's.
        let i = runs.iter().rposition(|r| r.line == line && r.from <= character)?;
        Some(ak::TextPosition {
            node: ids[i],
            character_index: character - runs[i].from,
        })
    };
    let [anchor, caret] = text.selection?;
    Some(ak::TextSelection {
        anchor: at(anchor)?,
        focus: at(caret)?,
    })
}

/// The lines and characters that places in the runs of `page`'s `field` stand for.
pub(super) fn place(
    page: Entity,
    field: NodeId,
    to: &ak::TextSelection,
    runs: &Query<&Run>,
) -> Option<[(usize, usize); 2]> {
    let of = |p: &ak::TextPosition| {
        let run = runs.get(Entity::try_from_bits(p.node.0)?).ok()?;
        (run.page == page && run.field == field).then_some((run.line, run.from + p.character_index))
    };
    Some([of(&to.anchor)?, of(&to.focus)?])
}
