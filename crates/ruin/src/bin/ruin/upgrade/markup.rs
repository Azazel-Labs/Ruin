//! Old names in HTML: its style sheets, `style` attributes, attributes and scripts. It reads tags as they're written, so a
//! template with holes in it, or half a page in a string, is fine.

use std::ops::Range;

use super::code::{self, Language};
use super::controls::Controls;
use super::css::{Css, Found, What};
use super::rules::{Kind, Rule};

/// One attribute: its name, and its value without quotes.
pub struct Attribute {
    pub name: Range<usize>,
    pub value: Range<usize>,
    pub end: usize,
}

/// What `text` is made of, as far as an upgrade cares.
pub enum Piece {
    Tag {
        name: Range<usize>,
        attributes: Vec<Attribute>,
        end: usize,
        close: Option<Range<usize>>,
    },
    Text(Range<usize>),
    /// What's in a `<style>`.
    Style(Range<usize>),
    Script(Range<usize>),
}

/// Whether `text` has a tag in it.
pub fn looks_like(text: &str) -> bool {
    text.as_bytes()
        .windows(2)
        .any(|w| w[0] == b'<' && w[1].is_ascii_alphabetic())
}

pub fn pieces(text: &str) -> Vec<Piece> {
    let b = text.as_bytes();
    let mut out: Vec<Piece> = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let k = ruin::dom::markup::text_end(&text[i..]);
        if k > 0 {
            out.push(Piece::Text(i..i + k));
            if i + k == b.len() {
                break;
            }
        }
        i += k + 1;
        if text[i..].starts_with("!--") {
            i = text[i..].find("-->").map_or(b.len(), |e| i + e + 3);
            continue;
        }
        if text[i..].starts_with('/') {
            let Some(end) = text[i..].find('>').map(|j| i + j) else {
                break;
            };
            let tag = text[i + 1..end].trim();
            if let Some(&index) = stack.last()
                && let Piece::Tag { name, close, .. } = &mut out[index]
                && text[name.clone()].eq_ignore_ascii_case(tag)
            {
                *close = Some(i - 1..end + 1);
                stack.pop();
            }
            i = end + 1;
            continue;
        }
        if !b.get(i).is_some_and(u8::is_ascii_alphabetic) {
            continue;
        }
        let name = i..run(b, i, |c| !c.is_ascii_whitespace() && c != b'>' && c != b'/');
        i = name.end;
        let mut attributes = Vec::new();
        loop {
            i = run(b, i, |c| c.is_ascii_whitespace() || c == b'/');
            if i >= b.len() || b[i] == b'>' {
                break;
            }
            let from = i;
            i = run(b, i + 1, |c| !c.is_ascii_whitespace() && !b"=>/".contains(&c));
            let attribute = from..i;
            let eq = run(b, i, |c| c.is_ascii_whitespace());
            let mut value = i..i;
            if b.get(eq) == Some(&b'=') {
                i = run(b, eq + 1, |c| c.is_ascii_whitespace());
                if let Some(&q @ (b'"' | b'\'')) = b.get(i) {
                    value = i + 1..run(b, i + 1, |c| c != q);
                    i = (value.end + 1).min(b.len());
                } else {
                    value = i..run(b, i, |c| !c.is_ascii_whitespace() && c != b'>');
                    i = value.end;
                }
            }
            attributes.push(Attribute {
                name: attribute,
                value,
                end: i,
            });
        }
        let start = (i + 1).min(b.len());
        let complete = i < b.len();
        let empty = complete
            && (text[..i].ends_with('/') || ruin::dom::markup::is_void(&text[name.clone()].to_ascii_lowercase()));
        i = start;
        if complete && !empty {
            stack.push(out.len());
        }
        out.push(Piece::Tag {
            name: name.clone(),
            attributes,
            end: start,
            close: empty.then_some(start..start),
        });
        for (tag, close) in [("style", "</style"), ("script", "</script"), ("textarea", "</textarea")] {
            if text[name.clone()].eq_ignore_ascii_case(tag) {
                let body = start..text[start..].find(close).map_or(b.len(), |e| start + e);
                i = body.end;
                if tag == "textarea" {
                    break;
                }
                out.push(if tag == "style" {
                    Piece::Style(body)
                } else {
                    Piece::Script(body)
                });
            }
        }
    }
    out
}

fn run(b: &[u8], from: usize, more: impl Fn(u8) -> bool) -> usize {
    let from = from.min(b.len());
    from + b[from..].iter().take_while(|c| more(**c)).count()
}

/// Notes the form controls in `text`, and which elements have which classes and ids.
pub fn controls(text: &str, out: &mut Controls) {
    for piece in pieces(text) {
        if let Piece::Tag { name, attributes, .. } = piece {
            out.add(
                &text[name],
                attributes
                    .iter()
                    .map(|a| (&text[a.name.clone()], &text[a.value.clone()])),
            );
        }
    }
}

/// Finds the old names in `text`, which starts `at` in its file.
pub fn find(text: &str, at: usize, rules: &[Rule], controls: &Controls, out: &mut Vec<Found>) {
    let css = |r: Range<usize>, out: &mut Vec<Found>| {
        Css {
            rules,
            controls,
            at: at + r.start,
            in_code: false,
        }
        .find(&text[r], out);
    };
    for piece in pieces(text) {
        match piece {
            Piece::Text(_) => {}
            Piece::Style(r) => css(r, out),
            Piece::Script(r) => code::find(&text[r.clone()], at + r.start, Language::Script, rules, controls, out),
            Piece::Tag { attributes, .. } => {
                for a in attributes {
                    let name = &text[a.name.clone()];
                    if name.eq_ignore_ascii_case("style") {
                        css(a.value, out);
                    } else if let Some(r) = rules.iter().find(|r| r.kind == Kind::Attribute && r.old == name) {
                        let span = a.name.start + at..a.name.end + at;
                        out.push(Found {
                            span,
                            what: What::Change(r.new.into()),
                        });
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::upgrade::{apply, rules::rules};

    #[test]
    fn a_page() {
        let rules = rules(crate::upgrade::rules::TESTS, None).unwrap();
        let page = "<!-- <a navscope> -->\n<style>\n  .sw ruin-check { width: 1px }\n</style>\n\
                    <div navscope style='-ruin-curve: 1px'>a < b, navscope</div>\n<input class=\"sw big\" type=checkbox checked>\n\
                    <script>el.style = \"-ruin-curve: 2px\"; // -ruin-curve\n</script>";
        let mut known = Controls::default();
        controls(page, &mut known);
        let mut out = Vec::new();
        find(page, 0, &rules, &known, &mut out);
        let want = page
            .replace(".sw ruin-check", ".sw::checkmark")
            .replace("<div navscope style='-ruin-curve", "<div nav-scope style='-ruin-bend")
            .replace("\"-ruin-curve", "\"-ruin-bend");
        assert_eq!(apply(page, &out), want);
    }

    #[test]
    fn half_a_page_ends() {
        for text in [
            "<",
            "<a",
            "<a b",
            "<a b=",
            "<a b=\"",
            "<style",
            "<style>",
            "<a b='c",
            "<é",
            "<a é=ü>",
        ] {
            pieces(text);
        }
    }
}
