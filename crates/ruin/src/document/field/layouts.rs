//! The layouts of Ruin's on-screen keyboard: where its letters go, as a region's phone keyboard has them, or in a
//! grid for a d-pad, which picks one key at a time and gains nothing from a layout made for ten fingers. A
//! field's `inputmode` still chooses the keys (digits, `@` for an address, `.com` for a URL); the layout only
//! arranges the letters.

use super::{Action, InputMode};

/// How a user's on-screen keyboard lays out its letters: see [`crate::Document::set_keyboard_layout`]. The
/// regional layouts are the rows of the region's phone keyboard, its digits above them; letters a phone keeps
/// behind a long press (French accents, ß on German phones) have no key unless the region's keyboard shows
/// one. The grids are for a d-pad or a TV remote, a key at a time: [`KeyboardLayout::Alphabetical`] finds a
/// letter by the alphabet, as TV apps' search does, and [`KeyboardLayout::Dpad`] puts the letters that follow
/// one another in English next to one another, to type in the fewest presses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum KeyboardLayout {
    /// English and most languages written in the Latin alphabet: `qwertyuiop`.
    #[default]
    Qwerty,
    /// French and Belgian: `azertyuiop`, with `m` at the end of the middle row.
    Azerty,
    /// German, Austrian and Swiss: `qwertzuiopü`, with `ö`, `ä` and `ß`.
    Qwertz,
    /// Spanish: QWERTY with `ñ`.
    Spanish,
    /// Swedish and Finnish: QWERTY with `å`, `ö` and `ä`.
    Nordic,
    /// Danish: QWERTY with `å`, `æ` and `ø`.
    Danish,
    /// Norwegian: QWERTY with `å`, `ø` and `æ`.
    Norwegian,
    /// Dvorak's: the vowels on the left of the middle row, the commonest consonants on its right.
    Dvorak,
    /// Colemak: QWERTY with the commonest letters moved to the middle row.
    Colemak,
    /// Russian ЙЦУКЕН, with `ъ` and `ё`.
    Russian,
    /// Greek, with the final `ς`.
    Greek,
    /// A to Z in a grid six keys wide, then 0 to 9, under a space bar and backspace: the keyboard TV apps' search
    /// shows, which anyone can find a letter on without knowing a typist's layout.
    Alphabetical,
    /// A grid six keys wide for a d-pad, its focus starting on `e`, with letters that often follow one another in
    /// English beside one another and the space key among them. Searched for over English text, it takes about 3.2
    /// presses a character there, where the alphabetical grid takes 4.3 and QWERTY 4.9. Digits are on its `?123`
    /// page.
    Dpad,
}

/// The letter rows of a regional layout, the digits row above them, and the symbols page's rows, key for key:
/// a row longer than another layout's takes the symbols at its row's end.
const DIGITS: &str = "1234567890";
const SYMBOLS: [&str; 4] = ["1234567890", "!@#$%^&*()[]", "-_=+;:'\"/{}", "<>\\|~`?€£¥"];

/// The symbols page of a grid, from its first key on, in reading order.
const GRID_SYMBOLS: &str = "1234567890!@#$%^&*()-_=+;:'\"/<>\\|~`?";

/// In a grid's rows: the space key, and backspace.
const SPACE: char = '␣';
const BACK: char = '⌫';

impl KeyboardLayout {
    /// Every layout, in the order a settings menu would list them.
    pub const ALL: [KeyboardLayout; 13] = [
        KeyboardLayout::Qwerty,
        KeyboardLayout::Azerty,
        KeyboardLayout::Qwertz,
        KeyboardLayout::Spanish,
        KeyboardLayout::Nordic,
        KeyboardLayout::Danish,
        KeyboardLayout::Norwegian,
        KeyboardLayout::Dvorak,
        KeyboardLayout::Colemak,
        KeyboardLayout::Russian,
        KeyboardLayout::Greek,
        KeyboardLayout::Alphabetical,
        KeyboardLayout::Dpad,
    ];

    /// The layout's name, as the keyboard's `data-layout` says and [`KeyboardLayout::from_name`] reads.
    pub fn name(self) -> &'static str {
        match self {
            KeyboardLayout::Qwerty => "qwerty",
            KeyboardLayout::Azerty => "azerty",
            KeyboardLayout::Qwertz => "qwertz",
            KeyboardLayout::Spanish => "spanish",
            KeyboardLayout::Nordic => "nordic",
            KeyboardLayout::Danish => "danish",
            KeyboardLayout::Norwegian => "norwegian",
            KeyboardLayout::Dvorak => "dvorak",
            KeyboardLayout::Colemak => "colemak",
            KeyboardLayout::Russian => "russian",
            KeyboardLayout::Greek => "greek",
            KeyboardLayout::Alphabetical => "abc",
            KeyboardLayout::Dpad => "dpad",
        }
    }

    /// The layout named `name` (see [`KeyboardLayout::name`]), in any case.
    pub fn from_name(name: &str) -> Option<KeyboardLayout> {
        KeyboardLayout::ALL
            .into_iter()
            .find(|l| l.name().eq_ignore_ascii_case(name))
    }

    /// What a settings menu calls it.
    pub fn title(self) -> &'static str {
        match self {
            KeyboardLayout::Qwerty => "QWERTY",
            KeyboardLayout::Azerty => "AZERTY (French)",
            KeyboardLayout::Qwertz => "QWERTZ (German)",
            KeyboardLayout::Spanish => "Spanish",
            KeyboardLayout::Nordic => "Swedish and Finnish",
            KeyboardLayout::Danish => "Danish",
            KeyboardLayout::Norwegian => "Norwegian",
            KeyboardLayout::Dvorak => "Dvorak",
            KeyboardLayout::Colemak => "Colemak",
            KeyboardLayout::Russian => "Russian",
            KeyboardLayout::Greek => "Greek",
            KeyboardLayout::Alphabetical => "A to Z",
            KeyboardLayout::Dpad => "D-pad",
        }
    }

    /// Whether it's a grid for a d-pad rather than a region's rows.
    pub fn is_grid(self) -> bool {
        matches!(self, KeyboardLayout::Alphabetical | KeyboardLayout::Dpad)
    }

    /// The letter rows: a region's below its digits, or a grid's whole, with [`SPACE`] and [`BACK`] where those
    /// keys go.
    pub(super) fn letters(self) -> &'static [&'static str] {
        match self {
            KeyboardLayout::Qwerty => &["qwertyuiop", "asdfghjkl", "zxcvbnm"],
            KeyboardLayout::Azerty => &["azertyuiop", "qsdfghjklm", "wxcvbn'"],
            KeyboardLayout::Qwertz => &["qwertzuiopü", "asdfghjklöä", "yxcvbnmß"],
            KeyboardLayout::Spanish => &["qwertyuiop", "asdfghjklñ", "zxcvbnm"],
            KeyboardLayout::Nordic => &["qwertyuiopå", "asdfghjklöä", "zxcvbnm"],
            KeyboardLayout::Danish => &["qwertyuiopå", "asdfghjklæø", "zxcvbnm"],
            KeyboardLayout::Norwegian => &["qwertyuiopå", "asdfghjkløæ", "zxcvbnm"],
            KeyboardLayout::Dvorak => &["pyfgcrl", "aoeuidhtns", "qjkxbmwvz"],
            KeyboardLayout::Colemak => &["qwfpgjluy", "arstdhneio", "zxcvbkm"],
            KeyboardLayout::Russian => &["йцукенгшщзхъ", "фывапролджэ", "ячсмитьбюё"],
            KeyboardLayout::Greek => &["ςερτυθιοπ", "ασδφγηξκλ", "ζχψωβνμ"],
            KeyboardLayout::Alphabetical => &["␣⌫", "abcdef", "ghijkl", "mnopqr", "stuvwx", "yz1234", "567890"],
            // From a search over English text (see the type's docs): each swap of two keys kept when it cut the
            // presses to type it, starting each phrase on `e`, backspace held in the corner.
            KeyboardLayout::Dpad => &["xvdfq⌫", "ginouz", "hterlb", "ws␣apy", "'-cmkj"],
        }
    }

    /// The letter a user's focus starts on, where it isn't the layout's first.
    pub(super) fn start(self) -> Option<char> {
        (self == KeyboardLayout::Dpad).then_some('e')
    }
}

/// `c` with Shift: its capital, where it has one of a single character (`ß` has none).
pub(super) fn upper(c: char) -> char {
    let mut u = c.to_uppercase();
    match (u.next(), u.next()) {
        (Some(x), None) => x,
        _ => c,
    }
}

/// The rows of keys for a field of `mode`, its letters laid out as `layout` says.
pub(super) fn layout(mode: InputMode, layout: KeyboardLayout) -> Vec<Vec<Action>> {
    let key = |c: char| Action::Char(c, c);
    let digits = |s: &str| s.chars().map(key).collect::<Vec<_>>();
    let pad = |mut last: Vec<Vec<Action>>| {
        let mut rows = vec![digits("123"), digits("456"), digits("789")];
        rows.append(&mut last);
        rows
    };
    // The keys beside Enter at the bottom, for what the field takes.
    let extras = || match mode {
        InputMode::Email => vec![key('@'), Action::Space, key('.')],
        InputMode::Url => vec![key('/'), Action::Text(".com"), key('.')],
        _ => vec![key(','), Action::Space, key('.')],
    };
    match mode {
        InputMode::Numeric => pad(vec![vec![Action::Enter, key('0'), Action::Backspace]]),
        InputMode::Decimal => pad(vec![
            vec![key(DECIMAL_POINT), key('0'), Action::Backspace],
            vec![Action::Enter],
        ]),
        InputMode::Number => pad(vec![
            vec![key(DECIMAL_POINT), key('0'), Action::Backspace],
            vec![key('-'), Action::Enter],
        ]),
        InputMode::Tel => pad(vec![
            vec![key('*'), key('0'), key('#')],
            vec![key('+'), Action::Backspace, Action::Enter],
        ]),
        _ if layout.is_grid() => {
            let mut symbols = GRID_SYMBOLS.chars();
            let mut rows: Vec<Vec<Action>> = layout
                .letters()
                .iter()
                .map(|row| {
                    row.chars()
                        .map(|c| match c {
                            SPACE => Action::Space,
                            BACK => Action::Backspace,
                            c => Action::Char(c, symbols.next().unwrap_or(c)),
                        })
                        .collect()
                })
                .collect();
            let has_space = rows.iter().flatten().any(|&a| a == Action::Space);
            let mut last = vec![Action::Shift, Action::Symbols];
            last.extend(extras().into_iter().filter(|&a| !(has_space && a == Action::Space)));
            last.push(Action::Enter);
            rows.push(last);
            rows
        }
        _ => {
            let paired = |letters: &str, symbols: &str| -> Vec<Action> {
                let mut symbols = symbols.chars();
                letters
                    .chars()
                    .map(|l| Action::Char(l, symbols.next().unwrap_or(l)))
                    .collect()
            };
            let mut rows = vec![paired(DIGITS, SYMBOLS[0])];
            rows.extend(layout.letters().iter().zip(&SYMBOLS[1..]).map(|(l, s)| paired(l, s)));
            let last = rows.len() - 1;
            rows[last].insert(0, Action::Shift);
            rows[last].push(Action::Backspace);
            let mut bottom = vec![Action::Symbols];
            bottom.extend(extras());
            bottom.push(Action::Enter);
            rows.push(bottom);
            rows
        }
    }
}

/// The decimal point a decimal pad types. Ruin has no locale to take another from.
const DECIMAL_POINT: char = '.';
