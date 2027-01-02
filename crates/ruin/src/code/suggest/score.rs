//! How well what someone typed fits a word, as VS Code ranks what it offers: its letters have to be in the word in order, and
//! count for more where a word begins, in the same case and beside each other. Ported from VS Code's `filters.ts`
//! (`LICENSE` beside `code/editor`).
//!
//! Places here are in UTF-16 units, as they are in VS Code, so that what's offered comes in the same order.

/// What's typed or a word is compared up to here.
const LONGEST: usize = 128;
const SIDE: usize = LONGEST + 1;
/// A gap's penalty.
const GAP: i32 = 5;

/// Text to compare, with its small letters beside it.
#[derive(Clone, Debug, Default)]
pub(super) struct Letters {
    units: Vec<u16>,
    small: Vec<u16>,
}

impl Letters {
    pub(super) fn new(text: &str) -> Letters {
        let mut letters = Letters::default();
        letters.set(text);
        letters
    }

    pub(super) fn set(&mut self, text: &str) {
        self.units.clear();
        self.small.clear();
        let mut buffer = [0; 2];
        for c in text.chars() {
            self.units.extend_from_slice(c.encode_utf16(&mut buffer));
            // A letter whose small form isn't as long stays as it is, so that the two have the same places.
            let mut small = c.to_lowercase();
            let small = match (small.next(), small.next()) {
                (Some(small), None) if small.len_utf16() == c.len_utf16() => small,
                _ => c,
            };
            self.small.extend_from_slice(small.encode_utf16(&mut buffer));
        }
    }

    pub(super) fn len(&self) -> usize {
        self.units.len()
    }

    pub(super) fn units(&self) -> &[u16] {
        &self.units
    }

    pub(super) fn same_letters(&self, other: &Letters) -> bool {
        self.small == other.small
    }

    fn is_capital(&self, at: usize) -> bool {
        self.units[at] != self.small[at]
    }

    fn separates(&self, at: usize) -> bool {
        let unit = self.small[at];
        let c = match self.small.get(at + 1) {
            Some(&next) if (0xD800..0xDC00).contains(&unit) && (0xDC00..0xE000).contains(&next) => {
                0x10000 + ((u32::from(unit) - 0xD800) << 10) + (u32::from(next) - 0xDC00)
            }
            _ => u32::from(unit),
        };
        match u8::try_from(c) {
            Ok(c) => b"_-. /\\'\":$<>()[]{}".contains(&c),
            Err(_) => is_emoji(c),
        }
    }

    /// Whether a word can begin here: after what separates words.
    fn is_after_gap(&self, at: usize) -> bool {
        at > 0 && (self.separates(at - 1) || self.small[at - 1] == u16::from(b'\t'))
    }

    fn swapped(&self, at: usize) -> Option<Letters> {
        if self.units.get(at)? == self.units.get(at + 1)? {
            return None;
        }
        let mut swapped = self.clone();
        swapped.units.swap(at, at + 1);
        swapped.small.swap(at, at + 1);
        Some(swapped)
    }
}

fn is_emoji(c: u32) -> bool {
    matches!(
        c,
        0x1F1E6..=0x1F1FF
            | 8986
            | 8987
            | 9200
            | 9203
            | 9728..=10175
            | 11088
            | 11093
            | 127_744..=128_591
            | 128_640..=128_764
            | 128_992..=129_008
            | 129_280..=129_535
            | 129_648..=129_782
    )
}

/// What's typed, to compare with many words.
#[derive(Clone, Debug, Default)]
pub(super) struct Typed {
    pub(super) letters: Letters,
    /// The same with two letters beside each other the other way around, and where: for slips of the fingers.
    swaps: Vec<(usize, Letters)>,
}

impl Typed {
    pub(super) fn new(text: &str) -> Typed {
        let letters = Letters::new(text);
        let most = match letters.len() {
            len @ 3.. => (len - 1).min(7),
            _ => 0,
        };
        let swaps = (1..most).filter_map(|at| Some((at, letters.swapped(at)?))).collect();
        Typed { letters, swaps }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Came {
    Diagonal,
    Left,
    LeftLeft,
}

#[derive(Clone, Copy)]
struct Cell {
    score: i32,
    /// How many letters beside each other fit, up to this one.
    run: i32,
    came: Came,
}

/// Compares words with what's typed. It's kept for its tables.
pub(super) struct Scorer {
    /// The first and last place in the word of each letter that's typed.
    first: [usize; LONGEST],
    last: [usize; LONGEST],
    cells: Vec<Cell>,
    /// Where the letters were found in the word at the last call, in order.
    found: Vec<usize>,
}

impl Default for Scorer {
    fn default() -> Scorer {
        let empty = Cell {
            score: 0,
            run: 0,
            came: Came::Diagonal,
        };
        Scorer {
            first: [0; LONGEST],
            last: [0; LONGEST],
            cells: vec![empty; SIDE * SIDE],
            found: Vec::new(),
        }
    }
}

impl Scorer {
    /// Where the letters were found in the word that was last compared, in order.
    pub(super) fn found(&self) -> &[usize] {
        &self.found
    }

    /// How well a word fits what's typed from `from` on, though two letters may be the wrong way around. Higher is better.
    pub(super) fn with_slips(&mut self, typed: &Typed, from: usize, word: &Letters) -> Option<i32> {
        let mut top = self.score(&typed.letters, from, word, false);
        let mut found = std::mem::take(&mut self.found);
        for (at, swapped) in &typed.swaps {
            if *at > from
                && let Some(score) = self.score(swapped, from, word, false).map(|score| score - 3)
                && top.is_none_or(|top| score > top)
            {
                top = Some(score);
                std::mem::swap(&mut found, &mut self.found);
            }
        }
        self.found = found;
        top
    }

    /// Finds as much of what's typed in a word as there is, to show where: what comes before it may not be in there.
    pub(super) fn find_any(&mut self, typed: &Letters, from: usize, word: &Letters) {
        for from in from..typed.len().min(13) {
            if self.score(typed, from, word, true).is_some() {
                return;
            }
        }
        self.found.clear();
    }

    /// How well a word fits what's typed from `from` on. Higher is better. Its first letter has to be where a word begins,
    /// unless it `can_be_weak`.
    pub(super) fn score(&mut self, typed: &Letters, from: usize, word: &Letters, can_be_weak: bool) -> Option<i32> {
        self.found.clear();
        let (typed_end, word_end) = (typed.len().min(LONGEST), word.len().min(LONGEST));
        if from >= typed_end || typed_end - from > word_end {
            return None;
        }
        self.find_ends(&typed.small[from..typed_end], &word.small[..word_end])?;
        let rows = typed_end - from;
        let mut is_strong = false;
        for row in 1..=rows {
            let at = from + row - 1;
            let (first, last) = (self.first[row - 1], self.last[row - 1]);
            let end = if row < rows { self.last[row] } else { word_end };
            for place in first..end {
                let column = place + 1;
                let above = self.cells[(row - 1) * SIDE + column - 1];
                let mut best = None;
                if place <= last && typed.small[at] == word.small[place] {
                    let fits = Fits {
                        typed,
                        from,
                        word,
                        word_end,
                    };
                    let (score, strong) = fits.at(at, place, row == 1 || above.run == 0);
                    is_strong |= strong;
                    best = Some(Cell {
                        score: score + above.score,
                        run: above.run + 1,
                        came: Came::Diagonal,
                    });
                }
                // An earlier place in the word wins when it's as good.
                if place > first {
                    let left = self.cells[row * SIDE + column - 1];
                    let gap = |cell: Cell| cell.score - if cell.run > 0 { GAP } else { 0 };
                    let mut other = Cell {
                        score: gap(left),
                        run: 0,
                        came: Came::Left,
                    };
                    if place > first + 1 && left.run > 0 {
                        let score = gap(self.cells[row * SIDE + column - 2]);
                        if score >= other.score {
                            other = Cell {
                                score,
                                run: 0,
                                came: Came::LeftLeft,
                            };
                        }
                    }
                    if best.is_none_or(|best| other.score >= best.score) {
                        best = Some(other);
                    }
                }
                self.cells[row * SIDE + column] = best.expect("the first place of a letter is one where it fits");
            }
        }
        if !is_strong && !can_be_weak {
            return None;
        }
        let score = self.cells[rows * SIDE + word_end].score + self.walk_back(typed, from, rows, word, word_end);
        Some(score)
    }

    /// Finds the first and the last place where each letter can be. None when they aren't all there.
    fn find_ends(&mut self, typed: &[u16], word: &[u16]) -> Option<()> {
        let mut places = word.iter().enumerate();
        for (letter, first) in typed.iter().zip(&mut self.first) {
            *first = places.find(|(_, unit)| *unit == letter)?.0;
        }
        let mut places = word.iter().enumerate().rev();
        for (letter, last) in typed.iter().zip(&mut self.last).rev() {
            *last = places.find(|(_, unit)| *unit == letter)?.0;
        }
        Some(())
    }

    /// Finds where each letter is in the word, from the last on, and what that adds to the score.
    fn walk_back(&mut self, typed: &Letters, from: usize, rows: usize, word: &Letters, word_end: usize) -> i32 {
        let (mut column, mut run, mut last) = (word_end, 0, 0);
        for row in (1..=rows).rev() {
            let mut found = column;
            loop {
                match self.cells[row * SIDE + found].came {
                    Came::Diagonal => break,
                    Came::Left => found -= 1,
                    Came::LeftLeft => found -= 2,
                }
            }
            // One that's beside those after it is better than an earlier one, when that makes more of them.
            if run > 1
                && typed.small[from + row - 1] == word.small[column - 1]
                && !word.is_capital(found - 1)
                && run + 1 > self.cells[row * SIDE + found].run
            {
                found = column;
            }
            run = if found == column { run + 1 } else { 1 };
            if last == 0 {
                last = found;
            }
            column = found - 1;
            self.found.push(column);
        }
        self.found.reverse();
        let skipped = last.cast_signed() - (from + rows).cast_signed();
        let whole = if word_end == from + rows { 2 } else { 0 };
        whole - i32::try_from(skipped).unwrap_or(0)
    }
}

struct Fits<'a> {
    typed: &'a Letters,
    from: usize,
    word: &'a Letters,
    word_end: usize,
}

impl Fits<'_> {
    /// What a letter that's typed counts for at a place in the word where it fits, and whether that's a place where a word
    /// begins. `begins` is when the letter before it isn't beside it.
    fn at(&self, at: usize, place: usize, begins: bool) -> (i32, bool) {
        let word = self.word;
        let same_case = if self.typed.units[at] == word.units[place] {
            7
        } else {
            5
        };
        let is_first = at == self.from;
        let (mut score, mut is_start) = (1, false);
        if place == at - self.from {
            score = same_case;
        } else if word.is_capital(place) && (place == 0 || !word.is_capital(place - 1)) {
            score = same_case;
            is_start = true;
        } else if word.separates(place) && (place == 0 || !word.separates(place - 1)) {
            score = 5;
        } else if word.is_after_gap(place) {
            score = 5;
            is_start = true;
        }
        let is_strong = score > 1 && is_first;
        is_start = is_start || word.is_capital(place) || word.is_after_gap(place);
        let gap = if is_start { 3 } else { 5 };
        if is_first {
            // What comes before it in the word is a gap.
            score -= if place > 0 { gap } else { 0 };
        } else if begins {
            score += if is_start { 2 } else { 0 };
        } else {
            score += if is_start { 0 } else { 1 };
        }
        // As if there was a gap after the word's last letter, as there is after any other.
        if place + 1 == self.word_end {
            score -= gap;
        }
        (score, is_strong)
    }
}

#[cfg(test)]
mod tests;
