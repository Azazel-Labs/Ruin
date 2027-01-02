//! Code: what's in brackets and between them, a statement at a time.

use super::doc::Doc;
use super::{Formatter, Gap, says_skip};
use crate::rnx::markup::{is_style, quoted};

/// What the last thing was, which says whether there's a space after it, and what a `<`, `|` or `-` there is.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Last {
    Nothing,
    /// A name or a number.
    Word,
    /// `return`, `in`: a value comes next.
    Keyword,
    Text,
    /// `'outer`
    Label,
    /// `)` or `]`
    Close,
    /// `}`
    Block,
    /// Between two values.
    Operator,
    /// `-` and `!` before one, and `..` too.
    Prefix,
    Comma,
    Semicolon,
    Colon,
    Dot,
    /// `::`
    Path,
    Question,
    /// The `!` of `format!`, and a `#`.
    Mark,
    /// `|a, b|`
    Params,
    /// `<Vec>` in `collect::<Vec>`
    Generic,
    Element,
    Style,
    Comment,
}

/// What a bracket is for.
#[derive(Clone, Copy, PartialEq)]
enum Of {
    /// `(…)`
    Call,
    /// `[…]`
    List,
    /// `#{ … }`, and the props of a component.
    Object,
    /// `use parts::{…}`
    Names,
    /// `{ … }` with statements.
    Block,
}

/// A statement, or one of a list.
struct Item {
    /// What's before it.
    gap: Gap,
    doc: Doc,
    last: Last,
    /// Nothing can be after it on its line.
    ends_line: bool,
}

/// A statement while it's read.
#[derive(Default)]
struct Statement {
    docs: Vec<Doc>,
    /// Where the lines start that are further in than its first.
    further: Option<usize>,
    /// Where it has an `if`, `match` or loop whose block is to come, and the lines of that which are further in.
    head: Option<usize>,
    head_further: Option<usize>,
    /// The blocks of an `if` and its `else`s, which are on one line or on several together.
    chain: Option<Chain>,
}

struct Chain {
    start: usize,
    /// How many elements there were before it.
    elements: usize,
    broken: bool,
}

/// Where a value comes next.
const KEYWORDS: [&str; 20] = [
    "return", "else", "in", "if", "while", "match", "break", "yield", "for", "loop", "let", "is", "not", "as", "async",
    "move", "select", "mut", "const", "continue",
];
/// What a statement goes on with on its next line, after a value.
const GOES_ON: [&str; 6] = ["as", "is", "not", "in", "else", "if"];
/// The same that's no word, and that no other statement can start with.
const GOES_ON_WITH: [&str; 7] = [".", "&&", "+", "/", "=", ";", ","];
const OPERATORS: [&str; 24] = [
    "<<=", ">>=", "..=", "...", "&&", "||", "==", "!=", "<=", ">=", "+=", "-=", "*=", "/=", "%=", "^=", "&=", "|=",
    "=>", "->", "<<", ">>", "..", "::",
];

impl Last {
    fn is_value(self) -> bool {
        use Last::*;
        matches!(self, Word | Text | Label | Close | Question | Generic)
    }

    /// An element can start here, and a `|` is a closure's.
    fn wants_value(self) -> bool {
        use Last::*;
        !self.is_value() && !matches!(self, Path | Element | Style)
    }

    /// Whether there's a space between it and `next`, which is at the start of `text`. `written` is whether there is now.
    fn space(self, next: Last, text: &str, written: bool) -> bool {
        use Last::*;
        match (self, next) {
            (Nothing, _) | (_, Generic) => false,
            (_, Comment) | (Comment, _) => true,
            (Prefix, _) if text.starts_with('{') => true,
            (Dot | Path | Prefix | Mark, _) => false,
            (_, Comma | Semicolon | Colon | Question) => false,
            (_, Dot | Path) => !(self.is_value() || self == Block),
            (_, Prefix) if text.starts_with("..") => !self.is_value(),
            (Word | Text, Text) | (Text, Word) => written,
            (Word, Mark) if text.starts_with('!') => false,
            _ if text.starts_with('(') => !matches!(self, Word | Close | Generic | Question),
            _ if text.starts_with('[') => !self.is_value(),
            _ => true,
        }
    }
}

impl Formatter<'_> {
    pub(super) fn file(&mut self) -> Doc {
        let (items, _) = self.items(None, false);
        let mut all = vec![];
        for (i, item) in items.into_iter().enumerate() {
            if i > 0 {
                all.push(if item.gap.lines > 1 { Doc::Blank } else { Doc::Hard });
            }
            all.push(item.doc);
        }
        Doc::All(all)
    }

    /// The code of a `{code}` among markup, from its `{` and with its `}`.
    pub(super) fn hole(&mut self) -> Doc {
        self.take(1);
        let first = self.peek_gap();
        let (items, end) = self.items(Some('}'), false);
        self.take(1);
        let broken = first.lines > 0 || is_broken(&items, end, false);
        let inside = between(items, &Doc::text(" "), false);
        let doc = if broken {
            Doc::All(vec![Doc::All(vec![Doc::Hard, inside]).indent(), Doc::Hard])
        } else {
            inside
        };
        Doc::All(vec![Doc::text("{"), doc, Doc::text("}")])
    }

    fn peek_gap(&mut self) -> Gap {
        let at = self.at;
        let gap = self.gap();
        self.at = at;
        gap
    }

    /// The statements, or the values of a list, up to `close`, and the space before that. With `types`, a `:` says what type
    /// something is.
    fn items(&mut self, close: Option<char>, types: bool) -> (Vec<Item>, Gap) {
        let mut items: Vec<Item> = vec![];
        let mut skip = false;
        loop {
            let gap = self.gap();
            if self.peek().is_none() || self.peek() == close {
                return (items, gap);
            }
            let (at, elements) = (self.at, self.elements);
            let mut item = self.item(close, types, gap);
            if skip {
                item.doc = Doc::raw(self.text[at..self.at].trim_end());
            }
            skip = item.last == Last::Comment && elements == self.elements && says_skip(&self.text[at..self.at]);
            if self.at == at {
                // It can't be read. The file is compared with what it was, and stays.
                item.doc = Doc::raw(self.rest());
                self.at = self.text.len();
            }
            items.push(item);
        }
    }

    fn item(&mut self, close: Option<char>, types: bool, before: Gap) -> Item {
        let mut s = Statement::default();
        let mut last = Last::Nothing;
        // What the last is when that's not a comment.
        let mut value = Last::Nothing;
        let mut is_type = false;
        let mut ends_line = false;
        loop {
            let start = self.at;
            let gap = if last == Last::Nothing {
                Gap::default()
            } else {
                self.gap()
            };
            let rest = self.rest();
            if rest.is_empty()
                || self.peek() == close
                || (last != Last::Nothing && !self.goes_on(last, value, gap, is_type))
            {
                self.at = start;
                break;
            }
            let word = word(rest);
            if last == Last::Nothing && word == "type" && close.is_none() {
                is_type = true;
            }
            let is_comment = rest.starts_with("//") || rest.starts_with("/*");
            if value == Last::Block && word != "else" && !is_comment {
                s.end_chain(self.elements);
            }
            let opens_block = rest.starts_with('{') && !types && !is_type && !matches!(value, Last::Path | Last::Mark);
            // Where the space goes, as what it is isn't known before it's read.
            let mut new_line = true;
            let line = if ends_line { gap.lines.max(1) } else { gap.lines };
            if opens_block && s.head_further.is_some() {
                s.end_head();
                s.docs.push(Doc::Hard);
            } else if line > 0 && (ends_line || !(opens_block || word == "else")) {
                s.go_on();
                s.docs.push(Doc::Hard);
            } else {
                new_line = false;
                s.docs.push(Doc::text(""));
            }
            ends_line = false;
            let (doc, this) = if opens_block {
                s.head = None;
                let chain = s.chain.get_or_insert(Chain {
                    start: s.docs.len(),
                    elements: self.elements,
                    broken: false,
                });
                let (doc, broken) = self.block();
                chain.broken |= broken;
                (doc, Last::Block)
            } else {
                self.token(value, types, &mut is_type)
            };
            if let Some(empty @ Doc::Text(_)) = s.docs.last_mut()
                && !new_line
                && last.space(this, rest, gap.is_there)
            {
                *empty = Doc::text(" ");
            }
            if matches!(word, "if" | "while" | "for" | "match") && this == Last::Keyword {
                s.head = Some(s.docs.len());
            }
            s.docs.push(doc);
            last = this;
            if this == Last::Comment {
                ends_line = rest.starts_with("//");
            } else {
                value = this;
            }
            if matches!(this, Last::Comma | Last::Semicolon) {
                ends_line = self.comment_after(&mut s.docs);
                if ends_line {
                    last = Last::Comment;
                }
                ends_line |= this == Last::Semicolon;
                break;
            }
        }
        s.end_chain(self.elements);
        Item {
            gap: before,
            last,
            ends_line: ends_line || last == Last::Style,
            doc: s.end(),
        }
    }

    /// A comment on the line that something ends on. Returns whether it ends that line.
    fn comment_after(&mut self, docs: &mut Vec<Doc>) -> bool {
        let start = self.at;
        let gap = self.gap();
        if gap.lines > 0 || !self.rest().starts_with("//") {
            self.at = start;
            return false;
        }
        docs.push(Doc::text(" "));
        docs.push(Doc::text(self.take_while(|c| c != '\n').trim_end()));
        true
    }

    /// Whether what's here belongs to the statement whose last thing was `last`, and `value` without the comments after that.
    fn goes_on(&self, last: Last, value: Last, gap: Gap, is_type: bool) -> bool {
        let rest = self.rest();
        let word = word(rest);
        // A comment on a line of its own before the first thing is one for itself.
        if value == Last::Nothing {
            return gap.lines == 0;
        }
        if gap.lines == 0 && last != Last::Comment {
            let is_next = value == Last::Block && !word.is_empty() && !GOES_ON.contains(&word);
            return value != Last::Style && !is_next;
        }
        let comment = rest.starts_with("//") || rest.starts_with("/*");
        match value {
            _ if word == "else" => true,
            Last::Style => false,
            Last::Block | Last::Element => {
                let after = ["?", ";", ",", "&&", "==", "!=", "=>", ":"];
                (rest.starts_with('.') && !rest.starts_with("..")) || after.iter().any(|a| rest.starts_with(a))
            }
            // One after a whole value is about what comes next, unless the value goes on there.
            _ if comment && value.is_value() && gap.lines > 0 => {
                let after = after_comments(rest);
                !after.is_empty()
                    && !after.starts_with([')', ']', '}'])
                    && GOES_ON_WITH.iter().any(|a| after.starts_with(a))
            }
            _ if comment => true,
            // `#[test]` has the function that it's for on the next line.
            _ if value.is_value() && !word.is_empty() => GOES_ON.contains(&word),
            _ if value.is_value() => !is_type || rest.starts_with(['|', '=', ';']),
            _ => true,
        }
    }

    /// `{ … }` with statements, as its lines are in the group of its chain, and whether it's on several in any case.
    fn block(&mut self) -> (Doc, bool) {
        self.bracket(Of::Block, '}', false)
    }

    /// What's from the bracket here to `close`, and whether it's on several lines in any case.
    fn bracket(&mut self, of: Of, close: char, types: bool) -> (Doc, bool) {
        let open = self.take(1);
        let first = self.peek_gap();
        let (items, end) = self.items(Some(close), types);
        self.take(close.len_utf8().min(self.rest().len()));
        let close = Doc::text(close.to_string());
        if items.is_empty() {
            return (Doc::All(vec![Doc::text(open), close]), false);
        }
        let has_space = matches!(of, Of::Object | Of::Block);
        let broken = first.lines > 0 || is_broken(&items, end, has_space);
        let is_call = of == Of::Call;
        if is_call && !broken {
            let inside = between(items, &Doc::text(" "), false);
            return (Doc::All(vec![Doc::text(open), inside, close]), false);
        }
        let edge = if broken {
            Doc::Hard
        } else if has_space {
            Doc::Line
        } else {
            Doc::Soft
        };
        let inside = between(items, &Doc::Line, of == Of::Block && broken);
        let inside = Doc::All(vec![edge.clone(), inside]).indent();
        let doc = Doc::All(vec![Doc::text(open), inside, edge, close]);
        match of {
            Of::Block => (doc, broken),
            _ if is_call => (doc.on_one_line(), broken),
            _ => (doc.group_alone(broken), broken),
        }
    }

    /// What's next, and what it is, after `last`.
    fn token(&mut self, last: Last, types: bool, is_type: &mut bool) -> (Doc, Last) {
        let rest = self.rest();
        let c = self.peek().unwrap_or_default();
        let at = self.at;
        if rest.starts_with("//") {
            return (Doc::text(self.take_while(|c| c != '\n').trim_end()), Last::Comment);
        }
        if rest.starts_with("/*") {
            self.through(2, "*/");
            return (self.comment(at), Last::Comment);
        }
        if is_style(rest) && (last.wants_value() || last == Last::Element) {
            return (self.style(), Last::Style);
        }
        let after = rest.chars().nth(1).unwrap_or_default();
        if c == '<' && last.wants_value() && !*is_type && (after.is_ascii_alphabetic() || after == '>') {
            return (self.element(), Last::Element);
        }
        match c {
            '"' => (Doc::raw(self.take(quoted(rest, '"'))), Last::Text),
            '`' => (self.template(), Last::Text),
            '\'' => {
                let second = rest[1..].chars().next();
                if second == Some('\\') || rest[1..].chars().nth(1) == Some('\'') {
                    return (Doc::text(self.take(quoted(rest, '\''))), Last::Text);
                }
                self.take(1);
                self.take_while(is_in_word);
                (Doc::text(&self.text[at..self.at]), Last::Label)
            }
            '(' => (
                self.bracket(Of::Call, ')', types || *is_type || self.is_signature(at))
                    .0,
                Last::Close,
            ),
            '[' => (self.bracket(Of::List, ']', false).0, Last::Close),
            '{' if last == Last::Path => (self.bracket(Of::Names, '}', false).0, Last::Block),
            '{' => (self.bracket(Of::Object, '}', types || *is_type).0, Last::Block),
            '|' if last.wants_value() && last != Last::Block && !*is_type => (self.params(), Last::Params),
            _ if c.is_numeric() => (self.number(last), Last::Word),
            _ if is_in_word(c) => {
                let word = self.take_while(is_in_word);
                let is_keyword = KEYWORDS.contains(&word) && !matches!(last, Last::Dot | Last::Path);
                (Doc::text(word), if is_keyword { Last::Keyword } else { Last::Word })
            }
            '<' if last == Last::Path => {
                let mut depth = 0;
                let text = self.take_while(|c| {
                    depth += i32::from(c == '<');
                    depth > 0 && {
                        depth -= i32::from(c == '>');
                        true
                    }
                });
                (Doc::raw(text), Last::Generic)
            }
            _ => self.operator(last, types, is_type),
        }
    }

    fn operator(&mut self, last: Last, types: bool, is_type: &mut bool) -> (Doc, Last) {
        let rest = self.rest();
        let long = OPERATORS.iter().find(|o| rest.starts_with(**o));
        let len = match long {
            Some(o) if !*is_type => o.len(),
            _ => self.peek().map_or(0, char::len_utf8),
        };
        let text = self.take(len);
        let this = match text {
            "," => {
                *is_type &= !types;
                Last::Comma
            }
            ";" => Last::Semicolon,
            ":" => {
                *is_type |= types;
                Last::Colon
            }
            "." => Last::Dot,
            "::" => Last::Path,
            "?" => Last::Question,
            "#" | "$" => Last::Mark,
            ".." | "..=" | "..." => Last::Prefix,
            // `Vec<String>`
            "<" | ">" if *is_type => {
                let this = if text == "<" { Last::Dot } else { Last::Generic };
                return (Doc::text(text), this);
            }
            "!" if last == Last::Word => Last::Mark,
            "-" | "!" | "*" | "&" if last.wants_value() && last != Last::Block => Last::Prefix,
            _ => {
                *is_type &= !(types && text == "=");
                Last::Operator
            }
        };
        (Doc::text(text), this)
    }

    /// `|a, b|`
    fn params(&mut self) -> Doc {
        if self.rest().starts_with("||") {
            return Doc::text(self.take(2));
        }
        let at = self.at;
        self.take(1);
        let (items, _) = self.items(Some('|'), false);
        self.take(1.min(self.rest().len()));
        let text = &self.text[at..self.at];
        if text.contains("//") || text.contains("/*") {
            return Doc::raw(text);
        }
        let inside = between(items, &Doc::text(" "), false);
        Doc::All(vec![Doc::text("|"), inside, Doc::text("|")])
    }

    fn number(&mut self, last: Last) -> Doc {
        let at = self.at;
        self.take_while(is_in_word);
        // `1.5`, and neither `pair.0.1` nor `1.max(2)` nor `0..3`.
        let fraction = self.rest().strip_prefix('.');
        if last != Last::Dot && fraction.is_some_and(|f| f.starts_with(|c: char| c.is_ascii_digit())) {
            self.take(1);
            self.take_while(is_in_word);
        }
        let hex = self.text[at..].starts_with("0x");
        if !hex && self.text[at..self.at].ends_with(['e', 'E']) && self.rest().starts_with(['-', '+']) {
            self.take(1);
            self.take_while(is_in_word);
        }
        Doc::text(&self.text[at..self.at])
    }

    /// `` `a ${template}` ``, which stays as it is.
    fn template(&mut self) -> Doc {
        let at = self.at;
        self.take(1);
        while let Some(c) = self.peek() {
            if c == '\\' {
                self.take(1 + self.rest()[1..].chars().next().map_or(0, char::len_utf8));
            } else if self.rest().starts_with("${") {
                self.take(1);
                self.hole();
            } else {
                self.take(c.len_utf8());
                if c == '`' {
                    break;
                }
            }
        }
        Doc::raw(&self.text[at..self.at])
    }

    /// Whether the `(` at `at` is after `fn name`.
    fn is_signature(&self, at: usize) -> bool {
        let before = self.text[..at].trim_end();
        let name = before.trim_end_matches(is_in_word);
        name.len() < before.len() && name.trim_end().ends_with("fn") && name.ends_with(char::is_whitespace)
    }
}

impl Statement {
    /// The next thing is on a line of its own, further in than the first.
    fn go_on(&mut self) {
        let here = self.docs.len();
        if self.head.is_some() {
            self.head_further.get_or_insert(here);
        } else if self.chain.is_none() {
            // An `else` is as far in as its `if`.
            self.further.get_or_insert(here);
        }
    }

    /// The block comes after the `if` or loop, whose own lines are further in than that is.
    fn end_head(&mut self) {
        self.head = None;
        if let Some(from) = self.head_further.take() {
            let lines = Doc::All(self.docs.split_off(from));
            self.docs.push(lines.indent());
        }
    }

    fn end_chain(&mut self, elements: usize) {
        let Some(chain) = self.chain.take() else { return };
        let doc = Doc::All(self.docs.split_off(chain.start));
        // Code alone is on one line when its author has it there and it has room.
        self.docs.push(if elements > chain.elements {
            doc.group_as(chain.broken)
        } else {
            doc.group_alone(chain.broken)
        });
    }

    fn end(mut self) -> Doc {
        self.end_head();
        if let Some(from) = self.further {
            let lines = Doc::All(self.docs.split_off(from));
            self.docs.push(lines.indent());
        }
        Doc::All(self.docs)
    }
}

/// Whether `items` are on several lines: their author has one of them on a line of its own, or the bracket after them when
/// that's `loose`.
fn is_broken(items: &[Item], end: Gap, loose: bool) -> bool {
    let comment = items.last().is_some_and(|i| i.ends_line && i.last == Last::Comment);
    comment || (loose && end.lines > 0) || items.iter().skip(1).any(|i| i.gap.lines > 0)
}

/// `items` with `separator` between those that are on one line. Of `statements`, each has its own.
fn between(items: Vec<Item>, separator: &Doc, statements: bool) -> Doc {
    let mut all = vec![];
    let mut ends_line = false;
    for (i, item) in items.into_iter().enumerate() {
        if i > 0 {
            all.push(match item.gap.lines {
                0 if statements && ends_line => Doc::Hard,
                0 => separator.clone(),
                1 => Doc::Hard,
                _ => Doc::Blank,
            });
        }
        ends_line = item.ends_line;
        all.push(item.doc);
    }
    Doc::All(all)
}

/// What's in `text` after the comments it starts with.
fn after_comments(mut text: &str) -> &str {
    loop {
        text = text.trim_start();
        let end = if text.starts_with("//") {
            "\n"
        } else if text.starts_with("/*") {
            "*/"
        } else {
            return text;
        };
        text = text.find(end).map_or("", |i| &text[i + end.len()..]);
    }
}

fn is_in_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn word(text: &str) -> &str {
    &text[..text.find(|c| !is_in_word(c)).unwrap_or(text.len())]
}
