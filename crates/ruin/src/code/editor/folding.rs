//! Folding lines away and getting them back: the commands, and what the cursors do about lines that are out of sight.

use ruin_css::Change;

use super::Editor;
use super::command::Command;
use super::cursor::Cursor;
use super::folds::{Region, Source};
use super::text::{Place, Selection};

/// Lines that can be folded into the first of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fold {
    /// The line that stays in sight.
    pub first: usize,
    pub last: usize,
    /// The lines after the first are out of sight.
    pub closed: bool,
}

/// What folds or unfolds along with the lines whose mark is clicked.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FoldWith {
    #[default]
    Alone,
    /// What can be folded in there first and, once all of that is, the lines themselves, as with Shift.
    Inside,
    /// All the others, and not those themselves, as with Alt.
    Others,
}

impl Editor {
    /// What can be folded, from the text's start to its end.
    pub fn folds(&self) -> impl Iterator<Item = Fold> + '_ {
        self.folds.regions.iter().map(fold)
    }

    /// The lines that fold into this one, if there are any.
    pub fn fold_at(&self, line: usize) -> Option<Fold> {
        self.fold_from(line).map(|i| fold(&self.folds.regions[i]))
    }

    /// Folds the lines that fold into this one, or unfolds them.
    pub fn toggle_fold(&mut self, line: usize, with: FoldWith) -> Change {
        let Some(at) = self.fold_from(line) else {
            return Change::Unchanged;
        };
        let regions = &self.folds.regions;
        let closed = regions[at].closed;
        let which = match with {
            FoldWith::Alone => vec![at],
            FoldWith::Inside => {
                let inside = self.folds.inside(Some(at)).into_iter().map(|(i, _)| i);
                let mut which: Vec<usize> = inside.filter(|&i| regions[i].closed == closed).collect();
                if closed || which.is_empty() {
                    which.push(at);
                }
                which
            }
            FoldWith::Others => {
                let others: Vec<usize> = (0..regions.len()).filter(|&i| !self.folds.nest(i, at)).collect();
                let closed: Vec<usize> = others.iter().copied().filter(|&i| regions[i].closed).collect();
                if closed.is_empty() { others } else { closed }
            }
        };
        let any = !which.is_empty();
        self.toggle_folds(which);
        Change::when(any)
    }

    /// Whether a line is out of sight, in lines that are folded.
    pub fn is_folded_away(&self, line: usize) -> bool {
        self.folds.seen(&self.text).is_hidden(line)
    }

    /// How many lines are in sight, or would be on a page tall enough.
    pub fn rows(&self) -> usize {
        self.folds.seen(&self.text).rows()
    }

    /// How many lines in sight are above this one. One that's folded away has the row of the line it's folded into.
    pub fn row(&self, line: usize) -> usize {
        self.folds.seen(&self.text).row(line.min(self.text.line_count() - 1))
    }

    /// The line on a row. Past the last it's the last.
    pub fn line_on_row(&self, row: usize) -> usize {
        let seen = self.folds.seen(&self.text);
        seen.line_at(row.min(seen.rows() - 1))
    }

    /// The place as the page shows it: one that's folded away is at the end of the line it's folded into.
    pub fn in_sight(&self, place: Place) -> Place {
        self.folds.seen(&self.text).nearest(self.text.nearest(place))
    }

    /// The one that begins at a line, by its number.
    fn fold_from(&self, line: usize) -> Option<usize> {
        self.folds.at(line).filter(|&i| self.folds.regions[i].first == line)
    }

    /// Does one that folds, unfolds, or goes to what can be folded, if it's that.
    pub(super) fn fold(&mut self, command: Command) -> bool {
        use Command as C;
        match command {
            C::Fold => self.toggle_each(|editor, line| editor.folds.around(line).find(|&i| !editor.is_closed(i))),
            C::Unfold => self.toggle_each(|editor, line| editor.folds.at(line).filter(|&i| editor.is_closed(i))),
            C::ToggleFold => self.toggle_each(|editor, line| editor.folds.at(line)),
            C::FoldRecursively => self.set_folds_inside(Some(true)),
            C::UnfoldRecursively => self.set_folds_inside(Some(false)),
            C::ToggleFoldRecursively => self.set_folds_inside(None),
            C::FoldAll => self.set_folds(true, |_, _| true),
            C::UnfoldAll => self.set_folds(false, |_, _| true),
            C::FoldAllExcept | C::UnfoldAllExcept => {
                let at: Vec<usize> = self
                    .fold_lines()
                    .iter()
                    .filter_map(|&line| self.folds.at(line))
                    .collect();
                self.set_folds(command == C::FoldAllExcept, |editor, i| {
                    !at.iter().any(|&at| editor.folds.nest(i, at))
                });
            }
            C::FoldLevel1 => self.fold_level(1),
            C::FoldLevel2 => self.fold_level(2),
            C::FoldLevel3 => self.fold_level(3),
            C::FoldLevel4 => self.fold_level(4),
            C::FoldLevel5 => self.fold_level(5),
            C::FoldLevel6 => self.fold_level(6),
            C::FoldLevel7 => self.fold_level(7),
            C::FoldAllBlockComments => {
                if let Some((open, _)) = self.rules.comments.block.clone() {
                    self.set_folds(true, |editor, i| editor.first_line(i).trim_start().starts_with(&open));
                }
            }
            C::FoldAllMarkerRegions | C::UnfoldAllMarkerRegions => {
                self.set_folds(command == C::FoldAllMarkerRegions, |editor, i| {
                    editor.rules.folding.is_start(editor.first_line(i))
                });
            }
            C::CreateFoldingRangeFromSelection => self.fold_selections(),
            C::RemoveManualFoldingRanges => self.remove_made_folds(),
            C::GotoParentFold => self.go_to_fold(Editor::fold_over),
            C::GotoPreviousFold => self.go_to_fold(|editor, line| editor.fold_beside(line, false)),
            C::GotoNextFold => self.go_to_fold(|editor, line| editor.fold_beside(line, true)),
            _ => return false,
        }
        true
    }

    fn is_closed(&self, i: usize) -> bool {
        self.folds.regions[i].closed
    }

    fn first_line(&self, i: usize) -> &str {
        self.text.line(self.folds.regions[i].first)
    }

    /// The lines that the commands go by: those where what's selected begins.
    fn fold_lines(&self) -> Vec<usize> {
        self.cursors.iter().map(|c| c.selection().start().line).collect()
    }

    /// Opens or closes these, which are closed or open, and has no cursor in what's hidden by it.
    fn toggle_folds(&mut self, which: Vec<usize>) {
        if self.folds.toggle(&self.text, which) {
            self.columns = None;
            self.leave_hidden();
            self.check_snippet();
        }
    }

    fn toggle_each(&mut self, which: impl Fn(&Editor, usize) -> Option<usize>) {
        let which = self.fold_lines().iter().filter_map(|&line| which(self, line)).collect();
        self.toggle_folds(which);
    }

    /// Closes or opens what the cursors are in and what's in there or, with none, whichever it isn't.
    fn set_folds_inside(&mut self, close: Option<bool>) {
        let mut which = Vec::new();
        for at in self.fold_lines().iter().filter_map(|&line| self.folds.at(line)) {
            let close = close.unwrap_or(!self.is_closed(at));
            let inside = self.folds.inside(Some(at)).into_iter().map(|(i, _)| i);
            which.extend(
                std::iter::once(at)
                    .chain(inside)
                    .filter(|&i| self.is_closed(i) != close),
            );
        }
        self.toggle_folds(which);
    }

    fn set_folds(&mut self, close: bool, which: impl Fn(&Editor, usize) -> bool) {
        let all = 0..self.folds.regions.len();
        let which = all.filter(|&i| self.is_closed(i) != close && which(self, i)).collect();
        self.toggle_folds(which);
    }

    fn fold_level(&mut self, level: usize) {
        let lines = self.fold_lines();
        let free = |i: usize| !self.is_closed(i) && !lines.iter().any(|&line| self.folds.regions[i].has(line));
        let all = self.folds.inside(None).into_iter();
        let which = all
            .filter(|&(i, deep)| deep == level && free(i))
            .map(|(i, _)| i)
            .collect();
        self.toggle_folds(which);
    }

    fn fold_selections(&mut self) {
        let mut made = Vec::new();
        let mut to = None;
        for range in self.selections().iter().map(Selection::range) {
            let last = range.end.line - usize::from(range.end.at == 0 && range.end.line > 0);
            if last > range.start.line {
                made.push(Region::made(range.start.line, last));
                to = Some(range.start.line);
            }
        }
        let Some(to) = to else { return };
        self.put_cursors(vec![Cursor::new(Selection::at(Place::new(to, 0)))]);
        if self.folds.add(&self.text, made) {
            self.leave_hidden();
        }
        self.settle();
    }

    /// Forgets the one at each cursor that someone made, or those in what's selected. A cursor in none forgets all.
    fn remove_made_folds(&mut self) {
        let selections = self.selections();
        let at: Vec<Option<usize>> = selections
            .iter()
            .filter(|s| s.is_empty())
            .map(|s| {
                let mut around = self.folds.around(s.caret.line);
                around.find(|&i| self.folds.regions[i].source != Source::Found)
            })
            .collect();
        let over = |region: &Region| {
            let some = selections.iter().filter(|s| !s.is_empty());
            let mut lines = some.map(|s| (s.start().line, s.end().line));
            lines.any(|(first, last)| first <= region.last && region.first <= last)
        };
        let all = at.contains(&None);
        let changed = self.folds.keep(&self.text, |i, region| {
            region.source == Source::Found || !(all || at.contains(&Some(i)) || over(region))
        });
        if changed {
            self.leave_hidden();
        }
        self.settle();
    }

    fn go_to_fold(&mut self, to: impl Fn(&Editor, usize) -> Option<usize>) {
        if let Some(line) = to(self, self.cursors[0].selection().start().line) {
            self.put_cursors(vec![Cursor::new(Selection::at(Place::new(line, 0)))]);
            self.settle();
        }
    }

    /// The first line of what a line is folded into, or of what that's in when it's that line.
    fn fold_over(&self, line: usize) -> Option<usize> {
        let region = &self.folds.regions[self.folds.at(line)?];
        if region.first != line {
            return Some(region.first);
        }
        region.parent.map(|parent| self.folds.regions[parent].first)
    }

    /// The first line of what can be folded before or after a line: from one of those, the next one in the same lines.
    fn fold_beside(&self, line: usize, after: bool) -> Option<usize> {
        let regions = &self.folds.regions;
        let Some(at) = self.fold_from(line) else {
            let mut all = regions.iter().map(|region| region.first);
            return if after {
                all.find(|&first| first > line)
            } else {
                all.rfind(|&first| first < line)
            };
        };
        let parent = regions[at].parent;
        let beside = |region: &&Region| region.parent == parent;
        if after {
            // VS Code looks no further than the last one's end, in no others.
            let end = parent.map_or(regions[regions.len() - 1].last, |parent| regions[parent].last);
            let mut rest = regions[at + 1..].iter().take_while(|region| region.first < end);
            rest.find(beside).map(|region| region.first)
        } else {
            let start = parent.map(|parent| regions[parent].first);
            let mut rest = regions[..at].iter().rev();
            rest.find(beside)
                .map(|region| region.first)
                .filter(|&first| start.is_none_or(|start| first > start))
        }
    }

    /// Has no cursor begin or end in what's out of sight: it goes to the end of the line that's folded there.
    fn leave_hidden(&mut self) {
        let seen = self.folds.seen(&self.text);
        if !self.folds.hides() || self.cursors.iter().all(|c| c.in_sight(seen) == *c) {
            return;
        }
        let moved = self.cursors.iter().map(|cursor| {
            let selection = cursor.selection();
            let (start, end) = (selection.start(), selection.end());
            if seen.is_hidden(start.line) || seen.is_hidden(end.line) {
                Cursor::new(selection.over(seen.nearest(start)..seen.nearest(end)))
            } else {
                cursor.clone()
            }
        });
        let moved = moved.collect();
        self.put_cursors(moved);
        self.finding = None;
        self.check_closed();
    }

    /// Follows the text and the cursors with the rest, once something is done with them: what can be folded is found in the
    /// text as it is, and what a cursor was put in is opened.
    pub(super) fn settle(&mut self) {
        self.check_closed();
        self.check_snippet();
        self.check_problem();
        self.check_notice();
        let selected = self.fold_lines();
        if self.folds.update(&self.text, &self.rules.folding, &selected) {
            self.leave_hidden();
        }
        if !self.folds.hides() {
            return;
        }
        let seen = self.folds.seen(&self.text);
        let mut open = Vec::new();
        for line in self.cursors.iter().map(|c| c.selection().anchor.line) {
            if seen.is_hidden(line) {
                let around = self.folds.around(line);
                open.extend(around.filter(|&i| self.is_closed(i) && self.folds.regions[i].first < line));
            }
        }
        if !open.is_empty() {
            self.toggle_folds(open);
        }
    }

    /// Finds what can be folded by other rules or tabs. What's folded stays so.
    pub(super) fn read_folds_again(&mut self) {
        self.folds.read_again(&self.text, self.tabs.width, &self.rules.folding);
        self.settle();
    }
}

fn fold(region: &Region) -> Fold {
    Fold {
        first: region.first,
        last: region.last,
        closed: region.closed,
    }
}
