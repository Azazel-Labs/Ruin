//! Single braces that were probably meant to be two: text to Ruin, so the page shows `{gold}` as it's written.
use super::*;
use crate::dom::diag::Diagnostic;
use crate::dom::markup::{braces_end, braces_start, is_custom_element_name};
use crate::dom::{SourceId, Span};
use crate::hash::FastSet;

/// The names `src` has outside its quotes, but for fields and functions: `a` and `b` of `a.hp + cost(b)`.
fn names(src: &str, out: &mut FastSet<String>) {
    let (mut quote, mut field) = (None, false);
    let mut at = 0;
    while let Some(c) = src[at..].chars().next() {
        if quote.is_some() || !(c.is_alphabetic() || c == '_') {
            match quote {
                Some(q) if q == c => quote = None,
                None if matches!(c, '\'' | '"') => quote = Some(c),
                _ => {}
            }
            field = c == '.' || field && c.is_whitespace();
            at += c.len_utf8();
            continue;
        }
        let len = (src[at..].find(|c: char| !c.is_alphanumeric() && c != '_')).unwrap_or(src.len() - at);
        let name = &src[at..at + len];
        at += len;
        let called = src[at..].trim_start().starts_with('(');
        if !field
            && !called
            && Model::is_name(name)
            && !matches!(name, "if" | "else" | "for" | "in" | "key" | "let" | "raw")
        {
            out.insert(name.into());
        }
        field = false;
    }
}

/// Each `{…}` in `text` that no double braces have, with where it is. One in another isn't looked at.
fn singles(text: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    let mut at = 0;
    // Where the next `}` is, and whether a `{{/raw}}` is left: each is looked for once, however many open before it.
    let (mut close, mut raws) = (0, true);
    while let Some(i) = text[at..].find('{') {
        at += i;
        let rest = &text[at..];
        if rest.starts_with("{{") {
            if let Some(raw) = rest.strip_prefix("{{raw}}").filter(|_| raws) {
                if let Some(len) = raw.find("{{/raw}}") {
                    at += "{{raw}}{{/raw}}".len() + len;
                    continue;
                }
                raws = false;
            }
            // One that nothing closes is an error of its own.
            let Some(end) = braces_end(text, at) else { break };
            at = end;
            continue;
        }
        if close <= at {
            let Some(end) = rest.find('}') else { break };
            close = at + end;
        }
        // `{a {b} c}` is no expression, and `b` may be one.
        let body = &text[at + 1..close];
        if !body.contains('{') {
            out.push((at, body));
            at = close + 1;
        } else {
            at += 1;
        }
    }
    out
}

/// Whether `body` reads as an expression, or starts a block, of names the page has: `gold`, `if gold > 3`.
fn is_meant(body: &str, known: &FastSet<String>) -> bool {
    let body = body.trim();
    let after = |word: &str| body.strip_prefix(word).filter(|r| r.starts_with(char::is_whitespace));
    let src = match (after("for"), after("else if").or_else(|| after("if"))) {
        (Some(header), _) => match header.split_once(" in ") {
            Some((_, list)) => list.split_once(" key ").map_or(list, |(list, _)| list),
            None => return false,
        },
        (None, Some(condition)) => condition,
        _ => match after("let").and_then(|named| named.split_once('=')) {
            Some((_, value)) => value,
            None => body,
        },
    };
    let mut read = FastSet::default();
    names(src, &mut read);
    !read.is_empty() && read.iter().all(|n| known.contains(n)) && expr::parse(src, &Cell::new(0)).is_ok()
}

/// A text or an attribute, and what's said of it.
struct Written<'a> {
    text: &'a str,
    source: Option<SourceId>,
    span: Span,
    /// The attribute's name.
    attribute: Option<&'a str>,
}

/// Adds a `single-braces` warning to `out` for each `{name}` in text or an attribute that names what the page has in
/// double braces elsewhere, and for each `on:`, `class:`, `style:` or `bind:` attribute in single ones. JSON, `{0}`,
/// scripts, style sheets and what's in `pre` and `code` are the page's own.
pub(crate) fn lints(doc: &Document, out: &mut Vec<Diagnostic>) {
    let (tree, atoms) = (doc.tree(), doc.atoms());
    let mut written = Vec::new();
    let mut known = FastSet::default();
    for n in tree.descendants(tree.root()) {
        let node = tree.node(n);
        let Some(e) = tree.element(n) else {
            let tag = |p| tree.element(p).map(|e| atoms.name(e.tag));
            let of_code = |&p: &NodeId| matches!(tag(p), Some("script" | "style" | "pre" | "code"));
            if let Some(text) = node.text().filter(|t| t.contains('{'))
                && !tree.ancestors(n).any(|p| of_code(&p))
            {
                written.push(Written {
                    text,
                    source: node.source,
                    span: node.span,
                    attribute: None,
                });
            }
            continue;
        };
        let tag = atoms.name(e.tag);
        for a in e.attrs.iter() {
            let (name, value) = (atoms.name(a.name), a.value.as_str());
            if tag == "template" && name == "state" {
                names(value, &mut known);
            } else if is_custom_element_name(tag) && !name.contains(':') {
                known.insert(name.replace('-', "_"));
            }
            if value.contains('{') && (!name.starts_with("on") || name.starts_with("on:")) {
                written.push(Written {
                    text: value,
                    source: node.source,
                    span: a.value_span,
                    attribute: Some(name),
                });
            }
        }
    }
    for w in &written {
        let mut at = 0;
        while let Some(open) = braces_start(&w.text[at..]).map(|i| at + i) {
            let Some(end) = braces_end(w.text, open) else { break };
            names(&w.text[open + 2..end - 2], &mut known);
            at = end;
        }
    }
    for w in written {
        let Some(source) = w.source else { continue };
        let bound = |a: &str| ["on:", "class:", "style:", "bind:"].iter().any(|k| a.starts_with(k));
        let whole = w.attribute.is_some_and(bound) && braces_start(w.text).is_none();
        // Where each is in the file, when the text is there as it's written.
        let file = doc
            .sources()
            .get(source)
            .text
            .get(w.span.start as usize..w.span.end as usize);
        let mut from = 0;
        let found: Vec<&str> = if whole {
            w.text.starts_with('{').then_some(w.text).into_iter().collect()
        } else {
            let meant = singles(w.text).into_iter().filter(|(_, body)| is_meant(body, &known));
            meant.map(|(open, body)| &w.text[open..open + body.len() + 2]).collect()
        };
        for all in found {
            let mut span = w.span;
            if let Some(i) = file.and_then(|f| f.get(from..)?.find(all)) {
                from += i + all.len();
                let start = w.span.start + (from - all.len()) as u32;
                span = Span {
                    start,
                    end: start + all.len() as u32,
                };
            }
            let message = format!("`{all}` is text, as a binding has two braces");
            out.push(
                Diagnostic::warning("single-braces", source, span, message).with_help(format!("write `{{{all}}}`")),
            );
        }
    }
}
