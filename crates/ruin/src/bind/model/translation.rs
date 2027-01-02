//! The host-owned translation boundary. Ruin does not load resources or select locales: it asks for a message by its
//! key, and shows the page's own words when nobody has it.

use std::cell::Cell;
use std::fmt::Write as _;

use super::expr::{self, Expr};
use super::{Model, Value, markup};
use crate::document::{Document, NodeId};
use crate::dom::markup::braces_start;

/// A typed, named message argument. Names are unique within a request, in markup order.
#[derive(Clone, Debug, PartialEq)]
pub struct TranslationArg<'a> {
    pub name: &'a str,
    pub value: Value,
}

/// A message value or attribute to format. All references last for the callback only.
/// Numbers remain numbers for plural selection; strings may contain Unicode isolation marks.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct Translation<'a> {
    pub key: &'a str,
    pub attribute: Option<&'a str>,
    /// The page's own words for it, in the language the page is written in, with an argument's name in braces where its
    /// value goes: `Hold {used} of {size}`. `None` where the page has none, as in `t('hold')`.
    pub source: Option<&'a str>,
    /// The page's own words for every `count` but one, where it has both: `{count} coins` in
    /// `t('coins', '{count} coin', plural: '{count} coins', count: gold)`.
    pub plural: Option<&'a str>,
    pub args: &'a [TranslationArg<'a>],
}

impl<'a> Translation<'a> {
    /// One the page has no words of its own for, such as for a test of a translator. Set the other fields after.
    pub fn new(key: &'a str, args: &'a [TranslationArg<'a>]) -> Translation<'a> {
        Translation {
            key,
            attribute: None,
            source: None,
            plural: None,
            args,
        }
    }

    /// Reads a named argument without converting its type.
    pub fn arg(&self, name: &str) -> Option<&Value> {
        self.args.iter().find(|a| a.name == name).map(|a| &a.value)
    }

    /// What's shown when no translator or message exists: the page's own words with the arguments' values in them, or
    /// `key` or `key.attribute` where it has none.
    pub fn fallback(&self) -> String {
        match (self.words(), self.attribute) {
            (Some(words), _) => fill(words, self.args),
            (None, Some(attribute)) => format!("{}.{attribute}", self.key),
            (None, None) => self.key.to_owned(),
        }
    }

    /// The page's own words for this count, with the arguments' names in braces.
    pub(super) fn words(&self) -> Option<&str> {
        let one = match self.arg("count") {
            Some(Value::Num(n)) => *n == 1.0,
            Some(Value::Str(s)) => &**s == "1",
            _ => false,
        };
        self.plural.filter(|_| !one).or(self.source)
    }
}

/// A message a page asks its translator for, as [`Model::messages`] lists them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub key: String,
    pub attribute: Option<String>,
    /// The page's own words for it, as in [`Translation::source`].
    pub source: Option<String>,
    /// Those for every `count` but one, as in [`Translation::plural`].
    pub plural: Option<String>,
    /// The arguments' names, in markup order.
    pub args: Vec<String>,
    /// The element or the text that asks, and its place in the page: `hud.html:12:5`, or nothing for markup made as the
    /// program runs.
    pub node: NodeId,
    pub place: String,
}

/// `text` with the value of each argument in place of its name in braces. Braces around anything else stay.
pub(super) fn fill(text: &str, args: &[TranslationArg<'_>]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        rest = &rest[open..];
        let found = rest[1..].find('}').and_then(|close| {
            let name = rest[1..=close].trim();
            Some((args.iter().find(|a| a.name == name)?, close + 2))
        });
        let taken = match found {
            Some((arg, taken)) => {
                _ = write!(out, "{}", arg.value);
                taken
            }
            None => {
                out.push('{');
                1
            }
        };
        rest = &rest[taken..];
    }
    out + rest
}

impl Model {
    /// Every message that the markup of `root` and what's in it asks a translator for, in the page's order, with the page's
    /// own words for it: for a tool that gathers what there is to translate. A message is there once for each place it's
    /// asked for in. One whose key is worked out as the page runs, `t(kind)`, isn't there, and markup that can't be read is
    /// left to [`Model::bind`] to tell of.
    ///
    /// ```
    /// use ruin::bind::Model;
    /// use ruin::document::Document;
    ///
    /// let doc = Document::from_html("menu.html", "<h1>{{t('hold', 'Hold {used} of {size}', used: used, size: size)}}</h1>");
    /// let messages = Model::messages(&doc, doc.tree().root());
    /// assert_eq!((messages[0].key.as_str(), messages[0].source.as_deref()), ("hold", Some("Hold {used} of {size}")));
    /// assert_eq!(messages[0].place, "menu.html:1:5");
    /// ```
    pub fn messages(doc: &Document, root: NodeId) -> Vec<Message> {
        let mut messages = Vec::new();
        for w in written(doc, root) {
            for e in w.expressions() {
                expr::walk(&e, &mut |e| messages.extend(Message::of(e, w.node)));
            }
        }
        for m in &mut messages {
            m.place = doc.written_at(m.node).unwrap_or_default();
        }
        messages
    }
}

impl Message {
    /// The one `e` asks for, if it's one whose key is written in the page.
    fn of(e: &Expr, node: NodeId) -> Option<Message> {
        let Expr::Translate {
            key,
            attribute,
            source,
            plural,
            args,
        } = e
        else {
            return None;
        };
        let Expr::Lit(key) = &**key else { return None };
        let attribute = match attribute.as_deref() {
            None => None,
            Some(Expr::Lit(a)) => Some(a.to_string()),
            Some(_) => return None,
        };
        Some(Message {
            key: key.to_string(),
            attribute,
            source: source.as_deref().map(Into::into),
            plural: plural.as_deref().map(Into::into),
            args: args.iter().map(|(name, _)| name.clone()).collect(),
            node,
            place: String::new(),
        })
    }
}

/// A text or an attribute of the page that has expressions in it, as it's written.
pub(super) struct Written<'a> {
    pub node: NodeId,
    /// The attribute's name.
    pub attribute: Option<&'a str>,
    pub text: &'a str,
}

/// Every one in `root` and what's in it, in the page's order, in each branch, loop and component too: nothing is bound, so
/// what it reads isn't looked up.
pub(super) fn written(doc: &Document, root: NodeId) -> Vec<Written<'_>> {
    let (tree, atoms) = (doc.tree(), doc.atoms());
    let mut out = Vec::new();
    let mut add = |node, attribute, text| {
        out.push(Written { node, attribute, text });
    };
    for node in std::iter::once(root).chain(tree.descendants(root)) {
        let Some(n) = tree.get(node) else { continue };
        if let Some(text) = n.text().filter(|t| braces_start(t).is_some()) {
            // What a control shows of its own, such as its placeholder, is its attribute's or its option's.
            let shown =
                |tag: &str| tag.starts_with("ruin-") || matches!(tag, "input" | "script" | "style" | "textarea");
            let parent = n.parent().and_then(|p| tree.element(p));
            if parent.is_none_or(|e| !shown(atoms.name(e.tag))) {
                add(node, None, text);
            }
        }
        let Some(e) = n.element() else { continue };
        for a in e.attrs.iter() {
            let (name, value) = (atoms.name(a.name), a.value.as_str());
            let own = name == "state" && atoms.name(e.tag) == "template";
            if own || braces_start(value).is_some() && (!name.starts_with("on") || name.starts_with("on:")) {
                add(node, Some(name), value);
            }
        }
    }
    out
}

impl Written<'_> {
    /// What it reads, in order. What can't be read is left out.
    fn expressions(&self) -> Vec<Expr> {
        let sites = Cell::new(0);
        if self.attribute == Some("state") && braces_start(self.text).is_none() {
            let values = expr::state(self.text, &sites).unwrap_or_default();
            return values.into_iter().filter_map(|(_, e)| e).collect();
        }
        let event = self.attribute.is_some_and(|a| a.starts_with("on:"));
        let mut out = Vec::new();
        for field in markup::fields(self.text)
            .map_while(Result::ok)
            .filter(|f| f.raw.is_none())
        {
            if event {
                let steps = expr::steps(field.body, &sites).unwrap_or_default();
                out.extend(steps.into_iter().map(|s| match s {
                    expr::Step::Call(e) | expr::Step::Set(_, e) => e,
                }));
            } else {
                out.extend(expression(field.body));
            }
        }
        out
    }
}

/// What the braces around `body` read: a value, a branch's condition or what a `let` names. A loop's list has no words.
pub(super) fn expression(body: &str) -> Option<Expr> {
    let body = body.trim();
    let after = |word: &str| body.strip_prefix(word).filter(|r| r.starts_with(char::is_whitespace));
    let src = match after("if").or_else(|| after("else").and_then(|r| r.trim_start().strip_prefix("if "))) {
        Some(condition) => condition,
        None => after("let").map_or(Some(body), |named| Some(named.split_once('=')?.1))?,
    };
    expr::parse(src, &Cell::new(0)).ok()
}
