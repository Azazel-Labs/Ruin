//! A sparse quotation program: only quoting elements and their ancestors participate.
//! Structural changes rebuild its order; unrelated paint/text changes reuse its resolved strings.
use sprig_dom::{Atoms, NodeId, Tree};
use sprig_hash::{FastMap, FastSet};
use sprig_style::{
    Styles,
    computed::{ComputedStyle, Content, ContentPart, Display},
    quotes::{Quote, Quotes},
};
use std::sync::Arc;

#[derive(Default)]
pub(crate) struct State {
    owners: Vec<NodeId>,
    nodes: Vec<(NodeId, Snapshot)>,
    steps: Vec<(usize, bool)>,
    texts: FastMap<(NodeId, usize), String>,
    #[cfg(test)]
    pub evaluations: usize,
    #[cfg(test)]
    pub visited: usize,
}
struct Part {
    quotes: Quotes,
    content: Arc<[ContentPart]>,
    attributes: Vec<(Arc<str>, String)>,
}
struct Snapshot {
    hidden: bool,
    contained: bool,
    language: Option<String>,
    parts: [Option<Part>; 2],
}
fn attribute<'a>(tree: &'a Tree, atoms: &Atoms, node: NodeId, name: &str) -> Option<&'a str> {
    tree.element(node)?.attr(atoms.get(name)?).map(|a| a.value.as_str())
}
fn parts(styles: &Styles, node: NodeId, which: usize) -> Option<(&ComputedStyle, &Arc<[ContentPart]>)> {
    let generated = styles.get(node)?.generated.as_deref()?;
    let style = if which == 0 {
        generated.before.as_ref()?
    } else {
        generated.after.as_ref()?
    };
    let Content::Parts(parts) = &style.content else {
        return None;
    };
    parts
        .iter()
        .any(|p| matches!(p, ContentPart::Quote(_)))
        .then_some((style, parts))
}
impl Snapshot {
    fn read(tree: &Tree, atoms: &Atoms, styles: &Styles, node: NodeId) -> Self {
        let style = styles.get(node);
        Self {
            hidden: style.is_some_and(|s| s.display == Display::None),
            contained: style.is_some_and(|s| s.contain.style),
            language: attribute(tree, atoms, node, "lang").map(str::to_owned),
            parts: std::array::from_fn(|which| {
                parts(styles, node, which).map(|(style, content)| Part {
                    quotes: style.quotes.clone(),
                    content: content.clone(),
                    attributes: content
                        .iter()
                        .filter_map(|p| {
                            if let ContentPart::Attr(name) = p {
                                Some((
                                    name.clone(),
                                    attribute(tree, atoms, node, name).unwrap_or("").to_owned(),
                                ))
                            } else {
                                None
                            }
                        })
                        .collect(),
                })
            }),
        }
    }
    fn matches(&self, tree: &Tree, atoms: &Atoms, styles: &Styles, node: NodeId) -> bool {
        let style = styles.get(node);
        if self.hidden != style.is_some_and(|s| s.display == Display::None)
            || self.contained != style.is_some_and(|s| s.contain.style)
            || self.language.as_deref() != attribute(tree, atoms, node, "lang")
        {
            return false;
        }
        (0..2).all(|which| match (&self.parts[which], parts(styles, node, which)) {
            (None, None) => true,
            (Some(old), Some((style, content))) => {
                old.quotes == style.quotes
                    && old.content == *content
                    && old
                        .attributes
                        .iter()
                        .all(|(name, value)| attribute(tree, atoms, node, name).unwrap_or("") == value)
            }
            _ => false,
        })
    }
}
impl State {
    pub(crate) fn clear(&mut self) {
        self.owners.clear();
        self.nodes.clear();
        self.steps.clear();
        self.texts.clear();
    }
    pub(crate) fn owners(&self) -> &[NodeId] {
        &self.owners
    }
    pub(crate) fn text(&self, node: NodeId, which: usize) -> Option<&str> {
        self.texts.get(&(node, which)).map(String::as_str)
    }
    pub(crate) fn sync(&mut self, tree: &Tree, atoms: &Atoms, styles: &Styles, structural: bool) {
        let mut owners: Vec<_> = styles.quote_owners().filter(|&n| tree.get(n).is_some()).collect();
        owners.sort_unstable();
        if owners.is_empty() {
            self.clear();
            return;
        }
        let mut changed = structural || owners != self.owners;
        if changed {
            self.owners = owners;
            self.nodes.clear();
            self.steps.clear();
            let mut included = FastSet::default();
            for &node in &self.owners {
                let mut at = Some(node);
                while let Some(n) = at {
                    if !included.insert(n) {
                        break;
                    }
                    at = tree.node(n).parent();
                }
            }
            // Only rebuild order on structural edits or changes to the quoting-owner set.
            let mut stack = vec![(tree.root(), None)];
            while let Some((node, exit)) = stack.pop() {
                if let Some(index) = exit {
                    self.steps.push((index, false));
                    continue;
                }
                let index = self.nodes.len();
                self.nodes.push((node, Snapshot::read(tree, atoms, styles, node)));
                self.steps.push((index, true));
                stack.push((node, Some(index)));
                let children: Vec<_> = tree.children(node).filter(|n| included.contains(n)).collect();
                stack.extend(children.into_iter().rev().map(|n| (n, None)));
            }
        } else {
            for (node, snapshot) in &mut self.nodes {
                if !snapshot.matches(tree, atoms, styles, *node) {
                    *snapshot = Snapshot::read(tree, atoms, styles, *node);
                    changed = true;
                }
            }
        }
        if !changed {
            return;
        }
        #[cfg(test)]
        {
            self.evaluations += 1;
            self.visited += self.nodes.len();
        }
        self.texts.clear();
        let mut depth = 0usize;
        let mut stack: Vec<(&str, bool, Option<usize>)> = Vec::new();
        for &(index, enter) in &self.steps {
            let (node, input) = &self.nodes[index];
            let (language, hidden, restore) = if enter {
                let parent = stack.last().copied().unwrap_or(("", false, None));
                let state = (
                    input.language.as_deref().unwrap_or(parent.0),
                    parent.1 || input.hidden,
                    input.contained.then_some(depth),
                );
                stack.push(state);
                state
            } else {
                stack.pop().expect("paired quote traversal")
            };
            let which = usize::from(!enter);
            if let Some(part) = &input.parts[which] {
                let text = if hidden {
                    String::new()
                } else {
                    render(part, language, &mut depth)
                };
                self.texts.insert((*node, which), text);
            }
            if !enter && let Some(before) = restore {
                depth = before;
            }
        }
    }
}
fn render(part: &Part, language: &str, depth: &mut usize) -> String {
    let mut out = String::new();
    for item in part.content.iter() {
        match item {
            ContentPart::Text(text) => out.push_str(text),
            ContentPart::Attr(name) => {
                if let Some((_, value)) = part.attributes.iter().find(|(n, _)| n == name) {
                    out.push_str(value)
                }
            }
            ContentPart::Quote(kind) => match kind {
                Quote::Open | Quote::NoOpen => {
                    if *kind == Quote::Open {
                        out.push_str(part.quotes.mark(language, *depth, false));
                    }
                    *depth = depth.saturating_add(1);
                }
                Quote::Close | Quote::NoClose => {
                    if *depth > 0 {
                        *depth -= 1;
                        if *kind == Quote::Close {
                            out.push_str(part.quotes.mark(language, *depth, true));
                        }
                    }
                }
            },
        }
    }
    out
}
