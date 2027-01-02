//! Which lines can be folded into the one above them, by how far they're indented and by a language's own marks, and which
//! of them are.
//!
//! What's found, and how it's kept as the text changes, follows VS Code's `indentRangeProvider.ts` and `foldingModel.ts`.

use std::ops::Range;

use super::rules::{Folding, Mark};
use super::text::{Edit, Place, Side, Text, follow};

/// How many can be folded in one text, as in VS Code. Past that, those that are indented furthest can't.
const MOST: usize = 5000;

/// What a line has to do with folding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Line {
    /// There's nothing on it but spaces.
    Blank,
    /// It's indented this far, in columns.
    Indented(u32, Option<Mark>),
}

impl Line {
    fn of(text: &str, tab: usize, rules: &Folding) -> Line {
        let mut indent = 0;
        for byte in text.bytes() {
            match byte {
                b' ' => indent += 1,
                b'\t' => indent = super::motion::next_stop(indent, tab),
                _ => return Line::Indented(u32::try_from(indent).unwrap_or(u32::MAX), rules.mark(text)),
            }
        }
        Line::Blank
    }
}

/// Where a fold comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Source {
    Found,
    /// It was closed when what it was found by went, such as by an edit that's half done.
    Kept,
    /// Someone made it of what was selected.
    Made,
}

/// Lines that fold into the first of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Region {
    pub(super) first: usize,
    pub(super) last: usize,
    pub(super) closed: bool,
    pub(super) source: Source,
    /// The innermost of those that it's in.
    pub(super) parent: Option<usize>,
}

impl Region {
    fn new(first: usize, last: usize) -> Region {
        Region {
            first,
            last,
            closed: false,
            source: Source::Found,
            parent: None,
        }
    }

    pub(super) fn made(first: usize, last: usize) -> Region {
        Region {
            closed: true,
            source: Source::Made,
            ..Region::new(first, last)
        }
    }

    pub(super) fn has(&self, line: usize) -> bool {
        self.first <= line && line <= self.last
    }

    fn is_in(&self, other: &Region) -> bool {
        other.first <= self.first && self.last <= other.last
    }
}

/// Lines that are out of sight, in one that's closed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Hidden {
    pub(super) lines: Range<usize>,
    /// How many lines are hidden before these.
    before: usize,
}

/// A text with the lines of it that are out of sight.
#[derive(Clone, Copy)]
pub(super) struct Seen<'a> {
    pub(super) text: &'a Text,
    hidden: &'a [Hidden],
}

impl Seen<'_> {
    /// All of a text.
    pub(super) fn all(text: &Text) -> Seen<'_> {
        Seen { text, hidden: &[] }
    }

    /// The hidden lines that are the last to begin at a line or before it.
    fn before(&self, line: usize) -> Option<&Hidden> {
        let after = self.hidden.partition_point(|h| h.lines.start <= line);
        after.checked_sub(1).map(|i| &self.hidden[i])
    }

    pub(super) fn is_hidden(&self, line: usize) -> bool {
        self.before(line).is_some_and(|h| line < h.lines.end)
    }

    /// How many lines in sight are above a line, or above the one that it's folded into.
    pub(super) fn row(&self, line: usize) -> usize {
        match self.before(line) {
            Some(h) if line < h.lines.end => h.lines.start - 1 - h.before,
            Some(h) => line - h.before - h.lines.len(),
            None => line,
        }
    }

    /// The line that has this many lines in sight above it.
    pub(super) fn line_at(&self, row: usize) -> usize {
        let after = self.hidden.partition_point(|h| h.lines.start - h.before <= row);
        match after.checked_sub(1).map(|i| &self.hidden[i]) {
            Some(h) => row + h.before + h.lines.len(),
            None => row,
        }
    }

    /// How many lines are in sight.
    pub(super) fn rows(&self) -> usize {
        let hidden = self.hidden.last().map_or(0, |h| h.before + h.lines.len());
        self.text.line_count() - hidden
    }

    /// A place in sight: one that isn't is at the end of the line that it's folded into.
    pub(super) fn nearest(&self, place: Place) -> Place {
        match self.before(place.line) {
            Some(h) if place.line < h.lines.end => self.text.end_of(h.lines.start - 1),
            _ => place,
        }
    }

    /// The last place in sight.
    pub(super) fn end(&self) -> Place {
        self.nearest(self.text.end())
    }
}

/// What in a text can be folded and is.
#[derive(Default)]
pub(super) struct Folds {
    lines: Vec<Line>,
    /// In the order of their first lines. No two have the same one.
    pub(super) regions: Vec<Region>,
    hidden: Vec<Hidden>,
    /// The lines aren't what the regions were found by.
    stale: bool,
    /// The text was edited since they were.
    edited: bool,
    /// One was opened as something in it was typed on, which the next edit leaves out if it isn't to be had any more.
    opened: bool,
    /// Some edit was of more than a line.
    moved: bool,
    /// Where those are now that are closed or don't come from the text alone, by their number.
    followed: Vec<(usize, Range<Place>)>,
}

impl Folds {
    /// Starts over with another text or language, with nothing folded.
    pub(super) fn start_over(&mut self, text: &Text, tab: usize, rules: &Folding) {
        let lines = (0..text.line_count()).map(|line| Line::of(text.line(line), tab, rules));
        *self = Folds {
            lines: lines.collect(),
            ..Folds::default()
        };
        self.regions = regions(&self.lines, rules.off_side);
        find_parents(&mut self.regions);
    }

    /// Goes by another width of tabs, or another language.
    pub(super) fn read_again(&mut self, text: &Text, tab: usize, rules: &Folding) {
        for (at, line) in self.lines.iter_mut().enumerate() {
            *line = Line::of(text.line(at), tab, rules);
        }
        self.stale = true;
    }

    pub(super) fn seen<'a>(&'a self, text: &'a Text) -> Seen<'a> {
        Seen {
            text,
            hidden: &self.hidden,
        }
    }

    pub(super) fn hides(&self) -> bool {
        !self.hidden.is_empty()
    }

    /// Follows edits to the text, which are in order and made at once. `back` is what [`Text::apply`] gave for them.
    pub(super) fn edited(&mut self, text: &Text, tab: usize, rules: &Folding, edits: &[Edit], back: &[Edit]) {
        let (Some(first), Some(last)) = (edits.first(), edits.last()) else {
            return;
        };
        let touched = first.range.start.line..last.range.end.line + 1;
        let now = back[0].range.start.line..back[back.len() - 1].range.end.line + 1;
        let same = touched.len() == now.len();
        let new: Vec<Line> = now.map(|line| Line::of(text.line(line), tab, rules)).collect();
        self.stale |= !same || self.lines[touched.clone()] != new[..];
        self.lines.splice(touched, new);
        self.moved |= edits
            .iter()
            .any(|edit| edit.range.start.line != edit.range.end.line || edit.text.contains('\n'));
        self.edited = true;
        let places = self
            .followed
            .iter_mut()
            .flat_map(|(_, Range { start, end })| [(start, Side::Before), (end, Side::After)]);
        follow(&mut places.collect::<Vec<_>>(), edits, back);
    }

    /// Finds what can be folded in the text as it is now. What's closed stays so, unless something that's selected, by
    /// these lines, begins in it. It says whether other lines are hidden, or the same as others.
    pub(super) fn update(&mut self, text: &Text, rules: &Folding, selected: &[usize]) -> bool {
        let edited = std::mem::take(&mut self.edited);
        if !self.stale && !(edited && (self.opened || !self.followed.is_empty())) {
            self.moved = false;
            return false;
        }
        self.stale = false;
        let begins_in = |lines: std::ops::RangeInclusive<usize>| selected.iter().any(|line| lines.contains(line));
        let mut opened = false;
        let followed: Vec<Region> = std::mem::take(&mut self.followed)
            .into_iter()
            .map(|(i, Range { start, end })| {
                let region = self.regions[i];
                let closed = region.closed && !begins_in(start.line + 1..=end.line);
                opened |= closed != region.closed;
                Region {
                    first: start.line,
                    last: end.line,
                    closed,
                    ..region
                }
            })
            .collect();
        self.opened = opened;
        let found = regions(&self.lines, rules.off_side);
        self.regions = merged(found, &followed, text.line_count(), begins_in);
        self.changed(text)
    }

    /// Puts these in with the others.
    pub(super) fn add(&mut self, text: &Text, mut made: Vec<Region>) -> bool {
        made.sort_by_key(|region| region.first);
        let old = std::mem::take(&mut self.regions);
        self.regions = merged(old, &made, text.line_count(), |_| false);
        self.stale = true;
        self.changed(text)
    }

    /// Keeps those that this says to, by their number.
    pub(super) fn keep(&mut self, text: &Text, keep: impl Fn(usize, &Region) -> bool) -> bool {
        let mut i = 0;
        self.regions.retain(|region| {
            i += 1;
            keep(i - 1, region)
        });
        // What those were over can be folded again.
        self.stale = true;
        self.changed(text)
    }

    /// Closes those of these that are open and opens the others, each once.
    pub(super) fn toggle(&mut self, text: &Text, mut which: Vec<usize>) -> bool {
        which.sort_unstable();
        which.dedup();
        for &i in &which {
            self.regions[i].closed = !self.regions[i].closed;
        }
        !which.is_empty() && self.changed(text)
    }

    /// Follows what the regions are now with the rest. It says whether other lines are hidden, or the same as others.
    fn changed(&mut self, text: &Text) -> bool {
        find_parents(&mut self.regions);
        let mut hidden: Vec<Hidden> = Vec::new();
        for region in self.regions.iter().filter(|region| region.closed) {
            let last = hidden.last();
            if last.is_some_and(|h| region.first < h.lines.end) {
                continue;
            }
            hidden.push(Hidden {
                lines: region.first + 1..region.last + 1,
                before: last.map_or(0, |h| h.before + h.lines.len()),
            });
        }
        let kept = self.regions.iter().enumerate();
        self.followed = kept
            .filter(|(_, region)| region.closed || region.source != Source::Found)
            .map(|(i, region)| (i, text.end_of(region.first)..text.end_of(region.last)))
            .collect();
        let other = std::mem::take(&mut self.moved) || hidden != self.hidden;
        self.hidden = hidden;
        other
    }

    /// The innermost one that a line is in, by its number.
    pub(super) fn at(&self, line: usize) -> Option<usize> {
        let after = self.regions.partition_point(|region| region.first <= line);
        let mut at = after.checked_sub(1);
        while let Some(i) = at
            && self.regions[i].last < line
        {
            at = self.regions[i].parent;
        }
        at
    }

    /// Those that a line is in, from the innermost out.
    pub(super) fn around(&self, line: usize) -> impl Iterator<Item = usize> {
        std::iter::successors(self.at(line), |&i| self.regions[i].parent)
    }

    /// Those in one, or all, with how deep each is in there. The outermost are at 1.
    pub(super) fn inside(&self, of: Option<usize>) -> Vec<(usize, usize)> {
        let first = of.map_or(0, |i| i + 1);
        let end = of.map_or(usize::MAX, |i| self.regions[i].last);
        let mut around: Vec<Region> = Vec::new();
        let mut all = Vec::new();
        for (i, region) in self.regions.iter().enumerate().skip(first) {
            if region.first >= end {
                break;
            }
            while around.last().is_some_and(|outer| !region.is_in(outer)) {
                around.pop();
            }
            around.push(*region);
            all.push((i, around.len()));
        }
        all
    }

    /// Whether one of two is in the other, or they're the same.
    pub(super) fn nest(&self, a: usize, b: usize) -> bool {
        let (a, b) = (&self.regions[a], &self.regions[b]);
        a.is_in(b) || b.is_in(a)
    }
}

/// What can be folded by how the lines are indented, and by the marks on them.
fn regions(lines: &[Line], off_side: bool) -> Vec<Region> {
    /// Lines further down that may be in one that a line above them begins.
    struct Below {
        /// None for what's above the mark of an end, which goes on until the one of its start.
        indent: Option<i64>,
        /// The line after the last one that's in it.
        end: usize,
        line: usize,
    }
    let mut below = vec![Below {
        indent: Some(-1),
        end: lines.len(),
        line: lines.len(),
    }];
    let mut found: Vec<(Region, i64)> = Vec::new();
    for (at, &line) in lines.iter().enumerate().rev() {
        let (indent, mark) = match line {
            Line::Blank => {
                if off_side && let Some(last) = below.last_mut() {
                    last.end = at;
                }
                continue;
            }
            Line::Indented(indent, mark) => (i64::from(indent), mark),
        };
        let here = |indent| Below {
            indent,
            end: at,
            line: at,
        };
        match mark {
            Some(Mark::End) => {
                below.push(here(None));
                continue;
            }
            Some(Mark::Start) => {
                if let Some(end) = below.iter().rposition(|b| b.indent.is_none()) {
                    found.push((Region::new(at, below[end].line), indent));
                    below.truncate(end);
                    below.push(here(Some(indent)));
                    continue;
                }
            }
            None => {}
        }
        let deeper = |b: &Below| b.indent.is_some_and(|other| other > indent);
        if below.last().is_some_and(deeper) {
            while below.last().is_some_and(deeper) {
                below.pop();
            }
            // The one for what's after the text is never deeper.
            let end = below.last().map_or(lines.len(), |b| b.end);
            if end - 1 > at {
                found.push((Region::new(at, end - 1), indent));
            }
        }
        match below.last_mut() {
            Some(last) if last.indent == Some(indent) => last.end = at,
            _ => below.push(here(Some(indent))),
        }
    }
    found.reverse();
    if found.len() > MOST {
        leave_out_deepest(&mut found);
    }
    found.into_iter().map(|(region, _)| region).collect()
}

/// Leaves [`MOST`] of them, those that are indented least.
fn leave_out_deepest(found: &mut Vec<(Region, i64)>) {
    let mut indents: Vec<i64> = found.iter().map(|&(_, indent)| indent).collect();
    indents.sort_unstable();
    let deepest = indents[MOST];
    let mut room = MOST - indents.partition_point(|&indent| indent < deepest);
    found.retain(|&(_, indent)| {
        indent < deepest
            || (indent == deepest && room > 0 && {
                room -= 1;
                true
            })
    });
}

/// Notes which each is in.
fn find_parents(regions: &mut [Region]) {
    let mut around: Vec<usize> = Vec::new();
    for i in 0..regions.len() {
        while around.last().is_some_and(|&outer| !regions[i].is_in(&regions[outer])) {
            around.pop();
        }
        regions[i].parent = around.last().copied();
        around.push(i);
    }
}

/// What was found with what was there before and stays: those that are closed, and those that someone made.
fn merged(
    found: Vec<Region>,
    kept: &[Region],
    lines: usize,
    begins_in: impl Fn(std::ops::RangeInclusive<usize>) -> bool,
) -> Vec<Region> {
    let mut found = found.into_iter().peekable();
    let mut rest = kept;
    let mut all: Vec<Region> = Vec::new();
    let mut around: Vec<usize> = Vec::new();
    loop {
        let next = match (found.peek().copied(), rest.split_first()) {
            (None, None) => break,
            (new, Some((&old, others))) if new.is_none_or(|new| new.first >= old.first) => {
                rest = others;
                match new.filter(|new| new.first == old.first) {
                    Some(new) => {
                        found.next();
                        if old.source == Source::Made {
                            old
                        } else {
                            let same = new.last == old.last || !begins_in(new.first + 1..=new.last + 1);
                            Region {
                                closed: old.closed && same,
                                source: Source::Found,
                                ..new
                            }
                        }
                    }
                    None if old.closed && old.source == Source::Found => Region {
                        source: Source::Kept,
                        ..old
                    },
                    None => old,
                }
            }
            (new, _) => {
                let Some(new) = new else { break };
                found.next();
                // One that someone made and that begins in this one and goes on after it is what stays.
                let mut in_it = rest.iter().take_while(|old| old.first <= new.last);
                if in_it.any(|old| old.source == Source::Made && old.last > new.last) {
                    continue;
                }
                new
            }
        };
        while around.last().is_some_and(|&outer| all[outer].last < next.first) {
            around.pop();
        }
        let fits = next.last > next.first
            && all.last().is_none_or(|last| next.first > last.first)
            && next.last < lines
            && around.last().is_none_or(|&outer| all[outer].last >= next.last);
        if fits {
            around.push(all.len());
            all.push(next);
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(text: &str, off_side: bool) -> Vec<(usize, usize)> {
        let text = Text::new(text);
        let mut rules = Folding::default();
        rules.off_side = off_side;
        let mut folds = Folds::default();
        folds.start_over(&text, 4, &rules);
        folds.regions.iter().map(|r| (r.first, r.last)).collect()
    }

    #[test]
    fn lines_fold_by_how_far_theyre_indented() {
        let text = "a\n  b\n    c\n\n  d\ne\n\n  f\n";
        // Without an `off side` language the blank line after a block stays with it, up to where the next one begins.
        assert_eq!(found(text, false), [(0, 4), (1, 3), (5, 8)]);
        assert_eq!(found(text, true), [(0, 4), (1, 2), (5, 7)]);
        // A tab goes to the next stop.
        assert_eq!(found("a\n\tb\n    c", false), [(0, 2)]);
        assert_eq!(found("a\nb", false), []);
    }

    #[test]
    fn rows_leave_out_what_is_hidden() {
        let text = Text::new("a\n b\n b\nc\n d\n  e\n d\nf");
        let mut folds = Folds::default();
        folds.start_over(&text, 4, &Folding::default());
        let seen = folds.seen(&text);
        assert_eq!((seen.rows(), seen.row(5), seen.line_at(5)), (8, 5, 5));
        assert_eq!(folds.regions.len(), 3);
        assert!(folds.toggle(&text, vec![0, 1]));
        // What's in one that's closed hides nothing more when it's closed too.
        assert!(!folds.toggle(&text, vec![2]));
        let seen = folds.seen(&text);
        assert_eq!(seen.rows(), 3);
        assert_eq!([0, 1, 2, 3, 4, 6, 7].map(|line| seen.row(line)), [0, 0, 0, 1, 1, 1, 2]);
        assert_eq!([0, 1, 2].map(|row| seen.line_at(row)), [0, 3, 7]);
        assert_eq!(seen.nearest(Place::new(5, 1)), Place::new(3, 1));
        assert_eq!(seen.nearest(Place::new(7, 1)), Place::new(7, 1));
    }

    #[test]
    fn a_text_with_very_many_keeps_the_outermost() {
        let block = "a\n  b\n    c\n";
        let text = Text::new(&block.repeat(4000));
        let mut folds = Folds::default();
        folds.start_over(&text, 4, &Folding::default());
        assert_eq!(folds.regions.len(), MOST);
        // Every `a`, and the first of the `b`s.
        let outer = folds.regions.iter().filter(|r| r.first % 3 == 0).count();
        assert_eq!(outer, 4000);
        assert_eq!(folds.regions.last().map(|r| r.first), Some(3 * 3999));
    }
}
