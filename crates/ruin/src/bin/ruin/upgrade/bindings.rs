//! Move old bindings to single braces. Work in byte ranges of the original
//! file, so escaped quotes in a host language survive without re-encoding it.
use std::ops::Range;

use ruin::bind::Model;
use ruin::dom::markup::{binding_name, find_old_braces};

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
    let parts = pieces(text);
    let binds = |name: &Range<usize>, a: &Attribute| {
        let old = text[a.name.clone()].to_ascii_lowercase();
        matches!(old.as_str(), "data-for" | "data-if")
            || binding_name(&text[name.clone()].to_ascii_lowercase(), &old).is_some()
            || find_old_braces(&text[a.value.clone()]).is_some()
    };
    let mut page = Page {
        text,
        raw,
        at,
        delimiter,
        bound: parts.iter().any(|p| match p {
            Piece::Tag { name, attributes, .. } => attributes.iter().any(|a| binds(name, a)),
            Piece::Text(r) => find_old_braces(&text[r.clone()]).is_some(),
            Piece::Style(_) | Piece::Script(_) => false,
        }),
        begun: parts.iter().any(|p| match p {
            Piece::Tag { attributes, .. } => attributes.iter().any(|a| {
                let name = &text[a.name.clone()];
                let new = ["class:", "style:", "on:"].iter().any(|k| name.starts_with(k));
                new || has_new(&text[a.value.clone()])
            }),
            Piece::Text(r) => has_new(&text[r.clone()]),
            Piece::Style(_) | Piece::Script(_) => false,
        }),
        out,
    };
    for part in parts {
        match part {
            Piece::Tag {
                name,
                attributes,
                end,
                close,
            } => page.tag(name, &attributes, end, close),
            Piece::Text(range) => {
                page.own_braces(range.clone(), '\'');
                page.braces(range);
            }
            Piece::Style(_) | Piece::Script(_) => {}
        }
    }
}

struct Page<'a> {
    text: &'a str,
    raw: &'a str,
    at: usize,
    delimiter: Option<char>,
    /// It has bindings as they were written before single braces, so a single brace in it is text. In a page without,
    /// it may be a binding as they're written now.
    bound: bool,
    /// It has some as they're written now too: it was upgraded before, with something left for a person. So what reads as
    /// a binding in it is one.
    begun: bool,
    out: &'a mut Vec<Found>,
}

/// Whether `body`, in single braces, can't be a binding as they're written now: JSON, code, `{0}`.
fn is_own(body: &str) -> bool {
    let body = body.trim();
    let number = body.starts_with(|c: char| c.is_ascii_digit()) && body.parse::<f64>().is_ok();
    !is_block(body) && (number || !Model::is_expression(body))
}

/// Whether `body` opens, parts or closes a block: `if ready`, `for p in players key p.id`, `else`, `/for`.
fn is_block(body: &str) -> bool {
    let (word, rest) = body.split_once(char::is_whitespace).unwrap_or((body, ""));
    match word {
        "if" => Model::is_expression(rest),
        "else" => rest.is_empty() || is_block(rest.trim_start()),
        "for" => rest.contains(" in ") && !rest.contains(';'),
        "/if" | "/for" => rest.is_empty(),
        _ => false,
    }
}

/// Whether `text` has what only a page has whose bindings are in single braces.
fn has_new(text: &str) -> bool {
    text.match_indices('{').any(|(i, _)| {
        let rest = &text[i..];
        let block = || rest[1..].split_once('}').is_some_and(|(body, _)| is_block(body.trim()));
        !rest.starts_with("{{") && (written_now(rest).is_some() || block())
    })
}

/// How long what `rest` starts with is, when it's a binding, as they were written or as they are now, and not text: one in
/// double braces, `{raw}…{/raw}`, `{json({…})}`, or a brace in quotes.
fn written_now(rest: &str) -> Option<usize> {
    let to = |end: &str| rest.find(end).map(|i| i + end.len());
    if rest.starts_with("{{") {
        return Some(to("}}").unwrap_or(rest.len()));
    }
    if rest.starts_with("{raw}") {
        return to("{/raw}");
    }
    if rest.starts_with("{json(") {
        return to(")}");
    }
    ["{'{'}", "{'}'}", "{\"{\"}", "{\"}\"}"]
        .iter()
        .find(|k| rest.starts_with(**k))
        .map(|k| k.len())
}

/// How long the block that `rest` starts with is, `{ if a { b } }`, when it's whole and has no binding in it.
fn block(rest: &str) -> Option<usize> {
    let mut inside = 0;
    for (i, c) in rest.char_indices() {
        match c {
            '{' if i > 0 && written_now(&rest[i..]).is_some() => return None,
            '{' => inside += 1,
            '}' if inside <= 1 => return (inside == 1).then_some(i + 1),
            '}' => inside -= 1,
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

    fn braces(&mut self, range: Range<usize>) {
        let mut i = range.start;
        while let Some(begin) = find_old_braces(&self.text[i..range.end]) {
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

    /// The braces that are the page's own text, in `range`: they'd be read as bindings now. They go between `{raw}` and
    /// `{/raw}`, from the first to the last with no binding between. `quote` is one that can be written there.
    fn own_braces(&mut self, range: Range<usize>, quote: char) {
        if !self.bound {
            return;
        }
        let (text, mut i) = (self.text, range.start);
        let mut run: Option<Range<usize>> = None;
        while let Some(begin) = text[i..range.end].find(['{', '}']) {
            let start = i + begin;
            let rest = &text[start..range.end];
            if let Some(len) = written_now(rest) {
                self.keep(run.take(), quote);
                i = start + len;
                continue;
            }
            let body = rest[1..].find(['{', '}']).map(|end| &rest[1..1 + end]);
            let whole = rest.starts_with('{') && body.is_some_and(|b| rest[1 + b.len()..].starts_with('}'));
            if let Some(body) = body.filter(|b| whole && !is_own(b)) {
                i = start + body.len() + 2;
                self.keep(run.take(), quote);
                if self.begun {
                    continue;
                }
                self.push(
                    start..i,
                    What::Left(format!(
                        "`{{{body}}}` is a binding now. If it was text, write `{{raw}}{{{body}}}{{/raw}}`"
                    )),
                );
                continue;
            }
            // Code has all that's in its braces, but for the bindings there.
            i = start + block(rest).unwrap_or(1);
            run = Some(run.map_or(start, |r| r.start)..i);
        }
        self.keep(run, quote);
    }

    /// Writes the braces in `run` as text.
    fn keep(&mut self, run: Option<Range<usize>>, quote: char) {
        let Some(run) = run else { return };
        let what = if self.delimiter.is_some() {
            // In a string of a program's, which may have escapes, or braces that the program puts values in.
            What::Left("braces are read as bindings now. To show them, put `{raw}` before and `{/raw}` after".into())
        } else if run.len() == 1 {
            What::Change(format!("{{{quote}{}{quote}}}", &self.raw[run.clone()]))
        } else {
            What::Change(format!("{{raw}}{}{{/raw}}", &self.raw[run.clone()]))
        };
        self.push(run, what);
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
                // What an `on...` attribute says isn't read for braces.
                if !old.starts_with("on") {
                    let single = self.text[..a.value.start].ends_with('\'');
                    self.own_braces(a.value.clone(), if single { '"' } else { '\'' });
                }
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
