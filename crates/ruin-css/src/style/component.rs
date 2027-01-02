//! Styles that belong to a component: a `<style>` right inside its `<template>`.

use crate::dom::{Atom, Atoms, Diagnostic, NodeId, SourceId, Tree};
use crate::style::selector::Pseudo;
use crate::style::sheet::{Rule, StyleSheet};

/// The component whose template a `<style>` is in. It styles what's written in that template, and the component's element.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Component {
    pub tag: Atom,
    /// Where the template is: its source, where it starts, and where the last thing in it does.
    pub source: SourceId,
    pub starts: [u32; 2],
}

impl Component {
    /// How near its rules are to `node`, as a scope's are ([`Rule::scope`]), and `None` when `node` isn't the component's.
    ///
    /// In the template they're nearer than rules in no scope. On the component's own element they're as far as those, so
    /// whoever uses the component can style it.
    pub(crate) fn near(&self, tree: &Tree, node: NodeId) -> Option<u32> {
        let n = tree.node(node);
        let [first, last] = self.starts;
        if n.source == Some(self.source) && (first..=last).contains(&n.span.start) {
            return Some(u32::MAX - 1);
        }
        n.element().is_some_and(|e| e.tag == self.tag).then_some(u32::MAX)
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
        let tag = atoms.name(self.tag);
        let problem = |rule: &Rule| {
            let message = format!(
                "this rule is for the page, and a `<style>` in `<{tag}>`'s template styles the component alone"
            );
            let help = format!("write `{tag}` for the component's own element, or put the rule in the page's styles");
            Diagnostic::warning("component-style", sheet.source, rule.span, message).with_help(help)
        };
        sheet.rules.iter().filter(page).map(problem).collect()
    }
}
