//! What an editor shows of a name, of a call that's being written, and of a whole file.

use std::ops::Range;
use std::path::PathBuf;

use ruin::dom::markup::{ATTRIBUTES, element_spec};

use super::complete::signature;
use super::css;
use super::infer::{Infer, Shape, code_of};
use super::meaning::Meaning;
use super::outline::Kind;
use super::project::{Project, Target};
use super::scan::{Frame, What, scan};
use super::words;
use super::{Action, Call, Edit, Hover, Level, Sort, Symbol, Trouble};
use crate::rnx::markup::Needed;

impl Project {
    /// What's said of the name at `at` of the file that's asked about.
    pub fn hover(&self, at: usize) -> Option<Hover> {
        let (meaning, span) = self.meaning_at(self.here, at)?;
        let (code, about) = self.told(&meaning)?;
        let text = match (code.is_empty(), about.is_empty()) {
            (true, true) => return None,
            (true, false) => about,
            (false, true) => format!("```rnx\n{code}\n```"),
            (false, false) => format!("```rnx\n{code}\n```\n\n{about}"),
        };
        Some(Hover { span, text })
    }

    /// How `meaning` is written, and what there is to say about it.
    fn told(&self, meaning: &Meaning) -> Option<(String, String)> {
        let infer = Infer::new(self);
        Some(match meaning {
            Meaning::Target(Target::File(f)) => {
                let name = self.module_path(self.here, *f).join("::");
                let path = self.paths[*f]
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                (format!("mod {name}"), format!("`{path}`"))
            }
            Meaning::Target(Target::Item(f, i)) => {
                let item = self.item((*f, *i));
                (self.written(*f, item), item.about.clone())
            }
            Meaning::Alias(f, name) => {
                let import = self.files[*f].imports.iter().find(|i| i.name == *name)?;
                match self.imported(*f, import, 0) {
                    Some(target) => self.told(&Meaning::Target(target))?,
                    None => (format!("use {} as {name}", import.path.join("::")), String::new()),
                }
            }
            Meaning::Local(f, at) => {
                let local = self.files[*f].locals.iter().find(|l| l.at.start == *at)?;
                let of = infer.code(&infer.variable(*f, local));
                (
                    format!(
                        "let {}{}",
                        local.name,
                        if of == "_" { String::new() } else { format!(": {of}") }
                    ),
                    String::new(),
                )
            }
            Meaning::Prop((f, i), name) => {
                let item = self.item((*f, *i));
                let prop = item.props.as_ref()?.props.iter().find(|p| p.name == *name)?;
                let optional = if prop.needed == Needed::Yes { "" } else { "?" };
                let default = prop
                    .default
                    .as_ref()
                    .map_or(String::new(), |(literal, _)| format!(" = {literal}"));
                let of = code_of(&prop.of);
                let of = if of == "_" { String::new() } else { format!(": {of}") };
                let choices = infer.literals(&Shape::Of(prop.of.clone(), *f));
                let about = match choices.iter().all(|c| of.contains(&**c)) || of == ": bool" {
                    true => String::new(),
                    false => format!(
                        "One of {}.",
                        choices.iter().map(|c| format!("`{c}`")).collect::<Vec<_>>().join(", ")
                    ),
                };
                (
                    format!("{name}{optional}{of}{default}"),
                    format!("A prop of `<{}>`. {about}", item.name).trim_end().to_owned(),
                )
            }
            Meaning::Class(..) => {
                let places = self.declared(meaning);
                let all = self.classes();
                let mut rules: Vec<_> = all
                    .iter()
                    .filter(|c| places.iter().any(|p| p.path == c.path && p.span == c.at))
                    .collect();
                rules.dedup_by_key(|c| c.about);
                let rules: Vec<_> = rules
                    .iter()
                    .take(8)
                    .map(|c| format!("- `{}`", squeezed(c.about)))
                    .collect();
                let about = match rules.is_empty() {
                    true => "No rule of the files and pages here has this class.".to_owned(),
                    false => rules.join("\n"),
                };
                (String::new(), about)
            }
            Meaning::Variable(name) => {
                let all = self.css_variables();
                let values: Vec<_> = all
                    .iter()
                    .filter(|v| v.name == name)
                    .map(|v| format!("- `{name}: {}`", squeezed(v.about)))
                    .collect();
                (String::new(), values.join("\n"))
            }
            Meaning::Template(name) => (format!("<{name}>"), "An HTML component of the app's pages.".to_owned()),
            Meaning::Word(word, gives) => {
                let of = gives.as_ref().map_or(String::new(), |g| {
                    if word.args.is_some() {
                        format!(" -> {g}")
                    } else {
                        format!(": {g}")
                    }
                });
                (format!("{}{}{of}", word.name, signature(word)), word.about.to_owned())
            }
            Meaning::Field(name, of, _) => (
                if of == "_" {
                    name.clone()
                } else {
                    format!("{name}: {of}")
                },
                String::new(),
            ),
            Meaning::Element(name) => (format!("<{name}>"), element_spec(name)?.meaning.to_owned()),
            Meaning::Attribute(name) => (name.clone(), about_attribute(name)?.to_owned()),
            Meaning::Event(name) => (name.clone(), words::when(name).to_owned()),
            Meaning::Property(name) => {
                let of = css::property(name)?;
                let inherited = if of.inherited {
                    "\n\nWhat's in the element has it too."
                } else {
                    ""
                };
                (String::new(), format!("`{name}: {}`{inherited}", of.syntax))
            }
            Meaning::App(path) => (path.clone(), "The app gives this.".to_owned()),
        })
    }

    /// The call that `at` of the file that's asked about is in, and which of its arguments comes there.
    pub fn call(&self, at: usize) -> Option<Call> {
        let file = self.file();
        let before = scan(file.text.get(..at)?);
        if before.open && before.tokens.last()?.what == What::Comment {
            return None;
        }
        let mut frames = before.inside.iter().rev();
        let open = frames.find_map(|frame| match frame {
            Frame::Bracket('(', at) => Some(Some(*at)),
            // In `f(#{ a: 1 })` and `f([1, 2])` it's still that call, but not in `f(|| { … })`.
            Frame::Bracket('{', at) if !file.text[..*at].ends_with('#') => Some(None),
            Frame::Tag(..) | Frame::Element(_) => Some(None),
            _ => None,
        })??;
        let open = file.tokens.iter().position(|t| t.at.start == open)?;
        let depth = file.tokens[open].depth;
        let active = before
            .tokens
            .iter()
            .skip(open + 1)
            .filter(|t| t.what == What::Sign(',') && t.depth == depth + 1)
            .count();
        let name = open.checked_sub(1)?;
        let (label, about) = match self.meaning_at(self.here, file.tokens[name].at.start) {
            Some((Meaning::Target(Target::Item(f, i)), _)) => {
                let item = self.item((f, i));
                if item.kind != Kind::Function || item.is_component() {
                    return None;
                }
                (
                    self.written(f, item).trim_start_matches("fn ").to_owned(),
                    item.about.clone(),
                )
            }
            Some((Meaning::Word(word, _), _)) if word.args.is_some() => {
                (format!("{}{}", word.name, signature(&word)), word.about.to_owned())
            }
            _ => return None,
        };
        let args = label.find('(')? + 1..label.rfind(')')?;
        Some(Call {
            arguments: parts(&label, args),
            label,
            about,
            active,
        })
    }

    /// What the file that's asked about has: its components, functions, types and values, and its classes.
    pub fn symbols(&self) -> Vec<Symbol> {
        let file = self.file();
        let items = file.items.iter().map(|item| Symbol {
            name: item.name.clone(),
            sort: match item.kind {
                Kind::Function if item.is_component() => Sort::Component,
                Kind::Function => Sort::Function,
                Kind::Type | Kind::Struct => Sort::Type,
                Kind::Const => Sort::Constant,
                Kind::Module => Sort::Module,
            },
            at: item.at.clone(),
            all: item.all.start.min(item.at.start)..item.all.end.max(item.at.end),
        });
        items.collect()
    }

    /// Both names of the `<Boat>` and `</Boat>` that `at` is in one of.
    pub fn tag_pair(&self, at: usize) -> Option<(Range<usize>, Range<usize>)> {
        let is_in = |r: &Range<usize>| r.start <= at && at <= r.end;
        self.file()
            .pairs
            .iter()
            .find(|(open, close)| is_in(open) || is_in(close))
            .cloned()
    }

    /// The `</Boat>` that's missing after the `>` that was typed right before `at`.
    pub fn close_tag(&self, at: usize) -> Option<String> {
        let file = self.file();
        let before = file.text.get(..at).filter(|t| t.ends_with('>'))?;
        let before = scan(before);
        let Some(Frame::Element(name)) = before.inside.last() else {
            return None;
        };
        // It's only now that it is open.
        if before.tokens.last()?.at.end != at || scan(&file.text[..at - 1]).inside.last() == before.inside.last() {
            return None;
        }
        let text = &file.text[name.clone()];
        let same = before.inside.iter().filter_map(|f| match f {
            Frame::Element(n) if file.text[n.clone()] == *text => Some(n),
            _ => None,
        });
        let mut same = same;
        let is_open = same.any(|n| !file.pairs.iter().any(|(open, _)| open == n));
        is_open.then(|| format!("</{text}>"))
    }

    /// What would mend `troubles`, which are of the file that's asked about.
    pub fn actions(&self, troubles: &[Trouble]) -> Vec<Action> {
        let file = self.file();
        let path = &self.paths[self.here];
        let mut found: Vec<Action> = vec![];
        let mut add = |title: String, edits: Vec<Edit>, mends: &Trouble| {
            let edits: Vec<(PathBuf, Edit)> = edits.into_iter().map(|e| (path.clone(), e)).collect();
            if !found.iter().any(|a| a.title == title && a.edits == edits) {
                found.push(Action {
                    title,
                    edits,
                    mends: mends.clone(),
                });
            }
        };
        for trouble in troubles {
            let Some(text) = file.text.get(trouble.span.clone()) else {
                continue;
            };
            if trouble.level == Level::Unused {
                if let Some(import) = file.imports.iter().find(|i| i.at == trouble.span) {
                    add(
                        format!("Remove the import of `{}`", import.name),
                        vec![self.without(&import.at)],
                        trouble,
                    );
                }
                continue;
            }
            // `<Panel>`, and `Panel` by itself
            let name = text
                .trim_start_matches(['<', '/'])
                .split(|c: char| !super::scan::is_in_word(c))
                .next()
                .unwrap_or_default();
            for (f, other) in self.files.iter().enumerate().filter(|(f, _)| *f != self.here) {
                let has = other
                    .items
                    .iter()
                    .any(|i| i.is_pub && i.name == name && i.kind != Kind::Module);
                if has && self.find(self.here, &[name]).is_none() {
                    let from = self.module_path(self.here, f).join("::");
                    add(
                        format!("Import `{name}` from `{from}`"),
                        vec![self.import(f, name)],
                        trouble,
                    );
                }
            }
            if let Some((old, better)) = better_name(trouble) {
                let at = text.find(old).map_or(0, |i| i + trouble.span.start);
                let span = if at == 0 {
                    trouble.span.clone()
                } else {
                    at..at + old.len()
                };
                let mut edits = vec![Edit {
                    span: span.clone(),
                    text: better.to_owned(),
                }];
                if let Some((_, close)) = self.tag_pair(span.start).filter(|(open, _)| *open == span) {
                    edits.push(Edit {
                        span: close,
                        text: better.to_owned(),
                    });
                }
                add(format!("Change it to `{better}`"), edits, trouble);
            }
        }
        found
    }

    /// The change that takes out the import whose name is at `at`, with the `use` if it's the only one.
    fn without(&self, at: &Range<usize>) -> Edit {
        let file = self.file();
        let text = &file.text;
        let all = file.statement_of(at.start);
        let others = file
            .imports
            .iter()
            .filter(|i| all.contains(&i.at.start) && i.at != *at)
            .count();
        if others == 0 {
            let end = text[all.end..]
                .find('\n')
                .filter(|n| text[all.end..all.end + n].trim().is_empty());
            return Edit {
                span: all.start..end.map_or(all.end, |n| all.end + n + 1),
                text: String::new(),
            };
        }
        // With the comma after it, or for the last one, the one before
        let end = at.end + text[at.end..all.end].find([',', '}']).unwrap_or(0);
        let span = match text[end..].starts_with(',') {
            true => {
                let rest = &text[end + 1..all.end];
                at.start..end + 1 + rest.len() - rest.trim_start().len()
            }
            false => text[all.start..at.start].rfind(',').map_or(at.start, |i| all.start + i)..end,
        };
        // `a::{b::c, d}` has more before the name.
        let first = text[all.start..at.start]
            .rfind([',', '{', ' '])
            .map_or(at.start, |i| all.start + i + 1);
        Edit {
            span: span.start.min(first.max(all.start))..span.end,
            text: String::new(),
        }
    }
}

/// The name that's wrong and the one that was meant, when a mistake says so: "there's no `onclik`: did you mean `onclick`?"
fn better_name(trouble: &Trouble) -> Option<(&str, &str)> {
    let bare = |name: &'_ str| -> Range<usize> {
        let start = name.len() - name.trim_start_matches(['<', '"', ':']).len();
        start..name.trim_end_matches(['>', '"']).len().max(start)
    };
    let of = |text: &str| {
        text.to_lowercase()
            .find("did you mean `")
            .map(|i| i + "did you mean `".len())
    };
    let help = trouble.help.as_deref().unwrap_or_default();
    let (said, at, before) = match (of(help), of(&trouble.message)) {
        (Some(at), _) => (help, at, &*trouble.message),
        (None, Some(at)) => (&*trouble.message, at, &trouble.message[..at - "did you mean `".len()]),
        _ => return None,
    };
    let better = said[at..].split('`').next()?;
    // `Panel` has no prop `titel`: the last that it names, unless that's the tag.
    let names = before.split('`').skip(1).step_by(2);
    let old = names
        .filter(|n| !n.starts_with('<') || better.starts_with('<'))
        .last()?;
    Some((&old[bare(old)], &better[bare(better)]))
}

fn about_attribute(name: &str) -> Option<&'static str> {
    Some(match name {
        "ref" => "The `use_ref()` that has this element as its `current`.",
        "key" => "Which one of a list it is, so that it stays the same one when others come and go.",
        _ => ATTRIBUTES.iter().find(|(n, _)| *n == name)?.1,
    })
}

fn squeezed(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Where each of the arguments in `args` of `text` is.
fn parts(text: &str, args: Range<usize>) -> Vec<Range<usize>> {
    let mut found = vec![];
    let (mut depth, mut start) = (0, args.start);
    let mut add = |from: usize, to: usize| {
        let piece = &text[from..to];
        let from = from + piece.len() - piece.trim_start().len();
        if !piece.trim().is_empty() {
            found.push(from..from + piece.trim().len());
        }
    };
    for (i, c) in text[args.clone()].char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                add(start, args.start + i);
                start = args.start + i + 1;
            }
            _ => {}
        }
    }
    add(start, args.end);
    found
}
