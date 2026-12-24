//! Attribute operators, Selectors 4 case flags, and HTML's default value matching rules.

use super::*;
use crate::dom::Namespace;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AttrOp {
    Exists,
    Equals(String),
    /// `~=`: one of the CSS-whitespace-separated words.
    Includes(String),
    /// `|=`: equal, or followed by `-`.
    DashMatch(String),
    Prefix(String),
    Suffix(String),
    Substring(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrCase {
    Sensitive,
    AsciiInsensitive,
    /// Default for HTML's enumerated attribute-name list; sensitive on SVG elements.
    HtmlAsciiInsensitive,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttrSel {
    pub name: Atom,
    pub op: AttrOp,
    pub case: AttrCase,
}

impl AttrSel {
    /// Compare without changing the stored attribute or allocating a folded copy.
    pub fn matches(&self, value: &str, namespace: Namespace) -> bool {
        let insensitive = self.case == AttrCase::AsciiInsensitive
            || self.case == AttrCase::HtmlAsciiInsensitive && namespace == Namespace::Html;
        let eq = |a: &[u8], b: &[u8]| if insensitive { a.eq_ignore_ascii_case(b) } else { a == b };
        let bytes = value.as_bytes();
        match &self.op {
            AttrOp::Exists => true,
            AttrOp::Equals(s) => eq(bytes, s.as_bytes()),
            AttrOp::Includes(s) => !s.is_empty() && value.split(css_space).any(|w| eq(w.as_bytes(), s.as_bytes())),
            AttrOp::DashMatch(s) => {
                eq(bytes, s.as_bytes())
                    || bytes.get(s.len()) == Some(&b'-') && bytes.get(..s.len()).is_some_and(|v| eq(v, s.as_bytes()))
            }
            AttrOp::Prefix(s) => !s.is_empty() && bytes.get(..s.len()).is_some_and(|v| eq(v, s.as_bytes())),
            AttrOp::Suffix(s) => {
                !s.is_empty()
                    && bytes
                        .len()
                        .checked_sub(s.len())
                        .is_some_and(|start| eq(&bytes[start..], s.as_bytes()))
            }
            AttrOp::Substring(s) => {
                !s.is_empty()
                    && if insensitive {
                        bytes.windows(s.len()).any(|v| v.eq_ignore_ascii_case(s.as_bytes()))
                    } else {
                        value.contains(s.as_str())
                    }
            }
        }
    }
}

fn css_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r' | '\u{c}')
}

pub(super) fn attribute(tokens: &[Token<'_>], span: Span, atoms: &mut Atoms) -> Result<AttrSel, SelectorError> {
    let toks: Vec<_> = tokens.iter().filter(|t| t.tok != Tok::Whitespace).collect();
    let bad = || {
        err(
            span,
            "expected an attribute name or value test, optionally followed by `i` or `s`",
            None,
        )
    };
    let name = match toks.first().map(|t| t.tok) {
        Some(Tok::Ident(n)) => atoms.intern(&lowercase(n)),
        _ => return Err(bad()),
    };
    let default = if html_insensitive(atoms.name(name)) {
        AttrCase::HtmlAsciiInsensitive
    } else {
        AttrCase::Sensitive
    };
    if toks.len() == 1 {
        return Ok(AttrSel {
            name,
            op: AttrOp::Exists,
            case: default,
        });
    }
    let (op, rest) = match (toks.get(1).map(|t| t.tok), toks.get(2).map(|t| t.tok)) {
        (Some(Tok::Delim('=')), _) => ('=', 2),
        (Some(Tok::Delim(c @ ('~' | '|' | '^' | '$' | '*'))), Some(Tok::Delim('=')))
            if toks[1].span.end == toks[2].span.start =>
        {
            (c, 3)
        }
        _ => return Err(bad()),
    };
    let value = match toks.get(rest).map(|t| t.tok) {
        Some(Tok::Str(s)) => crate::style::token::unescape(s),
        Some(Tok::Ident(s)) => crate::style::token::name_value(s).into_owned(),
        _ => return Err(bad()),
    };
    let case = match &toks[rest + 1..] {
        [] => default,
        [t] => match t.tok {
            Tok::Ident(s) if crate::style::token::name_eq(s, "i") => AttrCase::AsciiInsensitive,
            Tok::Ident(s) if crate::style::token::name_eq(s, "s") => AttrCase::Sensitive,
            _ => return Err(bad()),
        },
        _ => return Err(bad()),
    };
    let op = match op {
        '=' => AttrOp::Equals(value),
        '~' => AttrOp::Includes(value),
        '|' => AttrOp::DashMatch(value),
        '^' => AttrOp::Prefix(value),
        '$' => AttrOp::Suffix(value),
        _ => AttrOp::Substring(value),
    };
    Ok(AttrSel { name, op, case })
}

/// HTML's normative list applies even when the attribute has no behavior on that particular HTML element.
/// https://html.spec.whatwg.org/multipage/semantics-other.html#case-sensitivity-of-selectors
fn html_insensitive(name: &str) -> bool {
    matches!(
        name,
        "accept"
            | "accept-charset"
            | "align"
            | "alink"
            | "axis"
            | "bgcolor"
            | "charset"
            | "checked"
            | "clear"
            | "codetype"
            | "color"
            | "compact"
            | "declare"
            | "defer"
            | "dir"
            | "direction"
            | "disabled"
            | "enctype"
            | "face"
            | "frame"
            | "hreflang"
            | "http-equiv"
            | "lang"
            | "language"
            | "link"
            | "media"
            | "method"
            | "multiple"
            | "nohref"
            | "noresize"
            | "noshade"
            | "nowrap"
            | "readonly"
            | "rel"
            | "rev"
            | "rules"
            | "scope"
            | "scrolling"
            | "selected"
            | "shape"
            | "target"
            | "text"
            | "type"
            | "valign"
            | "valuetype"
            | "vlink"
    )
}

#[cfg(test)]
mod tests;
