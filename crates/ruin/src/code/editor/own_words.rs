//! Words as a language has them, which its files may say with a pattern: in CSS, `margin-left` is one. Moving by words goes
//! by letters alone, as in VS Code.

use std::ops::Range;
use std::sync::LazyLock;

use regress::{BudgetedMatch, Regex};

use super::Editor;
use super::text::{Place, at_units};
use crate::code::json::Json;

/// What's a word where a language doesn't say: a number with a fraction, or letters up to the next space or sign.
static USUAL: LazyLock<Regex> = LazyLock::new(|| {
    let pattern = r#"(-?\d*\.\d\w*)|([^`~!@#%^&*()\-=+\[{\]}\\|;:'",.<>/?\s]+)"#;
    Regex::new(pattern).expect("it's written right")
});

/// How much of a line is looked at around a cursor.
const MOST: usize = 1000;
/// How far before a cursor a word is first looked for, and how much further each time there's none.
const STEP: usize = 15;
/// How often a pattern can go back and try again for one word.
const TRIES: u64 = 200_000;

/// A language's pattern for a word, or none for the [`USUAL`] one.
#[derive(Debug, Default)]
pub(super) struct Words(Option<Regex>);

impl Words {
    /// Reads a `wordPattern`, which is a text or `{"pattern": ..., "flags": ...}`.
    pub(super) fn read(json: &Json) -> Result<Words, String> {
        let text = json.text().or_else(|| json.text_of("pattern"));
        let text = text.ok_or("a word's pattern isn't a text")?;
        let flags: String = json.text_of("flags").unwrap_or("").replace('g', "");
        match Regex::with_flags(text, flags.as_str()) {
            Ok(regex) => Ok(Words(Some(regex))),
            Err(problem) => Err(format!("`{text}`: {problem}")),
        }
    }

    /// Every word in a line, until `each` says that it has enough.
    pub(super) fn each(&self, line: &str, mut each: impl FnMut(Range<usize>) -> bool) {
        let mut at = 0;
        while let Some(range) = self.first(line, at) {
            at = range.end;
            if range.is_empty() {
                let Some(next) = line[at..].chars().next() else { return };
                at += next.len_utf8();
            } else if !each(range) {
                return;
            }
        }
    }

    fn first(&self, line: &str, from: usize) -> Option<Range<usize>> {
        let regex = self.0.as_ref().unwrap_or(&USUAL);
        match regex.find_from_budgeted(line, from, TRIES) {
            BudgetedMatch::Match(found) => Some(found.range()),
            BudgetedMatch::NoMatch | BudgetedMatch::BudgetExhausted => None,
        }
    }

    /// The word that a place in a line is in, or at an edge of.
    pub(super) fn at(&self, line: &str, at: usize) -> Option<Range<usize>> {
        let units = |text: &str| text.encode_utf16().count();
        let before = units(&line[..at]);
        // A pattern is looked for in the part of a long line that the place is in the middle of.
        let (start, line) = if before + units(&line[at..]) > MOST {
            let start = at_units(line, before.saturating_sub(MOST / 2));
            (start, &line[start..at + at_units(&line[at..], MOST / 2)])
        } else {
            (0, line)
        };
        let (at, before) = (at - start, units(&line[..at - start]));
        let mut found: Option<Range<usize>> = None;
        // The pattern may only say so from where the word begins, so that's looked for from further and further back.
        for step in 1.. {
            let from = before.saturating_sub(STEP * step);
            let mut next = at_units(line, from);
            let stop = (step > 1).then(|| at_units(line, before.saturating_sub(STEP * (step - 1))));
            let mut here = None;
            while let Some(range) = self.first(line, next) {
                if range.start <= at && at <= range.end {
                    here = Some(range);
                    break;
                }
                if range.start > at || stop.is_some_and(|stop| stop > 0 && range.start > stop) || range.is_empty() {
                    break;
                }
                next = range.end;
            }
            if here.is_none() && found.is_some() {
                break;
            }
            found = here;
            if from == 0 {
                break;
            }
        }
        found
            .filter(|range| !range.is_empty())
            .map(|range| range.start + start..range.end + start)
    }
}

impl Editor {
    /// The word at a place, as the language has them.
    pub(super) fn word_at(&self, place: Place) -> Option<Range<Place>> {
        let word = self.rules.words.at(self.text.line(place.line), place.at)?;
        Some(Place::new(place.line, word.start)..Place::new(place.line, word.end))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(words: &Words, line: &str) -> String {
        let at = line.find('|').unwrap();
        let line = line.replace('|', "");
        words.at(&line, at).map_or(String::new(), |word| line[word].to_owned())
    }

    fn read(pattern: &str) -> Words {
        Words::read(&Json::read(pattern).unwrap()).unwrap()
    }

    /// VS Code's `wordHelper.test.ts`, and what it says elsewhere.
    #[test]
    fn finds_the_word_at_a_place() {
        let usual = Words::default();
        assert_eq!(at(&usual, "hel|lo world"), "hello");
        assert_eq!(at(&usual, "hello| world"), "hello");
        assert_eq!(at(&usual, "hello |world"), "world");
        assert_eq!(at(&usual, "a  |  b"), "");
        assert_eq!(at(&usual, "x = -1|.25;"), "-1.25");
        assert_eq!(at(&usual, "$na|me + b"), "$name");
        assert_eq!(at(&usual, "ünï|cödé🦀"), "ünïcödé🦀");
        let long = format!("x {}|{} y", "a".repeat(40), "b".repeat(40));
        assert_eq!(at(&usual, &long).len(), 80);
        let longest = format!("{}wo|rd {}", "a ".repeat(900), "b ".repeat(900));
        assert_eq!(at(&usual, &longest), "word");
        assert_eq!(at(&usual, "|"), "");
    }

    #[test]
    fn a_language_says_what_a_word_is() {
        let css = read(r#""(#?-?\\d*\\.\\d\\w*%?)|(::?[\\w-]*(?=[^,{;]*[,{]))|(([@#.!])?[\\w-?]+%?|[@#!.])""#);
        assert_eq!(at(&css, "  margin-le|ft: 1px"), "margin-left");
        assert_eq!(at(&css, "a:ho|ver {"), ":hover");
        assert_eq!(at(&css, ".na|me {"), ".name");
        let marked = read(r#"{"pattern": "[\\p{L}]+", "flags": "ug"}"#);
        assert_eq!(at(&marked, "one_tw|o"), "two");
        assert!(Words::read(&Json::read("\"(\"").unwrap()).is_err());
    }

    #[test]
    fn goes_through_a_lines_words() {
        let mut all = Vec::new();
        let line = "let café = a.b - 2.5;";
        Words::default().each(line, |word| {
            all.push(&line[word]);
            true
        });
        assert_eq!(all, ["let", "café", "a", "b", "2.5"]);
    }
}
