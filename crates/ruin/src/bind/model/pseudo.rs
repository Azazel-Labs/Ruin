//! Pseudo-localization: a page in a made-up language that anyone can read, whose words are as long as a translation's
//! may be. What stays as it was isn't translated, and what doesn't fit wouldn't in German either.

use std::cell::Cell;

use super::expr::{self, Expr};
use super::translation::{fill, written};
use super::{Model, Translation};
use crate::document::{Document, NodeId};
use crate::dom::markup::{braces_end, braces_start};

impl Translation<'_> {
    /// [`Translation::fallback`] in a made-up language: the page's own words between brackets, with an accent on each
    /// letter that takes one, and longer, as translations are: twice as long for a word or two, down to a third longer for a
    /// paragraph. The arguments' values stay as they are.
    ///
    /// A game shown so is one to look at before there are translations. What has no brackets isn't asked for from a
    /// translator, and what has lost one is cut off:
    ///
    /// ```
    /// # use ruin::bind::{Bindings, Model};
    /// # let model = Model::new(&Bindings::new());
    /// model.translate(|asked| Some(asked.pseudo()));
    /// ```
    pub fn pseudo(&self) -> String {
        let args: Vec<_> = self.args.iter().map(|a| a.name).collect();
        match self.words() {
            Some(own) => fill(&pseudo(own, &args), self.args),
            None => pseudo(&self.fallback(), &[]),
        }
    }
}

/// How many times as long as the text it's from a translation may be, by the text's length in letters.
fn growth(letters: usize) -> f32 {
    match letters {
        0..=10 => 2.0,
        11..=30 => 1.6,
        _ => 1.35,
    }
}

/// `text` in the made-up language, but for each of `args` in braces. The spaces around it stay outside the brackets.
pub(super) fn pseudo(text: &str, args: &[&str]) -> String {
    let inner = text.trim();
    if inner.is_empty() {
        return text.to_owned();
    }
    let start = text.len() - text.trim_start().len();
    // The letters to change, without the arguments between them.
    let mut parts: Vec<(&str, bool)> = Vec::new();
    let (mut from, mut at) = (0, 0);
    while let Some(open) = inner[at..].find('{').map(|i| at + i) {
        at = open + 1;
        if let Some(close) = inner[at..].find('}').map(|i| at + i)
            && args.contains(&inner[at..close].trim())
        {
            parts.extend([(&inner[from..open], true), (&inner[open..=close], false)]);
            (from, at) = (close + 1, close + 1);
        }
    }
    parts.push((&inner[from..], true));
    let own = || parts.iter().filter(|p| p.1).flat_map(|p| p.0.chars());
    let letters = own().filter(|c| c.is_alphanumeric()).count();
    let vowels = own().filter(|&c| is_vowel(c)).count();
    let mut more = (letters as f32 * (growth(letters) - 1.0)).round() as usize;
    let mut left = vowels;
    let mut out = String::with_capacity(text.len() * 3);
    out.push_str(&text[..start]);
    out.push('[');
    for &(part, words) in &parts {
        if !words {
            out.push_str(part);
            continue;
        }
        for c in part.chars() {
            let c2 = accented(c);
            out.push(c2);
            // Each vowel takes its share, so that the words grow and not only the text.
            if is_vowel(c) {
                let share = more.div_ceil(left);
                out.extend(std::iter::repeat_n(accented(c.to_ascii_lowercase()), share));
                (more, left) = (more - share, left - 1);
            }
        }
    }
    // Writing with no vowels of ours says its beginning again.
    let again: Vec<char> = own().filter(|c| c.is_alphanumeric()).collect();
    out.extend(again.iter().cycle().take(if vowels == 0 { more } else { 0 }));
    out.push(']');
    out.push_str(&text[start + inner.len()..]);
    out
}

fn is_vowel(c: char) -> bool {
    matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u')
}

/// `c` with an accent, as a language of Europe writes it, so that a font for games has it.
fn accented(c: char) -> char {
    const PLAIN: &str = "acdeghijklnorstuwyzACDEGHIJKLNORSTUWYZ";
    const ACCENTED: &str = "áçďéğĥîĵķļñöŕšţûŵýžÁÇĎÉĞĤÎĴĶĻÑÖŔŠŢÛŴÝŽ";
    match PLAIN.find(c) {
        Some(i) => ACCENTED.chars().nth(i).unwrap_or(c),
        None => c,
    }
}

/// Something of a page that asks a translator for its words, and those words.
#[derive(Debug)]
pub(crate) struct Said {
    /// The text, or the element whose attribute it is.
    pub node: NodeId,
    pub attribute: Option<Box<str>>,
    /// The first message in it.
    pub key: String,
    parts: Vec<Part>,
}

#[derive(Debug)]
enum Part {
    /// What isn't translated.
    Plain(String),
    Message(String, Vec<String>),
}

impl Said {
    /// It with the page's own words in place of what asks for them, `made_up` or as they are.
    pub(crate) fn text(&self, made_up: bool) -> String {
        let part = |p: &Part| match p {
            Part::Message(text, args) if made_up => pseudo(text, &args.iter().map(String::as_str).collect::<Vec<_>>()),
            Part::Message(text, _) | Part::Plain(text) => text.clone(),
        };
        self.parts.iter().map(part).collect()
    }

    /// Whether some of it is words that no translator is asked for, as `Level` is in `Level {{n}} {{t('left', 'left')}}`.
    pub(crate) fn has_plain_words(&self) -> bool {
        self.parts
            .iter()
            .any(|p| matches!(p, Part::Plain(text) if has_words(text)))
    }
}

/// Whether there's something to translate in `text`, markup as it's written: two letters beside each other, outside
/// `{{values}}`.
pub(crate) fn has_words(text: &str) -> bool {
    pieces(text).any(|(piece, value)| {
        let mut before = false;
        !value
            && piece
                .chars()
                .any(|c| std::mem::replace(&mut before, c.is_alphabetic()) && c.is_alphabetic())
    })
}

/// `text` taken apart into what's in `{{braces}}`, with them, and what's between. What `{{raw}}` has is text.
fn pieces(text: &str) -> impl Iterator<Item = (&str, bool)> {
    let mut rest = text;
    std::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        let (len, value) = match braces_start(rest) {
            Some(0) => match rest.find("{{/raw}}").filter(|_| rest.starts_with("{{raw}}")) {
                Some(end) => (end + "{{/raw}}".len(), false),
                None => (braces_end(rest, 0).unwrap_or(rest.len()), true),
            },
            Some(open) => (open, false),
            None => (rest.len(), false),
        };
        let (piece, after) = rest.split_at(len);
        rest = after;
        Some((piece, value))
    })
}

/// The first key, and the longest words, of the messages in `e`: `on ? t('on', 'On') : t('off', 'Off')` has two.
fn message(e: &Expr) -> Option<(String, Part)> {
    let mut found: Option<(String, String, Vec<String>)> = None;
    expr::walk(e, &mut |e| {
        let Expr::Translate {
            key,
            attribute,
            source,
            plural,
            args,
        } = e
        else {
            return;
        };
        let key = match (&**key, attribute.as_deref()) {
            (Expr::Lit(key), None) => key.to_string(),
            (Expr::Lit(key), Some(Expr::Lit(attribute))) => format!("{key}.{attribute}"),
            _ => return,
        };
        let words = plural.as_deref().or(source.as_deref()).unwrap_or(&key).to_owned();
        let args = args.iter().map(|(name, _)| name.clone()).collect();
        match &mut found {
            None => found = Some((key, words, args)),
            Some((_, longest, its)) if longest.len() < words.len() => (*longest, *its) = (words, args),
            Some(_) => {}
        }
    });
    found.map(|(key, words, args)| (key, Part::Message(words, args)))
}

impl Model {
    /// All that a page no model is bound to yet asks a translator for to show or read out, in the page's order: in each
    /// branch, loop and component too.
    pub(crate) fn said(doc: &Document) -> Vec<Said> {
        let mut out = Vec::new();
        for w in written(doc, doc.tree().root()) {
            // What a handler is given, or a class or a style goes by, isn't shown.
            let shown = |a: &str| !["on:", "class:", "style:", "bind:"].iter().any(|k| a.starts_with(k));
            if !w.attribute.is_none_or(shown) {
                continue;
            }
            let mut first = None;
            let parts = pieces(w.text)
                .map(|(piece, value)| {
                    // A condition or a `let` is no value, and doesn't parse as one.
                    let body = (piece.strip_prefix("{{").and_then(|p| p.strip_suffix("}}"))).filter(|_| value);
                    match body.and_then(|b| message(&expr::parse(b, &Cell::new(0)).ok()?)) {
                        Some((key, part)) => {
                            first.get_or_insert(key);
                            part
                        }
                        None => Part::Plain(piece.to_owned()),
                    }
                })
                .collect();
            if let Some(key) = first {
                out.push(Said {
                    node: w.node,
                    attribute: w.attribute.map(Into::into),
                    key,
                    parts,
                });
            }
        }
        out
    }
}

#[cfg(test)]
mod tests;
