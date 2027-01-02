//! Whole lines again: sorting and reversing them, leaving out those that are there twice, trimming their ends, and giving
//! them the indentation that the language's rules say.

use std::collections::HashSet;
use std::ops::Range;

use super::Editor;
use super::collate::Key;
use super::indent::Lines;
use super::motion::indentation;
use super::operation::{After, Deed, Doing, Stops};
use super::text::{Edit, Place, Selection};
use crate::code::grammar::Kind;

impl Editor {
    /// What's selected or, with one cursor that selects nothing over lines, the whole text.
    fn selected_or_all(&self) -> Vec<Selection> {
        let selections = self.in_order();
        match &selections[..] {
            [one] if one.start().line == one.end().line => vec![Selection::new(Place::default(), self.text.end())],
            _ => selections,
        }
    }

    /// The lines in a place, each as its own text.
    fn lines_in(&self, lines: Range<usize>) -> Vec<String> {
        lines.map(|line| self.text.line(line).to_owned()).collect()
    }

    fn whole_lines(&self, first: usize, last: usize) -> Range<Place> {
        Place::new(first, 0)..self.text.end_of(last)
    }

    /// Sorts the lines that are selected, as a dictionary has them.
    pub(super) fn sort_lines(&mut self, backwards: bool) {
        let mut deeds = Vec::new();
        for selection in self.selected_or_all() {
            let Range { start, end } = selection.range();
            let last = end.line.saturating_sub(usize::from(end.at == 0));
            if start.line >= last {
                return;
            }
            let lines = self.lines_in(start.line..last + 1);
            let mut keyed: Vec<(Key, &String)> = lines.iter().map(|line| (Key::new(line), line)).collect();
            keyed.sort_by(|a, b| a.0.cmp(&b.0));
            let mut sorted: Vec<String> = keyed.into_iter().map(|(_, line)| line.clone()).collect();
            if backwards {
                sorted.reverse();
            }
            if sorted == lines {
                return;
            }
            let edit = Edit::new(self.whole_lines(start.line, last), sorted.join("\n"));
            deeds.push(Deed::around(selection, vec![edit]));
        }
        self.perform(deeds, Doing::Other, Stops::Both);
    }

    /// Keeps the first of the lines that read the same.
    pub(super) fn remove_duplicate_lines(&mut self) {
        if self.text.end() == Place::default() {
            return;
        }
        let selections = self.selected_or_all();
        let all = self.cursors.len() == 1 && selections[0] != self.selections()[0];
        let (mut edits, mut after) = (Vec::new(), Vec::new());
        let (mut gone, mut next) = (0, 0);
        let main = self.cursors[0].caret.line;
        for selection in selections {
            let (first, last) = (selection.start().line.max(next), selection.end().line);
            if first > last {
                continue;
            }
            next = last + 1;
            let mut seen = HashSet::new();
            let mut lines = self.lines_in(first..last + 1);
            lines.retain(|line| seen.insert(line.clone()));
            let start = Place::new(first - gone, 0);
            let end = Place::new(start.line + lines.len() - 1, lines[lines.len() - 1].len());
            gone += last + 1 - first - lines.len();
            edits.push(Edit::new(self.whole_lines(first, last), lines.join("\n")));
            after.push(Selection::new(start, end));
            if (first..=last).contains(&main) {
                // The main cursor stays that.
                after.rotate_right(1);
            }
        }
        if all {
            self.replace_in_place(edits, After::Grown);
        } else {
            self.replace_apart(edits, after);
        }
    }

    /// Turns the order of the lines around, and the cursors go with theirs.
    pub(super) fn reverse_lines(&mut self) {
        let mut blocks: Vec<(usize, usize)> = Vec::new();
        for selection in self.selected_or_all() {
            let Range { start, end } = selection.range();
            let mut last = end.line - usize::from(start.line < end.line && end.at == 0);
            // The empty line that a file ends with stays there.
            if last + 1 == self.text.line_count() && start.line < last && self.text.line(last).is_empty() {
                last -= 1;
            }
            match blocks.last_mut() {
                Some(before) if before.1 >= start.line => before.1 = before.1.max(last),
                _ => blocks.push((start.line, last)),
            }
        }
        let edits = blocks.iter().map(|&(first, last)| {
            let mut lines = self.lines_in(first..last + 1);
            lines.reverse();
            Edit::new(self.whole_lines(first, last), lines.join("\n"))
        });
        let edits = edits.collect();
        let turned = |place: Place| {
            let block = blocks
                .iter()
                .find(|(first, last)| (*first..=*last).contains(&place.line));
            Place::new(
                block.map_or(place.line, |(first, last)| first + last - place.line),
                place.at,
            )
        };
        let after = self.selections();
        let after = after.iter().map(|s| Selection::new(turned(s.anchor), turned(s.caret)));
        let after = after.collect();
        self.replace_apart(edits, after);
    }

    /// Takes the spaces and tabs away that lines end with.
    pub(super) fn trim_trailing_whitespace(&mut self) {
        let edits = (0..self.text.line_count()).filter_map(|line| {
            let text = self.text.line(line);
            let kept = text.trim_end_matches([' ', '\t']).len();
            (kept < text.len()).then(|| Edit::delete(Place::new(line, kept)..Place::new(line, text.len())))
        });
        let mut edits: Option<Vec<Edit>> = Some(edits.collect());
        let deeds = self.each(|_, selection| Deed::around(selection, edits.take().unwrap_or_default()));
        self.perform(deeds, Doing::Other, Stops::Both);
    }

    /// Gives lines the indentation that the language's rules say: those that are selected, or all.
    pub(super) fn reindent(&mut self, selected: bool) {
        self.colors.color(&self.text, self.text.line_count(), usize::MAX);
        let mut edits = Vec::new();
        if !selected {
            self.reindent_lines(0, self.text.line_count() - 1, &mut edits);
        }
        let mut next = 0;
        for selection in if selected { self.in_order() } else { Vec::new() } {
            let Range { start, end } = selection.range();
            let last = end.line - usize::from(start.line != end.line && end.at == 0);
            // They go by the line above them.
            let first = start.line.saturating_sub(1).max(next);
            if first < last {
                self.reindent_lines(first, last, &mut edits);
                next = last;
            }
        }
        self.replace_in_place(edits, After::Pushed);
    }

    /// What gives lines their indentation, by the first of them, which stays as it is.
    fn reindent_lines(&mut self, mut first: usize, last: usize, edits: &mut Vec<Edit>) {
        let rules = self.rules.clone();
        let Some(rules) = &rules.indentation else {
            return;
        };
        let code = |editor: &mut Editor, line| Lines::new(&editor.text, &mut editor.colors).code(line);
        while first <= last && rules.ignores(&code(self, first)) {
            first += 1;
        }
        if first >= last {
            return;
        }
        let line = code(self, first);
        // What the lines have from here on, and what the next one has.
        let mut level = indentation(self.text.line(first)).to_owned();
        let mut next = level.clone();
        if rules.increases(&line) {
            level = self.tabs.shifted(&level);
            next = level.clone();
        } else if rules.indents_next(&line) {
            next = self.tabs.shifted(&next);
        }
        for at in first + 1..=last {
            if self.starts_in_string(at) {
                continue;
            }
            let line = code(self, at);
            let line = format!("{next}{}", &line[indentation(&line).len()..]);
            if rules.decreases(&line) {
                next = self.tabs.unshifted(&next);
                level = self.tabs.unshifted(&level);
            }
            let has = indentation(self.text.line(at));
            if has != next {
                // Apart, as the cursors that are in it or before it go to the end of what's put in.
                let start = Place::new(at, 0);
                edits.push(Edit::insert(start, self.tabs.normalized(&next)));
                edits.push(Edit::delete(start..Place::new(at, has.len())));
            }
            if rules.ignores(&code(self, at)) {
                continue;
            }
            if rules.increases(&line) {
                level = self.tabs.shifted(&level);
                next = level.clone();
            } else if rules.indents_next(&line) {
                next = self.tabs.shifted(&next);
            } else {
                next = level.clone();
            }
        }
    }

    /// Says whether a line begins inside a string, whose spaces are its own.
    fn starts_in_string(&mut self, line: usize) -> bool {
        let text = self.text.line(line);
        let start = Place::new(line, 0);
        let (empty, indented) = (text.is_empty(), !indentation(text).is_empty());
        let inside = !empty && self.colors.kind(&self.text, start) == Kind::Text;
        if !empty && !inside {
            return false;
        }
        // A string that only begins there isn't one with a space before it.
        (inside && indented) || self.colors.kind_with(&self.text, start, ' ') == Kind::Text
    }

    /// Makes edits that are undone by themselves, and that the cursors go along with.
    pub(super) fn replace_in_place(&mut self, edits: Vec<Edit>, after: After) {
        if edits.is_empty() {
            return;
        }
        self.stop();
        self.replace_all(edits, after);
        self.stop();
        self.settle();
    }
}

#[cfg(test)]
pub(super) mod tests {
    use crate::code::{Command, Editor, Extensions, Place, Selection};

    /// An editor with a text that has `|` at its cursors, and `^` where the selection of one begins. The first is the main one.
    pub(in super::super) fn marked(text: &str) -> Editor {
        let mut extensions = Extensions::new();
        let rules = r#"{
            "brackets": [["{", "}"], ["(", ")"], ["[", "]"]],
            "indentationRules": {"increaseIndentPattern": "\\{$", "decreaseIndentPattern": "^\\s*\\}"}
        }"#;
        extensions.add_rules("c", rules).unwrap();
        let (mut plain, mut all) = (String::new(), Vec::new());
        let (mut anchor, mut caret) = (None, None);
        let marks = text.chars().filter(|&c| c == '^').count();
        for c in text.chars() {
            let line = plain.matches('\n').count();
            let here = Place::new(line, plain.len() - plain.rfind('\n').map_or(0, |i| i + 1));
            match c {
                '^' => anchor = Some(here),
                '|' => caret = Some(here),
                _ => plain.push(c),
            }
            match (anchor, caret) {
                (Some(from), Some(to)) => all.push(Selection::new(from, to)),
                (None, Some(to)) if marks == 0 => all.push(Selection::at(to)),
                _ => continue,
            }
            (anchor, caret) = (None, None);
        }
        let mut editor = Editor::new(&plain);
        editor.set_language(&extensions, "c");
        editor.set_selections(all);
        editor
    }

    /// An editor's text with the marks that [`marked`] reads.
    pub(in super::super) fn marks(editor: &Editor) -> String {
        let mut all = Vec::new();
        for s in editor.selections() {
            all.push((s.caret, '|'));
            if !s.is_empty() {
                all.push((s.anchor, '^'));
            }
        }
        all.sort_by_key(|(place, _)| std::cmp::Reverse(*place));
        let mut lines: Vec<String> = editor.text().to_string().split('\n').map(str::to_owned).collect();
        for (place, mark) in all {
            lines[place.line].insert(place.at, mark);
        }
        lines.join("\n")
    }

    /// Runs a command on each text, and undoes it.
    pub(in super::super) fn does(command: Command, cases: &[(&str, &str)]) {
        for (text, expected) in cases {
            let mut editor = marked(text);
            editor.run(command);
            assert_eq!(marks(&editor), *expected, "{command:?} on {text:?}");
            if editor.text().to_string() != text.replace(['|', '^'], "") {
                editor.run(Command::Undo);
            }
            assert_eq!(marks(&editor).replace(['|', '^'], ""), text.replace(['|', '^'], ""));
        }
    }

    #[test]
    fn lines_are_sorted() {
        does(
            Command::SortLinesAscending,
            &[
                ("^b\nC\na|\n1", "^a\nb\nC|\n1"),
                // A cursor alone is the whole text, which is selected then.
                ("b\n|C\na\n1", "^1\na\nb\nC|"),
                // The line that only its start is selected of isn't sorted.
                ("^b\na\n|0", "^a\nb\n|0"),
                ("^b|", "^b|"),
            ],
        );
        does(
            Command::SortLinesDescending,
            &[("^a\nb\nC|\nz", "^C\nb\na|\nz"), ("|c\nb\na", "|c\nb\na")],
        );
    }

    #[test]
    fn repeated_lines_go() {
        does(
            Command::RemoveDuplicateLines,
            &[
                ("^a\nb\na\nb\nc|\na", "^a\nb\nc|\na"),
                ("a\nb|\na\nc", "a\nb|\nc"),
                ("^x\nx|\ny\n^x\nx\nz|", "^x|\ny\n^x\nz|"),
                ("|", "|"),
            ],
        );
    }

    #[test]
    fn lines_are_turned_around() {
        does(
            Command::ReverseLines,
            &[
                ("^a\nb\nc|\nd", "c|\nb\n^a\nd"),
                ("a|1\nb\nc", "c\nb\na|1"),
                // The empty line at a file's end stays there.
                ("a|\nb\n", "b\na|\n"),
                ("^a\nb\n|c", "b\n^a\n|c"),
            ],
        );
    }

    #[test]
    fn spaces_at_the_ends_of_lines_go() {
        does(
            Command::TrimTrailingWhitespace,
            &[("a  \n  b\t |\n \nc d|", "a\n  b|\n\nc d|"), ("a|", "a|")],
        );
    }

    #[test]
    fn lines_get_the_indentation_that_their_brackets_say() {
        does(
            Command::ReindentLines,
            &[
                ("a {\nb {\n|c\n}\n  }\nd", "a {\n    b {\n        |c\n    }\n}\nd"),
                ("a {\n    b|\n}", "a {\n    b|\n}"),
            ],
        );
        does(
            Command::ReindentSelectedLines,
            &[("a {\n^b|\nc\n}", "a {\n    ^b|\nc\n}"), ("|  a\nb", "|  a\nb")],
        );
    }
}
