//! Writing words another way, such as in capitals, and putting letters in each other's place.

use std::ops::Range;

use super::Editor;
use super::folds::Seen;
use super::motion::{left, right};
use super::operation::{After, Deed, Doing, Stops};
use super::text::{Edit, Place, Selection};
use super::words;

/// A way to write words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Case {
    Upper,
    Lower,
    Title,
    Snake,
    Camel,
    Pascal,
    Kebab,
}

impl Case {
    /// A text written this way.
    pub(super) fn of(self, text: &str) -> String {
        match self {
            Case::Upper => text.to_uppercase(),
            Case::Lower => text.to_lowercase(),
            Case::Title => title(text),
            Case::Snake => apart(text, '_').to_lowercase(),
            Case::Camel => camel(text),
            Case::Pascal => pascal(text),
            Case::Kebab => apart(&underscores_as_dashes(text), '-').to_lowercase(),
        }
    }
}

fn title(text: &str) -> String {
    let lower = text.to_lowercase();
    let mut out = String::with_capacity(lower.len());
    // The two characters before, where a line's start is as good as a space.
    let (mut two, mut one) = (' ', ' ');
    for c in lower.chars() {
        let begins = if one == '\'' {
            !two.is_alphabetic()
        } else {
            !one.is_alphanumeric()
        };
        if begins && c.is_alphabetic() {
            out.extend(c.to_uppercase());
        } else {
            out.push(c);
        }
        (two, one) = (one, c);
    }
    out
}

/// A text with something between its words where only capitals say that there are several.
fn apart(text: &str, with: char) -> String {
    let letters: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() + 8);
    for (i, &c) in letters.iter().enumerate() {
        if let Some(&before) = i.checked_sub(1).and_then(|i| letters.get(i))
            && c.is_uppercase()
        {
            let last_capital = (before.is_uppercase() || before.is_numeric())
                && letters.get(i + 1).is_some_and(|next| next.is_lowercase());
            if before.is_lowercase() || last_capital {
                out.push(with);
            }
        }
        out.push(c);
    }
    out
}

/// Each underscore between two characters as a dash. As in VS Code, the character after one isn't also before the next.
fn underscores_as_dashes(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text.chars();
    while let Some(c) = rest.next() {
        out.push(c);
        let mut ahead = rest.clone();
        if !c.is_whitespace()
            && ahead.next() == Some('_')
            && let Some(next) = ahead.next().filter(|next| !next.is_whitespace())
        {
            out.push('-');
            out.push(next);
            rest = ahead;
        }
    }
    out
}

/// A word with its first letter as a capital.
fn capital(word: &str) -> String {
    let mut rest = word.chars();
    let first = rest.next().into_iter().flat_map(char::to_uppercase);
    first.chain(rest).collect()
}

fn camel(text: &str) -> String {
    let lines = text.contains('\n');
    let between = |c: char| c == '_' || c == '-' || (!lines && c.is_whitespace());
    let mut out = String::with_capacity(text.len());
    let mut words = text.split(between);
    // The first word's lines each begin small, when they don't begin with several capitals.
    for (i, line) in words.next().unwrap_or("").split('\n').enumerate() {
        if i > 0 {
            out.push('\n');
        }
        let mut letters = line.chars();
        match (letters.next(), letters.clone().next()) {
            (Some(first), next) if first.is_uppercase() && next.map_or(lines, |next| !next.is_uppercase()) => {
                out.extend(first.to_lowercase());
                out.push_str(letters.as_str());
            }
            _ => out.push_str(line),
        }
    }
    out.extend(words.filter(|word| !word.is_empty()).map(capital));
    out
}

fn pascal(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for word in text
        .split_inclusive('.')
        .flat_map(|part| part.split(['_', ' ', '\t', '-']))
    {
        let word = capital(word);
        let capitals = |line: &str| !line.is_empty() && line.chars().all(char::is_uppercase);
        let mut rest = word.chars();
        match rest.next() {
            Some(first) if !rest.as_str().is_empty() && word.split('\n').any(capitals) => {
                out.push(first);
                out.push_str(&rest.as_str().to_lowercase());
            }
            _ => out.push_str(&word),
        }
    }
    out
}

impl Editor {
    /// Writes what's selected another way, or the words that the cursors are at.
    pub(super) fn change_case(&mut self, case: Case) {
        let mut edits: Vec<Edit> = Vec::new();
        for selection in self.in_order() {
            let range = if selection.is_empty() {
                words::at(&self.text, selection.caret)
            } else {
                Some(selection.range())
            };
            let Some(range) = range else { continue };
            if edits.last().is_none_or(|before| before.range.end <= range.start) {
                let text = case.of(&self.text.slice(range.clone()));
                edits.push(Edit::new(range, text));
            }
        }
        self.replace_in_place(edits, After::Grown);
    }

    /// Puts the characters before and after each cursor in each other's place, and the cursor after them. At a line's end
    /// that's the last character and the line's end.
    pub(super) fn transpose(&mut self) {
        let deeds = self.each(|editor, selection| {
            let at = selection.caret;
            if !selection.is_empty() {
                return Deed::nothing(selection);
            }
            let text = &editor.text;
            let line = text.line(at.line);
            let before = line[..at.at].chars().next_back();
            let start = Place::new(at.line, at.at - before.map_or(0, char::len_utf8));
            let (after, end) = match line[at.at..].chars().next() {
                Some(c) => (c, Place::new(at.line, at.at + c.len_utf8())),
                None if at.line + 1 == text.line_count() => return Deed::nothing(selection),
                None => ('\n', Place::new(at.line + 1, 0)),
            };
            let turned: String = [after].into_iter().chain(before).collect();
            if after == '\n' {
                return Deed::replace(start..end, turned);
            }
            Deed::around(Selection::at(end), vec![Edit::new(start..end, turned)])
        });
        self.perform(deeds, Doing::Other, Stops::Both);
    }

    /// The same as a Mac does it: at a line's end it's the last two characters.
    pub(super) fn transpose_letters(&mut self) {
        let deeds = self.each(|editor, selection| {
            let at = selection.caret;
            let seen = Seen::all(&editor.text);
            let (first, line_end) = (left(seen, at), editor.text.end_of(at.line));
            let nothing = at == Place::default() || (at == line_end && first == Place::default() && at.line == 0);
            if !selection.is_empty() || nothing {
                return Deed::nothing(selection);
            }
            let end = if at == line_end { at } else { right(seen, at) };
            let middle = left(seen, end);
            let start = left(seen, middle);
            let turned = editor.text.slice(middle..end) + &editor.text.slice(start..middle);
            Deed::replace(start..end, turned)
        });
        self.perform(deeds, Doing::Other, Stops::Both);
    }

    /// Moves what's selected in a line past the character beside it.
    pub(super) fn move_caret(&mut self, back: bool) {
        let deeds = self.each(|editor, selection| {
            let Range { start, end } = selection.range();
            if selection.is_empty() || start.line != end.line {
                return Deed::nothing(selection);
            }
            let line = editor.text.line(start.line);
            let on_line = |at| Place::new(start.line, at);
            if back {
                let Some(c) = line[..start.at].chars().next_back() else {
                    return Deed::nothing(selection);
                };
                let gone = on_line(start.at - c.len_utf8())..start;
                return Deed::new(vec![Edit::delete(gone), Edit::insert(end, c)], move |landed| {
                    Selection::new(landed.made[0].start, landed.made[1].start)
                });
            }
            let Some(c) = line[end.at..].chars().next() else {
                return Deed::nothing(selection);
            };
            let gone = end..on_line(end.at + c.len_utf8());
            Deed::new(vec![Edit::insert(start, c), Edit::delete(gone)], move |landed| {
                Selection::new(landed.made[0].end, landed.made[1].start)
            })
        });
        self.perform(deeds, Doing::Other, Stops::Both);
    }
}

#[cfg(test)]
mod tests {
    use super::super::reorder::tests::does;
    use super::Case;
    use crate::code::Command as C;

    #[test]
    fn words_are_written_another_way() {
        for (case, text, expected) in [
            (Case::Upper, "straße foo_1", "STRASSE FOO_1"),
            (Case::Lower, "HTTPServer", "httpserver"),
            (
                Case::Title,
                "it's a FOO-bar 'quoted' 1st",
                "It's A Foo-Bar 'Quoted' 1st",
            ),
            (
                Case::Snake,
                "fooBar HTTPServer parseHTML2Text",
                "foo_bar http_server parse_html2_text",
            ),
            (Case::Camel, "foo_bar-baz qux", "fooBarBazQux"),
            (Case::Camel, "FooBar", "fooBar"),
            (Case::Camel, "HTTPServer", "HTTPServer"),
            (Case::Pascal, "foo_bar.baz qux-QUUX", "FooBar.BazQuxQuux"),
            (Case::Kebab, "fooBar_baz HTTPServer", "foo-bar-baz http-server"),
        ] {
            assert_eq!(case.of(text), expected, "{case:?} {text:?}");
        }
    }

    #[test]
    fn a_cursor_changes_its_word_and_a_selection_what_it_has() {
        does(
            C::TransformToUppercase,
            &[
                ("foo b|ar", "foo B|AR"),
                ("^foo b|ar", "^FOO B|ar"),
                ("f|oo\nb|ar", "F|OO\nB|AR"),
                ("a | b", "a | b"),
            ],
        );
        does(C::TransformToSnakecase, &[("^fooBar|(x)", "^foo_bar|(x)")]);
    }

    #[test]
    fn letters_trade_places() {
        does(
            C::TransposeLetters,
            &[("ab|cd", "acb|d"), ("abc|", "acb|"), ("|ab", "|ab"), ("a|\nb", "a|\nb")],
        );
        does(C::Transpose, &[("ab|cd", "acb|d"), ("ab|\ncd", "a\nb|cd")]);
        does(
            C::MoveCaretLeft,
            &[("ab^cd|e", "a^cd|be"), ("^ab|c", "^ab|c"), ("a|b", "a|b")],
        );
        does(
            C::MoveCaretRight,
            &[("a^bc|de", "ad^bc|e"), ("a^😀|é", "aé^😀|"), ("a^b|", "a^b|")],
        );
    }
}
