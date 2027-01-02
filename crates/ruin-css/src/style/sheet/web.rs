//! What only a page of the web's may write ([`Place::on_web`](super::Place::on_web)): the names that properties, values
//! and `@keyframes` had with `-webkit-` before they were standard. Its tokens are given their standard names before
//! they're parsed, each where it was written, so nothing past here knows of the old ones.
//!
//! Most are in the Compatibility Standard (<https://compat.spec.whatwg.org/#css-properties>), the old flexible box's
//! too; `-webkit-user-select`, `-webkit-margin-start` and its like are in no standard. `display: -webkit-box` and
//! `-webkit-box-orient` stay as they are: every page may write them
//! ([CSS Overflow](https://drafts.csswg.org/css-overflow-4/#webkit-line-clamp) says what they are with a clamp).

use crate::style::props;
use crate::style::token::{Tok, Token, lowercase};

/// Properties with nothing to do in Ruin, which has no highlight where a tap lands, smooths all text alike, never
/// makes text larger than its page says, and drags no pictures by itself. They're left out, and nothing is said.
const IDLE: [&str; 8] = [
    "-webkit-tap-highlight-color",
    "-webkit-font-smoothing",
    "-moz-osx-font-smoothing",
    "-webkit-text-size-adjust",
    "text-size-adjust",
    "-webkit-user-drag",
    "-webkit-touch-callout",
    "-webkit-overflow-scrolling",
];

/// The standard name of the property `name`, lowercase, when it's an old one.
fn standard_name(name: &str) -> Option<&'static str> {
    let rest = name.strip_prefix("-webkit-")?;
    // One that Ruin knows by its old name, which is the standard's (`-webkit-text-stroke`).
    if props::spec(name).is_some() {
        return None;
    }
    Some(match rest {
        "margin-start" => "margin-inline-start",
        "margin-end" => "margin-inline-end",
        "margin-before" => "margin-block-start",
        "margin-after" => "margin-block-end",
        "padding-start" => "padding-inline-start",
        "padding-end" => "padding-inline-end",
        "padding-before" => "padding-block-start",
        "padding-after" => "padding-block-end",
        "box-align" => "align-items",
        "box-pack" => "justify-content",
        "box-flex" => "flex-grow",
        "box-ordinal-group" => "order",
        "box-direction" => "flex-direction",
        // One Ruin leaves out has a reason to give, by its standard name.
        _ => match props::spec(rest) {
            Some(spec) => spec.name,
            None => props::UNSUPPORTED.iter().find(|(n, _)| *n == rest)?.0,
        },
    })
}

/// What the words of the value being read may be.
#[derive(Clone, Copy, PartialEq)]
enum Value {
    /// Nothing old.
    Plain,
    Display,
    /// Properties, as a `transition` names them.
    Names,
    Align,
    Pack,
    Direction,
    Composite,
    /// A `-webkit-box-ordinal-group`, which counts from 1 where `order` does from 0.
    Group,
}

impl Value {
    /// Of the property `name`, lowercase, as it's written.
    fn of(name: &str) -> Value {
        match name {
            "display" => Value::Display,
            "transition" | "transition-property" | "will-change" => Value::Names,
            "-webkit-transition" | "-webkit-transition-property" => Value::Names,
            "-webkit-box-align" => Value::Align,
            "-webkit-box-pack" => Value::Pack,
            "-webkit-box-direction" => Value::Direction,
            "-webkit-mask-composite" => Value::Composite,
            "-webkit-box-ordinal-group" => Value::Group,
            _ => Value::Plain,
        }
    }

    /// The standard's word for `word`, lowercase, where it's another.
    fn word(self, word: &str) -> Option<&'static str> {
        Some(match (self, word) {
            (Value::Display, "-webkit-flex") => "flex",
            (Value::Display, "-webkit-inline-flex") => "inline-flex",
            (Value::Names, _) => return standard_name(word),
            (Value::Align | Value::Pack, "start") => "flex-start",
            (Value::Align | Value::Pack, "end") => "flex-end",
            (Value::Pack, "justify") => "space-between",
            (Value::Direction, "normal") => "row",
            // With a vertical `-webkit-box-orient`, the computed style makes it `column-reverse`.
            (Value::Direction, "reverse") => "row-reverse",
            (Value::Composite, "source-over") => "add",
            (Value::Composite, "source-in") => "intersect",
            (Value::Composite, "source-out") => "subtract",
            (Value::Composite, "xor") => "exclude",
            _ => return None,
        })
    }
}

/// The first token of the value after a name, when `toks`, what's after the name, starts with a colon.
fn value<'a>(toks: &[Token<'a>]) -> Option<Tok<'a>> {
    let mut rest = toks.iter().map(|t| t.tok).filter(|t| *t != Tok::Whitespace);
    (rest.next() == Some(Tok::Colon)).then(|| rest.next()).flatten()
}

/// Where the declaration that starts at `from` ends, or `None` when it's the selector of a rule. `rule` is where the `{` of
/// the last one of those is: all before it is of that rule, and isn't read again.
fn end(toks: &[Token<'_>], from: usize, rule: &mut usize) -> Option<usize> {
    if from < *rule {
        return None;
    }
    let mut depth = 0i32;
    for (i, t) in toks.iter().enumerate().skip(from) {
        #[cfg(test)]
        tests::READ.set(tests::READ.get() + 1);
        match t.tok {
            Tok::LParen | Tok::Function(_) | Tok::LBracket => depth += 1,
            Tok::RParen | Tok::RBracket => depth -= 1,
            Tok::Semicolon if depth <= 0 => return Some(i),
            Tok::RBrace => return Some(i),
            Tok::LBrace => {
                *rule = i;
                return None;
            }
            _ => {}
        }
    }
    Some(toks.len())
}

/// `toks`, of a sheet or a `style` attribute on a page of the web's, with standard names for the old ones.
pub(super) fn standard(toks: Vec<Token<'_>>) -> Vec<Token<'_>> {
    let old = |t: &Token<'_>| match t.tok {
        Tok::Ident(n) | Tok::AtKeyword(n) => {
            let n = lowercase(n);
            n.starts_with("-webkit-") || IDLE.contains(&n.as_str())
        }
        _ => false,
    };
    if !toks.iter().any(old) {
        return toks;
    }
    let mut out = Vec::with_capacity(toks.len());
    let (mut starts, mut depth) = (true, 0u32);
    let mut reading = Value::Plain;
    let (mut i, mut rule) = (0, 0);
    while i < toks.len() {
        let mut t = toks[i];
        match t.tok {
            Tok::LBrace | Tok::RBrace => (starts, depth, reading) = (true, 0, Value::Plain),
            Tok::Semicolon => (starts, reading) = (true, Value::Plain),
            Tok::Whitespace => {}
            // A test of `@supports` is a declaration in parentheses.
            Tok::LParen => (starts, depth) = (true, depth + 1),
            Tok::Function(_) => (starts, depth) = (false, depth + 1),
            Tok::RParen => {
                (starts, depth) = (false, depth.saturating_sub(1));
                if depth == 0 && reading != Value::Names {
                    reading = Value::Plain;
                }
            }
            Tok::AtKeyword(n) => {
                starts = false;
                if lowercase(n) == "-webkit-keyframes" {
                    t.tok = Tok::AtKeyword("keyframes");
                }
            }
            Tok::Ident(n) if starts => {
                starts = false;
                let name = lowercase(n);
                if let Some(first) = value(&toks[i + 1..]) {
                    // The usual direction of the old box would undo a `flex-direction` of another rule.
                    let idle = match name.as_str() {
                        "-webkit-box-direction" => matches!(first, Tok::Ident(v) if lowercase(v) == "normal"),
                        n => IDLE.contains(&n),
                    };
                    // One in parentheses is asked for: the answer is that Ruin hasn't got it.
                    if idle
                        && depth == 0
                        && let Some(n) = end(&toks, i, &mut rule)
                    {
                        i = n;
                        continue;
                    }
                    reading = Value::of(&name);
                    if let Some(name) = standard_name(&name) {
                        t.tok = Tok::Ident(name);
                    }
                }
            }
            Tok::Ident(n) if reading != Value::Plain => {
                if let Some(word) = reading.word(&lowercase(n)) {
                    t.tok = Tok::Ident(word);
                }
            }
            Tok::Number(n) if reading == Value::Group => {
                t.tok = Tok::Number(n - 1.0);
                t.integer = t.integer.map(|n| n.saturating_sub(1));
            }
            _ => starts = false,
        }
        out.push(t);
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests;
