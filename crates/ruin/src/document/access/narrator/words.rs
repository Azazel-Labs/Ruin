//! The narrator's own words, in English, and what a game says in place of them.

use std::sync::Arc;

use super::super::Role;
use crate::Change;
use crate::document::Document;
use crate::document::words::{self, filled};

/// Every one. Each is what it's called by, too.
pub(in crate::document) const WORDS: &[&str] = &[
    "application",
    "article",
    "banner",
    "button",
    "cell",
    "check box",
    "column header",
    "combo box",
    "complementary",
    "content information",
    "dialog",
    "edit",
    "email edit",
    "feed",
    "figure",
    "form",
    "graphic",
    "grid",
    "group",
    "heading",
    "heading level {1}",
    "link",
    "list",
    "main",
    "math",
    "menu",
    "menu bar",
    "menu item",
    "meter",
    "multi-line edit",
    "navigation",
    "note",
    "password edit",
    "phone number edit",
    "progress bar",
    "radio button",
    "region",
    "row header",
    "scroll bar",
    "search",
    "search edit",
    "slider",
    "spin button",
    "switch",
    "tab",
    "tab list",
    "tab panel",
    "table",
    "tool bar",
    "tree",
    "web address edit",
    // How things stand.
    "blank",
    "busy",
    "checked",
    "collapsed",
    "current",
    "expanded",
    "hidden character",
    "invalid",
    "not checked",
    "not pressed",
    "not selected",
    "off",
    "on",
    "opens a menu",
    "partly checked",
    "partly pressed",
    "pressed",
    "read only",
    "required",
    "selected",
    "unavailable",
    "{1} hidden characters",
    "{1} of {2}",
    "row {1}, column {2}",
    // Characters that have no sound.
    "ampersand",
    "apostrophe",
    "asterisk",
    "at",
    "backslash",
    "caret",
    "close brace",
    "close bracket",
    "close parenthesis",
    "colon",
    "comma",
    "dash",
    "dollar",
    "dot",
    "equals",
    "exclamation mark",
    "grave accent",
    "greater than",
    "less than",
    "new line",
    "number sign",
    "open brace",
    "open bracket",
    "open parenthesis",
    "percent",
    "plus",
    "question mark",
    "quote",
    "semicolon",
    "slash",
    "space",
    "tilde",
    "underscore",
    "vertical bar",
];

/// What a role is called, if it's said at all: text, and what's only a kind of it, isn't.
pub(super) fn of_role(role: Role) -> Option<&'static str> {
    Some(match role {
        Role::Application => "application",
        Role::Article => "article",
        Role::Banner => "banner",
        Role::Button => "button",
        Role::CheckBox => "check box",
        Role::ColumnHeader => "column header",
        Role::ComboBox => "combo box",
        Role::Complementary => "complementary",
        Role::ContentInfo => "content information",
        Role::Dialog | Role::AlertDialog => "dialog",
        Role::EmailInput => "email edit",
        Role::Feed => "feed",
        Role::Figure => "figure",
        Role::Form => "form",
        Role::Image | Role::Canvas => "graphic",
        Role::Grid | Role::TreeGrid => "grid",
        Role::GridCell => "cell",
        Role::Group => "group",
        Role::Heading => "heading",
        Role::Link => "link",
        Role::List | Role::ListBox => "list",
        Role::Main => "main",
        Role::Math => "math",
        Role::Menu => "menu",
        Role::MenuBar => "menu bar",
        Role::MenuItem | Role::MenuItemCheckBox | Role::MenuItemRadio => "menu item",
        Role::Meter => "meter",
        Role::MultilineTextInput => "multi-line edit",
        Role::Navigation => "navigation",
        Role::Note => "note",
        Role::PasswordInput => "password edit",
        Role::PhoneNumberInput => "phone number edit",
        Role::ProgressBar => "progress bar",
        Role::RadioButton => "radio button",
        Role::RadioGroup => "group",
        Role::Region => "region",
        Role::RowHeader => "row header",
        Role::Scrollbar => "scroll bar",
        Role::Search => "search",
        Role::SearchInput => "search edit",
        Role::Slider => "slider",
        Role::SpinButton => "spin button",
        Role::Switch => "switch",
        Role::Tab => "tab",
        Role::TabList => "tab list",
        Role::TabPanel => "tab panel",
        Role::Table => "table",
        Role::TextInput => "edit",
        Role::Toolbar => "tool bar",
        Role::Tree => "tree",
        Role::UrlInput => "web address edit",
        _ => return None,
    })
}

/// The name of a character that a voice may pass over.
pub(super) fn of_char(c: char) -> Option<&'static str> {
    Some(match c {
        '\n' | '\r' => "new line",
        c if c.is_whitespace() => "space",
        '&' => "ampersand",
        '\'' => "apostrophe",
        '*' => "asterisk",
        '@' => "at",
        '\\' => "backslash",
        '^' => "caret",
        '}' => "close brace",
        ']' => "close bracket",
        ')' => "close parenthesis",
        ':' => "colon",
        ',' => "comma",
        '-' => "dash",
        '$' => "dollar",
        '.' => "dot",
        '=' => "equals",
        '!' => "exclamation mark",
        '`' => "grave accent",
        '>' => "greater than",
        '<' => "less than",
        '#' => "number sign",
        '{' => "open brace",
        '[' => "open bracket",
        '(' => "open parenthesis",
        '%' => "percent",
        '+' => "plus",
        '?' => "question mark",
        '"' => "quote",
        ';' => "semicolon",
        '/' => "slash",
        '~' => "tilde",
        '_' => "underscore",
        '|' => "vertical bar",
        _ => return None,
    })
}

/// What's said in place of [`WORDS`].
#[derive(Debug, Default)]
pub(super) struct Words {
    /// What the narrator was given.
    own: words::Words,
    /// What its page was, for the rest.
    page: Arc<words::Words>,
}

impl Words {
    pub(super) fn set(&mut self, word: &str, to: &str) -> Change {
        self.own.set(&[WORDS], word, to)
    }

    /// Takes in the words of the page to be read.
    pub(super) fn take_in(&mut self, doc: &Document) {
        if !Arc::ptr_eq(&self.page, &doc.words) {
            self.page = Arc::clone(&doc.words);
        }
    }

    pub(super) fn get(&self, word: &'static str) -> &str {
        debug_assert!(WORDS.contains(&word), "{word} isn't in the list");
        self.own.said(word).or_else(|| self.page.said(word)).unwrap_or(word)
    }

    /// `word` with its numbers in it.
    pub(super) fn with<const N: usize>(&self, word: &'static str, numbers: [u32; N]) -> String {
        filled(self.get(word), numbers)
    }
}

#[cfg(test)]
#[test]
fn every_word_that_is_said_is_in_the_list() {
    for role in Role::ALL {
        assert!(of_role(role).is_none_or(|w| WORDS.contains(&w)), "{role:?}");
    }
    for c in ' '..='~' {
        assert!(of_char(c).is_none_or(|w| WORDS.contains(&w)), "{c}");
        assert!(c.is_ascii_alphanumeric() || of_char(c).is_some(), "{c} has no name");
    }
}
