//! A sparse generated-content program: only counter/quote owners and their ancestors participate.
//! Structural changes rebuild its order; unrelated paint/text changes reuse its resolved strings.
use crate::document::generated::counters::Counted;
use crate::dom::{Atoms, NodeId, Tree};
use crate::hash::{FastSet, SlimMap};
use crate::style::{
    Styles,
    computed::{ComputedStyle, Content, ContentPart, Display},
    quotes::{Quote, Quotes},
};
use std::sync::Arc;

#[derive(Default)]
pub(crate) struct State {
    /// The elements that style a `::first-letter`, in or out of the page's text (see `letters::sync`).
    pub letters: Vec<NodeId>,
    /// Those that style a `::first-line` (see `lines::sync`).
    pub lines: Vec<NodeId>,
    owners: Vec<NodeId>,
    nodes: Vec<(NodeId, Snapshot)>,
    steps: Vec<(usize, bool)>,
    texts: SlimMap<(NodeId, usize), String>,
    /// What a screen reader says in place of those that give it.
    alternatives: SlimMap<(NodeId, usize), String>,
    #[cfg(test)]
    pub evaluations: usize,
    #[cfg(test)]
    pub visited: usize,
}
struct Part {
    list_item: bool,
    contained: bool,
    quotes: Quotes,
    operations: Option<Arc<crate::style::counters::Operations>>,
    content: Arc<[ContentPart]>,
    attributes: Vec<(Arc<str>, String)>,
}
struct Snapshot {
    hidden: bool,
    /// Whether it has no box, so that its counters aren't its own to change, and those in it are the element's around it.
    unboxed: bool,
    list_item: bool,
    contained: bool,
    language: Option<String>,
    operations: Option<Arc<crate::style::counters::Operations>>,
    /// Its `::before`, `::after`, `::marker`, the markers of the first two, its `::scroll-marker`, and from
    /// [`BUTTONS`] on its `::scroll-button()`s.
    parts: [Option<Part>; PARTS],
}

/// The first of the scroll buttons among an element's parts.
pub(super) const BUTTONS: usize = 6;
const PARTS: usize = BUTTONS + 4;
/// A `::backdrop`, which is always empty, so it has no place among them.
pub(super) const BACKDROP: usize = PARTS;
/// Its marker's place among them.
pub(super) const MARKER: usize = 5;
fn attribute<'a>(tree: &'a Tree, atoms: &Atoms, node: NodeId, name: &str) -> Option<&'a str> {
    tree.element(node)?.attr(atoms.get(name)?).map(|a| a.value.as_str())
}
fn parts(styles: &Styles, node: NodeId, which: usize) -> Option<(&ComputedStyle, &Arc<[ContentPart]>)> {
    let generated = styles.get(node)?.generated.as_deref()?;
    let style = match which {
        0 => generated.before.as_ref()?,
        1 => generated.after.as_ref()?,
        2 => generated.marker.as_ref()?,
        3 => generated.before.as_ref()?.generated.as_ref()?.marker.as_ref()?,
        4 => generated.after.as_ref()?.generated.as_ref()?.marker.as_ref()?,
        5 => generated.scroll.as_ref()?.marker.as_ref()?,
        _ => generated.scroll.as_ref()?.buttons[which - BUTTONS].as_ref()?,
    };
    let Content::Parts(parts) = &style.content else {
        return None;
    };
    (style.display.is_list_item()
        || style.counters.is_some()
        || parts
            .iter()
            .any(|p| matches!(p, ContentPart::Quote(_) | ContentPart::Counter(_))))
    .then_some((style, parts))
}
/// The language `node` says it's in: its `lang`, or for what's outermost, the page's own.
fn language<'a>(tree: &'a Tree, atoms: &Atoms, node: NodeId) -> Option<&'a str> {
    let outermost = || tree.node(node).parent() == Some(tree.root());
    attribute(tree, atoms, node, "lang").or_else(|| tree.language().filter(|_| outermost()))
}

impl Snapshot {
    fn read(tree: &Tree, atoms: &Atoms, styles: &Styles, node: NodeId) -> Self {
        let style = styles.get(node);
        Self {
            list_item: style.is_some_and(|s| s.display.is_list_item()),
            hidden: style.is_some_and(|s| s.display == Display::None),
            unboxed: style.is_some_and(|s| s.display == Display::Contents),
            contained: style.is_some_and(|s| s.containment().style),
            language: language(tree, atoms, node).map(str::to_owned),
            operations: style.and_then(|s| s.counters.clone()),
            parts: std::array::from_fn(|which| {
                parts(styles, node, which).map(|(style, content)| Part {
                    list_item: style.display.is_list_item(),
                    contained: style.containment().style,
                    quotes: style.quotes.clone(),
                    operations: style.counters.clone(),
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
        if self.list_item != style.is_some_and(|s| s.display.is_list_item())
            || self.operations.as_deref() != style.and_then(|s| s.counters.as_deref())
            || self.hidden != style.is_some_and(|s| s.display == Display::None)
            || self.unboxed != style.is_some_and(|s| s.display == Display::Contents)
            || self.contained != style.is_some_and(|s| s.containment().style)
            || self.language.as_deref() != language(tree, atoms, node)
        {
            return false;
        }
        (0..PARTS).all(|which| match (&self.parts[which], parts(styles, node, which)) {
            (None, None) => true,
            (Some(old), Some((style, content))) => {
                old.list_item == style.display.is_list_item()
                    && old.contained == style.containment().style
                    && old.operations == style.counters
                    && old.quotes == style.quotes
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
        self.alternatives.clear();
    }
    /// Whether nothing generated depends on more than the styles just made.
    pub(crate) fn is_idle(&self) -> bool {
        self.owners.is_empty() && self.letters.is_empty() && self.lines.is_empty()
    }
    pub(crate) fn owners(&self) -> &[NodeId] {
        &self.owners
    }
    pub(crate) fn text(&self, node: NodeId, which: usize) -> Option<&str> {
        self.texts.get(&(node, which)).map(String::as_str)
    }
    /// What a screen reader says in place of the text of part `which` of `node`, if it gives that and it has counters.
    pub(super) fn alternative(&self, node: NodeId, which: usize) -> Option<&str> {
        self.alternatives.get(&(node, which)).map(String::as_str)
    }
    pub(crate) fn sync(&mut self, tree: &Tree, atoms: &Atoms, styles: &Styles, structural: bool) {
        let mut owners: Vec<_> = styles.context_owners().filter(|&n| tree.get(n).is_some()).collect();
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
            // Only rebuild order on structural edits or changes to the context-owner set.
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
        let auto = self.nodes.iter().any(|(_, n)| {
            n.operations
                .iter()
                .chain(
                    n.parts[..BUTTONS]
                        .iter()
                        .flatten()
                        .filter_map(|p| p.operations.as_ref()),
                )
                .any(|o| o.reset.iter().any(|r| r.start.value().is_none()))
        });
        let counters = self.evaluate(super::counters::Counters::default(), !auto);
        if auto {
            self.evaluate(super::counters::Counters::with_seeds(counters.seeds()), true);
        }
    }
    fn evaluate(&mut self, mut counters: super::counters::Counters, emit: bool) -> super::counters::Counters {
        self.texts.clear();
        self.alternatives.clear();
        let mut depth = 0usize;
        // Language, hidden state, saved quote depth and the nearest counter containment boundary.
        let mut stack: Vec<(&str, bool, Option<usize>, Option<usize>)> = Vec::new();
        // How many of those have no box: their children are as deep as they are.
        let mut unboxed = 0;
        for &(index, enter) in &self.steps {
            let (node, input) = &self.nodes[index];
            if input.unboxed && enter {
                unboxed += 1;
            }
            let level = if enter { stack.len() } else { stack.len() - 1 } - unboxed;
            let (language, hidden, restore, barrier) = if enter {
                let parent = stack.last().copied().unwrap_or(("", false, None, None));
                let hidden = parent.1 || input.hidden;
                if !input.unboxed {
                    counters.enter(level);
                }
                if !hidden && !input.unboxed {
                    counters.apply(
                        input.operations.as_deref(),
                        level,
                        parent.3,
                        Counted::when(input.list_item),
                    );
                }
                let state = (
                    input.language.as_deref().unwrap_or(parent.0),
                    hidden,
                    input.contained.then_some(depth),
                    if input.contained { Some(level) } else { parent.3 },
                );
                stack.push(state);
                state
            } else {
                stack.pop().expect("paired context traversal")
            };
            // A scroll button reads the counters its element has, and changes none.
            let buttons = if enter { &input.parts[BUTTONS..] } else { &[] };
            for (which, part) in (BUTTONS..).zip(buttons) {
                if let Some(part) = part {
                    let text = if hidden {
                        String::new()
                    } else {
                        counters.enter(level + 1);
                        render(part, language, &mut depth.clone(), &mut counters, level + 1, emit)
                    };
                    if emit {
                        self.alternatives
                            .extend(alternative(part, (*node, which), &mut counters, level + 1));
                        self.texts.insert((*node, which), text);
                    }
                }
            }
            for &which in if enter { &[5, 2, 0][..] } else { &[1][..] } {
                if let Some(part) = &input.parts[which] {
                    counters.enter(level + 1);
                    let text = if hidden {
                        if emit && which < 2 && input.parts[which + 3].is_some() {
                            self.texts.insert((*node, which + 3), String::new());
                        }
                        String::new()
                    } else {
                        counters.apply(
                            part.operations.as_deref(),
                            level + 1,
                            barrier,
                            Counted::when(part.list_item),
                        );
                        let saved = part.contained.then_some(depth);
                        let part_barrier = if part.contained { Some(level + 1) } else { barrier };
                        if which < 2
                            && let Some(marker) = &input.parts[which + 3]
                        {
                            counters.enter(level + 2);
                            counters.apply(marker.operations.as_deref(), level + 2, part_barrier, Counted::Nothing);
                            let text = render(marker, language, &mut depth, &mut counters, level + 2, emit);
                            if emit {
                                self.texts.insert((*node, which + 3), text);
                            }
                        }
                        // Containment scopes descendants (the nested marker), not the pseudo's
                        // own content tokens. Restore before resolving those tokens.
                        counters.trim(level + 1);
                        if let Some(saved) = saved {
                            depth = saved;
                        }
                        render(part, language, &mut depth, &mut counters, level + 1, emit)
                    };
                    if emit {
                        self.alternatives
                            .extend(alternative(part, (*node, which), &mut counters, level + 1));
                        self.texts.insert((*node, which), text);
                    }
                }
            }
            if !enter {
                if input.unboxed {
                    unboxed -= 1;
                } else {
                    counters.trim(level);
                }
                if let Some(before) = restore {
                    depth = before;
                }
            }
        }
        counters
    }
}

/// The text after the `/` in `part`'s `content`, for its place `at`, if it has any.
fn alternative<K>(part: &Part, at: K, counters: &mut super::counters::Counters, level: usize) -> Option<(K, String)> {
    let from = part.content.iter().position(|p| *p == ContentPart::Alt)?;
    let mut out = String::new();
    for item in &part.content[from + 1..] {
        match item {
            ContentPart::Text(text) => out.push_str(text),
            ContentPart::Attr(name) => {
                out.push_str((part.attributes.iter().find(|(n, _)| n == name)).map_or("", |(_, v)| v));
            }
            ContentPart::Counter(reference) => out.push_str(&counters.read(reference, level)),
            ContentPart::Quote(_) | ContentPart::Image(_) | ContentPart::Alt => {}
        }
    }
    Some((at, out))
}

fn render(
    part: &Part,
    language: &str,
    depth: &mut usize,
    counters: &mut super::counters::Counters,
    level: usize,
    emit: bool,
) -> String {
    let mut out = String::new();
    for item in part.content.iter() {
        match item {
            ContentPart::Text(text) => {
                if emit {
                    out.push_str(text);
                }
            }
            ContentPart::Attr(name) => {
                if emit && let Some((_, value)) = part.attributes.iter().find(|(n, _)| n == name) {
                    super::push_attribute(&mut out, value);
                }
            }
            ContentPart::Image(_) => {
                if emit {
                    out.push(super::IMAGE);
                }
            }
            ContentPart::Alt => break,
            ContentPart::Counter(reference) if emit => out.push_str(&counters.read(reference, level)),
            ContentPart::Counter(reference) => counters.touch(reference, level),
            ContentPart::Quote(kind) => match kind {
                Quote::Open | Quote::NoOpen => {
                    if emit && *kind == Quote::Open {
                        out.push_str(part.quotes.mark(language, *depth, false));
                    }
                    *depth = depth.saturating_add(1);
                }
                Quote::Close | Quote::NoClose => {
                    if *depth > 0 {
                        *depth -= 1;
                        if emit && *kind == Quote::Close {
                            out.push_str(part.quotes.mark(language, *depth, true));
                        }
                    }
                }
            },
        }
    }
    out
}
