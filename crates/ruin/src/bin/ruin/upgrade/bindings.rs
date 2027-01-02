//! Move old `data-...` bindings to `{{name}}`, `{{if}}` and `{{for}}`, and a page written with single braces, as
//! they were between two releases, to double ones. Work in byte ranges of the original
//! file, so escaped quotes in a host language survive without re-encoding it.
use std::ops::Range;

use ruin::document::EVENTS;
use ruin::dom::markup::{binding_name, braces_start};

use super::css::{Found, What};
use super::markup::{Attribute, Piece, pieces};
use super::rules::{BRACE_BINDINGS, Kind, Rule};

pub fn enabled(rules: &[Rule]) -> bool {
    rules.iter().any(|r| r.kind == Kind::With && r.old == BRACE_BINDINGS)
}

/// Whether `text` may have something to change, at a glance.
pub fn may_have(text: &str) -> bool {
    text.contains("data-") || ["{/if}", "{/for}", ":"].iter().any(|k| text.contains(k)) && text.contains('{')
}

pub fn find(text: &str, raw: &str, at: usize, delimiter: Option<char>, out: &mut Vec<Found>) {
    if !may_have(text) {
        return;
    }
    let parts = pieces(text);
    let mut page = Page {
        text,
        raw,
        at,
        delimiter,
        out,
    };
    page.single_braces(&parts);
    for part in parts {
        if let Piece::Tag {
            name,
            attributes,
            end,
            close,
        } = part
        {
            page.tag(name, &attributes, end, close);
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

/// How long what `text` starts with is, `{json({a: 1})}`, to the brace that closes it. `None` when none does.
fn closed(text: &str) -> Option<usize> {
    let (mut inside, mut quote) = (0, None);
    for (i, c) in text.char_indices() {
        match (quote, c) {
            (Some(q), _) if q == c => quote = None,
            (Some(_), _) => {}
            (None, '\'' | '"') => quote = Some(c),
            (None, '{') => inside += 1,
            (None, '}') if inside == 1 => return Some(i + 1),
            (None, '}') => inside -= 1,
            _ => {}
        }
    }
    None
}

impl Page<'_> {
    fn push(&mut self, r: Range<usize>, what: What) {
        self.out.push(Found {
            span: self.at + r.start..self.at + r.end,
            what,
        });
    }

    /// A page whose blocks and attributes are in single braces, which are text now. One with any double braces isn't:
    /// its single ones are text already, and so are those of a page with no `{/if}`, `{/for}` or `class:x="{...}"`.
    fn single_braces(&mut self, parts: &[Piece]) {
        let mut ranges = Vec::new();
        let mut is_one = false;
        for part in parts {
            match part {
                Piece::Tag { name, attributes, .. } => {
                    for a in attributes {
                        let attr = self.text[a.name.clone()].to_ascii_lowercase();
                        let tag = self.text[name.clone()].to_ascii_lowercase();
                        // What `onclick` says isn't a binding, and the old ones are changed by themselves.
                        if (attr.starts_with("on") && !attr.starts_with("on:")) || binding_name(&tag, &attr).is_some() {
                            continue;
                        }
                        let value = &self.text[a.value.clone()];
                        // `on:click` is somebody else's: Ruin has no such event, and a component may.
                        let ours = match attr.strip_prefix("on:") {
                            Some(event) => EVENTS.contains(&event) || event.contains('-') || tag.contains('-'),
                            None => ["class:", "style:", "bind:"].iter().any(|k| attr.starts_with(k)),
                        };
                        is_one |= ours && value.starts_with('{');
                        ranges.push(a.value.clone());
                    }
                }
                Piece::Text(r) => {
                    let text = &self.text[r.clone()];
                    is_one |= text.contains("{/if}") || text.contains("{/for}");
                    ranges.push(r.clone());
                }
                Piece::Style(_) | Piece::Script(_) => {}
            }
        }
        if !is_one {
            return;
        }
        let mut changes = Vec::new();
        for r in ranges {
            let mut i = r.start;
            while let Some(begin) = self.text[i..r.end].find('{') {
                let start = i + begin;
                let rest = &self.text[start..r.end];
                let raw = rest.strip_prefix("{raw}").and_then(|t| t.split_once("{/raw}"));
                if raw.is_none() && rest.starts_with("{{") {
                    return;
                }
                let len = match raw {
                    Some((inner, _)) => Some("{raw}{/raw}".len() + inner.len()),
                    None => closed(rest),
                };
                let Some(len) = len else {
                    i = start + 1;
                    continue;
                };
                i = start + len;
                let written = &self.raw[start..i];
                let new = match raw {
                    Some((inner, _)) if braces_start(inner).is_none() => {
                        written["{raw}".len()..len - "{/raw}".len()].to_string()
                    }
                    Some(_) => format!(
                        "{{{{raw}}}}{}{{{{/raw}}}}",
                        &written["{raw}".len()..len - "{/raw}".len()]
                    ),
                    None if matches!(&rest[..len], "{'{'}" | "{'}'}") => written[2..3].to_string(),
                    None => format!("{{{written}}}"),
                };
                changes.push((start..i, new));
            }
        }
        if self.delimiter.is_some() {
            // The program may put values of its own in braces.
            if let Some((first, _)) = changes.first() {
                let why = "a binding has double braces, `{{name}}` and `{{if ready}}`: single ones are text";
                self.push(first.clone(), What::Left(why.into()));
            }
            return;
        }
        for (r, new) in changes {
            self.push(r, What::Change(new));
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
                open = format!("{{{{for {value}");
                if let Some(key) = get("data-key") {
                    open += " key ";
                    open += &self.value(key).replace('<', "&lt;");
                    self.remove(key);
                }
                open.push_str("}}");
                shut.push_str("{{/for}}");
            } else {
                open += &format!("{{{{if {value}}}}}");
                shut.insert_str(0, "{{/if}}");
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
            let Some(new) = binding_name(&tag, &old) else { continue };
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
                    self.push(end..r.start, What::Change(format!("{{{{t({q}{value}{q})}}}}")));
                    self.remove(a);
                } else {
                    self.push(
                        a.name.clone(),
                        What::Left("replace the element's content with {{t('key')}} and remove data-t".into()),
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
                What::Change(format!("{new}={quote}{{{{{value}}}}}{quote}")),
            );
        }
    }
}
