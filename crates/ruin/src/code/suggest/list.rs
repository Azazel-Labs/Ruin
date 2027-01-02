//! What's offered that fits what's typed, the best first. Ported from VS Code's `completionModel.ts` and `suggest.ts`
//! (`LICENSE` beside `code/editor`).
//!
//! Places in a line are in UTF-16 units here.

use std::ops::Range;

use super::Suggestion;
use super::score::{Letters, Scorer, Typed};

/// With more than this to compare, two letters the wrong way around aren't looked for.
const MANY: usize = 2000;
/// The score of what there's nothing typed for, which is less than any.
const NO_SCORE: i32 = -100;

/// Where something that's offered is from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::code) enum Source {
    App,
    Words,
    Snippets,
    /// One of the texts that the snippet's place has.
    Choice,
}

/// Whether the app has said more about something that it offered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::code) enum More {
    #[default]
    Unasked,
    /// The question that asks for it.
    Asked(u64),
    Said,
}

/// The line that was asked about.
#[derive(Clone, Debug, Default)]
pub(in crate::code) struct Asked {
    pub(in crate::code) line: usize,
    pub(in crate::code) text: String,
    /// Where the cursor was, in bytes.
    pub(in crate::code) at: usize,
    /// The word it was in or at the edge of, or where it was.
    pub(in crate::code) word: Range<usize>,
}

impl Asked {
    /// How far into the line a byte is.
    pub(in crate::code) fn units(&self, at: usize) -> Option<usize> {
        self.text.get(..at).map(units)
    }
}

pub(in crate::code) fn units(text: &str) -> usize {
    text.encode_utf16().count()
}

/// Something that's offered, ready to compare.
#[derive(Clone, Debug)]
pub(in crate::code) struct Item {
    pub(in crate::code) suggestion: Suggestion,
    pub(in crate::code) source: Source,
    pub(in crate::code) more: More,
    /// Where the cursor was when it was asked for.
    pub(in crate::code) column: usize,
    /// Where what it replaces begins.
    pub(in crate::code) start: usize,
    /// Where that ends, and where it does when the whole word goes.
    pub(in crate::code) ends: [usize; 2],
    label: Letters,
    filter: Option<Letters>,
    score: i32,
}

impl Item {
    /// None when it can't be put in the line.
    pub(in crate::code) fn new(suggestion: Suggestion, source: Source, asked: &Asked) -> Option<Item> {
        if suggestion.label.is_empty() {
            return None;
        }
        let in_line = |range: &Range<super::Place>| {
            let fits = range.start.line == asked.line && range.end.line == asked.line;
            (fits && range.start.at <= asked.at && asked.at <= range.end.at).then_some(range.start.at..range.end.at)
        };
        let (range, wide) = match (&suggestion.range, &suggestion.wide_range) {
            (None, None) => (asked.word.start..asked.at, asked.word.clone()),
            (None, Some(wide)) => {
                let wide = in_line(wide)?;
                (wide.start..asked.at, wide)
            }
            (Some(range), None) => (in_line(range)?, in_line(range)?),
            (Some(range), Some(wide)) => (in_line(range)?, in_line(wide)?),
        };
        if range.start != wide.start {
            return None;
        }
        Some(Item {
            source,
            more: More::default(),
            column: asked.units(asked.at)?,
            start: asked.units(range.start)?,
            ends: [asked.units(range.end)?, asked.units(wide.end)?],
            label: Letters::new(&suggestion.label),
            filter: suggestion.filter.as_deref().map(Letters::new),
            score: NO_SCORE,
            suggestion,
        })
    }

    /// What's put in.
    pub(in crate::code) fn text(&self) -> &str {
        self.suggestion.text.as_deref().unwrap_or(&self.suggestion.label)
    }
}

/// Puts what's offered in order, before any of it is compared with what's typed.
pub(in crate::code) fn sort(items: &mut [Item]) {
    items.sort_by_cached_key(|item| {
        let Suggestion { label, sort, kind, .. } = &item.suggestion;
        let sort = sort.as_ref().unwrap_or(label).to_lowercase();
        (sort, label.clone(), *kind)
    });
}

/// How many letters of the line before the cursor what's typed is for an item, and where in them it begins: what it
/// replaces may begin with spaces that aren't in it.
struct Before {
    length: usize,
    from: usize,
}

/// What's offered, and what of it fits what's typed.
#[derive(Default)]
pub(in crate::code) struct List {
    items: Vec<Item>,
    /// Those that fit, the best first.
    fitting: Vec<usize>,
    /// Where the cursor was when the list was made.
    column: usize,
    /// The line before the cursor now, and how much further the cursor is.
    before: String,
    moved: isize,
    /// Two letters may be the wrong way around.
    slips: bool,
    scorer: Box<Scorer>,
}

impl List {
    pub(in crate::code) fn new(items: Vec<Item>, column: usize, before: &str, moved: isize) -> List {
        let mut list = List {
            fitting: (0..items.len()).collect(),
            items,
            column,
            before: before.to_owned(),
            moved,
            ..List::default()
        };
        list.compare();
        list
    }

    pub(in crate::code) fn len(&self) -> usize {
        self.fitting.len()
    }

    /// The one in a row.
    pub(in crate::code) fn get(&self, row: usize) -> Option<&Item> {
        self.fitting.get(row).map(|&i| &self.items[i])
    }

    pub(in crate::code) fn get_mut(&mut self, row: usize) -> Option<&mut Item> {
        self.fitting.get(row).map(|&i| &mut self.items[i])
    }

    /// The one that a question is about.
    pub(in crate::code) fn asked(&mut self, id: u64) -> Option<&mut Item> {
        self.items.iter_mut().find(|item| item.more == More::Asked(id))
    }

    /// All that were offered, whether they fit or not.
    pub(in crate::code) fn items(&self) -> &[Item] {
        &self.items
    }

    pub(in crate::code) fn line(&self) -> (&str, isize) {
        (&self.before, self.moved)
    }

    /// Compares it all with what's before the cursor now, `moved` units from where the list was made.
    pub(in crate::code) fn set_line(&mut self, before: &str, moved: isize) {
        if self.before == before && self.moved == moved {
            return;
        }
        // What didn't fit what was typed doesn't fit when more is.
        if moved <= self.moved {
            self.fitting = (0..self.items.len()).collect();
        }
        self.before.clear();
        self.before.push_str(before);
        self.moved = moved;
        self.compare();
    }

    fn before(&self, item: &Item) -> Before {
        let replaced = item.column - item.start;
        let length = replaced as isize + self.moved - (item.column as isize - self.column as isize);
        let length = length.max(0) as usize;
        let skipped = || {
            let units = units(&self.before);
            let word = self.before.encode_utf16().skip(units.saturating_sub(length));
            word.take(replaced).take_while(|&u| u == 32 || u == 9).count()
        };
        Before {
            length,
            from: if length == 0 { 0 } else { skipped() },
        }
    }

    fn typed(&self, length: usize) -> Typed {
        let units = self.before.encode_utf16().collect::<Vec<_>>();
        Typed::new(&String::from_utf16_lossy(&units[units.len().saturating_sub(length)..]))
    }

    fn compare(&mut self) {
        self.slips = self.fitting.len() <= MANY;
        let mut fitting = std::mem::take(&mut self.fitting);
        let mut typed = (0, Typed::default());
        fitting.retain(|&i| {
            let Before { length, from } = self.before(&self.items[i]);
            if typed.0 != length {
                typed = (length, self.typed(length));
            }
            let item = &mut self.items[i];
            let score = if from >= length {
                Some(NO_SCORE)
            } else {
                let word = item.filter.as_ref().unwrap_or(&item.label);
                score(&mut self.scorer, &typed.1, from, word, self.slips)
            };
            item.score = score.unwrap_or(NO_SCORE);
            score.is_some()
        });
        // Those with the same score stay in the order they were in.
        fitting.sort_by_key(|&i| std::cmp::Reverse(self.items[i].score));
        self.fitting = fitting;
    }

    /// Which to choose first: of the best, the one that says so.
    pub(in crate::code) fn first_choice(&self) -> usize {
        let best = self.get(0).map(|item| item.score);
        let mut best = (0..self.len()).take_while(|&row| self.get(row).map(|item| item.score) == best);
        best.find(|&row| self.get(row).is_some_and(|item| item.suggestion.preselect))
            .unwrap_or(0)
    }

    /// The parts of a row's label that are what's typed, in bytes.
    pub(in crate::code) fn found(&mut self, row: usize) -> Vec<Range<usize>> {
        let Some(&i) = self.fitting.get(row) else {
            return Vec::new();
        };
        let Before { length, from } = self.before(&self.items[i]);
        if from >= length {
            return Vec::new();
        }
        let typed = self.typed(length);
        let (item, scorer) = (&self.items[i], &mut *self.scorer);
        match &item.filter {
            Some(filter) if !filter.same_letters(&item.label) => scorer.find_any(&typed.letters, from, &item.label),
            other => {
                let word = other.as_ref().unwrap_or(&item.label);
                if score(scorer, &typed, from, word, self.slips).is_none() {
                    return Vec::new();
                }
            }
        }
        let mut found: Vec<Range<usize>> = Vec::new();
        let mut at = scorer.found().iter().copied().peekable();
        let mut unit = 0;
        for (byte, c) in item.suggestion.label.char_indices() {
            unit += c.len_utf16();
            let mut is_found = false;
            while at.next_if(|&at| at < unit).is_some() {
                is_found = true;
            }
            if is_found {
                let end = byte + c.len_utf8();
                match found.last_mut() {
                    Some(last) if last.end == byte => last.end = end,
                    _ => found.push(byte..end),
                }
            }
        }
        found
    }
}

fn score(scorer: &mut Scorer, typed: &Typed, from: usize, word: &Letters, slips: bool) -> Option<i32> {
    if slips {
        scorer.with_slips(typed, from, word)
    } else {
        scorer.score(&typed.letters, from, word, false)
    }
}

#[cfg(test)]
mod tests;
