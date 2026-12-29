//! Pseudo-localization: a page in a made-up language that anyone can read, whose words are as long as a translation's
//! may be. What stays as it was isn't translated, and what doesn't fit wouldn't in German either.

use std::rc::Rc;

use super::expr::{self, Expr};
use super::translation::{fill, own_text};
use super::{Found, Model, Op, Seg, Translation};
use crate::bind::Bindings;
use crate::document::{Document, NodeId};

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
    pub attribute: Option<Rc<str>>,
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

/// `text` taken apart into what's in `{{braces}}`, with them, and what's between.
fn pieces(text: &str) -> impl Iterator<Item = (&str, bool)> {
    let mut rest = text;
    std::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        let (len, value) = match rest.find("{{") {
            Some(0) => (rest.find("}}").map_or(rest.len(), |i| i + 2), true),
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

impl Found {
    /// Lists what `op` says, if that's what is looked for.
    pub(super) fn say(&mut self, doc: &Document, node: NodeId, op: &Op) {
        let Some(said) = &mut self.said else { return };
        match op {
            Op::Text(segs) => {
                let text = doc.tree().get(node).and_then(|n| n.text()).unwrap_or("");
                let mut exprs = segs.iter().filter_map(|s| match s {
                    Seg::Expr(e) => Some(e),
                    Seg::Lit(_) => None,
                });
                let mut first = None;
                let parts = pieces(text)
                    .map(|(piece, value)| match value.then(|| message(exprs.next()?)).flatten() {
                        Some((key, part)) => {
                            first.get_or_insert(key);
                            part
                        }
                        None => Part::Plain(piece.to_owned()),
                    })
                    .collect();
                if let Some(key) = first {
                    said.push(Said {
                        node,
                        attribute: None,
                        key,
                        parts,
                    });
                }
            }
            Op::Attr(name, e) => {
                if let Some((key, part)) = message(e) {
                    said.push(Said {
                        node,
                        attribute: Some(name.clone()),
                        key,
                        parts: vec![part],
                    });
                }
            }
            Op::T(t) => {
                if let Some(node) = own_text(doc, node) {
                    let args = t.args.iter().map(|(name, _)| name.clone()).collect();
                    said.push(Said {
                        node,
                        attribute: None,
                        key: t.key.to_string(),
                        parts: vec![Part::Message(t.own.to_string(), args)],
                    });
                }
            }
            _ => {}
        }
    }
}

impl Model {
    /// All that a page no model is bound to yet asks a translator for, in the page's order.
    pub(crate) fn said(doc: &Document) -> Vec<Said> {
        let model = Model::new(&Bindings::new());
        model.set_accepts_late_names(true);
        let mut found = Found {
            said: Some(Vec::new()),
            ..Found::default()
        };
        model.walk(doc, doc.tree().root(), &mut Vec::new(), None, &mut found);
        found.said.unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bind::Model;
    use crate::document::Viewport;

    #[test]
    fn words_get_longer_and_values_stay() {
        assert_eq!(pseudo("New game", &[]), "[Ñééééŵ ğááámééé]");
        assert_eq!(pseudo(" {n} of {{m}} ", &["n"]), " [{n} ööööf {{m}}] ");
        assert_eq!(pseudo("  ", &[]), "  ");
        assert_eq!(pseudo("設定", &[]), "[設定設定]", "writing with no vowels of ours");
        let long = "Press any key to go on with the game you left at the river";
        let grown = pseudo(long, &[]).chars().count() as f32 / long.len() as f32;
        assert!((1.2..1.5).contains(&grown), "{grown}");
    }

    /// A game can show itself so while it runs, with its values in place.
    #[test]
    fn a_running_page_is_shown_in_it() {
        let mut doc = Document::from_html(
            "p.html",
            "<p>{{t('coins', '{count} coin', plural: '{count} coins', count: gold)}}</p><b>{{t('quit')}}</b>",
        );
        let mut binds = Bindings::new();
        let gold = binds.var(3);
        let model = Model::new(&binds);
        model.value("gold", &gold);
        model.translate(|asked| Some(asked.pseudo()));
        let root = doc.tree().root();
        assert!(model.bind(&mut binds, &mut doc, root).errors.is_empty());
        let mut texts = || {
            binds.flush(&mut doc);
            _ = doc.update(Viewport {
                width: 300.0,
                height: 200.0,
                auto_height: false,
            });
            let tree = doc.tree();
            let all = tree.descendants(tree.root());
            all.filter_map(|n| Some(tree.node(n).text()?.to_owned()))
                .collect::<Vec<_>>()
        };
        assert_eq!(texts(), ["[3 çööööîîîñš]", "[qûûûîîîţ]"]);
        gold.set(1);
        assert_eq!(texts()[0], "[1 çöööîîîñ]");
    }

    #[test]
    fn only_words_are_to_translate() {
        for (text, words) in [
            ("Play", true),
            ("{{gold}}", false),
            ("40 x 3", false),
            ("設定", true),
            ("A", false),
        ] {
            assert_eq!(has_words(text), words, "{text}");
        }
    }
}
