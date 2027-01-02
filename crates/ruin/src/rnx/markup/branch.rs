//! `if let Some(boat) = boat { … }`, which Rune 0.14 can't compile: it has the new name hide the old before it reads the
//! value. So where a name is in both, the value is read first:
//!
//! ```text
//! if let Some(boat) = boat { a } else { b }
//! { let __of = boat; if let Some(boat) = __of { a } else { b }}
//! ```

use super::text::quoted;
use super::{Compiler, Mistake, word_of};

/// A block of an `if` or its `else`s.
pub(super) struct Branch {
    /// Where its `{` is in the file.
    pub at: usize,
    /// How many `}` are to come after the last of them.
    pub closing: usize,
    pub is_else: bool,
}

impl Compiler<'_> {
    /// At an `if`: writes the start of it up to its block, when its value has to be read first. Returns whether it did.
    // DEBT(until rune reads the value of an `if let` before it defines its names, which 0.14.2 doesn't): this is only for that.
    pub(super) fn value_first(&mut self) -> Result<bool, Mistake> {
        let start = self.at;
        let rest = self.rest();
        let after = rest["if".len()..].trim_start();
        if word_of(after) != Some("let") || !after.starts_with("let") {
            return Ok(false);
        }
        let pattern = start + (rest.len() - after.len()) + "let".len();
        let Some(equals) = self.find(pattern, |rest, before| {
            rest.starts_with('=')
                && !rest.starts_with("==")
                && !rest.starts_with("=>")
                && !before.ends_with(['=', '<', '>', '!'])
        }) else {
            return Ok(false);
        };
        let value = equals + 1;
        let Some(block) = self.find(value, |rest, before| rest.starts_with('{') && !before.ends_with('#')) else {
            return Ok(false);
        };
        let of = |from: usize, to: usize| {
            self.text[from..to]
                .split(|c: char| !c.is_alphanumeric() && c != '_')
                .filter(|w| !w.is_empty())
        };
        if !of(pattern, equals).any(|name| of(value, block).any(|w| w == name)) {
            return Ok(false);
        }
        self.write("{ let __of = (", start);
        self.at = value;
        let outer = self.stops_at.replace(block);
        self.code(Some(start))?;
        self.stops_at = outer;
        self.write("); if let", start);
        self.at = pattern;
        self.copy(equals - pattern);
        self.write("= __of ", value);
        self.at = block;
        Ok(true)
    }

    /// The first place from `at` on that `is` true of, given what's there and what's before it, and not in brackets, in text
    /// or in a comment.
    fn find(&self, mut at: usize, is: impl Fn(&str, &str) -> bool) -> Option<usize> {
        let mut depth = 0;
        while let Some(c) = self.text[at..].chars().next() {
            let rest = &self.text[at..];
            if depth == 0 && is(rest, &self.text[..at]) {
                return Some(at);
            }
            at += match c {
                '"' | '`' => quoted(rest, c),
                '/' if rest.starts_with("//") => rest.find('\n').unwrap_or(rest.len()),
                '/' if rest.starts_with("/*") => rest.find("*/").map_or(rest.len(), |i| i + 2),
                '(' | '[' | '{' => {
                    depth += 1;
                    1
                }
                ')' | ']' | '}' if depth == 0 => return None,
                ')' | ']' | '}' => {
                    depth -= 1;
                    1
                }
                c => c.len_utf8(),
            };
        }
        None
    }
}
