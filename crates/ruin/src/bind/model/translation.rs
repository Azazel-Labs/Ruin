//! The host-owned translation boundary. Ruin does not load resources or select locales: it asks for a message by its
//! key, and shows the page's own words when nobody has it.

use std::fmt::Write as _;

use super::expr::{self, Expr, Names as _};
use super::{Env, Found, Model, Op, Scope, Seg, Value};
use crate::bind::Bindings;
use crate::document::{Document, NodeId};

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

/// `text` on one line, without the spaces that only lay out the markup: what a translator gets to see.
fn one_line(text: &str) -> String {
    text.split_ascii_whitespace().collect::<Vec<_>>().join(" ")
}

/// The text a `data-t` on `node` translates, where the page has words there: the first of its own that isn't blank.
pub(super) fn own_text(doc: &Document, node: NodeId) -> Option<NodeId> {
    let tree = doc.tree();
    tree.children(node).find(|&c| {
        let text = tree.get(c).and_then(|c| c.text());
        text.is_some_and(|t| !t.trim_ascii().is_empty())
    })
}

/// Whether a `data-t` on the element that `text` is in translates it.
pub(super) fn is_own(doc: &Document, text: NodeId) -> bool {
    let Some(parent) = doc.tree().get(text).and_then(|t| t.parent()) else {
        return false;
    };
    attribute(doc, parent, "data-t").is_some() && own_text(doc, parent) == Some(text)
}

fn attribute<'a>(doc: &'a Document, node: NodeId, name: &str) -> Option<&'a str> {
    let atoms = doc.atoms();
    let attrs = &doc.tree().get(node)?.element()?.attrs;
    let a = attrs.iter().find(|a| atoms.name(a.name) == name)?;
    Some(a.value.as_str())
}

/// `e`, bound to `node`'s attribute `name`: a `t` or `t_attr` with no words of its own has those the attribute is written
/// with, as in `<input placeholder="Search" data-attr-placeholder="t('search')">`.
pub(super) fn with_own(doc: &Document, node: NodeId, name: &str, mut e: Expr) -> Expr {
    if let Expr::Translate { source, .. } = &mut e
        && source.is_none()
    {
        *source = attribute(doc, node, name).map(Into::into);
    }
    e
}

/// What `data-t` binds: a message, and the element's own words for when nobody has it.
pub(super) struct Translated {
    pub(super) key: Box<str>,
    /// The words as they're written, but for each `{{name}}`, which is `{name}` here. Empty when there are none.
    pub(super) own: Box<str>,
    /// The same on one line.
    source: Option<Box<str>>,
    pub(super) args: Vec<(String, Expr)>,
}

impl Translated {
    /// What the element says.
    pub fn text(&self, env: &Env<'_>) -> String {
        let args: Vec<_> = self
            .args
            .iter()
            .map(|(name, value)| TranslationArg {
                name,
                value: env.eval(value),
            })
            .collect();
        let request = Translation {
            key: &self.key,
            attribute: None,
            source: self.source.as_deref(),
            plural: None,
            args: &args,
        };
        env.translate(request).unwrap_or_else(|| match self.source {
            Some(_) => fill(&self.own, &args),
            None => request.fallback(),
        })
    }
}

impl Model {
    /// Reads `data-t="key"` and the words of its element, whose `{{name}}`s are the message's arguments.
    pub(super) fn translated(
        &self,
        doc: &Document,
        node: NodeId,
        key: &str,
        scope: Option<&Scope>,
    ) -> Result<Translated, String> {
        let text = own_text(doc, node)
            .and_then(|n| doc.tree().node(n).text())
            .unwrap_or("");
        let mut own = String::with_capacity(text.len());
        let mut args: Vec<(String, Expr)> = Vec::new();
        for seg in self.segments(doc, node, text, scope)? {
            let e = match seg {
                Seg::Lit(t) => {
                    own.push_str(&t);
                    continue;
                }
                Seg::Expr(e) => e,
            };
            let Expr::Name(name, field) = &e else {
                return Err(
                    "a value in translated text is a name, as in `{{gold}}`: write one that's worked out as `{{t('key', \
                     '{total} gold', total: gold * 2)}}`, without `data-t`"
                        .into(),
                );
            };
            let name = match field {
                Some(f) => format!("{}_{}", &**name, f.replace('.', "_")),
                None => name.to_string(),
            };
            _ = write!(own, "{{{name}}}");
            match args.iter().find(|a| a.0 == name) {
                None => args.push((name, e)),
                Some((_, same)) if *same == e => {}
                Some(_) => return Err(format!("two values would both be `{name}` to a translator")),
            }
        }
        let source = one_line(&own);
        Ok(Translated {
            key: key.into(),
            own: own.into(),
            source: (!source.is_empty()).then(|| source.into()),
            args,
        })
    }

    /// Every message that the markup of `root` and what's in it asks a translator for, in the page's order, with the page's
    /// own words for it: for a tool that gathers what there is to translate. A message is there once for each place it's
    /// asked for in. One whose key is worked out as the page runs, `t(kind)`, isn't there, and markup that can't be read is
    /// left to [`Model::bind`] to tell of.
    ///
    /// ```
    /// use ruin::bind::Model;
    /// use ruin::document::Document;
    ///
    /// let doc = Document::from_html("menu.html", r#"<h1 data-t="hold">Hold {{used}} of {{size}}</h1><b>{{t('quit', 'Quit')}}</b>"#);
    /// let messages = Model::messages(&doc, doc.tree().root());
    /// assert_eq!((messages[0].key.as_str(), messages[0].source.as_deref()), ("hold", Some("Hold {used} of {size}")));
    /// assert_eq!((messages[1].key.as_str(), messages[1].source.as_deref()), ("quit", Some("Quit")));
    /// assert_eq!(messages[0].place, "menu.html:1:1");
    /// ```
    pub fn messages(doc: &Document, root: NodeId) -> Vec<Message> {
        let model = Model::new(&Bindings::new());
        model.set_accepts_late_names(true);
        let mut found = Found {
            messages: Some(Vec::new()),
            ..Found::default()
        };
        model.walk(doc, root, &mut Vec::new(), None, &mut found);
        found.messages.unwrap_or_default()
    }
}

impl Found {
    /// Lists the messages `op` asks for, if that's what is looked for.
    pub(super) fn note(&mut self, doc: &Document, node: NodeId, op: &Op) {
        let Some(messages) = &mut self.messages else { return };
        let place = || doc.written_at(node).unwrap_or_default();
        let mut of = |e: &Expr| {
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
                let Expr::Lit(key) = &**key else { return };
                let attribute = match attribute.as_deref() {
                    None => None,
                    Some(Expr::Lit(a)) => Some(a.to_string()),
                    Some(_) => return,
                };
                messages.push(Message {
                    key: key.to_string(),
                    attribute,
                    source: source.as_deref().map(Into::into),
                    plural: plural.as_deref().map(Into::into),
                    args: args.iter().map(|(name, _)| name.clone()).collect(),
                    node,
                    place: place(),
                });
            });
        };
        match op {
            Op::Text(segs) => segs.iter().for_each(|s| match s {
                Seg::Expr(e) => of(e),
                Seg::Lit(_) => {}
            }),
            Op::Show(e) | Op::Class(_, e) | Op::Attr(_, e) | Op::Value(e) | Op::Checked(e) => of(e),
            Op::Style(style) => of(&style.value),
            Op::On(calls) => calls.args.iter().for_each(of),
            Op::T(t) => messages.push(Message {
                key: t.key.to_string(),
                attribute: None,
                source: t.source.as_deref().map(Into::into),
                plural: None,
                args: t.args.iter().map(|(name, _)| name.clone()).collect(),
                node,
                place: place(),
            }),
        }
    }
}
