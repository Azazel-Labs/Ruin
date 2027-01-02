//! Styles that belong to a component: a `<style>` right inside its `<template>`, and those a front end gives one of its
//! own.

use crate::dom::{Atom, Atoms, Diagnostic, NodeId, SourceId, Tree};
use crate::style::selector::Pseudo;
use crate::style::sheet::{Rule, StyleSheet};

/// The component whose styles a sheet has, and nothing else's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Component {
    /// The one whose template a `<style>` is in. It styles what's written in that template, and the component's element.
    Template {
        tag: Atom,
        /// Where the template is: its source, where it starts, and where the last thing in it does.
        source: SourceId,
        starts: [u32; 2],
    },
    /// A front end's own, by name. It styles the elements that say so ([`Tree::styled_by`]).
    Named(Atom),
}

impl Component {
    /// How near its rules are to `node`, as a scope's are ([`Rule::scope`]), and `None` when `node` isn't the component's.
    ///
    /// In a template they're nearer than rules in no scope. On the component's own element they're as far as those, so
    /// whoever uses the component can style it. Of the named ones, those an element names later are nearer, so whoever
    /// uses a component can style what it's made of, and all are nearer than rules in no scope.
    pub(crate) fn near(&self, tree: &Tree, node: NodeId) -> Option<u32> {
        match *self {
            Component::Template { tag, source, starts } => {
                let n = tree.node(node);
                let [first, last] = starts;
                if n.source == Some(source) && (first..=last).contains(&n.span.start) {
                    return Some(u32::MAX - 1);
                }
                n.element().is_some_and(|e| e.tag == tag).then_some(u32::MAX)
            }
            Component::Named(name) => {
                let i = tree.styled_by(node).iter().position(|&n| n == name)?;
                Some(u32::MAX - 1 - i as u32)
            }
        }
    }

    /// Whether `node` is the element its scopes without a selector start at: the component's own.
    pub(crate) fn starts_at(&self, tree: &Tree, node: NodeId) -> bool {
        match *self {
            Component::Template { tag, .. } => tree.element(node).is_some_and(|e| e.tag == tag),
            Component::Named(name) => {
                let has = |n: NodeId| tree.styled_by(n).contains(&name);
                has(node) && !tree.node(node).parent().is_some_and(has)
            }
        }
    }

    /// What's wrong with `sheet`, its styles: a rule for the page's root element can't reach it from here.
    pub fn problems(&self, sheet: &StyleSheet, atoms: &Atoms) -> Vec<Diagnostic> {
        let page = |rule: &&Rule| {
            rule.scope.is_none()
                && rule.selectors.iter().all(|selector| {
                    let subject = selector.subject();
                    let root = |p: &Pseudo| matches!(p, Pseudo::Root | Pseudo::ScopeRoot);
                    subject.pseudos.iter().any(root)
                        || subject.tag.is_some_and(|t| matches!(atoms.name(t), "html" | "body"))
                })
        };
        let (message, help) = match *self {
            Component::Template { tag, .. } => {
                let tag = atoms.name(tag);
                (
                    format!(
                        "this rule is for the page, and a `<style>` in `<{tag}>`'s template styles the component alone"
                    ),
                    format!("write `{tag}` for the component's own element, or put the rule in the page's styles"),
                )
            }
            Component::Named(_) => (
                "this rule is for the page, and these styles are one component's alone".to_owned(),
                "put the rule in the page's styles, outside the component".to_owned(),
            ),
        };
        let problem = |rule: &Rule| {
            Diagnostic::warning("component-style", sheet.source, rule.span, message.clone()).with_help(help.clone())
        };
        sheet.rules.iter().filter(page).map(problem).collect()
    }
}
