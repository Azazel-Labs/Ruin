//! The ranges of commands that changed, merged into the few that a renderer visits.

use super::*;
use ruin_css::sort::Starts as _;

/// Changes below this many are merged by sorting them; more, by marking a bit per command.
pub(crate) const SORTED_CHANGES: usize = 256;

/// The most commands between two changed ranges that [`merge_changes`] joins them across.
pub(crate) const JOINED_GAP: usize = 6;

/// Whether two changed ranges with `gap` between them are handed out as one: when it's only the transforms
/// around groups (one group's end and the next one's start, as a theme that recolors every card leaves), which
/// a renderer passes over unchanged, so it has one range to visit rather than one for each group.
pub(crate) fn joins(gap: &[Cmd]) -> bool {
    gap.len() <= JOINED_GAP
        && gap
            .iter()
            .all(|c| matches!(c, Cmd::PushTransform(_) | Cmd::PopTransform))
}

/// Merges changed ranges of `cmds` into ranges in order, joining those that touch or that only transforms
/// separate ([`joins`]), emptying `changed`. Many are marked in `marks` and read back in order, rather than
/// sorted, when they aren't in order.
pub(crate) fn merge_changes(
    changed: &mut Vec<Range<usize>>,
    marks: &mut Vec<u64>,
    cmds: &[Cmd],
    mut merged: Vec<Range<usize>>,
) -> Vec<Range<usize>> {
    // The one list a patch hands out, given back by the host to fill again, sized once.
    merged.clear();
    merged.reserve(changed.len());
    // Those found in order (texts that change, down a page) are merged as they come.
    let in_order = changed.is_sorted_by_key(|r| r.start);
    if in_order || changed.len() < SORTED_CHANGES {
        if !in_order {
            changed.order_by_start();
        }
        for r in changed.drain(..) {
            match merged.last_mut() {
                Some(m) if m.end >= r.start || joins(&cmds[m.end..r.start]) => m.end = m.end.max(r.end),
                _ => merged.push(r),
            }
        }
        return merged;
    }
    marks.clear();
    marks.resize(cmds.len().div_ceil(64), 0);
    for r in changed.drain(..) {
        let mut at = r.start;
        while at < r.end {
            // What of it is in this word.
            let n = (64 - at % 64).min(r.end - at);
            marks[at / 64] |= (u64::MAX >> (64 - n)) << (at % 64);
            at += n;
        }
    }
    for (w, &word) in marks.iter().enumerate() {
        let mut bits = word;
        while bits != 0 {
            let skip = bits.trailing_zeros() as usize;
            let run = (bits >> skip).trailing_ones() as usize;
            let (start, end) = (w * 64 + skip, w * 64 + skip + run);
            match merged.last_mut() {
                Some(m) if m.end == start || joins(&cmds[m.end..start]) => m.end = end,
                _ => merged.push(start..end),
            }
            bits = if skip + run >= 64 {
                0
            } else {
                bits & !((1 << (skip + run)) - 1)
            };
        }
    }
    merged
}
