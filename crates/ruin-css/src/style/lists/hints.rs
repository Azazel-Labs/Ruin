//! HTML list attributes and `lang` are author-origin presentational hints, below author rules.
use std::sync::Arc;

use crate::dom::{Atom, Atoms, Element, Namespace, Span};
use crate::style::{
    counters::{Change, Reset, Start, Style},
    props::{Decl, FontControl},
    sheet::Declaration,
};
#[derive(Clone, Copy, Debug)]
pub(crate) struct Hints {
    ol: Atom,
    ul: Atom,
    li: Atom,
    start: Atom,
    reversed: Atom,
    value: Atom,
    kind: Atom,
    lang: Atom,
}
impl Hints {
    pub fn new(a: &mut Atoms) -> Self {
        Self {
            ol: a.intern("ol"),
            ul: a.intern("ul"),
            li: a.intern("li"),
            start: a.intern("start"),
            reversed: a.intern("reversed"),
            value: a.intern("value"),
            kind: a.intern("type"),
            lang: a.intern("lang"),
        }
    }
    pub fn applies(&self, e: &Element) -> bool {
        e.attr(self.lang).is_some() || self.lists(e)
    }
    fn lists(&self, e: &Element) -> bool {
        e.namespace == Namespace::Html
            && [self.ol, self.ul, self.li].contains(&e.tag)
            && [self.start, self.reversed, self.value, self.kind]
                .iter()
                .any(|&a| e.attr(a).is_some())
    }
    pub fn append(&self, e: &Element, out: &mut Vec<Declaration>) {
        let mut push = |decl, span| {
            out.push(Declaration {
                decl,
                span,
                important: false,
            })
        };
        // The language of the text, for a font's forms of it. An empty one says that it isn't known.
        if let Some(a) = e.attr(self.lang) {
            let language = Some(a.value.trim()).filter(|l| !l.is_empty()).map(Arc::from);
            push(Decl::FontControl(FontControl::Language(language)), a.value_span);
        }
        if !self.lists(e) {
            return;
        }
        if e.tag == self.ol && (e.attr(self.start).is_some() || e.attr(self.reversed).is_some()) {
            let start = e.attr(self.start).and_then(|a| integer(&a.value));
            let reversed = e.attr(self.reversed).is_some();
            let value = if reversed {
                Some(Start::Reversed(start.map(|n| n.saturating_add(1))))
            } else {
                start.map(|n| Start::Value(n.saturating_sub(1)))
            };
            if let Some(start) = value {
                push(
                    Decl::CounterReset(
                        vec![Reset {
                            name: "list-item".into(),
                            start,
                        }]
                        .into(),
                    ),
                    Span::default(),
                );
            }
        }
        if e.tag == self.li
            && let Some(a) = e.attr(self.value)
            && let Some(value) = integer(&a.value)
        {
            push(
                Decl::CounterSet(
                    vec![Change {
                        name: "list-item".into(),
                        value,
                    }]
                    .into(),
                ),
                a.value_span,
            );
        }
        if let Some(a) = e.attr(self.kind) {
            let numeric = match a.value.as_str() {
                "1" => Some(Style::Decimal),
                "a" => Some(Style::LowerAlpha),
                "A" => Some(Style::UpperAlpha),
                "i" => Some(Style::LowerRoman),
                "I" => Some(Style::UpperRoman),
                _ => None,
            };
            let bullet = match a.value.to_ascii_lowercase().as_str() {
                "none" => Some(Style::None),
                "disc" => Some(Style::Disc),
                "circle" => Some(Style::Circle),
                "square" => Some(Style::Square),
                _ => None,
            };
            let kind = if e.tag == self.ol {
                numeric
            } else if e.tag == self.ul {
                bullet
            } else {
                numeric.or(bullet)
            };
            if let Some(kind) = kind {
                push(Decl::ListStyleType(super::Type::Counter(kind)), a.value_span);
            }
        }
    }
}
/// HTML integer parsing accepts leading ASCII whitespace, a sign and a digit prefix.
fn integer(s: &str) -> Option<i32> {
    let s = s.trim_start_matches([' ', '\t', '\n', '\r', '\x0c']);
    let negative = s.starts_with('-');
    let s = s.strip_prefix(['+', '-']).unwrap_or(s);
    let mut digits = s.bytes().take_while(u8::is_ascii_digit).peekable();
    digits.peek()?;
    let limit = if negative { i32::MAX as u64 + 1 } else { i32::MAX as u64 };
    let n = digits.fold(0u64, |n, b| {
        n.saturating_mul(10).saturating_add(u64::from(b - b'0')).min(limit)
    });
    Some(if negative { (-(n as i64)) as i32 } else { n as i32 })
}
