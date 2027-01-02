//! Where what's in a sheet ends: a block at its own `}`, a prelude at its `{` and a declaration at its `;`. What's between
//! a `(`, `[` or `{` and its own closing one is a part of it whatever it is, other brackets that close nothing too.

use crate::dom::{Diagnostic, SourceId, Span};
use crate::style::token::{Tok, Token};

/// The brackets still open, innermost last: two bits for each, so that no list is kept for the few there ever are.
#[derive(Default)]
struct Open {
    /// The innermost ones, the last in the low bits.
    top: u64,
    /// How many of them.
    n: u32,
    /// Those around them, 32 at a time.
    around: Vec<u64>,
}

const ROUND: u64 = 1;
const SQUARE: u64 = 2;
const CURLY: u64 = 3;

impl Open {
    /// Reads `tok`: a bracket opens one more, or closes the innermost if it's of its kind.
    #[inline]
    fn read(&mut self, tok: Tok<'_>) {
        let (kind, opens) = match tok {
            Tok::LParen | Tok::Function(_) => (ROUND, true),
            Tok::LBracket => (SQUARE, true),
            Tok::LBrace => (CURLY, true),
            Tok::RParen => (ROUND, false),
            Tok::RBracket => (SQUARE, false),
            Tok::RBrace => (CURLY, false),
            _ => return,
        };
        if opens {
            if self.n == 32 {
                self.around.push(self.top);
                self.n = 0;
            }
            self.top = self.top << 2 | kind;
            self.n += 1;
        } else if self.n > 0 && self.top & 3 == kind {
            self.close();
        }
    }

    fn close(&mut self) {
        self.top >>= 2;
        self.n -= 1;
        if self.n == 0
            && let Some(top) = self.around.pop()
        {
            (self.top, self.n) = (top, 32);
        }
    }

    fn none(&self) -> bool {
        self.n == 0
    }
}

/// Whether `tok` opens or closes a block.
#[inline]
fn is_bracket(tok: &Tok<'_>) -> bool {
    matches!(
        tok,
        Tok::LParen | Tok::Function(_) | Tok::LBracket | Tok::LBrace | Tok::RParen | Tok::RBracket | Tok::RBrace
    )
}

/// The index of the first token from `start` that's in no bracket opened since and `ends` holds for, or how many there
/// are.
fn end(toks: &[Token<'_>], start: usize, ends: impl Fn(Tok<'_>) -> bool) -> usize {
    let mut open = Open::default();
    for (k, t) in toks.iter().enumerate().skip(start) {
        // Most tokens are neither, and this runs for each of a sheet's, several times over: so it's asked first, and
        // once.
        if is_bracket(&t.tok) || ends(t.tok) {
            if open.none() && ends(t.tok) {
                return k;
            }
            open.read(t.tok);
        }
    }
    toks.len()
}

/// The `}` of the `{` at `open`, or how many tokens there are when it has none.
pub(super) fn matching_brace(toks: &[Token<'_>], open: usize) -> usize {
    end(toks, open + 1, |t| matches!(t, Tok::RBrace))
}

/// The index after an at-rule: past its `;` or its block.
pub(super) fn skip_statement(toks: &[Token<'_>], start: usize) -> usize {
    let end = at_rule_header_end(toks, start);
    match toks.get(end).map(|t| t.tok) {
        Some(Tok::LBrace) => matching_brace(toks, end) + 1,
        Some(_) => end + 1,
        None => end,
    }
}

/// Where the prelude of the at-rule at `start` ends: at its `;` or its block's `{`.
pub(super) fn at_rule_header_end(toks: &[Token<'_>], start: usize) -> usize {
    end(toks, start + 1, |t| matches!(t, Tok::Semicolon | Tok::LBrace))
}

/// Where the prelude of the rule at `start` ends: at its block's `{`, or in a block (not `top`) at a `;` before one,
/// which leaves it without.
pub(super) fn prelude_end(toks: &[Token<'_>], start: usize, top: bool) -> usize {
    end(toks, start, |t| {
        matches!(t, Tok::LBrace) || (!top && matches!(t, Tok::Semicolon))
    })
}

/// Where the declaration from token `start` ends: at the next `;`, or with the tokens.
pub(super) fn declaration_end(toks: &[Token<'_>], start: usize) -> usize {
    end(toks, start, |t| matches!(t, Tok::Semicolon))
}

/// `toks` with the brackets that are open where a sheet or a `style` attribute ends closed, as CSS closes them there, and
/// the first of those. `None` when none is.
pub(super) fn closed<'a>(toks: &[Token<'a>]) -> Option<(Vec<Token<'a>>, Token<'a>)> {
    // Most have no bracket, or close all they open.
    let mut left = Open::default();
    toks.iter()
        .filter(|t| is_bracket(&t.tok))
        .for_each(|t| left.read(t.tok));
    if left.none() {
        return None;
    }
    let mut open: Vec<Token<'a>> = Vec::new();
    let closing = |t: Tok<'_>| match t {
        Tok::LBracket => Tok::RBracket,
        Tok::LBrace => Tok::RBrace,
        _ => Tok::RParen,
    };
    for t in toks {
        match t.tok {
            Tok::LParen | Tok::Function(_) | Tok::LBracket | Tok::LBrace => open.push(*t),
            tok if open.last().is_some_and(|o| closing(o.tok) == tok) => {
                open.pop();
            }
            _ => {}
        }
    }
    let first = *open.first()?;
    let at = toks.last()?.span.end;
    let mut whole = toks.to_vec();
    whole.extend(open.iter().rev().map(|o| Token {
        tok: closing(o.tok),
        span: Span { start: at, end: at },
        integer: None,
    }));
    Some((whole, first))
}

/// The report of a bracket, `open`, in a declaration that ends before it's closed.
pub(super) fn unclosed_bracket(source: SourceId, open: Tok<'_>, at: Span) -> Diagnostic {
    let name = match open {
        Tok::Function(name) => name,
        _ => "",
    };
    let bracket = match open {
        Tok::LBracket => '[',
        Tok::LBrace => '{',
        _ => '(',
    };
    let message = format!("`{name}{bracket}` is never closed: all that's after it is in it");
    Diagnostic::error("unclosed-bracket", source, at, message).with_help("close it where it ends")
}

#[cfg(test)]
mod tests;
