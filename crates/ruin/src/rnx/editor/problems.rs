//! What's wrong with the files, while they're being written.

use std::ops::Range;
use std::path::PathBuf;

use ruin::dom::diag::suggest;
use ruin::dom::markup::{
    Problem, attribute_problems, element_problem, is_custom_element_name, is_known_on, unknown_attribute,
};
use ruin::{Document, Severity};

use super::outline::{File, Kind};
use super::project::Project;
use super::scan::{Token, What};
use super::{Level, Trouble, words};
use crate::rnx::files::Files;
use crate::rnx::markup::{self, Found};
use crate::rnx::program;
use crate::rnx::report::Problems;

impl Project {
    /// What's wrong, for each file of the project, in their order.
    pub fn problems(&self) -> Vec<Vec<Trouble>> {
        let mut all: Vec<Vec<Trouble>> = vec![vec![]; self.files.len()];
        let mut page = Document::new();
        let mut found = Found::default();
        let mut is_well = true;
        for (i, file) in self.files.iter().enumerate() {
            let name = self.name_of(i);
            match markup::compile(&name, &file.text, &mut found) {
                Err(m) => {
                    is_well = false;
                    all[i].push(Trouble {
                        help: m.help,
                        ..Trouble::new(Level::Error, "markup", m.span, m.message)
                    });
                }
                Ok(compiled) => {
                    page.set_stylesheet(&name, &compiled.css);
                    for (component, css) in &compiled.styles {
                        page.set_component_stylesheet(component, &name, css);
                    }
                    all[i].extend(unused(file));
                    all[i].extend(self.no_types(i));
                }
            }
            all[i].extend(of_tags(file));
        }
        let mut told = Problems::default();
        told.add(&page.diagnostics(), page.sources());
        if is_well {
            let texts = self.paths.iter().zip(&self.files);
            let texts: Vec<(PathBuf, String)> = texts.map(|(p, f)| (p.clone(), f.text.to_string())).collect();
            // The one that's open may be no part of the app yet.
            let mains = [0, self.here];
            let is_alone = self.here > 0 && self.files[self.here].module.is_empty();
            for &main in &mains[..1 + usize::from(is_alone)] {
                let files = Files::from(&self.paths[main]).edited(texts.clone());
                if let Err(wrong) = program::look_at(&files) {
                    told.append(&wrong);
                }
            }
        }
        for d in &told.list {
            let source = told.sources.get(d.source);
            let Some(i) = (0..self.files.len()).find(|&i| self.name_of(i) == *source.name) else {
                continue;
            };
            let span = match source.is_code() {
                // It's said of the whole file.
                true => 0..0,
                false => d.span.start as usize..d.span.end as usize,
            };
            let level = if d.severity == Severity::Error {
                Level::Error
            } else {
                Level::Warning
            };
            all[i].push(Trouble {
                help: d.help.clone(),
                ..Trouble::new(level, d.code, span, d.message.clone())
            });
        }
        for (list, file) in all.iter_mut().zip(&self.files) {
            list.retain(|t| file.text.get(t.span.clone()).is_some());
            // What isn't there takes no props either.
            let missing: Vec<_> = list
                .iter()
                .filter(|t| t.message.ends_with("` here"))
                .map(|t| t.span.clone())
                .collect();
            list.retain(|t| {
                t.code != "component" || !missing.iter().any(|m| t.span.start < m.end && m.start < t.span.end)
            });
            list.sort_by_key(|t| (t.span.start, t.level as u8));
            list.dedup_by(|a, b| a.span == b.span && a.message == b.message);
        }
        all
    }

    /// Names of types in file `f` that are nearly another's. A name that no file has is a type of the app's, which needs no
    /// `use`, so there's no saying that it's wrong.
    fn no_types(&self, f: usize) -> Vec<Trouble> {
        let file = &self.files[f];
        if file.imports.iter().any(|i| i.name == "*") {
            return vec![];
        }
        let is_type = |i: &usize| {
            let token = &file.tokens[*i];
            let is_in = file.items.iter().any(|item| match item.kind {
                Kind::Function => item.args.contains(i),
                Kind::Type => item.at.end < token.at.start && token.at.end <= item.all.end,
                _ => false,
            });
            let after = [':', '|', '<', '='].iter().any(|&sign| *i > 0 && file.is(i - 1, sign)) && !file.is(i - 2, ':');
            is_in && after && token.what == What::Word && file.str(*i).starts_with(char::is_uppercase)
        };
        let all = (2..file.tokens.len())
            .filter(is_type)
            .filter(|&i| self.meaning(f, i).is_none());
        let told = all.filter_map(|i| {
            let name = file.str(i);
            let here = self
                .files
                .iter()
                .flat_map(|f| &f.items)
                .filter(|i| i.kind == Kind::Type);
            let known = words::words(words::TYPES).map(|w| w.name).chain(here.map(|i| &*i.name));
            let help = suggest(name, known).map(|near| format!("did you mean `{near}`?"))?;
            let message = format!("no file here has a type `{name}`");
            let trouble = Trouble::new(Level::Warning, "unknown-type", file.tokens[i].at.clone(), message);
            Some(Trouble {
                help: Some(help),
                ..trouble
            })
        });
        told.collect()
    }

    /// The one that mistakes in file `file` are told with: see [`Files::from`].
    fn name_of(&self, file: usize) -> String {
        let root = self.main().parent().and_then(|p| p.parent());
        let path = &self.paths[file];
        let short = root.and_then(|root| path.strip_prefix(root).ok()).unwrap_or(path);
        short.display().to_string().replace('\\', "/")
    }
}

/// What's wrong with the names of HTML elements and attributes, and with what's given in quotes.
fn of_tags(file: &File) -> Vec<Trouble> {
    let mut told = vec![];
    let mut tag = "";
    for (i, Token { what, at, .. }) in file.tokens.iter().enumerate() {
        let mut tell = |span: &Range<usize>, p: Problem| {
            told.push(Trouble {
                help: Some(p.help),
                ..Trouble::new(Level::Warning, p.code, span.clone(), p.message)
            });
        };
        match what {
            What::Tag => {
                tag = file.str(i);
                // One that nobody finished yet isn't wrong.
                if is_html(tag) && at.end < file.text.len() {
                    element_problem(tag).into_iter().for_each(|p| tell(at, p));
                }
            }
            What::Attribute if is_html(tag) => {
                let name = file.str(i);
                let is_ours = matches!(name, "key" | "ref") || name.starts_with("on");
                if is_ours || is_custom_element_name(tag) {
                    continue;
                }
                if !is_known_on(name, tag) {
                    tell(at, unknown_attribute(name, tag));
                    continue;
                }
                let value = (i + 1..i + 4).find(|&i| file.tokens.get(i).is_some_and(|t| t.what == What::Given));
                let value = value.filter(|&v| file.is(i + 1, '=') && v == i + 3);
                if let Some(value) = value {
                    attribute_problems(name, file.str(value), tag, |p| {
                        let span = if p.in_value { &file.tokens[value].at } else { at };
                        tell(span, p);
                    });
                }
            }
            _ => {}
        }
    }
    told
}

fn is_html(tag: &str) -> bool {
    tag.starts_with(|c: char| c.is_ascii_lowercase()) && !tag.contains("::")
}

/// What nothing uses, which an editor shows paler.
fn unused(file: &File) -> Vec<Trouble> {
    let mut told = vec![];
    let mut tell = |at: &Range<usize>, what: &str, name: &str| {
        let message = format!("{what} `{name}` isn't used");
        told.push(Trouble::new(Level::Unused, "unused", at.clone(), message));
    };
    let is_named = |t: &Token, name: &str| {
        let text = &file.text[t.at.clone()];
        match t.what {
            What::Word => text == name,
            What::Tag => text.split("::").next() == Some(name),
            _ => false,
        }
    };
    for import in &file.imports {
        let all = file.statement_of(import.at.start);
        if import.name == "*" || file.text[all.clone()].starts_with("pub") {
            continue;
        }
        let mut words = file.tokens.iter().filter(|t| !all.contains(&t.at.start));
        if !words.any(|t| is_named(t, &import.name)) {
            tell(&import.at, "the import", &import.name);
        }
    }
    for local in &file.locals {
        if local.name.starts_with('_') || local.name == "children" {
            continue;
        }
        let mut words = file.tokens.iter().filter(|t| {
            let is_in = local.scope.start <= t.at.start && t.at.end <= local.scope.end;
            is_in && t.at != local.at
        });
        if !words.any(|t| is_named(t, &local.name)) {
            tell(&local.at, "the variable", &local.name);
        }
    }
    told
}
