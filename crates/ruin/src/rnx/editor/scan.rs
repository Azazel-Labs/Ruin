//! A file as an editor has it: cut off where someone is typing, with tags that nothing closes yet. Everything in it gets a
//! token, and nothing is a mistake.

use std::ops::Range;

use crate::rnx::markup::{VOID, is_style, quoted};

/// What a [`Token`] is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum What {
    /// A name or a word of the language's own, in code.
    Word,
    Number,
    /// A text in code, or a piece of a template's that's between its `${…}`.
    Text,
    Comment,
    Sign(char),
    /// The name in `<Boat`.
    Tag,
    /// The one in `</Boat>`.
    Close,
    /// The name in `name="…"` and `name={…}`.
    Attribute,
    /// What's between the quotes after one.
    Given,
    /// Text between tags.
    Said,
    /// What's in a `<style>`.
    Css,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Token {
    pub what: What,
    pub at: Range<usize>,
    /// How many brackets, tags and elements it's in. A bracket is as deep as what it's in.
    pub depth: usize,
}

/// What a place in a file is in.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Frame {
    /// A bracket in code, and where that is. `{` is also an element's `{code}` and an attribute's.
    Bracket(char, usize),
    /// A tag, from its `<` to its `>`, with the name of it and of the attributes it has so far.
    Tag(Range<usize>, Vec<Range<usize>>),
    /// Between `<Boat>` and `</Boat>`: the name.
    Element(Range<usize>),
    /// A template's text.
    Template,
}

/// A file, or what's before a place in one.
pub(super) struct Scan {
    pub tokens: Vec<Token>,
    /// What the end is in, the innermost last.
    pub inside: Vec<Frame>,
    /// The last token goes on after the end, as a text whose quote is still to come.
    pub open: bool,
    /// The names in `<Boat>` and its `</Boat>`.
    pub pairs: Vec<(Range<usize>, Range<usize>)>,
}

/// Reads `text`. That's all of a file, or what's before the place someone is typing at.
pub(super) fn scan(text: &str) -> Scan {
    let mut s = Scanner {
        text,
        at: 0,
        out: Scan {
            tokens: vec![],
            inside: vec![],
            open: false,
            pairs: vec![],
        },
    };
    while s.at < text.len() {
        match s.out.inside.last() {
            None | Some(Frame::Bracket(..)) => s.code(),
            Some(Frame::Tag(..)) => s.tag(),
            Some(Frame::Element(_)) => s.element(),
            Some(Frame::Template) => s.template(),
        }
    }
    s.out
}

/// Words that a value comes after, so that a `<` there starts an element.
pub(super) const BEFORE_VALUE: [&str; 9] = [
    "return", "else", "in", "if", "while", "match", "break", "yield", "async",
];

/// What a file's own things start with, at the start of a line.
const AT_TOP: [&str; 10] = [
    "pub", "fn", "async", "mod", "use", "type", "struct", "enum", "impl", "const",
];

pub(super) fn is_in_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn is_in_name(c: char) -> bool {
    is_in_word(c) || matches!(c, '-' | ':')
}

struct Scanner<'a> {
    text: &'a str,
    at: usize,
    out: Scan,
}

impl<'a> Scanner<'a> {
    fn rest(&self) -> &'a str {
        &self.text[self.at..]
    }

    fn token(&mut self, what: What, len: usize) -> Range<usize> {
        let at = self.at..self.at + len;
        self.out.tokens.push(Token {
            what,
            at: at.clone(),
            depth: self.out.inside.len(),
        });
        self.at = at.end;
        at
    }

    /// How much of the rest is up to `end` and with it. When it isn't there, that's all, and it's open.
    fn through(&mut self, skip: usize, end: &str) -> usize {
        let rest = self.rest();
        let found = rest.get(skip..).and_then(|r| r.find(end));
        self.out.open = found.is_none();
        found.map_or(rest.len(), |i| skip + i + end.len())
    }

    /// The length of the word or name here.
    fn while_in(&self, is_in: fn(char) -> bool) -> usize {
        let rest = self.rest();
        rest.find(|c| !is_in(c)).unwrap_or(rest.len())
    }

    /// At the start of a line that a function or a type of the file's starts on: whatever is open was never closed.
    fn start_over(&mut self) {
        let is_start = self.text[..self.at].ends_with('\n') && !self.out.inside.is_empty();
        let word = &self.rest()[..self.while_in(is_in_word)];
        let after = &self.rest()[word.len()..];
        if is_start && AT_TOP.contains(&word) && after.starts_with(' ') {
            self.out.inside.clear();
        }
    }

    fn space(&mut self) -> bool {
        let rest = self.rest();
        let len = rest.len() - rest.trim_start().len();
        self.at += len;
        len > 0
    }

    fn code(&mut self) {
        self.space();
        self.start_over();
        let rest = self.rest();
        let Some(c) = rest.chars().next() else { return };
        match c {
            '/' if rest.starts_with("//") => {
                let len = rest.find('\n').unwrap_or(rest.len());
                self.out.open = len == rest.len();
                self.token(What::Comment, len);
            }
            '/' if rest.starts_with("/*") => {
                let len = self.through(2, "*/");
                self.token(What::Comment, len);
            }
            '"' => {
                let mut len = quoted(rest, '"');
                // One without its end takes no function after it along.
                if let Some(end) = rest[..len].find("\npub ").or_else(|| rest[..len].find("\nfn ")) {
                    len = rest[..end].find('\n').unwrap_or(end);
                }
                self.out.open = len == rest.len() && (len == 1 || !rest.ends_with('"') || rest.ends_with("\\\""));
                self.token(What::Text, len);
            }
            '\'' => {
                let mut chars = rest[1..].chars();
                let first = chars.next();
                let is_char = first == Some('\\') || chars.next() == Some('\'');
                let len = if is_char { quoted(rest, '\'') } else { 1 };
                self.token(if is_char { What::Text } else { What::Sign('\'') }, len);
            }
            '`' => {
                self.token(What::Sign('`'), 1);
                self.out.inside.push(Frame::Template);
            }
            '(' | '[' | '{' => {
                let at = self.token(What::Sign(c), 1);
                self.out.inside.push(Frame::Bracket(c, at.start));
            }
            ')' | ']' | '}' => {
                self.out.inside.pop();
                self.token(What::Sign(c), 1);
            }
            '<' if is_style(rest) && self.is_value_next() => self.style(),
            '<' if self.is_value_next() && starts_tag(rest) => self.open_tag(),
            c if c.is_ascii_digit() => {
                let len = rest.find(|c: char| !is_in_word(c) && c != '.').unwrap_or(rest.len());
                // `0..3` is two of them.
                let len = rest[..len].find("..").unwrap_or(len);
                self.token(What::Number, len);
            }
            c if is_in_word(c) => {
                let len = self.while_in(is_in_word);
                self.token(What::Word, len);
            }
            c => {
                self.token(What::Sign(c), c.len_utf8());
            }
        }
    }

    /// Whether a value comes here, and not an operator.
    fn is_value_next(&self) -> bool {
        let mut before = self.out.tokens.iter().rev().filter(|t| t.what != What::Comment);
        let Some(last) = before.next() else { return true };
        match last.what {
            What::Word => BEFORE_VALUE.contains(&&self.text[last.at.clone()]),
            What::Sign(':') => !before
                .next()
                .is_some_and(|t| t.what == What::Sign(':') && t.at.end == last.at.start),
            What::Sign('>') => {
                // A tag's end, or that of `|a| a > b`, where an element can be too; but not that of `Vec<String>`.
                true
            }
            What::Number | What::Text | What::Sign(')' | ']') => false,
            // An end of a template is a value, and its start is followed by what's in it.
            What::Sign('`') => false,
            _ => true,
        }
    }

    /// `<style>…</style>`.
    fn style(&mut self) {
        self.token(What::Sign('<'), 1);
        self.token(What::Tag, "style".len());
        let len = self.through(0, ">");
        self.at += len - 1;
        self.token(What::Sign('>'), 1);
        let rest = self.rest();
        let len = rest.find("</style>");
        self.out.open = len.is_none();
        self.token(What::Css, len.unwrap_or(rest.len()));
        if len.is_some() {
            self.at += 2;
            self.token(What::Close, "style".len());
            self.token(What::Sign('>'), 1);
        }
    }

    /// From the `<` of a tag.
    fn open_tag(&mut self) {
        self.token(What::Sign('<'), 1);
        if self.rest().starts_with('/') {
            return self.close_tag();
        }
        let len = self.while_in(is_in_name);
        let name = self.token(What::Tag, len);
        self.out.inside.push(Frame::Tag(name, vec![]));
    }

    /// From the `/` of `</Boat>`. It closes the innermost one of that name, and what in that isn't closed.
    fn close_tag(&mut self) {
        self.at += 1;
        let len = self.while_in(is_in_name);
        let at = self.at..self.at + len;
        let is_this = |f: &Frame| matches!(f, Frame::Element(name) if self.text[name.clone()] == self.text[at.clone()]);
        // A block's braces stay, which are what it's in.
        let from = self
            .out
            .inside
            .iter()
            .rposition(|f| matches!(f, Frame::Bracket(..)))
            .map_or(0, |i| i + 1);
        let found = self.out.inside[from..].iter().rposition(is_this).map(|i| from + i);
        if let Some(i) = found
            && (at.end < self.text.len())
        {
            if let Frame::Element(name) = &self.out.inside[i] {
                self.out.pairs.push((name.clone(), at.clone()));
            }
            self.out.inside.truncate(i);
        }
        self.token(What::Close, len);
        if self.rest().starts_with('>') {
            self.token(What::Sign('>'), 1);
        }
    }

    /// In a tag, after its name.
    fn tag(&mut self) {
        self.space();
        let rest = self.rest();
        let Some(c) = rest.chars().next() else { return };
        let Some(Frame::Tag(name, attributes)) = self.out.inside.last_mut() else {
            unreachable!("it's in a tag")
        };
        match c {
            '>' => {
                let name = name.clone();
                self.out.inside.pop();
                self.token(What::Sign('>'), 1);
                if !VOID.contains(&&self.text[name.clone()]) {
                    self.out.inside.push(Frame::Element(name));
                }
            }
            '/' if rest.starts_with("/>") => {
                self.out.inside.pop();
                self.token(What::Sign('/'), 1);
                self.token(What::Sign('>'), 1);
            }
            '/' if rest.starts_with("//") => {
                let len = rest.find('\n').unwrap_or(rest.len());
                self.out.open = len == rest.len();
                self.token(What::Comment, len);
            }
            '/' if rest.starts_with("/*") => {
                let len = self.through(2, "*/");
                self.token(What::Comment, len);
            }
            '<' => {
                // The one before is still being written.
                self.out.inside.pop();
                match starts_tag(rest) {
                    true => self.open_tag(),
                    false => {
                        self.token(What::Sign('<'), 1);
                    }
                }
            }
            '{' => {
                let at = self.token(What::Sign('{'), 1);
                self.out.inside.push(Frame::Bracket('{', at.start));
            }
            '"' | '\'' if self.text[..self.at].ends_with('=') => {
                self.token(What::Sign(c), 1);
                let rest = self.rest();
                let len = rest.find(c);
                self.out.open = len.is_none();
                self.token(What::Given, len.unwrap_or(rest.len()));
                if len.is_some() {
                    self.token(What::Sign(c), 1);
                }
            }
            c if is_in_name(c) => {
                let len = rest.find(|c| !is_in_name(c)).unwrap_or(rest.len());
                attributes.push(self.at..self.at + len);
                self.token(What::Attribute, len);
            }
            c => {
                self.token(What::Sign(c), c.len_utf8());
            }
        }
    }

    /// Between tags.
    fn element(&mut self) {
        let rest = self.rest();
        let len = rest.find(['<', '{', '\n']).unwrap_or(rest.len());
        if !rest[..len].trim().is_empty() {
            self.token(What::Said, len);
            return;
        }
        self.at += len;
        let rest = self.rest();
        if rest.starts_with('\n') {
            self.at += 1;
            return self.start_over();
        }
        if rest.starts_with("<!--") {
            let len = self.through(4, "-->");
            self.token(What::Comment, len);
        } else if is_style(rest) {
            self.style();
        } else if starts_tag(rest) {
            self.open_tag();
        } else if rest.starts_with('{') {
            let at = self.token(What::Sign('{'), 1);
            self.out.inside.push(Frame::Bracket('{', at.start));
        } else if !rest.is_empty() {
            self.token(What::Said, 1);
        }
    }

    /// In a template's text.
    fn template(&mut self) {
        let rest = self.rest();
        let mut end = 0;
        while end < rest.len() {
            let here = &rest[end..];
            if here.starts_with('`') || here.starts_with("${") {
                break;
            }
            let c = here.chars().next().unwrap_or_default();
            end += c.len_utf8();
            if c == '\\' {
                end += rest[end..].chars().next().map_or(0, char::len_utf8);
            }
        }
        if end > 0 {
            self.out.open = end == rest.len();
            self.token(What::Text, end);
        }
        let rest = self.rest();
        if rest.starts_with('`') {
            self.out.inside.pop();
            self.token(What::Sign('`'), 1);
        } else if rest.starts_with("${") {
            self.at += 1;
            let at = self.token(What::Sign('{'), 1);
            self.out.inside.push(Frame::Bracket('{', at.start));
        }
    }
}

/// Whether the `<` here starts a tag: one being written too, which has no name yet.
fn starts_tag(rest: &str) -> bool {
    let Some(rest) = rest.strip_prefix('<') else {
        return false;
    };
    let next = rest.chars().next();
    next.is_none_or(|c| c.is_ascii_alphabetic() || matches!(c, '>' | '/'))
}
