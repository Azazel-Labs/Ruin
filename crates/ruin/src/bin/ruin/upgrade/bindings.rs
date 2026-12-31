//! Move old bindings to single braces. Work in byte ranges of the original
//! file, so escaped quotes in a host language survive without re-encoding it.
use std::ops::Range;

use ruin::dom::markup::binding_name;

use super::css::{Found, What};
use super::markup::{Attribute, Piece, pieces};
use super::rules::{BRACE_BINDINGS, Kind, Rule};

pub fn enabled(rules: &[Rule]) -> bool {
    rules.iter().any(|r| r.kind == Kind::With && r.old == BRACE_BINDINGS)
}

pub fn find(text: &str, raw: &str, at: usize, delimiter: Option<char>, out: &mut Vec<Found>) {
    if !text.contains("{{") && !text.contains("data-") {
        return;
    }
    let mut page = Page {
        text,
        raw,
        at,
        delimiter,
        out,
    };
    for part in pieces(text) {
        match part {
            Piece::Tag {
                name,
                attributes,
                end,
                close,
            } => page.tag(name, &attributes, end, close),
            Piece::Text(range) => page.braces(range),
            Piece::Style(_) | Piece::Script(_) => {}
        }
    }
}

struct Page<'a> {
    text: &'a str,
    raw: &'a str,
    at: usize,
    delimiter: Option<char>,
    out: &'a mut Vec<Found>,
}

impl Page<'_> {
    fn push(&mut self, r: Range<usize>, what: What) {
        self.out.push(Found {
            span: self.at + r.start..self.at + r.end,
            what,
        });
    }

    fn braces(&mut self, range: Range<usize>) {
        let mut i = range.start;
        while let Some(begin) = self.text[i..range.end].find("{{") {
            let start = i + begin;
            let mut quote = None;
            let mut close = None;
            for (j, c) in self.text[start + 2..range.end].char_indices() {
                if let Some(q) = quote {
                    if q == c {
                        quote = None;
                    }
                } else if matches!(c, '\'' | '"') {
                    quote = Some(c);
                } else if matches!(c, '{' | '}') {
                    let end = start + 2 + j;
                    if self.text[end..range.end].starts_with("}}") && end > start + 2 {
                        close = Some(end);
                    }
                    break;
                }
            }
            let Some(end) = close else {
                self.push(
                    start..start + 2,
                    What::Left("check this incomplete or nested double-brace expression".into()),
                );
                break;
            };
            i = end + 2;
            self.push(start..i, What::Change(self.raw[start + 1..i - 1].into()));
        }
    }

    // An escaped closing quote contributes a space to the lexical view.
    // Exclude its backslash from the expression in the original.
    fn value<'a>(&'a self, a: &Attribute) -> &'a str {
        let mut r = a.value.clone();
        if r.end < a.end && self.raw[r.clone()].ends_with('\\') && self.text[r.clone()].ends_with(' ') {
            r.end -= 1;
        }
        &self.raw[r]
    }

    fn remove(&mut self, a: &Attribute) {
        let start = self.text[..a.name.start].trim_end_matches([' ', '\t']).len();
        self.push(start..a.end, What::Change(String::new()));
    }

    fn tag(&mut self, name: Range<usize>, attrs: &[Attribute], end: usize, close: Option<Range<usize>>) {
        let tag = self.text[name.clone()].to_ascii_lowercase();
        let get = |key: &str| {
            attrs
                .iter()
                .find(|a| self.text[a.name.clone()].eq_ignore_ascii_case(key))
        };
        let mut open = String::new();
        let mut shut = String::new();
        for kind in ["data-for", "data-if"] {
            let Some(a) = get(kind) else { continue };
            let value = self.value(a).trim().replace('<', "&lt;");
            if close.is_none() || value.is_empty() {
                self.push(
                    a.name.clone(),
                    What::Left(format!("wrap the complete element in a {} block", &kind[5..])),
                );
                continue;
            }
            if kind == "data-for" {
                open = format!("{{for {value}");
                if let Some(key) = get("data-key") {
                    open += " key ";
                    open += &self.value(key).replace('<', "&lt;");
                    self.remove(key);
                }
                open.push('}');
                shut.push_str("{/for}");
            } else {
                open += &format!("{{if {value}}}");
                shut.insert_str(0, "{/if}");
                self.push(
                    a.name.clone(),
                    What::Note("a false branch removes its controls. Bind hidden instead to keep their state".into()),
                );
            }
            self.remove(a);
        }
        if !open.is_empty()
            && let Some(r) = &close
        {
            let start = name.start - 1;
            self.push(start..start, What::Change(open));
            self.push(r.end..r.end, What::Change(shut));
        }

        for a in attrs {
            let old = self.text[a.name.clone()].to_ascii_lowercase();
            if matches!(old.as_str(), "data-for" | "data-if") {
                continue;
            }
            let Some(new) = binding_name(&tag, &old) else {
                self.braces(a.value.clone());
                continue;
            };
            let value = self.value(a);
            if value.is_empty() || value.contains("{{") || self.text.as_bytes().get(end - 1) != Some(&b'>') {
                self.push(a.name.clone(), What::Left(format!("check the expression for {old}")));
                continue;
            }
            if old == "data-t" {
                if let Some(r) = &close
                    && !r.is_empty()
                    && !self.text[end..r.start].contains(['<', '{'])
                    && !value.contains(['\'', '"'])
                {
                    let q = if self.delimiter == Some('\'') { '"' } else { '\'' };
                    self.push(end..r.start, What::Change(format!("{{t({q}{value}{q})}}")));
                    self.remove(a);
                } else {
                    self.push(
                        a.name.clone(),
                        What::Left("replace the element's content with {t('key')} and remove data-t".into()),
                    );
                }
                continue;
            }
            if get(&new).is_some()
                || attrs.iter().any(|other| {
                    other.name != a.name && binding_name(&tag, &self.text[other.name.clone()]).as_deref() == Some(&new)
                })
            {
                self.push(
                    a.name.clone(),
                    What::Left(format!("combine {old} with the other {new} attribute")),
                );
                continue;
            }
            let before = &self.raw[a.name.end..a.value.start];
            let quote = if before.ends_with("\\\"") {
                "\\\""
            } else if before.ends_with("\\'") {
                "\\'"
            } else if before.ends_with('"') {
                "\""
            } else if before.ends_with('\'') || self.delimiter == Some('"') {
                "'"
            } else {
                "\""
            };
            self.push(
                a.name.start..a.end,
                What::Change(format!("{new}={quote}{{{value}}}{quote}")),
            );
        }
    }
}
