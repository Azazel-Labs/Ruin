//! Looking for a text or a regular expression in the lines, as VS Code does. Its regular expressions are JavaScript's.

use std::borrow::Cow;
use std::ops::Range;

use regress::{BudgetedMatch, Regex};

use super::Find;
use super::replacement::Groups;
use super::text::{Place, Text};
use super::words;

/// How often a regular expression can go back and try again for one match. One that needs more would hold up the app.
const TRIES: u64 = 2_000_000;

/// What's looked for, ready to look.
pub(super) struct Search {
    how: How,
    whole_words: bool,
    /// It can go over the end of a line.
    over_lines: bool,
}

enum How {
    Text(String),
    Pattern(Box<Regex>),
}

/// A regular expression that takes too long.
#[derive(Debug, PartialEq)]
pub(super) struct TooSlow;

/// Goes on looking, or not.
pub(super) type GoesOn = bool;

/// What a match is given to, with what its groups matched.
type Found<'a> = dyn FnMut(Range<Place>, &Groups<'_>) -> GoesOn + 'a;

impl Search {
    /// None when there's nothing to look for, and what's wrong when it's a regular expression that can't be read.
    pub(super) fn new(find: &Find) -> Result<Option<Search>, String> {
        if find.text.is_empty() {
            return Ok(None);
        }
        let over_lines = if find.regex {
            goes_over_lines(&find.text)
        } else {
            find.text.contains('\n')
        };
        let has_case = find.text.to_lowercase() != find.text.to_uppercase();
        let how = if !find.regex && !over_lines && (find.match_case || !has_case) {
            How::Text(find.text.clone())
        } else {
            let source = if find.regex {
                Cow::Borrowed(&find.text)
            } else {
                Cow::Owned(regress::escape(&find.text))
            };
            let mut flags = String::from("u");
            flags.extend((!find.match_case).then_some('i'));
            flags.extend(over_lines.then_some('m'));
            let regex = Regex::with_flags(&source, flags.as_str()).map_err(|error| error.to_string())?;
            How::Pattern(Box::new(regex))
        };
        Ok(Some(Search {
            how,
            whole_words: find.whole_words,
            over_lines,
        }))
    }

    /// Every match in some parts of the text, in order, until `found` has enough. A match is inside its part, which begins
    /// and ends there as far as a regular expression can tell.
    pub(super) fn each(&self, text: &Text, parts: &[Range<Place>], found: &mut Found<'_>) -> Result<(), TooSlow> {
        for part in parts {
            let Range { start, end } = part.clone();
            if self.over_lines {
                let hay = text.slice(start..end);
                let mut places = Places::new(&hay, start);
                let goes_on = self.each_in(&hay, 0, &mut |range, groups| {
                    found(places.at(range.start)..places.at(range.end), groups)
                })?;
                if !goes_on {
                    return Ok(());
                }
                continue;
            }
            for line in start.line..=end.line {
                let from = if line == start.line { start.at } else { 0 };
                let content = text.line(line);
                let to = if line == end.line { end.at } else { content.len() };
                let goes_on = self.each_in(&content[from..to], 0, &mut |range, groups| {
                    found(
                        Place::new(line, from + range.start)..Place::new(line, from + range.end),
                        groups,
                    )
                })?;
                if !goes_on {
                    return Ok(());
                }
            }
        }
        Ok(())
    }

    /// The first match from a place on or, when there's none, from the text's start.
    pub(super) fn first_from(&self, text: &Text, from: Place, found: &mut Found<'_>) -> Result<(), TooSlow> {
        let mut done = false;
        let mut found = |range: Range<Place>, groups: &Groups<'_>| {
            done = true;
            found(range, groups);
            false
        };
        if self.over_lines {
            for from in [from, Place::default()] {
                let start = Place::new(from.line, 0);
                let hay = text.slice(start..text.end());
                let mut places = Places::new(&hay, start);
                let goes_on = self.each_in(&hay, from.at, &mut |range, groups| {
                    found(places.at(range.start)..places.at(range.end), groups)
                })?;
                if !goes_on {
                    break;
                }
            }
            return Ok(());
        }
        let lines = text.line_count();
        for nth in 0..=lines {
            let line = (from.line + nth) % lines;
            let at = if nth == 0 { from.at } else { 0 };
            let goes_on = self.each_in(text.line(line), at, &mut |range, groups| {
                found(Place::new(line, range.start)..Place::new(line, range.end), groups)
            })?;
            if !goes_on {
                break;
            }
        }
        Ok(())
    }

    /// Every match in one string from a place on.
    fn each_in(
        &self,
        hay: &str,
        from: usize,
        found: &mut dyn FnMut(Range<usize>, &Groups<'_>) -> GoesOn,
    ) -> Result<GoesOn, TooSlow> {
        let mut at = from;
        let mut last = None;
        while last.as_ref().is_none_or(|last: &Range<usize>| last.end < hay.len()) {
            let mut matched = None;
            let range = match &self.how {
                How::Text(text) => match hay[at..].find(text.as_str()) {
                    Some(n) => at + n..at + n + text.len(),
                    None => break,
                },
                How::Pattern(regex) => match regex.find_from_budgeted(hay, at, TRIES) {
                    BudgetedMatch::Match(found) => matched.insert(found).range(),
                    BudgetedMatch::NoMatch => break,
                    BudgetedMatch::BudgetExhausted => return Err(TooSlow),
                },
            };
            at = range.end;
            if last.as_ref() == Some(&range) {
                // It matches nothing here, and would again.
                let Some(next) = hay[at..].chars().next() else { break };
                at += next.len_utf8();
                continue;
            }
            last = Some(range.clone());
            if self.whole_words && !is_whole_word(hay, &range) {
                continue;
            }
            let goes_on = match &matched {
                Some(matched) => {
                    let groups: Vec<Option<&str>> =
                        matched.groups().map(|group| group.map(|range| &hay[range])).collect();
                    found(range, &groups)
                }
                None => found(range.clone(), &[Some(&hay[range])]),
            };
            if !goes_on {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

/// Whether a regular expression says something about line ends, so that it has to see more than one line.
fn goes_over_lines(source: &str) -> bool {
    let mut chars = source.chars();
    while let Some(c) = chars.next() {
        match c {
            '\n' => return true,
            '\\' if matches!(chars.next(), Some('n' | 'r' | 'W')) => return true,
            _ => {}
        }
    }
    false
}

/// Whether a word doesn't go on past either end of a match. The end of a line is one beside a match, but not in it.
fn is_whole_word(hay: &str, range: &Range<usize>) -> bool {
    let inside = &hay[range.clone()];
    let ends = |outside: Option<char>, edge: Option<char>| {
        !outside.is_some_and(goes_on_in_word) || edge.is_some_and(|edge| !words::is_letter(edge))
    };
    ends(hay[..range.start].chars().next_back(), inside.chars().next())
        && ends(hay[range.end..].chars().next(), inside.chars().next_back())
}

fn goes_on_in_word(c: char) -> bool {
    words::is_letter(c) && !matches!(c, '\n' | '\r')
}

/// Where the places of a string of several lines are in the text, asked for in order.
struct Places<'a> {
    hay: &'a str,
    /// How far it's been looked through, and the place there.
    at: usize,
    place: Place,
}

impl<'a> Places<'a> {
    fn new(hay: &'a str, start: Place) -> Places<'a> {
        Places {
            hay,
            at: 0,
            place: start,
        }
    }

    fn at(&mut self, at: usize) -> Place {
        let between = &self.hay[self.at..at];
        let lines = between.matches('\n').count();
        if lines == 0 {
            self.place.at += between.len();
        } else {
            let last = between.len() - between.rfind('\n').map_or(0, |n| n + 1);
            self.place = Place::new(self.place.line + lines, last);
        }
        self.at = at;
        self.place
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(text: &str, find: Find) -> Vec<String> {
        let text = Text::new(text);
        let mut all = Vec::new();
        let search = Search::new(&find).unwrap().unwrap();
        search
            .each(&text, &[Place::default()..text.end()], &mut |range, groups| {
                let Range { start, end } = range;
                assert_eq!(groups[0], Some(text.slice(start..end).as_str()));
                all.push(format!("{}:{}-{}:{}", start.line, start.at, end.line, end.at));
                true
            })
            .unwrap();
        all
    }

    fn text(text: &str) -> Find {
        Find {
            text: text.into(),
            ..Find::default()
        }
    }

    fn regex(text: &str) -> Find {
        Find {
            text: text.into(),
            regex: true,
            ..Find::default()
        }
    }

    #[test]
    fn a_text_is_found_in_any_case_unless_it_has_to_match() {
        assert_eq!(found("One one\nONE", text("one")), ["0:0-0:3", "0:4-0:7", "1:0-1:3"]);
        let same = Find {
            match_case: true,
            ..text("one")
        };
        assert_eq!(found("One one\nONE", same), ["0:4-0:7"]);
        assert_eq!(found("a.b axb", text("a.b")), ["0:0-0:3"]);
        assert_eq!(found("aaaa", text("aa")), ["0:0-0:2", "0:2-0:4"]);
        assert_eq!(found("ab\nAB\nab", text("b\na")), ["0:1-1:1", "1:1-2:1"]);
        // U+212A is the sign for kelvin, a K.
        assert_eq!(found("\u{212a} k", text("K")), ["0:0-0:3", "0:4-0:5"]);
    }

    #[test]
    fn whole_words_end_where_letters_do() {
        let whole = |text: &str| Find {
            whole_words: true,
            match_case: true,
            ..self::text(text)
        };
        assert_eq!(found("go gone go_ go.", whole("go")), ["0:0-0:2", "0:12-0:14"]);
        assert_eq!(found("a(b) (b)", whole("(b)")), ["0:1-0:4", "0:5-0:8"]);
        assert_eq!(found("xgo go", whole("go")), ["0:4-0:6"]);
    }

    #[test]
    fn a_regular_expression_is_javascripts() {
        assert_eq!(found("ab\nb\n", regex("^")), ["0:0-0:0", "1:0-1:0", "2:0-2:0"]);
        assert_eq!(found("baac", regex("a*")), ["0:0-0:0", "0:1-0:3", "0:3-0:3", "0:4-0:4"]);
        assert_eq!(found("aa", regex("a*")), ["0:0-0:2"]);
        assert_eq!(found("a\nb", regex("[^a]")), ["1:0-1:1"]);
        assert_eq!(found("a\nb", regex(r"\n")), ["0:1-1:0"]);
        assert_eq!(found("é1 \u{661}", regex(r"\d")), ["0:2-0:3"]);
        assert_eq!(found("xyxy", regex(r"(?<=x)y")), ["0:1-0:2", "0:3-0:4"]);
        for wrong in ["(", "a**", r"\x", "[b-a]"] {
            assert!(Search::new(&regex(wrong)).is_err(), "{wrong}");
        }
    }

    #[test]
    fn a_part_begins_and_ends_where_it_does() {
        let text = Text::new("one one\ntwo one\none");
        let part = [Place::new(0, 4)..Place::new(1, 4), Place::new(2, 0)..Place::new(2, 1)];
        let mut all = Vec::new();
        let search = Search::new(&regex("^o|e$|^.$")).unwrap().unwrap();
        let mut keep = |range: Range<Place>, _: &Groups<'_>| {
            all.push((range.start.line, range.start.at));
            true
        };
        search.each(&text, &part, &mut keep).unwrap();
        assert_eq!(all, [(0, 4), (0, 6), (2, 0)]);
    }

    #[test]
    fn one_that_takes_too_long_is_given_up() {
        let text = Text::new(&format!("{}!", "a".repeat(60)));
        let search = Search::new(&regex("^(a+)+$")).unwrap().unwrap();
        let all = Place::default()..text.end();
        assert_eq!(search.each(&text, &[all], &mut |_, _| true), Err(TooSlow));
    }
}
