//! What each name in the files stands for, and where else the same thing is named.

use std::ops::Range;
use std::path::Path;

use super::css::{self, CssIn, is_in_ident};
use super::infer::{Infer, Shape, members};
use super::outline::{File, From, Kind};
use super::project::{Project, Target};
use super::scan::What;
use super::words::{self, Word, word};
use super::{Edit, Place};
use crate::rnx::events;
use crate::rnx::types::Type;

/// What a name is.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Meaning {
    Target(Target),
    /// What a file calls something by an `as`.
    Alias(usize, String),
    /// A variable of file `.0`, by where it's declared.
    Local(usize, usize),
    /// A prop of a component, which is a variable in it.
    Prop((usize, usize), String),
    /// A class, and the component whose `<style>` it's of, if it's one's.
    Class(String, Option<(usize, usize)>),
    /// A `--variable` of CSS.
    Variable(String),
    /// A component that's written in HTML.
    Template(String),
    /// What every file has, or a method, and how the value is shown that it gives.
    Word(Word, Option<String>),
    /// A field of a value, and where a `type` says it.
    Field(String, String, Option<Place>),
    Element(String),
    Attribute(String),
    Event(String),
    Property(String),
    /// A name that the app gives.
    App(String),
}

/// A place where something is named.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Use {
    pub place: Place,
    pub how: How,
}

/// What a new name does there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum How {
    Plain,
    /// `#{ wide }` is `#{ wide: new }`.
    AsValue,
    /// `#{ wide }` is `#{ new: wide }`.
    AsKey,
}

impl Project {
    /// What's named at `at` of file `f`, and where that name is.
    pub fn meaning_at(&self, f: usize, at: usize) -> Option<(Meaning, Range<usize>)> {
        let file = &self.files[f];
        let first = file.tokens.partition_point(|t| t.at.end < at);
        let touching = (first..file.tokens.len()).take_while(|&i| file.tokens[i].at.start <= at);
        touching
            .filter(|&i| !matches!(file.tokens[i].what, What::Sign(_)))
            .find_map(|i| {
                let token = &file.tokens[i];
                match token.what {
                    What::Css => self.in_css(f, token.at.clone(), at, CssIn::Sheet),
                    What::Given if file.str(i.checked_sub(3)?) == "style" => {
                        self.in_css(f, token.at.clone(), at, CssIn::Attribute)
                    }
                    What::Given | What::Text => self.in_text(f, i, at),
                    // `parts` and `Panel` of `<parts::Panel>` are two.
                    What::Tag | What::Close => {
                        let name = file.str(i);
                        let end = name[at - token.at.start..]
                            .find("::")
                            .map_or(name.len(), |n| n + at - token.at.start);
                        let start = name[..end].rfind("::").map_or(0, |n| n + 2);
                        let meaning = self.tag(f, &name[..end], at)?;
                        Some((meaning, token.at.start + start..token.at.start + end))
                    }
                    _ => Some((self.meaning(f, i)?, token.at.clone())),
                }
            })
    }

    fn tag(&self, f: usize, name: &str, at: usize) -> Option<Meaning> {
        let path: Vec<_> = name.split("::").collect();
        if let Some(meaning) = self.of_path(f, &path, at) {
            return Some(meaning);
        }
        if let Some(word) = word(words::COMPONENTS, name) {
            return Some(Meaning::Word(word, None));
        }
        if self.html_components().any(|(_, n, _)| n == name) {
            return Some(Meaning::Template(name.to_owned()));
        }
        Some(Meaning::Element(name.to_owned()))
    }

    /// What `path` is, where nothing else says: an item, a module or a variable.
    fn of_path(&self, f: usize, path: &[&str], at: usize) -> Option<Meaning> {
        let file = &self.files[f];
        if let [name] = path {
            if let Some(local) = file.variable(name, at) {
                return Some(match local.from {
                    From::Prop(i) => Meaning::Prop((f, i), local.name.clone()),
                    _ => Meaning::Local(f, local.at.start),
                });
            }
            if let Some(import) = file.imports.iter().find(|i| i.name == *name)
                && import.path.last().is_some_and(|last| last != name)
            {
                return Some(Meaning::Alias(f, import.name.clone()));
            }
        }
        self.find(f, path).map(Meaning::Target)
    }

    /// What token `i` of file `f` names, which is a name of its own.
    pub fn meaning(&self, f: usize, i: usize) -> Option<Meaning> {
        let file = &self.files[f];
        let (name, token) = (file.str(i), file.tokens.get(i)?);
        match token.what {
            What::Word => {}
            What::Attribute => return self.attribute(f, i),
            What::Tag | What::Close => return self.tag(f, name, token.at.start),
            _ => return None,
        }
        let is = |back: usize, sign: char| i >= back && file.is(i - back, sign);
        if let Some(mut path) = file.use_path(i) {
            // What's after an `as` is a name for what's before it.
            if i > 0 && file.str(i - 1) == "as" {
                return Some(Meaning::Alias(f, name.to_owned()));
            }
            path.push(name.to_owned());
            let found = self.find(if path.len() == 1 { 0 } else { f }, &path);
            return Some(found.map_or_else(|| Meaning::App(path.join("::")), Meaning::Target));
        }
        if is(1, '.') && !is(2, '.') {
            return i.checked_sub(2).and_then(|last| self.member(f, last, name));
        }
        if let Some(item) = file.items.iter().position(|item| item.at == token.at) {
            return match file.items[item].kind {
                Kind::Module => self.find(f, &[name]).map(Meaning::Target),
                _ => Some(Meaning::Target(Target::Item(f, item))),
            };
        }
        if is(1, ':') && is(2, ':') {
            let path = self.path_to(f, i);
            let found = self.find(f, &path);
            return Some(found.map_or_else(|| Meaning::App(path.join("::")), Meaning::Target));
        }
        if file.is_key(i) && !file.is_short(i) {
            return None;
        }
        if let Some(meaning) = self.of_path(f, &[name], token.at.start) {
            return Some(meaning);
        }
        if let Some(import) = file.imports.iter().find(|import| import.name == name) {
            return Some(Meaning::App(import.path.join("::")));
        }
        let with_mark = format!("{name}!");
        let tables = [(words::HOOKS, name), (words::MACROS, &*with_mark), (words::TYPES, name)];
        let found = tables.into_iter().find_map(|(table, name)| word(table, name));
        found.map(|word| Meaning::Word(word, None))
    }

    /// What `.name` is, after the value that ends with token `last`.
    fn member(&self, f: usize, last: usize, name: &str) -> Option<Meaning> {
        let infer = Infer::new(self);
        let of = infer.ending_at(f, last);
        let settled = infer.settled(of.clone());
        if let Shape::Object(fields) = &settled
            && let Some((_, field)) = fields.iter().find(|(n, _)| n == name)
        {
            let at = if let Shape::Of(Type::Named(of), f) = &of {
                self.field_of(*f, of, name)
            } else {
                None
            };
            return Some(Meaning::Field(name.to_owned(), infer.code(field), at));
        }
        let word = members(&settled).into_iter().find(|w| w.name == name)?;
        let of = match &settled {
            Shape::State(it) | Shape::Reducer(it) | Shape::Ref(it) | Shape::Option(it) | Shape::List(it) => {
                infer.code(it)
            }
            _ => String::new(),
        };
        let gives = match word.gives {
            "it" => Some(of).filter(|of| of != "_" && !of.is_empty()),
            _ => None,
        };
        Some(Meaning::Word(word, gives))
    }

    /// Where the type called `of` in file `f` has its field `name`.
    fn field_of(&self, f: usize, of: &str, name: &str) -> Option<Place> {
        let (f, i) = self.type_of(f, of)?;
        let (file, item) = (&self.files[f], self.item((f, i)));
        if let Some(Type::Named(other)) = &item.of {
            return self.field_of(f, other, name).filter(|_| other != of);
        }
        let inside = file
            .tokens
            .iter()
            .enumerate()
            .filter(|(_, t)| item.all.start <= t.at.start && t.at.end <= item.all.end);
        let mut named = inside.filter(|(n, _)| file.str(*n) == name && (file.is(n + 1, ':') || file.is(n + 1, '?')));
        named.next().map(|(_, t)| Place::new(&self.paths[f], t.at.clone()))
    }

    fn attribute(&self, f: usize, i: usize) -> Option<Meaning> {
        let file = &self.files[f];
        let (name, depth) = (file.str(i), file.tokens[i].depth);
        let tag = (0..i)
            .rev()
            .find(|&t| file.tokens[t].what == What::Tag && file.tokens[t].depth < depth)?;
        let tag_name = file.str(tag);
        if let Some(Target::Item(of, item)) = self.find(f, &self.path_to(f, tag)) {
            let props = self.item((of, item)).props.as_ref();
            if props.is_some_and(|s| s.props.iter().any(|p| p.name == name)) {
                return Some(Meaning::Prop((of, item), name.to_owned()));
            }
        }
        let is_event = events::NAMES.contains(&name);
        let is_element = tag_name.starts_with(|c: char| c.is_ascii_lowercase()) || matches!(name, "key");
        Some(match is_event {
            true => Meaning::Event(name.to_owned()),
            false if is_element => Meaning::Attribute(name.to_owned()),
            false => return None,
        })
    }

    /// The class at `at` of a text, or the value that it is.
    fn in_text(&self, f: usize, i: usize, at: usize) -> Option<(Meaning, Range<usize>)> {
        let file = &self.files[f];
        if !file.is_of_class(i) {
            return None;
        }
        let word = word_at(&file.text, at, |c| !c.is_whitespace() && !matches!(c, '"' | '`' | '\''))?;
        let name = file.text[word.clone()].to_owned();
        let of = self.scope_of(f, word.start, &name);
        Some((Meaning::Class(name, of), word))
    }

    /// The component around `at` of file `f`, if its own `<style>` has class `name`.
    fn scope_of(&self, f: usize, at: usize, name: &str) -> Option<(usize, usize)> {
        let file = &self.files[f];
        let i = file
            .items
            .iter()
            .position(|i| i.kind == Kind::Function && i.all.contains(&at))?;
        let around = &file.items[i].all;
        let is_it = |class: &css::Name<'_>| {
            class.path == self.paths[f]
                && around.contains(&class.at.start)
                && class.name.strip_prefix('.') == Some(name)
        };
        self.classes().iter().any(is_it).then_some((f, i))
    }

    fn in_css(&self, f: usize, css: Range<usize>, at: usize, place: CssIn) -> Option<(Meaning, Range<usize>)> {
        let text = &self.files[f].text;
        let word = word_at(text, at, is_in_ident).filter(|w| css.start <= w.start && w.end <= css.end)?;
        let name = &text[word.clone()];
        let before = text[css.start..word.start].chars().next_back();
        let meaning = if name.starts_with("--") {
            Meaning::Variable(name.to_owned())
        } else if before == Some('.') && place == CssIn::Sheet {
            self.classes()
                .iter()
                .find(|c| c.path == self.paths[f] && c.at == word)?;
            Meaning::Class(name.to_owned(), self.scope_of(f, word.start, name))
        } else {
            let is_first = text[css.start..word.start].trim_end().ends_with(['{', ';', '}', '/']);
            let is_first = is_first || text[css.start..word.start].trim().is_empty();
            css::property(name).filter(|_| is_first && text[word.end..].trim_start().starts_with(':'))?;
            Meaning::Property(name.to_owned())
        };
        Some((meaning, word))
    }

    /// Everywhere that `of` is named, in the order of the files. Nothing for what has no end of places, as `<div>`.
    pub fn uses(&self, of: &Meaning) -> Vec<Use> {
        let mut found = vec![];
        let name = match of {
            Meaning::Target(Target::Item(f, i)) => self.item((*f, *i)).name.clone(),
            Meaning::Target(Target::File(f)) => match self.files[*f].module.last() {
                Some(name) => name.clone(),
                None => return vec![],
            },
            Meaning::Local(f, at) => match self.files[*f].locals.iter().find(|l| l.at.start == *at) {
                Some(local) => local.name.clone(),
                None => return vec![],
            },
            Meaning::Alias(_, name) | Meaning::Prop(_, name) | Meaning::Template(name) => name.clone(),
            Meaning::Class(name, scope) => return self.uses_of_class(name, *scope),
            Meaning::Variable(name) => return self.uses_of_variable(name),
            Meaning::App(path) => path.rsplit("::").next().unwrap_or_default().to_owned(),
            _ => return vec![],
        };
        for (f, file) in self.files.iter().enumerate() {
            for (i, token) in file.tokens.iter().enumerate() {
                let (text, start) = (file.str(i), token.at.start);
                let spans: Vec<Range<usize>> = match token.what {
                    What::Word | What::Attribute if text == name => vec![token.at.clone()],
                    What::Tag | What::Close => {
                        let parts = text.split("::").scan(0, |at, part| {
                            let here = *at;
                            *at += part.len() + 2;
                            Some((here, part))
                        });
                        let same = parts.filter(|(_, part)| *part == name);
                        same.map(|(at, part)| start + at..start + at + part.len()).collect()
                    }
                    _ => continue,
                };
                for span in spans {
                    let meaning = match token.what {
                        What::Tag | What::Close => self.tag(f, &text[..span.end - start], start),
                        _ => self.meaning(f, i),
                    };
                    if meaning.as_ref() == Some(of) {
                        let how = if file.is_short(i) { How::AsValue } else { How::Plain };
                        found.push(Use {
                            place: Place::new(&self.paths[f], span),
                            how,
                        });
                    }
                }
            }
        }
        if let Meaning::Template(name) = of {
            for (path, n, at) in self.html_components().filter(|(_, n, _)| n == name) {
                found.push(plain(path, at.start..at.start + n.len()));
            }
            for (path, text) in &self.pages {
                for start in ["<", "</"] {
                    let tag = format!("{start}{name}");
                    let tags = text.match_indices(&tag).map(|(i, m)| i + start.len()..i + m.len());
                    let whole = tags.filter(|at| !text[at.end..].starts_with(is_in_ident));
                    found.extend(whole.map(|at| plain(path, at)));
                }
            }
        }
        found
    }

    fn uses_of_class(&self, name: &str, scope: Option<(usize, usize)>) -> Vec<Use> {
        let mut found = vec![];
        for class in self.classes() {
            let file = self.paths.iter().position(|p| p == class.path);
            let of = file.and_then(|f| self.scope_of(f, class.at.start, name));
            if class.name.strip_prefix('.') == Some(name) && of == scope {
                found.push(plain(class.path, class.at));
            }
        }
        for (f, file) in self.files.iter().enumerate() {
            for (i, token) in file.tokens.iter().enumerate() {
                let text = file.str(i);
                let is_one = match token.what {
                    What::Word => text == name && file.is_key(i),
                    What::Given | What::Text => text.contains(name),
                    _ => false,
                };
                if !is_one || !file.is_of_class(i) || self.scope_of(f, token.at.start, name) != scope {
                    continue;
                }
                if token.what == What::Word {
                    let how = if file.is_short(i) { How::AsKey } else { How::Plain };
                    found.push(Use {
                        place: Place::new(&self.paths[f], token.at.clone()),
                        how,
                    });
                } else {
                    found.extend(
                        words_of(text, name)
                            .map(|at| plain(&self.paths[f], token.at.start + at..token.at.start + at + name.len())),
                    );
                }
            }
        }
        if scope.is_none() {
            for (path, text) in &self.pages {
                for (i, m) in text.match_indices("class=\"") {
                    let start = i + m.len();
                    let given = text[start..].split('"').next().unwrap_or_default();
                    found.extend(words_of(given, name).map(|at| plain(path, start + at..start + at + name.len())));
                }
                for (i, m) in text.match_indices(&format!("class:{name}")) {
                    if !text[i + m.len()..].starts_with(is_in_ident) {
                        found.push(plain(path, i + 6..i + m.len()));
                    }
                }
            }
        }
        found
    }

    fn uses_of_variable(&self, name: &str) -> Vec<Use> {
        let mut found = vec![];
        let texts = self.paths.iter().zip(self.files.iter().map(|f| &*f.text));
        for (path, text) in texts.chain(self.pages.iter().map(|(p, t)| (p, &**t))) {
            let all = text.match_indices(name).map(|(i, m)| i..i + m.len());
            let whole =
                all.filter(|at| !text[at.end..].starts_with(is_in_ident) && !text[..at.start].ends_with(is_in_ident));
            found.extend(whole.map(|at| plain(path, at)));
        }
        found
    }

    /// Where `of` is declared.
    pub fn declared(&self, of: &Meaning) -> Vec<Place> {
        match of {
            Meaning::Target(Target::File(f)) => vec![Place::new(&self.paths[*f], 0..0)],
            Meaning::Target(Target::Item(f, i)) => vec![Place::new(&self.paths[*f], self.item((*f, *i)).at.clone())],
            Meaning::Alias(f, name) => {
                let import = self.files[*f].imports.iter().find(|i| i.name == *name);
                let target = import.and_then(|i| self.imported(*f, i, 0));
                target.map_or(vec![], |t| self.declared(&Meaning::Target(t)))
            }
            Meaning::Local(f, at) => {
                let local = self.files[*f].locals.iter().find(|l| l.at.start == *at);
                local
                    .map(|l| Place::new(&self.paths[*f], l.at.clone()))
                    .into_iter()
                    .collect()
            }
            Meaning::Prop((f, i), name) => {
                let is_it = |l: &&super::outline::Local| l.from == From::Prop(*i) && l.name == *name;
                let local = self.files[*f].locals.iter().find(is_it);
                let at = local.map_or_else(|| self.item((*f, *i)).at.clone(), |l| l.at.clone());
                vec![Place::new(&self.paths[*f], at)]
            }
            Meaning::Class(name, scope) => {
                let mut places = vec![];
                for class in self
                    .classes()
                    .into_iter()
                    .filter(|c| c.name.strip_prefix('.') == Some(name))
                {
                    let file = self.paths.iter().position(|p| p == class.path);
                    if file.and_then(|f| self.scope_of(f, class.at.start, name)) == *scope {
                        places.push(Place::new(class.path, class.at));
                    }
                }
                places
            }
            Meaning::Variable(name) => {
                let all = self.css_variables().into_iter().filter(|v| v.name == name);
                all.map(|v| Place::new(v.path, v.at)).collect()
            }
            Meaning::Template(name) => {
                let all = self.html_components().filter(|(_, n, _)| n == name);
                all.map(|(path, _, at)| Place::new(path, at)).collect()
            }
            Meaning::Field(_, _, place) => place.clone().into_iter().collect(),
            _ => vec![],
        }
    }

    /// What can be renamed at `at` of the file that's asked about, or why it can't be.
    pub fn renamed(&self, at: usize) -> Result<(Meaning, Range<usize>), String> {
        let (meaning, span) = self
            .meaning_at(self.here, at)
            .ok_or("there's no name here that can be changed")?;
        let text = &self.file().text[span.clone()];
        Err(match &meaning {
            Meaning::Target(Target::File(_)) => "a file's name is its module's: rename the file, and its `mod`".into(),
            Meaning::Target(Target::Item(0, _)) if text == "App" => "an app starts with what's called `App`".into(),
            Meaning::App(name) => format!("`{name}` is the app's own, and has its name in Rust"),
            Meaning::Word(word, _) => format!("`{}` is a part of Ruin", word.name),
            Meaning::Field(name, ..) => format!("`{name}` is a field, and not everywhere that has it can be found"),
            Meaning::Element(_) | Meaning::Attribute(_) | Meaning::Event(_) | Meaning::Property(_) => {
                format!("`{text}` is a name that HTML or CSS has")
            }
            _ => return Ok((meaning, span)),
        })
    }

    /// The changes that give what's at `at` the name `new`, everywhere.
    pub fn rename(&self, at: usize, new: &str) -> Result<Vec<(std::path::PathBuf, Edit)>, String> {
        let (meaning, span) = self.renamed(at)?;
        let old = &self.file().text[span];
        let is_css = matches!(
            meaning,
            Meaning::Class(..) | Meaning::Variable(_) | Meaning::Template(_)
        );
        let is_name = match is_css {
            true => new.chars().all(is_in_ident) && !new.starts_with(|c: char| c.is_ascii_digit()),
            false => {
                let is_word = words::words(words::KEYWORDS).any(|w| w.name == new);
                !is_word && new.chars().all(super::scan::is_in_word) && !new.starts_with(|c: char| c.is_ascii_digit())
            }
        };
        if new.is_empty() || !is_name {
            return Err(format!("`{new}` can't be a name here"));
        }
        if matches!(meaning, Meaning::Variable(_)) && !new.starts_with("--") {
            return Err("a variable of CSS starts with `--`".into());
        }
        if matches!(meaning, Meaning::Template(_)) && !new.contains('-') {
            return Err("an HTML component has a `-` in its name".into());
        }
        let is_component = matches!(meaning, Meaning::Target(Target::Item(f, i)) if self.item((f, i)).is_component());
        if is_component && !new.starts_with(char::is_uppercase) {
            return Err("a component's name starts with a capital letter".into());
        }
        let edits = self.uses(&meaning).into_iter().map(|u| {
            // A class of an object that isn't a name in code is in quotes there.
            let key = if new.contains('-') {
                format!("\"{new}\"")
            } else {
                new.to_owned()
            };
            let in_code = is_css && self.is_word(&u.place);
            let text = match u.how {
                How::Plain if in_code => key,
                How::Plain => new.to_owned(),
                How::AsValue => format!("{old}: {new}"),
                How::AsKey => format!("{key}: {old}"),
            };
            (
                u.place.path,
                Edit {
                    span: u.place.span,
                    text,
                },
            )
        });
        Ok(edits.collect())
    }

    fn is_word(&self, place: &Place) -> bool {
        let file = self.paths.iter().position(|p| *p == place.path).map(|f| &self.files[f]);
        file.is_some_and(|f| f.tokens.iter().any(|t| t.at == place.span && t.what == What::Word))
    }
}

fn plain(path: &Path, span: Range<usize>) -> Use {
    Use {
        place: Place::new(path, span),
        how: How::Plain,
    }
}

/// The piece of `text` around `at` whose characters are all `is_in`.
fn word_at(text: &str, at: usize, is_in: impl Fn(char) -> bool) -> Option<Range<usize>> {
    let start = text[..at].trim_end_matches(&is_in).len();
    let end = text.len() - text[at..].trim_start_matches(&is_in).len();
    (start < end).then_some(start..end)
}

/// Where `name` is among the words of `text`.
fn words_of<'a>(text: &'a str, name: &'a str) -> impl Iterator<Item = usize> + 'a {
    let is_edge = |c: Option<char>| c.is_none_or(|c| !is_in_ident(c));
    text.match_indices(name).filter_map(move |(i, m)| {
        let (before, after) = (text[..i].chars().next_back(), text[i + m.len()..].chars().next());
        (is_edge(before) && is_edge(after)).then_some(i)
    })
}

impl File {
    /// What's before token `i` of a `use`: nothing for `pa` in `use pa`, and `parts` for `Me` in `use parts::{Panel, Me`.
    pub fn use_path(&self, i: usize) -> Option<Vec<String>> {
        let is_start = |i: &usize| self.tokens[*i].what == What::Word && self.str(*i) == "use";
        let start = (0..i).rev().take_while(|&i| !self.is(i, ';')).find(is_start)?;
        if self.tokens[start].depth > 0 {
            return None;
        }
        let mut outer: Vec<Vec<String>> = vec![];
        let mut path = vec![];
        for i in start + 1..i {
            match self.tokens[i].what {
                What::Word => path.push(self.str(i).to_owned()),
                What::Sign('{') => outer.push(path.clone()),
                What::Sign(',') => path = outer.last().cloned().unwrap_or_default(),
                What::Sign('}') => {
                    outer.pop();
                }
                _ => {}
            }
        }
        Some(path)
    }

    /// Whether token `i` is a name in `#{ … }`, before the `:` if it has one.
    pub fn is_key(&self, i: usize) -> bool {
        let starts = i > 0 && (self.is(i - 1, '{') || self.is(i - 1, ','));
        let ends = self.is(i + 1, ',') || self.is(i + 1, '}') || (self.is(i + 1, ':') && !self.is(i + 2, ':'));
        if !starts || !ends || self.tokens[i].what != What::Word {
            return false;
        }
        let depth = self.tokens[i].depth;
        let open = (0..i).rev().find(|&o| self.tokens[o].depth < depth);
        open.is_some_and(|o| o > 0 && self.is(o, '{') && self.is(o - 1, '#'))
    }

    /// Whether token `i` is the `wide` in `#{ wide }`, which is a name and a value.
    pub fn is_short(&self, i: usize) -> bool {
        self.is_key(i) && !self.is(i + 1, ':')
    }

    /// Whether token `i` is in what a `class` is given.
    pub fn is_of_class(&self, i: usize) -> bool {
        if self.tokens[i].what == What::Given {
            return i >= 3 && self.str(i - 3) == "class";
        }
        let attributes = (0..i)
            .rev()
            .filter(|&a| self.tokens[a].what == What::Attribute && self.tokens[a].depth < self.tokens[i].depth);
        let mut around = attributes.filter(|&a| self.is(a + 1, '=') && self.is(a + 2, '{') && self.close_of(a + 2) > i);
        around.next().is_some_and(|a| self.str(a) == "class")
    }
}
