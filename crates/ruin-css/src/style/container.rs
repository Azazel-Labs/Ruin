//! Container queries. `container-type` and `container-name` make an element a query container; a sheet's
//! `@container` groups hold for an element when the nearest container that can answer them (by name, and by the
//! axes its type sizes it in) has a content box of the sizes they ask for. Sizes come from the last layout, so a
//! document lays out again when a container's answers change (see [`RuleIndex::set_containers`]).
//!
//! [`RuleIndex::set_containers`]: crate::style::RuleIndex::set_containers

use std::sync::Arc;

use crate::dom::{NodeId, Tree};
use crate::hash::FastMap;

use crate::style::computed::{ComputedStyle, Contain, ContentVisibility};
use crate::style::media::{QueryList, Truth};
use crate::style::props::DeclError;
use crate::style::token::{Tok, Token, lowercase, name_value};
use crate::style::values::Input;

mod state;

pub use state::ScrollState;
pub(in crate::style) use state::StateFeature;

#[cfg(test)]
mod tests;

/// `container-type`: whether an element is a query container, and for which axes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ContainerKind {
    /// Not a container for size queries.
    #[default]
    Normal,
    /// Answers queries of both axes, with size containment in both.
    Size,
    /// Answers queries of the inline axis, with size containment in it.
    InlineSize,
}

/// `container-name`'s names, or `None` for `none`.
pub type Names = Option<Arc<[Arc<str>]>>;

/// `container-type` and `container-name`. Not inherited.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Container {
    pub kind: ContainerKind,
    /// `container-type: scroll-state`: whether it answers scroll-state queries.
    pub scroll: bool,
    /// The names `@container` finds it by, or `None` for `none`. Case-sensitive.
    pub names: Names,
}

impl ComputedStyle {
    /// The containment the box has: its `contain`, what its `container-type` applies with it (style
    /// containment, and size containment in the axes it answers), and what its `content-visibility` does (layout,
    /// style and paint containment, and size containment while its content is left out: always when `hidden`, and
    /// when `auto` as [`Skips`](crate::style::computed::Skips) says).
    #[inline]
    pub fn containment(&self) -> Contain {
        let mut contain = self.contain;
        // What has no box contains no layout or paint, and isn't sized.
        if self.display == crate::style::computed::Display::Contents {
            let style = contain.style || self.container.kind != ContainerKind::Normal;
            return Contain {
                style,
                ..Contain::default()
            };
        }
        match self.container.kind {
            ContainerKind::Normal => {}
            ContainerKind::Size => {
                contain.style = true;
                contain.inline_size = true;
                contain.block_size = true;
            }
            ContainerKind::InlineSize => {
                contain.style = true;
                contain.inline_size = true;
            }
        }
        let content = self.content_visibility();
        if content != ContentVisibility::Visible {
            (contain.layout, contain.paint, contain.style) = (true, true, true);
            if content == ContentVisibility::Hidden {
                (contain.inline_size, contain.block_size) = (true, true);
            }
        }
        contain
    }
}

/// `container-type`'s value: the axes whose size it answers, and whether it answers scroll-state queries.
pub(crate) fn kind(i: &mut Input<'_, '_>) -> Result<(ContainerKind, bool), Option<DeclError>> {
    if i.eat_ident("normal") {
        return Ok((ContainerKind::Normal, false));
    }
    let (mut kind, mut scroll) = (ContainerKind::Normal, false);
    while let Some(Tok::Ident(name)) = i.peek() {
        match lowercase(name).as_str() {
            "size" if kind == ContainerKind::Normal => kind = ContainerKind::Size,
            "inline-size" if kind == ContainerKind::Normal => kind = ContainerKind::InlineSize,
            "scroll-state" if !scroll => scroll = true,
            _ => return Err(None),
        }
        i.ident();
    }
    if kind == ContainerKind::Normal && !scroll {
        return Err(None);
    }
    Ok((kind, scroll))
}

/// `container-name`'s value: `none`, or names.
pub(crate) fn names(i: &mut Input<'_, '_>) -> Result<Names, Option<DeclError>> {
    if i.eat_ident("none") {
        return Ok(None);
    }
    let mut names: Vec<Arc<str>> = Vec::new();
    while let Some(Tok::Ident(name)) = i.peek() {
        if !is_name(name) {
            return Err(None);
        }
        i.ident();
        names.push(name_value(name).into());
    }
    if names.is_empty() {
        return Err(None);
    }
    Ok(Some(names.into()))
}

/// The `container` shorthand: names, then optionally `/` and a type.
pub(crate) fn shorthand(i: &mut Input<'_, '_>) -> Result<Container, Option<DeclError>> {
    let names = names(i)?;
    let (kind, scroll) = if i.eat(Tok::Delim('/')) {
        kind(i)?
    } else {
        (ContainerKind::Normal, false)
    };
    Ok(Container { kind, scroll, names })
}

/// Whether an identifier can name a container: not a keyword of `container-name` or of `@container`.
fn is_name(name: &str) -> bool {
    !matches!(
        lowercase(name).as_str(),
        "none"
            | "and"
            | "not"
            | "or"
            | "default"
            | "initial"
            | "inherit"
            | "unset"
            | "revert"
            | "revert-layer"
            | "revert-rule"
    )
}

/// One `@container` rule's condition in a sheet: the name it looks for, and its query.
#[derive(Clone, Debug)]
pub struct Group {
    /// The group it's nested in, which holds too for its rules to apply.
    pub parent: Option<u32>,
    pub name: Option<Arc<str>>,
    pub query: QueryList,
}

/// Why an `@container` prelude didn't parse.
pub(crate) enum PreludeError {
    /// It isn't a name and a condition.
    Invalid,
    /// It parsed, but a part of it isn't a size query Ruin answers, so that part is unknown.
    Unknown(Group),
}

impl Group {
    /// Parses `@container`'s prelude: an optional name, then a condition.
    pub(crate) fn parse(toks: &[Token<'_>], parent: Option<u32>) -> Result<Group, PreludeError> {
        let mut start = 0;
        while toks.get(start).is_some_and(|t| t.tok == Tok::Whitespace) {
            start += 1;
        }
        let name = match toks.get(start).map(|t| t.tok) {
            Some(Tok::Ident(name)) if !crate::style::token::name_eq(name, "not") => {
                if !is_name(name) {
                    return Err(PreludeError::Invalid);
                }
                start += 1;
                Some(Arc::from(name_value(name)))
            }
            _ => None,
        };
        let query = QueryList::parse_container(&toks[start..]).ok_or(PreludeError::Invalid)?;
        let group = Group { parent, name, query };
        if group.query.unknown {
            return Err(PreludeError::Unknown(group));
        }
        Ok(group)
    }

    /// Whether a container can answer it: it has the name, if one is asked for, its type sizes it in the axes the query
    /// reads, and it answers scroll-state queries if that's one.
    fn answers(&self, container: &Container) -> bool {
        let axes = match container.kind {
            ContainerKind::Normal => self.query.state,
            ContainerKind::InlineSize => !self.query.block,
            ContainerKind::Size => true,
        };
        // One that asks for both is for a container that answers both.
        let axes = axes && (!self.query.size || container.kind != ContainerKind::Normal);
        axes && (!self.query.state || container.scroll)
            && self
                .name
                .as_ref()
                .is_none_or(|n| container.names.as_deref().is_some_and(|names| names.contains(n)))
    }
}

/// A query container as the last layout left it: its type and names, its content box's size, and what it answers
/// scroll-state queries.
#[derive(Clone, Debug, PartialEq)]
pub struct QueryContainer {
    pub container: Container,
    pub size: (f32, f32),
    pub state: ScrollState,
}

/// Every element that's a query container, by node.
pub type Containers = FastMap<NodeId, QueryContainer>;

/// The size container units are of inside `node`, or for its pseudo-elements: its content box on each axis it's
/// a query container for (as the last layout left it), else `outer`, what they're of for `node` itself.
pub fn units(containers: &Containers, node: Option<NodeId>, outer: (f32, f32)) -> (f32, f32) {
    let Some(c) = node.and_then(|n| containers.get(&n)) else {
        return outer;
    };
    units_of(c, outer)
}

fn units_of(c: &QueryContainer, outer: (f32, f32)) -> (f32, f32) {
    match c.container.kind {
        ContainerKind::Size => c.size,
        ContainerKind::InlineSize => (c.size.0, outer.1),
        ContainerKind::Normal => outer,
    }
}

/// What of a container units inside it read: its type, its width, and its height when it's a `size` container.
pub(crate) fn unit_sizes(c: &QueryContainer) -> (ContainerKind, f32, f32) {
    let (w, h) = units_of(c, (0.0, 0.0));
    (c.container.kind, w, h)
}

/// Whether group `group` of `groups`, and every group it's nested in, holds for an element: each against the
/// nearest container that answers it, among the element's ancestors, or from the element itself for one of its
/// pseudo-elements (`own`). With no container to answer it, a query is unknown, which doesn't hold.
pub(crate) fn holds(
    groups: &[Group],
    group: u32,
    tree: &Tree,
    node: NodeId,
    own: bool,
    containers: &Containers,
    scratch: &mut Vec<Truth>,
) -> bool {
    if containers.is_empty() {
        return false;
    }
    let mut next = Some(group);
    while let Some(g) = next {
        let group = &groups[g as usize];
        let mut at = if own { Some(node) } else { tree.node(node).parent() };
        let found = loop {
            let Some(a) = at else { break None };
            if let Some(c) = containers.get(&a)
                && group.answers(&c.container)
            {
                break Some(c);
            }
            at = tree.node(a).parent();
        };
        match found {
            Some(c) if group.query.matches_container(c.size, c.state, scratch) => {}
            _ => return false,
        }
        next = group.parent;
    }
    true
}

/// Whether a container's answers to any of `sheets`' groups differ between two layouts, or it became or stopped
/// being one, or changed its names or type.
pub(crate) fn answers_differ(
    sheets: &[crate::style::StyleSheet],
    old: Option<&QueryContainer>,
    new: Option<&QueryContainer>,
    scratch: &mut Vec<Truth>,
) -> bool {
    let (Some(old), Some(new)) = (old, new) else {
        return true;
    };
    if old.container != new.container {
        return true;
    }
    if old.size == new.size && old.state == new.state {
        return false;
    }
    sheets.iter().flat_map(|s| &s.containers).any(|g| {
        g.answers(&new.container)
            && g.query.matches_container(old.size, old.state, scratch)
                != g.query.matches_container(new.size, new.state, scratch)
    })
}
