//! A language's brackets: where they are in a line, and which closes which.

use std::ops::Range;

/// A bracket in a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Found {
    pub(super) start: usize,
    pub(super) end: usize,
    /// Which one, of [`Brackets`].
    pub(super) which: u16,
}

#[derive(Debug)]
struct Bracket {
    text: String,
    /// The opening brackets that it closes, by their place in the list; none for one that opens.
    closes: Vec<u16>,
}

/// The brackets that are matched with each other.
#[derive(Debug, Default)]
pub(super) struct Brackets {
    /// Those that open are first.
    all: Vec<Bracket>,
    /// In the order they're looked for: a longer one before one that it starts with.
    order: Vec<u16>,
}

impl Brackets {
    pub(super) fn new(pairs: &[(String, String)]) -> Brackets {
        let mut all: Vec<Bracket> = Vec::new();
        for (open, _) in pairs {
            if all.iter().all(|b| !b.text.eq_ignore_ascii_case(open)) {
                all.push(Bracket {
                    text: open.clone(),
                    closes: Vec::new(),
                });
            }
        }
        let opening = all.len();
        for (open, close) in pairs {
            let id = all[..opening]
                .iter()
                .position(|b| b.text.eq_ignore_ascii_case(open))
                .unwrap_or(0) as u16;
            match all[opening..].iter_mut().find(|b| b.text.eq_ignore_ascii_case(close)) {
                Some(there) if there.closes.contains(&id) => {}
                Some(there) => there.closes.push(id),
                None => all.push(Bracket {
                    text: close.clone(),
                    closes: vec![id],
                }),
            }
        }
        // One that both opens and closes is taken to close.
        let mut order: Vec<u16> = (0..all.len() as u16).rev().collect();
        order.sort_by(|&a, &b| all[b as usize].text.cmp(&all[a as usize].text));
        Brackets { all, order }
    }

    /// The first bracket at or after `from` in a part of a line. Nothing outside the part counts.
    pub(super) fn find(&self, line: &str, part: Range<usize>, from: usize) -> Option<Found> {
        let text = &line[part.clone()];
        let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
        let bytes = text.as_bytes();
        (from - part.start..text.len()).find_map(|at| {
            let found = self.order.iter().find(|&&i| {
                let b = self.all[i as usize].text.as_bytes();
                let Some(here) = bytes.get(at..at + b.len()) else {
                    return false;
                };
                let whole = || {
                    let apart = |a: u8, b: Option<&u8>| !word(a) || b.is_none_or(|&b| !word(b));
                    !b.iter().all(|&b| word(b) || b == b' ')
                        || (apart(b[0], at.checked_sub(1).and_then(|i| bytes.get(i)))
                            && apart(b[b.len() - 1], bytes.get(at + b.len())))
                };
                here.eq_ignore_ascii_case(b) && whole()
            })?;
            Some(Found {
                start: part.start + at,
                end: part.start + at + self.all[*found as usize].text.len(),
                which: *found,
            })
        })
    }

    /// The opening bracket with this text.
    pub(super) fn opening(&self, text: &str) -> Option<u16> {
        let at = self.all.iter().position(|b| b.closes.is_empty() && b.text == text)?;
        // Not when the same text also closes.
        let closes = self.all.iter().any(|b| !b.closes.is_empty() && b.text == text);
        (!closes).then_some(at as u16)
    }

    pub(super) fn closing(&self, text: &str) -> Option<u16> {
        let at = self
            .all
            .iter()
            .position(|b| !b.closes.is_empty() && b.text.eq_ignore_ascii_case(text))?;
        Some(at as u16)
    }

    pub(super) fn opens(&self, which: u16) -> bool {
        self.all[which as usize].closes.is_empty()
    }

    /// The bracket itself when it opens, or else the first of those it closes.
    pub(super) fn opening_of(&self, which: u16) -> u16 {
        self.all[which as usize].closes.first().copied().unwrap_or(which)
    }

    pub(super) fn is_closed_by(&self, opening: u16, closing: u16) -> bool {
        self.all[closing as usize].closes.contains(&opening)
    }
}

/// Matches brackets, which it's given in the text's order.
pub(super) struct Matcher<'a, At> {
    brackets: &'a Brackets,
    pub(super) open: Vec<(At, u16)>,
}

/// What a bracket turned out to be.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Matched<At> {
    Opens,
    /// It closes this one.
    Closes(At),
    /// There's nothing for it to close.
    Alone,
}

impl<'a, At> Matcher<'a, At> {
    pub(super) fn new(brackets: &'a Brackets) -> Matcher<'a, At> {
        Matcher {
            brackets,
            open: Vec::new(),
        }
    }

    pub(super) fn add(&mut self, at: At, which: u16) -> Matched<At> {
        if self.brackets.opens(which) {
            self.open.push((at, which));
            return Matched::Opens;
        }
        match self
            .open
            .iter()
            .rposition(|(_, open)| self.brackets.is_closed_by(*open, which))
        {
            Some(i) => {
                // Those inside it were never closed.
                self.open.truncate(i + 1);
                self.open.pop().map_or(Matched::Alone, |(at, _)| Matched::Closes(at))
            }
            None => Matched::Alone,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Brackets, Matched, Matcher};

    #[test]
    fn finds_and_matches_brackets() {
        let pair = |open: &str, close: &str| (open.to_owned(), close.to_owned());
        let all = Brackets::new(&[
            pair("(", ")"),
            pair("if", "end"),
            pair("do", "end"),
            pair("[", "]"),
            pair("[[", "]]"),
        ]);
        let line = "IF(x]) do endless [[) End]]";
        let mut matcher = Matcher::new(&all);
        let (mut at, mut found) = (0, Vec::new());
        while let Some(b) = all.find(line, 0..line.len(), at) {
            found.push((&line[b.start..b.end], matcher.add(b.start, b.which)));
            at = b.end;
        }
        use Matched::{Alone, Closes, Opens};
        let expected = [
            ("IF", Opens),
            ("(", Opens),
            ("]", Alone),
            (")", Closes(2)),
            ("do", Opens),
            ("[[", Opens),
            (")", Alone),
            ("End", Closes(7)),
            ("]]", Alone),
        ];
        assert_eq!(found, expected);
        assert_eq!(matcher.open, [(0, 1)]);
    }
}
