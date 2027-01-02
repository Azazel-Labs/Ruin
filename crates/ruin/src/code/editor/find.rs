//! Finding and replacing, as VS Code's find box does.

use std::ops::Range;

use ruin_css::Change;

use super::Editor;
use super::cursor::Cursor;
use super::operation::{Deed, Doing, Stops};
use super::replacement::Replacement;
use super::search::{Search, TooSlow};
use super::text::{Edit, Place, Selection, Side, follow, plain};
use super::words;

/// As many matches as are kept to be marked and counted. Replacing and selecting all of them goes on past it.
const MOST_MATCHES: usize = 19_999;
/// Longer than this, what's selected isn't what's looked for.
const LONGEST: usize = 524_288;

/// What the find box looks for, and what it puts in its place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Find {
    pub text: String,
    /// With `regex`, `$1` in it is what the first group matched, `$&` is the whole match, and `\n` and `\t` are what they
    /// are elsewhere. `\u`, `\l`, `\U` and `\L` give the next group another case.
    pub replacement: String,
    /// The text is a regular expression, as JavaScript writes them.
    pub regex: bool,
    pub match_case: bool,
    pub whole_words: bool,
    /// The replacement has the case of what it's for, if it's no pattern.
    pub keep_case: bool,
}

/// The find box's state.
#[derive(Default)]
pub(super) struct Finder {
    find: Find,
    /// It looks for a word, whatever its options say: see [`Editor::is_finding_word`].
    for_word: bool,
    open: bool,
    replaces: bool,
    /// The parts of the text it looks in, or none for all of it.
    within: Vec<Range<Place>>,
    matches: Vec<Range<Place>>,
    /// The matches are of a text or for something from before.
    stale: bool,
    /// The one that's counted as where the cursor is.
    current: Option<usize>,
    /// The find box went to it, and nothing else has moved the cursor since.
    marked: bool,
    /// Where it goes on from as the text that's looked for changes.
    from: Place,
    wrong: Option<String>,
}

impl Finder {
    /// Goes with the text.
    pub(super) fn edited(&mut self, edits: &[Edit], back: &[Edit]) {
        self.stale = true;
        if !self.within.is_empty() {
            let mut places = Vec::with_capacity(2 * self.within.len());
            for Range { start, end } in &mut self.within {
                places.extend([(start, Side::Before), (end, Side::After)]);
            }
            follow(&mut places, edits, back);
        }
    }

    /// The cursor is somewhere that the find box didn't put it.
    pub(super) fn moved(&mut self, caret: Place) {
        self.from = caret;
        self.marked = false;
    }

    pub(super) fn start_over(&mut self) {
        self.within.clear();
        self.stale = true;
        self.moved(Place::default());
    }
}

impl Editor {
    /// What's looked for. The commands that go to matches and replace them go by it.
    pub fn find(&self) -> &Find {
        &self.finder.find
    }

    /// Looks for something else. The cursor stays where it is: [`Command::NextMatchFind`](super::Command) goes to
    /// a match.
    pub fn set_find(&mut self, find: Find) -> Change {
        self.finding = None;
        self.change_find(find, false)
    }

    /// Looks for something else as someone types it into a find box: the first match from where they put the cursor is
    /// selected.
    pub fn find_as_typed(&mut self, find: Find) -> Change {
        self.finding = None;
        self.change_find(find, true)
    }

    fn change_find(&mut self, mut find: Find, goes: bool) -> Change {
        if find.text.contains('\r') {
            find.text = plain(&find.text).into_owned();
        }
        let old = self.looked_for();
        if old.text != find.text || (old.match_case, old.whole_words) != (find.match_case, find.whole_words) {
            self.finding = None;
        }
        let same = old.text == find.text
            && (old.regex, old.match_case, old.whole_words) == (find.regex, find.match_case, find.whole_words);
        self.finder.for_word = false;
        let change = Change::set(&mut self.finder.find, find);
        if !same {
            self.search_again(goes);
        }
        change
    }

    /// What the matches are of: what's in the box, but that a word is looked for as itself while the command that selects the
    /// next of it goes on.
    fn looked_for(&self) -> Find {
        let mut find = self.finder.find.clone();
        if self.finder.for_word {
            (find.regex, find.match_case, find.whole_words) = (false, true, true);
        }
        find
    }

    /// Whether the find box is open, which commands open and close.
    pub fn is_finding(&self) -> bool {
        self.finder.open
    }

    /// Whether the open find box has a field for a replacement.
    pub fn is_replacing(&self) -> bool {
        self.finder.open && self.finder.replaces
    }

    /// The parts of the text that it looks in, or none for all of it.
    pub fn find_within(&self) -> &[Range<Place>] {
        &self.finder.within
    }

    /// Every match, in order, as of now. There are at most 19,999: more aren't counted.
    pub fn matches(&mut self) -> &[Range<Place>] {
        self.look();
        &self.finder.matches
    }

    /// Which of the [`matches`](Self::matches) the cursor is at, or is the last before it.
    pub fn current_match(&mut self) -> Option<usize> {
        self.look();
        self.finder.current
    }

    /// Whether that match is where the find box went last, so that it's marked apart from the others.
    pub(crate) fn is_at_match(&self) -> bool {
        self.finder.marked
    }

    /// What's wrong with the regular expression that's looked for, when something is.
    pub fn find_error(&mut self) -> Option<&str> {
        self.look();
        self.finder.wrong.as_deref()
    }

    fn look(&mut self) {
        if self.finder.for_word && !self.is_finding_word() {
            self.look_for_word(false);
        }
        if self.finder.stale {
            self.search_again(false);
        }
    }

    /// Looks for what the command that selects the same text again does and, for as long as that goes on from a word, only for
    /// that word.
    pub(super) fn find_same(&mut self, text: &str, word: bool) {
        self.look_for_word(word);
        if self.finder.find.text != text {
            self.finder.find.text = text.to_owned();
            self.finder.stale = true;
        }
        if self.finder.open && self.finder.stale {
            self.search_again(false);
        }
    }

    fn look_for_word(&mut self, word: bool) {
        let old = self.looked_for();
        self.finder.for_word = word;
        self.finder.stale |= self.looked_for() != old;
    }

    /// Finds the matches as the text and what's looked for are now.
    fn search_again(&mut self, goes: bool) {
        for part in &mut self.finder.within {
            if part.start.line != part.end.line {
                let last = part.end.line - usize::from(part.end.at == 0);
                *part = Place::new(part.start.line, 0)..self.text.end_of(last);
            }
        }
        self.finder.stale = false;
        self.finder.marked = false;
        self.finder.wrong = None;
        let mut matches = std::mem::take(&mut self.finder.matches);
        matches.clear();
        if let Some(search) = self.search() {
            self.search_all(&search, MOST_MATCHES, &mut matches);
        }
        let selection = self.cursors[0].selection();
        let touches = matches.partition_point(|m| m.end < selection.start());
        self.finder.current = if matches.get(touches).is_some_and(|m| m.start <= selection.end()) {
            Some(touches)
        } else {
            let key = (selection.start(), selection.end());
            matches.partition_point(|m| (m.start, m.end) < key).checked_sub(1)
        };
        self.finder.matches = matches;
        if goes {
            self.go_to_next(self.finder.from);
        }
    }

    fn search(&mut self) -> Option<Search> {
        Search::new(&self.looked_for()).unwrap_or_else(|error| {
            self.finder.wrong = Some(error);
            None
        })
    }

    pub(super) fn parts(&self) -> Vec<Range<Place>> {
        let all = Place::default()..self.text.end();
        if self.finder.within.is_empty() {
            return vec![all];
        }
        let mut parts = self.finder.within.clone();
        parts.sort_by_key(|part| (part.start, part.end));
        parts.dedup_by(|next, part| {
            let over = next.start < part.end;
            if over {
                part.end = part.end.max(next.end);
            }
            over
        });
        parts
    }

    fn search_all(&mut self, search: &Search, most: usize, matches: &mut Vec<Range<Place>>) {
        profiling::scope!("ruin code find");
        let parts = self.parts();
        let done = search.each(&self.text, &parts, &mut |range, _| {
            matches.push(range);
            matches.len() < most
        });
        self.note_slow(done);
    }

    fn note_slow(&mut self, done: Result<(), TooSlow>) {
        if done.is_err() {
            self.finder.wrong = Some("It takes too long to match".to_owned());
        }
    }

    /// The matches, all of them even when there are more than are marked.
    pub(super) fn all_matches(&mut self) -> Vec<Range<Place>> {
        self.look();
        if self.finder.matches.len() < MOST_MATCHES {
            return self.finder.matches.clone();
        }
        let mut matches = Vec::new();
        if let Some(search) = self.search() {
            self.search_all(&search, usize::MAX, &mut matches);
        }
        matches
    }

    /// Selects the next match from a place on, or the first.
    fn go_to_next(&mut self, from: Place) {
        let all = self.all_matches();
        let next = |from| {
            let next = all.partition_point(|m| m.start < from);
            all.get(next).or(all.first())
        };
        let mut found = next(from);
        if found.is_some_and(|m| m.is_empty() && m.start == from) {
            let end = self.text.end_of(from.line);
            found = next(if !self.goes_by_lines() && from != end {
                Place::new(
                    from.line,
                    from.at
                        + self.text.line(from.line)[from.at..]
                            .chars()
                            .next()
                            .map_or(0, char::len_utf8),
                )
            } else if from.line + 1 < self.text.line_count() {
                Place::new(from.line + 1, 0)
            } else {
                Place::default()
            });
        }
        if let Some(found) = found.cloned() {
            self.go_to_match(found);
        }
    }

    /// Selects the last match before a place, or the last of all.
    fn go_to_previous(&mut self, from: Place) {
        let all = self.all_matches();
        let previous = |from| {
            let after = all.partition_point(|m| m.end <= from);
            after.checked_sub(1).map(|i| &all[i]).or(all.last())
        };
        let mut found = previous(from);
        if found.is_some_and(|m| m.is_empty() && m.start == from) {
            found = previous(if !self.goes_by_lines() && from.at > 0 {
                let before = self.text.line(from.line)[..from.at].chars().next_back();
                Place::new(from.line, from.at - before.map_or(0, char::len_utf8))
            } else {
                let line = from.line.checked_sub(1).unwrap_or(self.text.line_count() - 1);
                self.text.end_of(line)
            });
        }
        if let Some(found) = found.cloned() {
            self.go_to_match(found);
        }
    }

    /// Whether what's looked for is the start or end of a line, of which each has only one.
    fn goes_by_lines(&self) -> bool {
        self.looked_for().regex && self.finder.find.text.contains(['^', '$'])
    }

    fn go_to_match(&mut self, found: Range<Place>) {
        let matches = &self.finder.matches;
        self.finder.current = matches
            .binary_search_by_key(&(found.start, found.end), |m| (m.start, m.end))
            .ok();
        self.finder.marked = true;
        let found = Selection::new(found.start, found.end);
        if self.selections() != [found] {
            self.move_cursors(vec![Cursor::new(found)]);
        }
    }

    /// Selects a match by its number among the [`matches`](Self::matches), when there's one.
    pub fn select_match_at(&mut self, index: usize) -> Change {
        let Some(found) = self.matches().get(index).cloned() else {
            return Change::Failed(ruin_css::SetError::Invalid);
        };
        let before = self.selections();
        self.go_to_match(found);
        Change::when(self.selections() != before)
    }

    /// Opens the find box. With `seeds`, it looks for what's selected or the word at the cursor.
    pub(super) fn start_find(&mut self, seeds: bool) {
        self.finding = None;
        self.open_find(seeds.then(|| self.selected_text()).flatten());
    }

    /// Opens it with a field for the replacement. With `seeds`, it looks for what's selected, unless that's nothing or goes
    /// over lines.
    pub(crate) fn start_replace(&mut self, seeds: bool) {
        let selected = !self.cursors[0].selection().is_empty();
        self.start_find(seeds && selected);
        self.finder.replaces = true;
    }

    /// Shows the open find box's field for the replacement, or hides it.
    pub(crate) fn show_replacement(&mut self, shows: bool) {
        self.finder.replaces = shows;
    }

    fn open_find(&mut self, text: Option<String>) {
        self.finder.replaces &= self.finder.open;
        self.finder.open = true;
        self.finder.for_word = false;
        if let Some(text) = text {
            self.finder.find.text = text;
        }
        self.finder.moved(self.cursors[0].caret);
        self.search_again(false);
    }

    /// The text that's selected on one line or the word at the cursor, as what's looked for.
    fn selected_text(&self) -> Option<String> {
        let selection = self.cursors[0].selection();
        let Range { start, end } = selection.range();
        if start.line != end.line || end.at - start.at >= LONGEST {
            return None;
        }
        let range = if selection.is_empty() {
            words::at(&self.text, selection.caret)?
        } else {
            selection.range()
        };
        let text = self.text.slice(range);
        Some(if self.finder.find.regex {
            regress::escape(&text)
        } else {
            text
        })
    }

    pub(super) fn find_with_selection(&mut self) {
        self.finding = None;
        let selection = self.cursors[0].selection();
        let text = if selection.is_empty() {
            words::at(&self.text, selection.caret).map(|word| self.text.slice(word))
        } else {
            Some(self.text.slice(selection.range())).filter(|text| text.len() < LONGEST)
        };
        self.open_find(text);
    }

    /// Goes to the next match or the one before, and opens the find box when it isn't.
    pub(super) fn find_next(&mut self, back: bool) {
        self.stop();
        if self.finder.open && self.goes_on(back) {
            return;
        }
        let seed = if self.finder.find.text.is_empty() {
            self.selected_text()
        } else {
            None
        };
        self.open_find(seed);
        self.goes_on(back);
    }

    /// The same, for what's selected or the word at the cursor.
    pub(super) fn find_next_selected(&mut self, back: bool) {
        self.stop();
        if let Some(text) = self.selected_text() {
            let options = self.finder.find.clone();
            self.change_find(Find { text, ..options }, false);
        }
        if !self.finder.open {
            self.open_find(None);
        }
        self.goes_on(back);
    }

    fn goes_on(&mut self, back: bool) -> bool {
        let before = self.cursors[0].selection();
        if back {
            self.go_to_previous(before.start());
        } else {
            self.go_to_next(before.end());
        }
        self.cursors[0].selection() != before
    }

    pub(super) fn close_find(&mut self) {
        self.finder.open = false;
        self.finder.for_word = false;
        self.finder.within.clear();
        self.finder.stale = true;
        self.finder.marked = false;
    }

    /// Changes one of its options, while the cursor stays.
    pub(super) fn toggle_find(&mut self, change: impl FnOnce(&mut Find)) {
        let old = self.looked_for();
        let mut new = old.clone();
        change(&mut new);
        let mut find = self.finder.find.clone();
        find.keep_case = new.keep_case;
        if new.regex != old.regex {
            find.regex = new.regex;
        }
        if new.match_case != old.match_case {
            find.match_case = new.match_case;
        }
        if new.whole_words != old.whole_words {
            find.whole_words = new.whole_words;
        }
        self.change_find(find, false);
    }

    /// Looks only in what's selected or, when it does already, everywhere.
    pub(super) fn toggle_find_within(&mut self) {
        let within = if self.finder.within.is_empty() {
            let selections = self.cursors.iter().map(|cursor| cursor.selection().range());
            selections
                .map(|Range { start, end }| {
                    if end.at == 0 && end.line > start.line {
                        start..self.text.end_of(end.line - 1)
                    } else {
                        start..end
                    }
                })
                .filter(|part| !part.is_empty())
                .collect()
        } else {
            Vec::new()
        };
        if within.is_empty() && self.finder.within.is_empty() {
            return;
        }
        self.finder.within = within;
        self.finder.for_word = false;
        if self.finder.open {
            self.search_again(true);
        } else {
            self.finder.stale = true;
        }
    }

    fn replacement(&self) -> Replacement {
        let Find {
            replacement,
            regex,
            keep_case,
            ..
        } = self.looked_for();
        if regex {
            Replacement::of_pattern(&replacement, keep_case)
        } else {
            Replacement::plain(&replacement, keep_case)
        }
    }

    /// Replaces the match that's selected and goes to the next one, or only goes there.
    pub(super) fn replace_one(&mut self) {
        if !self.finder.open || self.matches().is_empty() {
            return;
        }
        let selection = self.cursors[0].selection();
        let Some((range, text)) = self.replaced_from(selection.start()) else {
            return;
        };
        if range != selection.range() {
            self.finder.moved(selection.caret);
            self.go_to_match(range);
            return;
        }
        // Undoing it selects what was replaced, and nothing beside it.
        self.cursors.truncate(1);
        self.perform(vec![Deed::replace(range, plain(&text))], Doing::Other, Stops::Both);
        self.finder.moved(self.cursors[0].caret);
        self.search_again(true);
    }

    /// The first match from a place on or, after the last, the first of all, and what it becomes.
    fn replaced_from(&mut self, from: Place) -> Option<(Range<Place>, String)> {
        let search = self.search()?;
        let replacement = self.replacement();
        let mut found = None;
        let done = if self.finder.within.is_empty() {
            search.first_from(&self.text, from, &mut |range, groups| {
                found = Some((range, replacement.of(groups)));
                false
            })
        } else {
            search.each(&self.text, &self.parts(), &mut |range, groups| {
                let past = range.start >= from;
                if past || found.is_none() {
                    found = Some((range, replacement.of(groups)));
                }
                !past
            })
        };
        self.note_slow(done);
        found
    }

    /// Replaces every match, as one step to undo.
    pub(super) fn replace_every(&mut self) {
        if !self.finder.open || self.matches().is_empty() {
            return;
        }
        let Some(search) = self.search() else {
            return;
        };
        let replacement = self.replacement();
        let parts = self.parts();
        let mut edits: Vec<Edit> = Vec::new();
        let done = search.each(&self.text, &parts, &mut |range, groups| {
            let text = replacement.of(groups);
            let text = plain(&text);
            match edits.last_mut() {
                Some(last) if last.range.end == range.start => {
                    last.range.end = range.end;
                    last.text.push_str(&text);
                }
                _ => edits.push(Edit::new(range, text)),
            }
            true
        });
        if done.is_ok() {
            let main = self.cursors[0].selection();
            let from = self.finder.from;
            self.cursors.truncate(1);
            self.perform(vec![Deed::around(main, edits)], Doing::Other, Stops::Both);
            self.finder.from = if from.line < self.text.line_count() && from.at > self.text.line(from.line).len() {
                self.text.nearest(Place::new(from.line + 1, 0))
            } else {
                self.text.nearest(from)
            };
        }
        self.search_again(false);
        self.note_slow(done);
    }

    /// Selects every match. The one that's selected already stays the main one.
    pub(super) fn select_every_match(&mut self) {
        self.stop();
        if !self.finder.open || self.matches().is_empty() {
            return;
        }
        let mut all = self.all_matches();
        let main = self.cursors[0].selection();
        let mut cursors = Vec::with_capacity(all.len());
        if let Some(at) = all.iter().position(|m| *m == main.range()) {
            all.remove(at);
            cursors.push(Cursor::new(main));
        }
        cursors.extend(all.into_iter().map(|m| Cursor::new(Selection::new(m.start, m.end))));
        self.move_cursors(cursors);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::code::Command;

    fn editor(text: &str, find: &str) -> Editor {
        let mut editor = Editor::new(text);
        editor.set_find(Find {
            text: find.into(),
            ..Find::default()
        });
        editor.start_find(false);
        editor
    }

    fn select(editor: &mut Editor, anchor: (usize, usize), caret: (usize, usize)) {
        let place = |(line, at)| Place::new(line, at);
        editor.set_selections([Selection::new(place(anchor), place(caret))]);
    }

    fn selected(editor: &Editor) -> ((usize, usize), (usize, usize)) {
        let Range { start, end } = editor.selections()[0].range();
        ((start.line, start.at), (end.line, end.at))
    }

    #[test]
    fn next_and_previous_go_around() {
        let mut editor = editor("one two\none\nthree one", "one");
        assert_eq!(editor.matches().len(), 3);
        let mut went = Vec::new();
        for command in [Command::NextMatchFind; 4] {
            editor.run(command);
            went.push((selected(&editor).0, editor.current_match()));
        }
        assert_eq!(
            went,
            [
                ((0, 0), Some(0)),
                ((1, 0), Some(1)),
                ((2, 6), Some(2)),
                ((0, 0), Some(0))
            ]
        );
        editor.run(Command::PreviousMatchFind);
        assert_eq!(selected(&editor), ((2, 6), (2, 9)));
        assert!(editor.is_at_match());
        editor.run(Command::CursorLeft);
        assert!(!editor.is_at_match());
    }

    #[test]
    fn what_is_typed_into_the_find_box_is_found_from_where_it_began() {
        let mut editor = editor("tar tap top", "");
        let mut look = |text: &str| {
            _ = editor.find_as_typed(Find {
                text: text.into(),
                ..Find::default()
            });
            selected(&editor)
        };
        assert_eq!(look("t"), ((0, 0), (0, 1)));
        assert_eq!(look("to"), ((0, 8), (0, 10)));
        assert_eq!(look("t"), ((0, 0), (0, 1)));
        assert_eq!(look("tap"), ((0, 4), (0, 7)));
    }

    #[test]
    fn the_matches_go_with_the_text() {
        let mut editor = editor("one one", "one");
        editor.type_text("one");
        assert_eq!(editor.matches().len(), 3);
        assert_eq!(editor.current_match(), Some(0));
        editor.run(Command::Undo);
        assert_eq!(editor.matches().len(), 2);
        editor.set_text("none");
        assert_eq!(editor.matches(), [Place::new(0, 1)..Place::new(0, 4)]);
    }

    #[test]
    fn replacing_one_goes_on_to_the_next() {
        let mut editor = editor("cat dog cat", "cat");
        let find = Find {
            replacement: "cats".into(),
            ..editor.find().clone()
        };
        editor.set_find(find);
        // The first time it only goes there.
        editor.run(Command::ReplaceOne);
        assert_eq!(editor.text().to_string(), "cat dog cat");
        editor.run(Command::ReplaceOne);
        assert_eq!(editor.text().to_string(), "cats dog cat");
        assert_eq!(selected(&editor), ((0, 9), (0, 12)));
        editor.run(Command::ReplaceOne);
        assert_eq!(editor.text().to_string(), "cats dog cats");
        editor.run(Command::Undo);
        assert_eq!(editor.text().to_string(), "cats dog cat");
    }

    #[test]
    fn replacing_all_is_undone_at_once() {
        let mut editor = editor("let a = 1;\nlet b = 2;", "");
        editor.set_find(Find {
            text: r"let (\w) = (\d)".into(),
            replacement: r"\u$1: $2".into(),
            regex: true,
            ..Find::default()
        });
        select(&mut editor, (1, 9), (1, 10));
        editor.run(Command::ReplaceAll);
        assert_eq!(editor.text().to_string(), "A: 1;\nB: 2;");
        assert_eq!(selected(&editor), ((1, 4), (1, 5)));
        assert!(editor.matches().is_empty());
        editor.run(Command::Undo);
        assert_eq!(editor.text().to_string(), "let a = 1;\nlet b = 2;");
    }

    #[test]
    fn it_looks_only_in_what_is_selected() {
        let mut editor = editor("a\na a\na\na", "a");
        select(&mut editor, (1, 1), (3, 0));
        editor.run(Command::ToggleFindInSelection);
        // Several lines are looked in as a whole.
        assert_eq!(editor.find_within(), [Place::new(1, 0)..Place::new(2, 1)]);
        assert_eq!(editor.matches().len(), 3);
        editor.edit([Edit::insert(Place::default(), "a\n")]);
        assert_eq!(editor.find_within(), [Place::new(2, 0)..Place::new(3, 1)]);
        assert_eq!(editor.matches().len(), 3);
        editor.set_find(Find {
            replacement: "b".into(),
            ..editor.find().clone()
        });
        editor.run(Command::ReplaceAll);
        assert_eq!(editor.text().to_string(), "a\na\nb b\nb\na");
        editor.run(Command::ToggleFindInSelection);
        assert_eq!(editor.matches().len(), 3);
    }

    #[test]
    fn the_find_box_begins_with_what_is_selected() {
        let mut editor = Editor::new("f(x) and f(x)");
        select(&mut editor, (0, 0), (0, 4));
        editor.run(Command::ToggleFindRegex);
        editor.run(Command::StartFind);
        assert_eq!(editor.find().text, r"f\(x\)");
        assert!(editor.is_finding() && !editor.is_replacing());
        editor.run(Command::SelectAllMatches);
        assert_eq!(editor.selections().len(), 2);
        editor.run(Command::CloseFind);
        editor.run(Command::ToggleFindRegex);
        select(&mut editor, (0, 6), (0, 6));
        editor.run(Command::StartFindReplace);
        assert_eq!(editor.find().text, r"f\(x\)");
        assert!(editor.is_replacing());
        editor.run(Command::StartFind);
        assert_eq!(editor.find().text, "and");
        assert!(editor.is_replacing());
    }

    #[test]
    fn a_wrong_pattern_says_what_is_wrong() {
        let mut editor = editor("a(b", "");
        let mut find = Find {
            text: "a(".into(),
            regex: true,
            ..Find::default()
        };
        editor.set_find(find.clone());
        assert!(editor.matches().is_empty() && editor.find_error().is_some());
        find.regex = false;
        editor.set_find(find);
        assert!(editor.matches().len() == 1 && editor.find_error().is_none());
    }

    #[test]
    fn a_match_of_nothing_is_gone_past() {
        let mut editor = editor("ab\ncd", "");
        editor.set_find(Find {
            text: "$".into(),
            regex: true,
            ..Find::default()
        });
        let mut next = || {
            editor.run(Command::NextMatchFind);
            selected(&editor).0
        };
        assert_eq!([next(), next(), next()], [(0, 2), (1, 2), (0, 2)]);
    }
}
