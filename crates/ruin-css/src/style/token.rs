//! A CSS tokenizer: the subset of CSS Syntax Level 3 that Ruin's grammar needs, with byte spans.

use crate::dom::Span;

mod escape;
pub use escape::{eq as name_eq, name as name_value, string as unescape};

/// A decoded word in ASCII lowercase, for comparing against keywords. Ordinary lowercase names are borrowed;
/// short unescaped uppercase names use an inline buffer. Escaped or long uppercase names are allocated.
pub enum Lower<'s> {
    Same(&'s str),
    Short([u8; 32], u8),
    Long(String),
}

/// Decode a CSS name and fold ASCII case. Unescaped lowercase or short keyword names do not allocate.
pub fn lowercase(s: &str) -> Lower<'_> {
    if let std::borrow::Cow::Owned(value) = name_value(s) {
        return Lower::Long(value.to_ascii_lowercase());
    }
    if !s.bytes().any(|b| b.is_ascii_uppercase()) {
        return Lower::Same(s);
    }
    if s.len() <= 32 {
        let mut buf = [0u8; 32];
        for (to, b) in buf.iter_mut().zip(s.bytes()) {
            *to = b.to_ascii_lowercase();
        }
        return Lower::Short(buf, s.len() as u8);
    }
    Lower::Long(s.to_ascii_lowercase())
}

impl Lower<'_> {
    pub fn as_str(&self) -> &str {
        match self {
            Lower::Same(s) => s,
            // ASCII lowercase keeps UTF-8 valid.
            Lower::Short(buf, n) => std::str::from_utf8(&buf[..*n as usize]).unwrap_or_default(),
            Lower::Long(s) => s,
        }
    }
}

impl std::ops::Deref for Lower<'_> {
    type Target = str;
    fn deref(&self) -> &str {
        self.as_str()
    }
}

impl PartialEq<str> for Lower<'_> {
    fn eq(&self, other: &str) -> bool {
        self.as_str() == other
    }
}

impl PartialEq<&str> for Lower<'_> {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}

impl std::fmt::Display for Lower<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Borrowed CSS tokens. Text payloads retain source spelling for byte-accurate diagnostics.
/// Decode names with [`name_value`], [`lowercase`] or [`name_eq`], and strings with [`unescape`].
/// Escaped punctuation belongs to its token; it must not be decoded before tokenization.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tok<'a> {
    Ident(&'a str),
    /// A name followed by `(`; the arguments are the tokens up to the matching [`Tok::RParen`].
    Function(&'a str),
    AtKeyword(&'a str),
    /// `#` and the name after it.
    Hash(&'a str),
    Str(&'a str),
    /// An unquoted `url(...)`: what's between its parentheses, without the whitespace around it. A quoted one is
    /// a [`Tok::Function`] with a [`Tok::Str`] argument.
    Url(&'a str),
    Number(f32),
    Percentage(f32),
    Dimension(f32, &'a str),
    Whitespace,
    Colon,
    Semicolon,
    Comma,
    LBrace,
    RBrace,
    LParen,
    RParen,
    LBracket,
    RBracket,
    /// Any other character, or `<!--` or `-->`, which are a NUL.
    Delim(char),
    /// A string with a line end before its closing quote.
    BadString,
}

/// `<!--` or `-->`, which a sheet may have between its rules: old pages hid theirs in an HTML comment. It's this rather than
/// two kinds of their own, as the NUL character is part of a name and so never a [`Tok::Delim`].
pub(crate) const COMMENT_MARK: Tok<'static> = Tok::Delim('\0');

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Token<'a> {
    pub tok: Tok<'a>,
    pub span: Span,
    /// Exact clamped integer for a number token with CSS integer syntax (no fraction/exponent).
    pub integer: Option<i32>,
}

/// The unquoted `url(` whose body starts at `from` (just past the parenthesis): its token and where the token
/// ends, past the `)` or with the text. `None` when the body is quoted, which is a function and a string. One with a quote,
/// a parenthesis or whitespace inside is a bad string.
fn unquoted_url(text: &str, from: usize) -> Option<(Tok<'_>, usize)> {
    let b = text.as_bytes();
    if b.get(from - 1) != Some(&b'(') {
        return None;
    }
    let body = from + b[from..].iter().take_while(|c| escape::whitespace(**c)).count();
    if matches!(b.get(body), Some(b'"' | b'\'')) {
        return None;
    }
    let mut j = body;
    while j < b.len() && !matches!(b[j], b')' | b'"' | b'\'' | b'(') && !escape::whitespace(b[j]) {
        if b[j] == b'\\' {
            if !escape::valid(b, j) {
                break;
            }
            j = escape::end(b, j);
        } else {
            j += 1;
        }
    }
    let j = j.min(b.len());
    let close = j + b[j..].iter().take_while(|c| escape::whitespace(**c)).count();
    if close == b.len() || b[close] == b')' {
        Some((Tok::Url(&text[body..j]), (close + 1).min(b.len())))
    } else {
        // Up to the `)`, or the end, so what follows tokenizes as it would after a whole url.
        let mut end = j;
        while end < b.len() && b[end] != b')' {
            end = if escape::valid(b, end) {
                escape::end(b, end)
            } else {
                end + 1
            };
        }
        Some((Tok::BadString, (end + 1).min(b.len())))
    }
}

/// How deep functions, and the parentheses and brackets in them, go: what's in deeper ones has no tokens, so the value it's
/// in isn't valid. Values and selectors are read by functions that call themselves for each.
const MAX_NESTED: u32 = 64;

/// Tokens of `text`, comments dropped, and what's in more than `MAX_NESTED` functions. Spans are relative to `text`.
pub fn tokenize(text: &str) -> Vec<Token<'_>> {
    // A guess of one token per three bytes of text saves most of the copies growing the list would make.
    let mut out = Vec::with_capacity(text.len() / 3);
    tokenize_into(text, &mut out);
    out
}

/// [`tokenize`], for a whole style sheet: what marks a file as Unicode, which many editors on Windows write at its start,
/// isn't part of its first rule.
pub(crate) fn tokenize_sheet(text: &str) -> Vec<Token<'_>> {
    let mut out = Vec::with_capacity(text.len() / 3);
    tokenize_from(text, if text.starts_with('\u{feff}') { 3 } else { 0 }, &mut out);
    out
}

/// An empty token list with `spare`'s memory, for text of any lifetime; [`spare_tokens`] gives the memory back.
pub fn reuse_tokens<'a>(spare: &mut Vec<Token<'static>>) -> Vec<Token<'a>> {
    let mut v = std::mem::take(spare);
    v.clear();
    // Collecting an empty list's iterator into one of the same layout keeps its memory.
    v.into_iter().map(|_| unreachable!("the list is empty")).collect()
}

/// A token list's memory, emptied, for [`reuse_tokens`].
pub fn spare_tokens(mut v: Vec<Token<'_>>) -> Vec<Token<'static>> {
    v.clear();
    v.into_iter().map(|_| unreachable!("the list is empty")).collect()
}

/// [`tokenize`], appending to `out`.
pub fn tokenize_into<'a>(text: &'a str, out: &mut Vec<Token<'a>>) {
    tokenize_from(text, 0, out);
}

/// [`tokenize_into`], of `text` from byte `i`.
fn tokenize_from<'a>(text: &'a str, mut i: usize, out: &mut Vec<Token<'a>>) {
    let b = text.as_bytes();
    let mut open = 0u32;
    while i < b.len() {
        let start = i;
        let c = b[i];
        let mut integer = None;
        let tok = match c {
            b'/' if b.get(i + 1) == Some(&b'*') => {
                i = text[i + 2..].find("*/").map_or(b.len(), |e| i + 2 + e + 2);
                continue;
            }
            c if escape::whitespace(c) => {
                while i < b.len() && escape::whitespace(b[i]) {
                    i += 1;
                }
                Tok::Whitespace
            }
            b'"' | b'\'' => {
                let body = i + 1;
                let mut j = body;
                while j < b.len() && b[j] != c && !matches!(b[j], b'\n' | b'\r' | b'\x0c') {
                    j = if b[j] == b'\\' { escape::end(b, j) } else { j + 1 };
                }
                let j = j.min(b.len());
                // The end of the text closes it too.
                if j == b.len() || b[j] == c {
                    i = (j + 1).min(b.len());
                    Tok::Str(&text[body..j])
                } else {
                    i = j;
                    Tok::BadString
                }
            }
            b'#' if b.get(i + 1).is_some_and(|&n| is_name(n)) || escape::valid(b, i + 1) => {
                i = name_end(b, i + 1);
                Tok::Hash(&text[start + 1..i])
            }
            b'<' if b[i..].starts_with(b"<!--") => {
                i += 4;
                COMMENT_MARK
            }
            b'-' if b[i..].starts_with(b"-->") => {
                i += 3;
                COMMENT_MARK
            }
            b'@' if starts_ident(&b[i + 1..]) => {
                i = name_end(b, i + 1);
                Tok::AtKeyword(&text[start + 1..i])
            }
            _ if starts_number(&b[i..]) => {
                i = number_end(b, i);
                let raw = &text[start..i];
                let (value, exact) = number(raw);
                if b.get(i) == Some(&b'%') {
                    i += 1;
                    Tok::Percentage(value)
                } else if starts_ident(&b[i..]) {
                    let u = i;
                    i = name_end(b, i);
                    Tok::Dimension(value, &text[u..i])
                } else {
                    integer = exact;
                    Tok::Number(value)
                }
            }
            _ if starts_ident(&b[i..]) => {
                i = name_end(b, i);
                let url = b.get(i) == Some(&b'(') && name_eq(&text[start..i], "url");
                if url && let Some((tok, end)) = unquoted_url(text, i + 1) {
                    i = end;
                    tok
                } else if b.get(i) == Some(&b'(') {
                    i += 1;
                    Tok::Function(&text[start..i - 1])
                } else {
                    Tok::Ident(&text[start..i])
                }
            }
            _ => {
                let ch = if c.is_ascii() {
                    c as char
                } else {
                    text[i..].chars().next().unwrap()
                };
                i += ch.len_utf8();
                match ch {
                    ':' => Tok::Colon,
                    ';' => Tok::Semicolon,
                    ',' => Tok::Comma,
                    '{' => Tok::LBrace,
                    '}' => Tok::RBrace,
                    '(' => Tok::LParen,
                    ')' => Tok::RParen,
                    '[' => Tok::LBracket,
                    ']' => Tok::RBracket,
                    c => Tok::Delim(c),
                }
            }
        };
        match tok {
            // One that's never closed ends with its block.
            Tok::LBrace | Tok::RBrace => open = 0,
            // Outside a function they're a query's, which is read in a loop.
            Tok::LParen | Tok::LBracket | Tok::RParen | Tok::RBracket if open == 0 => {}
            Tok::Function(_) | Tok::LParen | Tok::LBracket => {
                open += 1;
                if open > MAX_NESTED {
                    continue;
                }
            }
            Tok::RParen | Tok::RBracket => {
                open -= 1;
                if open >= MAX_NESTED {
                    continue;
                }
            }
            _ if open > MAX_NESTED => continue,
            _ => {}
        }
        out.push(Token {
            integer,
            tok,
            span: Span::new(start, i),
        });
    }
}

/// A number's value, and its exact clamped integer when it has CSS integer syntax (no fraction or exponent).
/// Integers of up to seven digits are exact in `f32` and skip the general float parser.
fn number(raw: &str) -> (f32, Option<i32>) {
    let negative = raw.starts_with('-');
    let digits = raw.trim_start_matches(['+', '-']);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return (raw.parse().unwrap_or(0.0), None);
    }
    let limit = if negative { i32::MAX as u64 + 1 } else { i32::MAX as u64 };
    let value = digits.bytes().fold(0u64, |n, b| {
        n.saturating_mul(10).saturating_add(u64::from(b - b'0')).min(limit)
    });
    let integer = if negative {
        (-(value as i64)) as i32
    } else {
        value as i32
    };
    let float = if digits.len() <= 7 {
        // Below 2^24, so the conversion is exact, and negation keeps `-0` negative as the parser does.
        let magnitude = value as f32;
        if negative { -magnitude } else { magnitude }
    } else {
        raw.parse().unwrap_or(0.0)
    };
    (float, Some(integer))
}

fn is_name(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'-' || c == b'_' || c == 0 || c >= 0x80
}

fn starts_ident(b: &[u8]) -> bool {
    let start = |c: u8| c.is_ascii_alphabetic() || c == b'_' || c == 0 || c >= 0x80;
    match b {
        [b'-', rest @ ..] => rest.first().is_some_and(|&c| start(c) || c == b'-') || escape::valid(rest, 0),
        [c, ..] => start(*c) || escape::valid(b, 0),
        [] => false,
    }
}

/// Whether a source spelling is a complete CSS identifier (hash tokens can also start with digits).
pub fn is_ident(raw: &str) -> bool {
    starts_ident(raw.as_bytes()) && name_end(raw.as_bytes(), 0) == raw.len()
}

fn name_end(b: &[u8], mut i: usize) -> usize {
    while i < b.len() {
        if is_name(b[i]) {
            i += 1;
        } else if escape::valid(b, i) {
            i = escape::end(b, i);
        } else {
            break;
        }
    }
    i
}

fn starts_number(b: &[u8]) -> bool {
    let b = match b {
        [b'+' | b'-', rest @ ..] => rest,
        _ => b,
    };
    match b {
        [c, ..] if c.is_ascii_digit() => true,
        [b'.', c, ..] => c.is_ascii_digit(),
        _ => false,
    }
}

fn number_end(b: &[u8], mut i: usize) -> usize {
    if matches!(b[i], b'+' | b'-') {
        i += 1;
    }
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    if i + 1 < b.len() && b[i] == b'.' && b[i + 1].is_ascii_digit() {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && matches!(b[j], b'+' | b'-') {
            j += 1;
        }
        if j < b.len() && b[j].is_ascii_digit() {
            i = j;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
        }
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toks(s: &str) -> Vec<Tok<'_>> {
        tokenize(s).into_iter().map(|t| t.tok).collect()
    }

    #[test]
    fn functions_nest_so_deep_and_no_deeper() {
        let deep = |n: usize| format!("{}1px{}", "calc(".repeat(n), ")".repeat(n));
        assert_eq!(toks(&deep(64)).len(), 129);
        // The 65th has nothing in it, and isn't there itself.
        assert_eq!(toks(&deep(65)).len(), 128);
        assert_eq!(toks(&deep(100_000)).len(), 128);
        let parens = |n: usize| format!("calc({}1px{})", "(".repeat(n), ")".repeat(n));
        assert_eq!(toks(&parens(1000)).len(), 128);
        // A query's parentheses aren't limited, and what follows a block that left some open is read.
        assert_eq!(toks(&"(".repeat(1000)).len(), 1000);
        let after = toks(&format!("{}}}a", "calc(".repeat(1000))).len();
        assert_eq!(after, 66);
    }

    #[test]
    fn tokenizes_a_rule() {
        assert_eq!(
            toks("a.b > #c{margin:-1.5em 10%/*x*/;--x:rgb(1 2 3)}"),
            [
                Tok::Ident("a"),
                Tok::Delim('.'),
                Tok::Ident("b"),
                Tok::Whitespace,
                Tok::Delim('>'),
                Tok::Whitespace,
                Tok::Hash("c"),
                Tok::LBrace,
                Tok::Ident("margin"),
                Tok::Colon,
                Tok::Dimension(-1.5, "em"),
                Tok::Whitespace,
                Tok::Percentage(10.0),
                Tok::Semicolon,
                Tok::Ident("--x"),
                Tok::Colon,
                Tok::Function("rgb"),
                Tok::Number(1.0),
                Tok::Whitespace,
                Tok::Number(2.0),
                Tok::Whitespace,
                Tok::Number(3.0),
                Tok::RParen,
                Tok::RBrace,
            ]
        );
    }

    #[test]
    fn short_integers_read_as_the_float_parser_reads_them() {
        for raw in [
            "0",
            "-0",
            "+0",
            "7",
            "-12",
            "007",
            "1234567",
            "-1234567",
            "9999999",
            "12345678",
            "16777217",
            "99999999999",
            "-2147483649",
        ] {
            let (value, integer) = number(raw);
            assert_eq!(value.to_bits(), raw.parse::<f32>().unwrap().to_bits(), "{raw}");
            let clamped = raw.parse::<i64>().unwrap().clamp(i32::MIN.into(), i32::MAX.into());
            assert_eq!(integer, Some(clamped as i32), "{raw}");
        }
        assert_eq!(number("1.5"), (1.5, None));
        assert_eq!(number("-2e3"), (-2000.0, None));
        assert_eq!(
            tokenize("3 3px 3%").iter().map(|t| t.integer).collect::<Vec<_>>(),
            [Some(3), None, None, None, None]
        );
    }

    #[test]
    fn numbers_and_strings() {
        assert_eq!(
            toks(".5px 1e2 +3"),
            [
                Tok::Dimension(0.5, "px"),
                Tok::Whitespace,
                Tok::Number(100.0),
                Tok::Whitespace,
                Tok::Number(3.0)
            ]
        );
        assert_eq!(
            toks("'a b' \"c\n"),
            [Tok::Str("a b"), Tok::Whitespace, Tok::BadString, Tok::Whitespace]
        );
        assert_eq!(toks("'a b' \"c"), [Tok::Str("a b"), Tok::Whitespace, Tok::Str("c")]);
        assert_eq!(toks("url( a/b.png )"), [Tok::Url("a/b.png")]);
        assert_eq!(
            toks("URL(#x) red"),
            [Tok::Url("#x"), Tok::Whitespace, Tok::Ident("red")]
        );
        assert_eq!(
            toks("url(\"a b.png\")"),
            [Tok::Function("url"), Tok::Str("a b.png"), Tok::RParen]
        );
        assert_eq!(
            toks("url(a b) red"),
            [Tok::BadString, Tok::Whitespace, Tok::Ident("red")]
        );
        assert_eq!(
            toks("url(a b\\) c) red"),
            [Tok::BadString, Tok::Whitespace, Tok::Ident("red")]
        );
        assert_eq!(toks("url(a"), [Tok::Url("a")]);
        assert_eq!(toks("url( a "), [Tok::Url("a")]);
        assert_eq!(toks("<!---->"), [COMMENT_MARK, COMMENT_MARK]);
        assert_eq!(
            toks("<!--a--> <!-"),
            [
                COMMENT_MARK,
                Tok::Ident("a--"),
                Tok::Delim('>'),
                Tok::Whitespace,
                Tok::Delim('<'),
                Tok::Delim('!'),
                Tok::Delim('-')
            ]
        );
        assert_eq!(toks("url()"), [Tok::Url("")]);
        assert_eq!(
            toks("-x @media"),
            [Tok::Ident("-x"), Tok::Whitespace, Tok::AtKeyword("media")]
        );
    }
}
