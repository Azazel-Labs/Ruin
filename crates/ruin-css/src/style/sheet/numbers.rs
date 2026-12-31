//! Declarations whose numbers a program changes every frame, `width: 40%` to `width: 41%`: read once, and given
//! numbers from then on. An element's `style` attribute still says what they are, but nobody reads it again.

use super::inline::{overlap, property_name};
use super::{InlineScratch, components, parse_inline_into};
use crate::dom::{SourceId, Span};
use crate::style::props::{self, Decl};
use crate::style::sheet::Declaration;
use crate::style::token::{Tok, Token, tokenize};
use std::fmt::Write as _;
use std::ops::Range;

/// The most numbers one value has places for.
pub const MOST_NUMBERS: usize = 8;
/// The most tokens it's made of.
const MOST_TOKENS: usize = 32;

/// A property's value with places for numbers, `translate(_px, _px)`, taken apart into tokens.
#[derive(Clone, Debug)]
pub struct NumberValue {
    property: String,
    /// What's written around the numbers: one more than there are numbers.
    around: Vec<String>,
    /// `around` with a `1` in each place, which the tokens' names are ranges of.
    text: String,
    tokens: Vec<Piece>,
    container_units: bool,
}

#[derive(Clone, Debug)]
enum Piece {
    /// A token without a name: punctuation, or a number that stays.
    Plain(Tok<'static>, Option<i32>),
    Named(Name, Range<usize>),
    /// A number that stays, and its unit.
    Dimension(f32, Range<usize>),
    /// The next of the numbers.
    Number,
    Percentage,
    Length(Range<usize>),
}

#[derive(Clone, Copy, Debug)]
enum Name {
    Ident,
    Function,
    Hash,
    Str,
    Url,
}

impl NumberValue {
    /// `property`'s value with a number between each two of `around`. `None` when it takes more than putting numbers in
    /// to know what it means: with a `var()`, say, or when a number is a part of a name (`col-1`).
    pub fn new(property: &str, around: Vec<String>) -> Option<NumberValue> {
        let property = property_name(property);
        let numbers = around.len().checked_sub(1)?;
        // A custom property's value is its text, and a transition's may have something to report.
        if numbers == 0 || numbers > MOST_NUMBERS || property.starts_with("--") || property.contains("transition") {
            return None;
        }
        let mut text = around[0].trim_start().to_owned();
        let mut places = Vec::new();
        for part in &around[1..] {
            places.push(text.len());
            text.push('1');
            text += part;
        }
        text.truncate(text.trim_end().len());
        let toks = tokenize(&text);
        if toks.len() > MOST_TOKENS || components::value(&toks)? {
            return None;
        }
        let mut places = places.into_iter().peekable();
        let mut tokens = Vec::with_capacity(toks.len());
        for t in &toks {
            let (start, end) = (t.span.start as usize, t.span.end as usize);
            let unit = |u: &str| end - u.len()..end;
            if places.next_if_eq(&start).is_some() {
                tokens.push(match t.tok {
                    Tok::Number(_) if end == start + 1 => Piece::Number,
                    Tok::Percentage(_) if end == start + 2 => Piece::Percentage,
                    Tok::Dimension(_, u) if end == start + 1 + u.len() => Piece::Length(unit(u)),
                    _ => return None,
                });
                continue;
            }
            tokens.push(match t.tok {
                Tok::Ident(n) => Piece::Named(Name::Ident, unit(n)),
                Tok::Function(_) => Piece::Named(Name::Function, start..end - 1),
                Tok::Hash(n) => Piece::Named(Name::Hash, unit(n)),
                Tok::Str(_) => Piece::Named(Name::Str, start + 1..end - 1),
                Tok::Url(n) => {
                    let from = n.as_ptr() as usize - text.as_ptr() as usize;
                    Piece::Named(Name::Url, from..from + n.len())
                }
                Tok::Dimension(v, u) => Piece::Dimension(v, unit(u)),
                Tok::Number(v) => Piece::Plain(Tok::Number(v), t.integer),
                Tok::Percentage(v) => Piece::Plain(Tok::Percentage(v), None),
                Tok::Whitespace => Piece::Plain(Tok::Whitespace, None),
                Tok::Comma => Piece::Plain(Tok::Comma, None),
                Tok::LParen => Piece::Plain(Tok::LParen, None),
                Tok::RParen => Piece::Plain(Tok::RParen, None),
                Tok::LBracket => Piece::Plain(Tok::LBracket, None),
                Tok::RBracket => Piece::Plain(Tok::RBracket, None),
                Tok::Delim(c) if c != '!' => Piece::Plain(Tok::Delim(c), None),
                _ => return None,
            });
        }
        // A place that's inside a name or a string has no token of its own.
        if places.next().is_some() {
            return None;
        }
        let container_units = crate::style::values::has_container_units(&toks);
        Some(NumberValue {
            property,
            around,
            tokens,
            container_units,
            text,
        })
    }

    pub fn property(&self) -> &str {
        &self.property
    }

    /// The value as CSS writes it, added to `out`.
    pub fn write(&self, numbers: &[f32], out: &mut String) {
        out.push_str(self.around[0].trim_start());
        for (n, after) in numbers.iter().zip(&self.around[1..]) {
            _ = write!(out, "{n}{after}");
        }
        out.truncate(out.trim_end().len());
    }

    /// What it declares with these numbers, added to `out`. Whether Ruin takes it.
    fn declare(&self, numbers: &[f32], out: &mut Vec<Decl>) -> bool {
        let mut numbers = numbers.iter().copied();
        let mut next = || numbers.next().unwrap_or(0.0);
        let blank = Token {
            tok: Tok::Whitespace,
            span: Span::default(),
            integer: None,
        };
        let mut toks = [blank; MOST_TOKENS];
        for (t, piece) in toks.iter_mut().zip(&self.tokens) {
            t.tok = match piece {
                Piece::Plain(tok, integer) => {
                    t.integer = *integer;
                    *tok
                }
                Piece::Named(name, at) => {
                    let text = &self.text[at.clone()];
                    match name {
                        Name::Ident => Tok::Ident(text),
                        Name::Function => Tok::Function(text),
                        Name::Hash => Tok::Hash(text),
                        Name::Str => Tok::Str(text),
                        Name::Url => Tok::Url(text),
                    }
                }
                Piece::Dimension(v, unit) => Tok::Dimension(*v, &self.text[unit.clone()]),
                Piece::Number => {
                    let v = next();
                    t.integer = (v.fract() == 0.0).then_some(v as i32);
                    Tok::Number(v)
                }
                Piece::Percentage => Tok::Percentage(next()),
                Piece::Length(unit) => Tok::Dimension(next(), &self.text[unit.clone()]),
            };
        }
        props::parse_onto(&self.property, &toks[..self.tokens.len()], out).is_ok()
    }
}

/// An element's `style` attribute with what it declares, kept because a number in it changes.
#[derive(Clone, Debug, Default)]
pub struct ReadStyle {
    text: String,
    pub(crate) declarations: Vec<Declaration>,
    pub(crate) container_units: bool,
    /// Where the declarations' spans start.
    base: u32,
    /// The properties whose declaration is known to be the one that counts, none of them overlapping.
    settled: Vec<String>,
}

impl ReadStyle {
    /// Reads `text`, whose declaration of `value`'s property has just been set (with
    /// [`with_declaration`](super::with_declaration)). `None` when there's something wrong in it to report each time.
    pub fn read(text: &str, source: SourceId, base: u32, value: &NumberValue, before: ReadStyle) -> Option<ReadStyle> {
        let mut read = ReadStyle {
            text: text.to_owned(),
            base,
            ..ReadStyle::default()
        };
        let mut problems = Vec::new();
        read.container_units = parse_inline_into(
            text,
            source,
            base,
            &mut problems,
            &mut InlineScratch::default(),
            &mut read.declarations,
        );
        read.settled = before.settled;
        read.settled.retain(|p| !overlap(p, &value.property));
        read.settled.push(value.property.clone());
        problems.is_empty().then_some(read)
    }

    /// The attribute this was read from, as it is now.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Gives `value` numbers, without reading anything: whether that changed the style. `None` when it has to be set as
    /// text: Ruin doesn't take the value, or the property isn't settled yet.
    pub fn set(&mut self, value: &NumberValue, numbers: &[f32], scratch: &mut Vec<Decl>) -> Option<bool> {
        if !self.settled.contains(&value.property) {
            return None;
        }
        let spans = |d: &Declaration| (d.span.start - self.base) as usize..(d.span.end - self.base) as usize;
        let first = self.declarations.iter().position(|d| {
            let written = &self.text[spans(d)];
            written
                .strip_prefix(value.property.as_str())
                .is_some_and(|rest| rest.starts_with(':'))
        })?;
        let Declaration { span, important, .. } = self.declarations[first];
        let old = spans(&self.declarations[first]);
        let count = self.declarations[first..].iter().take_while(|d| d.span == span).count();
        if important {
            return None;
        }
        scratch.clear();
        if !value.declare(numbers, scratch) {
            return None;
        }
        // The new text goes at the end, and what's after the old one's place follows it.
        let end = self.text.len();
        self.text += &value.property;
        self.text += ": ";
        value.write(numbers, &mut self.text);
        let written = self.text.len() - end;
        if self.text[old.clone()] == self.text[end..] {
            self.text.truncate(end);
            return Some(false);
        }
        let new = self.text.split_off(end);
        self.text.replace_range(old, &new);
        let moved = written as i64 - i64::from(span.end - span.start);
        let shift = |at: u32| (i64::from(at) + moved) as u32;
        for d in &mut self.declarations[first + count..] {
            d.span = Span {
                start: shift(d.span.start),
                end: shift(d.span.end),
            };
        }
        let span = Span {
            start: span.start,
            end: shift(span.end),
        };
        let declared = scratch.drain(..).map(|decl| Declaration {
            decl,
            span,
            important: false,
        });
        self.declarations.splice(first..first + count, declared);
        self.container_units |= value.container_units;
        Some(true)
    }
}

#[cfg(test)]
mod tests;
