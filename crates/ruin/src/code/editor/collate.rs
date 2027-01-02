//! The order that a dictionary has words in, for sorting lines.

#[cfg(test)]
use std::cmp::Ordering;

/// What isn't a letter or a digit, in the order of Unicode's own list, where digits come next.
const SIGNS: &str = "_-–—,;:!¡?¿.…·'‘’‚‹›\"“”„«»()[]{}§¶@*/\\&#%†‡•`´^¯¨¸°©®←→+±÷×<=>¬|¦~";
const MONEY: &str = "¤¢$£¥€";

/// Letters with a mark, which are the letter before them but where nothing else differs, each letter's in their order.
const MARKED: &[(char, &str)] = &[
    ('a', "ªáàăắằẵẳâấầẫẩǎåǻäǟãȧǡąāảȁȃạặậḁ"),
    ('b', "ḃḅḇ"),
    ('c', "ćĉčċçḉ"),
    ('d', "ďḋḑđḍḓḏð"),
    ('e', "éèĕêếềễểěëẽėȩḝęēḗḕẻȅȇẹệḙḛ"),
    ('f', "ḟ"),
    ('g', "ǵğĝǧġģḡ"),
    ('h', "ĥȟḧḣḩħḥḫẖ"),
    ('i', "íìĭîǐïḯĩįīỉȉȋịḭ"),
    ('j', "ĵǰ"),
    ('k', "ḱǩķḳḵ"),
    ('l', "ĺľļłḷḹḽḻŀ"),
    ('m', "ḿṁṃ"),
    ('n', "ńǹňñṅņṇṋṉ"),
    ('o', "ºóòŏôốồỗổǒöȫőõṍṏȭȯȱøǿǫǭōṓṑỏȍȏơớờỡởợọộ"),
    ('p', "ṕṗ"),
    ('r', "ŕřṙŗȑȓṛṝṟ"),
    ('s', "śṥŝšṧṡşṣṩșſẛ"),
    ('t', "ťẗṫţṭțṱṯ"),
    ('u', "úùŭûǔůüǘǜǚǖűũṹųūṻủȕȗưứừữửựụṳṷṵ"),
    ('v', "ṽṿ"),
    ('w', "ẃẁŵẘẅẇẉ"),
    ('x', "ẍẋ"),
    ('y', "ýỳŷẙÿỹẏȳỷỵ"),
    ('z', "źẑžżẓẕ"),
];

/// One line as it's compared. What letters are in it says more than the marks on them, and both more than which are capitals.
///
/// It's the order of Unicode's list, which VS Code sorts by, for Latin letters and what's on a keyboard. Letters of other
/// scripts are in the order they have in Unicode, which is their alphabet's for most.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Key {
    letters: Vec<u32>,
    marks: Vec<u8>,
    capitals: Vec<bool>,
}

impl Key {
    pub(super) fn new(line: &str) -> Key {
        let mut key = Key {
            letters: Vec::with_capacity(line.len()),
            marks: Vec::new(),
            capitals: Vec::new(),
        };
        for c in line.chars() {
            key.add(c);
        }
        key
    }

    fn add(&mut self, c: char) {
        // Marks that are characters of their own go with the letter before them.
        if ('\u{300}'..='\u{36f}').contains(&c) {
            if let Some(mark) = self.marks.last_mut() {
                *mark = mark.saturating_add(100 + (c as u32 - 0x300) as u8);
            }
            return;
        }
        let small = c.to_lowercase().next().unwrap_or(c);
        let two = match small {
            'æ' => ['a', 'e'],
            'œ' => ['o', 'e'],
            'ß' => ['s', 's'],
            _ if c.is_control() && !c.is_whitespace() => return,
            _ => return self.push(small, 0, small != c),
        };
        for letter in two {
            self.push(letter, 99, small != c);
        }
    }

    fn push(&mut self, c: char, mark: u8, capital: bool) {
        let marked = |&(letter, all): &(char, &str)| Some((letter, all.chars().position(|m| m == c)? as u8 + 1));
        let (c, mark) = if c.is_ascii() {
            (c, mark)
        } else {
            MARKED.iter().find_map(marked).unwrap_or((c, mark))
        };
        let among = |all: &str| all.chars().position(|sign| sign == c).map(|at| at as u32);
        let code = c as u32;
        // Spaces, signs, other symbols, money, digits and letters: each kind after the one before it.
        let letter = if c.is_whitespace() {
            code
        } else if c.is_alphabetic() {
            0x50_0000 + code
        } else if let Some(digit) = c.to_digit(10) {
            0x40_0000 + digit
        } else if let Some(at) = among(MONEY) {
            0x30_0000 + at
        } else if let Some(at) = among(SIGNS) {
            0x10_0000 + at
        } else {
            0x20_0000 + code
        };
        self.letters.push(letter);
        self.marks.push(mark);
        self.capitals.push(capital);
    }
}

/// How two lines are in a dictionary.
#[cfg(test)]
fn compare(a: &str, b: &str) -> Ordering {
    Key::new(a).cmp(&Key::new(b))
}

#[cfg(test)]
mod tests {
    use super::compare;

    /// As JavaScript's `Intl.Collator` has them, which VS Code sorts by.
    #[test]
    fn lines_are_in_a_dictionarys_order() {
        let ascii =
            "\t _-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$0123456789aAbBcCdDeEfFgGhHiIjJkKlLmMnNoOpPqQrRsStTuUvVwWxXyYzZ";
        let all: Vec<String> = ascii.chars().map(String::from).collect();
        for pair in all.windows(2) {
            assert!(compare(&pair[0], &pair[1]).is_lt(), "{pair:?}");
        }
        for pair in [
            ["a", "Á"],
            ["A", "á"],
            ["áa", "ab"],
            ["apple", "Banana"],
            ["Banana", "cherry"],
            ["foo", "foo bar"],
            ["foo bar", "foo-bar"],
            ["foo-bar", "foobar"],
            ["foo_bar", "foo-bar"],
            ["item10", "item9"],
            ["œuf", "of"],
            ["straße", "strasse1"],
            ["resume", "résumé"],
            ["résumé", "resumes"],
            ["z", "д"],
            ["д", "Д"],
            ["д", "е"],
            ["д", "日"],
            ["~", "😀"],
            ["😀", "$"],
            ["", "a"],
        ] {
            assert!(compare(pair[0], pair[1]).is_lt(), "{pair:?}");
            assert!(compare(pair[1], pair[0]).is_gt(), "{pair:?}");
        }
        assert!(compare("a\0b", "ab").is_eq());
    }
}
