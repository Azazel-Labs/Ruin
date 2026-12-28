//! The `an+b` of `:nth-child()` and its kin.
use crate::style::token::{Tok, Token};

/// Reads an `an+b` from what's between a structural pseudo-class's parentheses: `odd`, `even`, `3`, `2n+1`,
/// `-n + 3`, `n`. `None` when it isn't one.
pub(super) fn an_plus_b(toks: &[Token<'_>]) -> Option<(i32, i32)> {
    // Written out compactly, whitespace dropped: the tokens split `2n+1` as `2n` and `+1`, and `2n-1` as `2n`
    // with the unit `n-1`.
    let mut text = String::new();
    for t in toks {
        match t.tok {
            // A leading sign belongs to what follows it: `+ 3` and `- n` aren't positions.
            Tok::Whitespace if text.ends_with(['+', '-']) && !text.to_ascii_lowercase().contains('n') => return None,
            Tok::Whitespace => {}
            Tok::Ident(s) => text.push_str(&crate::style::token::name_value(s)),
            Tok::Delim(c @ ('+' | '-')) => text.push(c),
            Tok::Number(v) | Tok::Dimension(v, _) if v.fract() != 0.0 => return None,
            Tok::Number(v) => {
                let signed = text.ends_with(['+', '-']);
                if v >= 0.0 && !text.is_empty() && !signed {
                    text.push('+');
                }
                text.push_str(&(v as i32).to_string());
            }
            Tok::Dimension(v, unit) => {
                text.push_str(&(v as i32).to_string());
                text.push_str(&crate::style::token::name_value(unit));
            }
            _ => return None,
        }
    }
    let text = text.to_ascii_lowercase();
    let int = |s: &str| -> Option<i32> {
        let digits = s.strip_prefix(['+', '-']).unwrap_or(s);
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        s.parse().ok()
    };
    match text.as_str() {
        "odd" => Some((2, 1)),
        "even" => Some((2, 0)),
        _ => match text.split_once('n') {
            Some((a, b)) => {
                let a = match a {
                    "" | "+" => 1,
                    "-" => -1,
                    a => int(a)?,
                };
                let b = match b {
                    "" => 0,
                    b if b.starts_with(['+', '-']) => int(b)?,
                    _ => return None,
                };
                Some((a, b))
            }
            None => Some((0, int(&text)?)),
        },
    }
}

/// Whether position `p` (from 1) is `a*n + b` for some whole `n` of 0 or more.
pub(super) fn nth_matches(a: i32, b: i32, p: i64) -> bool {
    let (a, b) = (i64::from(a), i64::from(b));
    if a == 0 {
        return p == b;
    }
    let d = p - b;
    d % a == 0 && d / a >= 0
}
