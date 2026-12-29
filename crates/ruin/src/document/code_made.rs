//! What a front end's code gives the page, element by element, reported on as markup is: at the line of code that
//! made it, when that's known ([`Document::set_site`]).

use crate::dom::markup::{
    attribute_problems, duplicate_attribute, element_problem, is_known_attribute, unknown_attribute,
};
use crate::dom::{Atom, Diagnostic, NodeId, NodeKind, Source, SourceId};

use crate::document::edit::intern_lowercase;
use crate::document::field::{hint_problem, is_hint_attr, pattern_problem, unknown_type};
use crate::document::{CodeSite, Document};

/// The problems kept before those since put right are looked for.
const FEW: usize = 64;

/// Where the nodes code made are reported at, and which of them have something wrong.
#[derive(Debug, Default)]
pub(crate) struct CodeMade {
    /// The source of each site, by the site's index.
    pub(crate) sites: Vec<Option<SourceId>>,
    /// The source of the elements of each tag that code made without saying where, by the tag's atom.
    tags: Vec<Option<SourceId>>,
    /// What's known of each name, by its atom, as an element's and as an attribute's.
    elements: Vec<Name>,
    attributes: Vec<Name>,
    /// What was wrong when it was made or set. It may have been put right since.
    wrong: Vec<(NodeId, Wrong)>,
    /// The texts of the front end's own files ([`Document::set_source_text`]).
    pub(crate) files: Vec<Source>,
    /// How long `wrong` gets before it's gone through.
    room: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Name {
    #[default]
    NotAsked,
    /// Nothing to say of it.
    Fine,
    /// What's wrong, if anything, is in its value, or that this element has it.
    ByValue,
    Wrong,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Wrong {
    Tag,
    Attribute(Atom),
    Twice(Atom),
}

/// The slot of `list` for `atom`.
fn slot<T: Clone + Default>(list: &mut Vec<T>, atom: Atom) -> &mut T {
    if list.len() <= atom.index() {
        list.resize(atom.index() + 1, T::default());
    }
    &mut list[atom.index()]
}

impl Document {
    /// Reports what's wrong with element `node`, which code made with the attributes `given`.
    pub(crate) fn check_made(&mut self, node: NodeId, given: &[(&str, &str)]) {
        let Some(e) = self.tree.element(node) else { return };
        let tag = e.tag;
        let known = slot(&mut self.code_made.elements, tag);
        if *known == Name::NotAsked {
            *known = match element_problem(self.atoms.name(tag)) {
                Some(_) => Name::Wrong,
                None => Name::Fine,
            };
        }
        let wrong = *known == Name::Wrong;
        self.report_at_site(node);
        if wrong {
            self.add_wrong(node, Wrong::Tag);
        }
        for (i, (name, _)) in given.iter().enumerate() {
            let twice = given[..i].iter().any(|(n, _)| n.eq_ignore_ascii_case(name));
            let name = intern_lowercase(&mut self.atoms, name);
            if twice {
                self.add_wrong(node, Wrong::Twice(name));
            } else {
                self.check_attr(node, name, true);
            }
        }
    }

    /// Reports what's wrong with the attribute `name` that code set on `node`. `new` when it had none.
    pub(crate) fn check_attr(&mut self, node: NodeId, name: Atom, new: bool) {
        let known = slot(&mut self.code_made.attributes, name);
        if *known == Name::NotAsked {
            let name = self.atoms.name(name);
            *known = if !is_known_attribute(name) {
                Name::Wrong
            } else if matches!(name, "role" | "dir" | "type" | "pattern" | "method" | "formmethod")
                || name.starts_with("aria-")
                || is_hint_attr(name)
            {
                Name::ByValue
            } else {
                Name::Fine
            };
        }
        let wrong = match *known {
            Name::Wrong => new,
            Name::ByValue => self.is_wrong(node, Wrong::Attribute(name)),
            _ => false,
        };
        if wrong {
            self.add_wrong(node, Wrong::Attribute(name));
        }
    }

    fn add_wrong(&mut self, node: NodeId, what: Wrong) {
        if self.code_made.wrong.len() >= self.code_made.room.max(FEW) {
            let mut wrong = each_once(std::mem::take(&mut self.code_made.wrong));
            wrong.retain(|&(node, what)| self.is_wrong(node, what));
            self.code_made.room = wrong.len() * 2;
            self.code_made.wrong = wrong;
        }
        self.code_made.wrong.push((node, what));
    }

    fn is_wrong(&self, node: NodeId, what: Wrong) -> bool {
        let mut any = false;
        self.problems_of(node, what, |_| any = true);
        any
    }

    /// Gives `report` what's wrong with `node`, if `what` still is.
    fn problems_of(&self, node: NodeId, what: Wrong, mut report: impl FnMut(Diagnostic)) {
        let Some(n) = self.tree.get(node) else { return };
        let NodeKind::Element(e) = &n.kind else { return };
        let source = n.source.unwrap_or(self.page);
        let tag = self.atoms.name(e.tag);
        // On an element that's written in markup, it isn't there to be found.
        let set = if self.sources.get(source).is_code() {
            ""
        } else {
            " (set by code)"
        };
        let mut tell = |p: crate::dom::markup::Problem| {
            report(Diagnostic::warning(p.code, source, n.span, format!("{}{set}", p.message)).with_help(p.help));
        };
        let name = match what {
            Wrong::Tag => return element_problem(tag).into_iter().for_each(tell),
            Wrong::Attribute(name) | Wrong::Twice(name) => name,
        };
        let Some(value) = e.attr(name).map(|a| a.value.as_str()) else {
            return;
        };
        let text = self.atoms.name(name);
        if let Wrong::Twice(_) = what {
            return tell(duplicate_attribute(text));
        }
        if !is_known_attribute(text) {
            if !crate::dom::markup::is_custom_element_name(tag) {
                tell(unknown_attribute(text, tag));
            }
            return;
        }
        attribute_problems(text, value, tell);
        let more = match text {
            "type" if tag == "input" => unknown_type(&self.tree, node, name, source),
            "pattern" if tag == "input" => pattern_problem(&self.tree, node, name, source),
            _ => hint_problem(text, value, tag, source, n.span),
        };
        if let Some(mut d) = more {
            d.span = n.span;
            d.message.push_str(set);
            report(d);
        }
    }

    /// What's wrong now with what code made, by where it was made, the same thing said of one place once.
    pub(crate) fn code_problems(&self) -> Vec<Diagnostic> {
        let mut found: Vec<Diagnostic> = Vec::new();
        for (node, what) in each_once(self.code_made.wrong.clone()) {
            self.problems_of(node, what, |d| found.push(d));
        }
        let key = |d: &Diagnostic| (d.source.0, d.span.start);
        found.sort_by(|a, b| {
            key(a)
                .cmp(&key(b))
                .then_with(|| (a.code, &a.message).cmp(&(b.code, &b.message)))
        });
        found.dedup();
        found
    }

    /// Reports element `node`, if code made it, at its site from now on.
    pub(crate) fn report_at_site(&mut self, node: NodeId) {
        let Some(n) = self.tree.get(node) else { return };
        let written = n.source.is_some_and(|s| !self.sources.get(s).is_code());
        let (false, NodeKind::Element(e)) = (written, &n.kind) else {
            return;
        };
        let tag = e.tag;
        let source = match self.tree.site_id(node) {
            Some(id) => {
                let list = &mut self.code_made.sites;
                if list.len() <= id.index() {
                    list.resize(id.index() + 1, None);
                }
                *list[id.index()].get_or_insert_with(|| {
                    let site: &CodeSite = self.tree.site(node).expect("a node with a site");
                    let file = self.code_made.files.iter().find(|f| f.name == site.file);
                    let line = file.map_or("", |f| f.line_if_any(site.line));
                    self.sources.push(Source::of_site(site, line))
                })
            }
            None => *slot(&mut self.code_made.tags, tag)
                .get_or_insert_with(|| self.sources.push(Source::of_code(self.atoms.name(tag)))),
        };
        self.tree.set_source(node, Some(source));
    }
}

fn each_once(mut wrong: Vec<(NodeId, Wrong)>) -> Vec<(NodeId, Wrong)> {
    wrong.sort_unstable_by_key(|&(node, what)| (node.to_bits(), what));
    wrong.dedup();
    wrong
}
