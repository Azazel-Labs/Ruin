//! Looks for a grammar's patterns. They're written for Oniguruma, the regular expressions that VS Code uses, and
//! Ferroni is that in Rust: this says to it what VS Code says to Oniguruma.

use std::borrow::Cow;
use std::ops::Range;

use ferroni::scanner::{CaptureIndex, Scanner, ScannerConfig, ScannerFindOptions, ScannerPatternCache};

/// Matches nothing: it stands for a pattern that can't be read, so that the others keep their places.
const NOTHING: &str = "(?!)";

/// What a match took: all of it, and each of its groups.
#[derive(Clone, Debug)]
pub(crate) struct Groups(Vec<CaptureIndex>);

impl Groups {
    pub(crate) fn all(&self) -> Range<usize> {
        self.0[0].start..self.0[0].end
    }

    /// What a group took, which is nothing when it wasn't in the match. `None` when the pattern has no such group.
    pub(crate) fn get(&self, group: usize) -> Option<Range<usize>> {
        self.0.get(group).map(|g| g.start..g.end)
    }

    pub(crate) fn len(&self) -> usize {
        self.0.len()
    }
}

/// Where a search starts, for the patterns that ask.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct From {
    pub place: usize,
    /// `\G` is here.
    pub here: bool,
    /// Nothing of the document is before the text, so `\A` is at its start.
    pub first: bool,
}

/// Some patterns, looked for at once.
pub(crate) struct Patterns {
    scanner: Scanner,
    last: Option<Looked>,
}

/// A search that was made, for the next time it's asked for.
struct Looked {
    text: u64,
    from: From,
    found: Option<(usize, Groups)>,
}

impl Patterns {
    /// Reads patterns, those in `read` once for all that have them.
    pub(crate) fn new(texts: &[&str], read: &mut ScannerPatternCache) -> Option<Patterns> {
        let config = ScannerConfig::default();
        let mut texts: Vec<Cow<'_, str>> = texts.iter().map(|t| as_vs_code(t)).collect();
        let mut scan = |texts: &[Cow<'_, str>]| {
            let texts: Vec<&str> = texts.iter().map(AsRef::as_ref).collect();
            Scanner::with_pattern_cache(&texts, &config, read)
        };
        let scanner = match scan(&texts) {
            Ok(scanner) => scanner,
            Err(_) => {
                for text in &mut texts {
                    if scan(std::slice::from_ref(text)).is_err() {
                        *text = NOTHING.into();
                    }
                }
                scan(&texts).ok()?
            }
        };
        Some(Patterns { scanner, last: None })
    }

    /// The first match in `text` that starts at `from` or later, and which pattern's it is: the first's, when several
    /// start there. `id` is the text's own number.
    pub(crate) fn find(&mut self, text: &str, id: u64, from: From) -> Option<(usize, Groups)> {
        if let Some(Looked {
            text: of,
            from: was,
            found,
        }) = &self.last
        {
            // A match that's still ahead is what it would find again, if nothing asks where the search starts.
            let ahead = was.place <= from.place && found.as_ref().is_none_or(|(_, g)| g.all().start >= from.place);
            if *of == id && (*was == from || (ahead && !was.here && !from.here && was.first == from.first)) {
                return found.clone();
            }
        }
        let mut options = ScannerFindOptions::NONE;
        if !from.here {
            options |= ScannerFindOptions::NOT_BEGIN_POSITION;
        }
        if !from.first {
            options |= ScannerFindOptions::NOT_BEGIN_STRING;
        }
        let found = self
            .scanner
            .find_next_match_with_id(text, id, from.place, options)
            .map(|m| (m.index, Groups(m.into_captures())));
        self.last = Some(Looked {
            text: id,
            from,
            found: found.clone(),
        });
        found
    }
}

/// What's wrong with a pattern, if it can't be read.
pub(crate) fn problem(text: &str) -> Option<String> {
    Scanner::new(&[&as_vs_code(text)]).err().map(|e| e.to_string())
}

/// A pattern as VS Code gives it to Oniguruma.
fn as_vs_code(text: &str) -> Cow<'_, str> {
    if !text.contains(r"\z") && !text.contains(r"\p") && !text.contains(r"\P") {
        return text.into();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('\\') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let mut after = rest[1..].chars();
        let (escaped, next) = (after.next(), after.next());
        match escaped {
            // A line has its end here, and a pattern's `\z` means what it does in a file without one.
            Some('z') => out.push_str(r"$(?!\n)(?<!\n)"),
            // A letter's kind has braces. Oniguruma before 6.9.10, which VS Code has, takes another `\p` for a `p`.
            Some(p @ ('p' | 'P')) if next != Some('{') => out.push(p),
            _ => out.push_str(&rest[..1 + escaped.map_or(0, char::len_utf8)]),
        }
        rest = &rest[1 + escaped.map_or(0, char::len_utf8)..];
    }
    out.push_str(rest);
    out.into()
}

#[cfg(test)]
mod tests {
    use super::{From, Patterns, problem};
    use ferroni::scanner::ScannerPatternCache;

    const START: From = From {
        place: 0,
        here: true,
        first: true,
    };

    fn patterns(texts: &[&str]) -> Patterns {
        Patterns::new(texts, &mut ScannerPatternCache::new()).unwrap()
    }

    /// Which pattern matches first, and where.
    fn found(texts: &[&str], text: &str, from: From) -> Option<(usize, std::ops::Range<usize>)> {
        patterns(texts).find(text, 1, from).map(|(i, g)| (i, g.all()))
    }

    #[test]
    fn finds_the_first_match_and_of_two_the_first_pattern() {
        assert_eq!(found(&["b", "a"], "xab", START), Some((1, 1..2)));
        assert_eq!(found(&["ab", "a"], "xab", START), Some((0, 1..3)));
        assert_eq!(found(&["c"], "xab", START), None);
    }

    #[test]
    fn a_pattern_it_cant_read_matches_nothing_and_says_why() {
        assert!(problem("(a").is_some());
        assert_eq!(problem("(a)"), None);
        assert_eq!(found(&["(a", "b"], "ab", START), Some((1, 1..2)));
    }

    #[test]
    fn anchors_are_where_the_search_says() {
        let later = From { here: false, ..START };
        assert_eq!(found(&[r"\Ga"], "aa", START), Some((0, 0..1)));
        assert_eq!(found(&[r"\Ga"], "aa", later), None);
        assert_eq!(found(&[r"\Aa"], "aa", later), Some((0, 0..1)));
        let inside = From { first: false, ..later };
        assert_eq!(found(&[r"\Aa"], "aa", inside), None);
    }

    #[test]
    fn reads_what_vs_codes_oniguruma_does() {
        assert_eq!(found(&[r"a\z"], "a\n", START), None);
        assert_eq!(found(&[r"a\z"], "a", START), Some((0, 0..1)));
        assert_eq!(found(&[r"[\p]+"], "app", START), Some((0, 1..3)));
        assert_eq!(found(&[r"\p{L}+\\z"], r"1a\z", START), Some((0, 1..4)));
    }

    #[test]
    fn what_it_found_before_is_what_it_finds_again() {
        let text = "a b a b";
        let mut kept = patterns(&["b", r"\Ga", r"(?<=\s)a"]);
        for id in 1..3 {
            for place in 0..=text.len() {
                for here in [false, true] {
                    let from = From {
                        place,
                        here,
                        first: false,
                    };
                    let new = found(&["b", r"\Ga", r"(?<=\s)a"], text, from);
                    assert_eq!(kept.find(text, id, from).map(|(i, g)| (i, g.all())), new, "{from:?}");
                }
            }
        }
    }
}
