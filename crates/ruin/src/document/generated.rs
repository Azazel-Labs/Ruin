//! Generated boxes: `::before`, `::after`, `::first-letter` and list markers (including nested markers), made nodes so layout,
//! paint and hit testing take them as they take any element. They're in the tree as the element's
//! [`Tree::generated`] boxes, never among its children, so the document's structure doesn't have them.

use super::*;
mod children;
mod context;
mod counters;
mod letters;
mod lines;
mod scroll;
use crate::dom::Element;
use crate::hash::{FastMap, FastSet};
use crate::style::StyleChange;
use crate::style::computed::{Content, ContentPart};
use children::Among;
pub(crate) use context::State as ContextState;
use edit::Splices;

/// Generated slots, in storage order: before, after, marker, backdrop, first letter, first line. Render order puts the
/// marker first.
const TAGS: [&str; crate::dom::GENERATED] = [
    "::before",
    "::after",
    "::marker",
    "::backdrop",
    "::first-letter",
    "::first-line",
];
/// A scroll container's marker group, which has markers in it (see [`scroll`]) and no content of its own.
const GROUP: &str = "::scroll-marker-group";

/// What making generated boxes changed, for an update to take in. A fresh frame needs none of it.
pub(crate) struct Changed<'a> {
    pub splices: &'a mut Splices,
    /// Generated boxes whose style changed in place.
    pub changes: &'a mut Vec<StyleChange>,
    /// Their texts that changed.
    pub texts: &'a mut Vec<NodeId>,
}

/// What letters and lines are to be, each by the node it's found from: a page may have thousands, and every update asks
/// for each.
struct ByNode<T> {
    at: FastMap<NodeId, usize>,
    items: Vec<T>,
}

impl<T> Default for ByNode<T> {
    fn default() -> Self {
        ByNode {
            at: FastMap::default(),
            items: Vec::new(),
        }
    }
}

impl<T> ByNode<T> {
    fn get_mut(&mut self, node: NodeId) -> Option<&mut T> {
        self.at.get(&node).map(|&i| &mut self.items[i])
    }

    /// Adds `item` for `node`, which has none.
    fn push(&mut self, node: NodeId, item: T) {
        self.at.insert(node, self.items.len());
        self.items.push(item);
    }

    fn iter(&self) -> impl Iterator<Item = &T> {
        #[cfg(test)]
        WALKS.set(WALKS.get() + 1);
        self.items.iter()
    }
}

#[cfg(test)]
thread_local! {
    /// How often all of a [`ByNode`] was gone through.
    pub(crate) static WALKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Makes, restyles or removes generated boxes so each element has those its style gives it: of the elements the
/// cascade styled with some since last time ([`Styles::generated`]), and of `restyled`, which may have lost
/// theirs. A fresh frame passes every element with generated boxes as `restyled`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync(
    tree: &mut Tree,
    atoms: &mut Atoms,
    styles: &mut Styles,
    restyled: &[NodeId],
    changed: Option<Changed<'_>>,
    context: &mut ContextState,
    structural: bool,
    media: &Media,
) {
    profiling::scope!("ruin generated content");
    if styles.generated.is_empty() && !tree.has_generated() && !tree.has_beside() && context.is_idle() {
        context.clear();
        return;
    }
    context.sync(tree, atoms, styles, structural);
    let mut owners = std::mem::take(&mut styles.generated);
    owners.extend_from_slice(context.owners());
    owners.extend(restyled.iter().filter(|&&n| {
        tree.generated(n) != [None; crate::dom::GENERATED]
            || tree.beside(n).is_some()
            || tree.scroll_marker(n).is_some()
    }));
    owners.sort_unstable();
    owners.dedup();
    // Generated descendants are synchronized through their authored origin below, never twice.
    owners.retain(|&n| tree.get(n).is_some() && !tree.is_generated(n));
    let mut lettered = std::mem::take(&mut context.letters);
    let mut lined = std::mem::take(&mut context.lines);
    lettered.extend(&owners);
    // Lines are looked for only where there are some, or were.
    let had = !lined.is_empty() || owners.iter().any(|&n| tree.generated(n)[crate::dom::LINE].is_some());
    lined.extend(owners.iter().filter(|&&n| lines::style_of(styles, n).is_some()));
    let mut sync = Sync {
        tree,
        atoms,
        styles,
        changed,
        context,
        media,
    };
    for &owner in &owners {
        let generated = sync.styles.get(owner).and_then(|s| s.generated.clone());
        // The letters and lines have a look of their own, below.
        for which in 0..crate::dom::LETTER {
            let want = generated.as_deref().and_then(|g| match which {
                0 => g.before.as_ref(),
                1 => g.after.as_ref(),
                2 => g.marker.as_ref(),
                _ => g.backdrop.as_ref(),
            });
            // A marker of `::before` and of `::after` are parts 3 and 4.
            let part = if which == 3 { context::BACKDROP } else { which };
            if let Some(node) = sync.one(owner, owner, which, part, want)
                && which < 2
            {
                let marker = want
                    .and_then(|s| s.generated.as_deref())
                    .and_then(|g| g.marker.as_ref());
                sync.one(node, owner, 2, which + 3, marker);
            }
        }
    }
    sync.scroll_parts(&owners, structural);
    let mut changed = sync.changed;
    letters::sync(tree, atoms, styles, &mut lettered, &mut changed);
    if had || !lined.is_empty() {
        lines::sync(tree, atoms, styles, &mut lined, &mut changed);
    }
    (context.letters, context.lines) = (lettered, lined);
    owners.clear();
    styles.generated = owners;
}

struct Sync<'a, 'b> {
    tree: &'a mut Tree,
    atoms: &'a mut Atoms,
    styles: &'a mut Styles,
    changed: Option<Changed<'b>>,
    context: &'a ContextState,
    media: &'a Media,
}
impl Sync<'_, '_> {
    fn one(
        &mut self,
        owner: NodeId,
        origin: NodeId,
        which: usize,
        part: usize,
        want: Option<&ComputedStyle>,
    ) -> Option<NodeId> {
        let have = self.tree.generated(owner)[which];
        self.put(have, origin, part, want, owner, TAGS[which], |tree, node| {
            tree.set_generated(owner, which, node)
        })
    }

    /// Makes, restyles or takes away one generated box, `have` until now, so it's as `want`: `origin`'s, its
    /// text `part` of the texts counters and quotes make, laid out in `holder`. `place` puts a new one, `tag`, in
    /// the tree.
    #[allow(clippy::too_many_arguments)]
    fn put(
        &mut self,
        have: Option<NodeId>,
        origin: NodeId,
        part: usize,
        want: Option<&ComputedStyle>,
        holder: NodeId,
        tag: &str,
        place: impl FnOnce(&mut Tree, NodeId),
    ) -> Option<NodeId> {
        let Self {
            tree,
            atoms,
            styles,
            changed,
            context,
            media,
        } = self;
        let mut images = Vec::new();
        let marker = want.and_then(|s| Some((s, s.marker_image.as_deref()?)));
        if let Some((s, image)) = marker {
            images.extend(children::image(
                s,
                image,
                Among::Markers,
                media,
                children::old(tree, styles, have, 0),
            ));
        }
        let drawn = !images.is_empty();
        let want = want.filter(|s| drawn || matches!(s.content, Content::Parts(_)));
        let text = want.map(|s| {
            if drawn {
                return format!("{IMAGE} ");
            }
            // It's an image itself, and holds nothing.
            if s.content.replacement().is_some() {
                return String::new();
            }
            let text = context
                .text(origin, part)
                .map(str::to_owned)
                .unwrap_or_else(|| content_text(tree, atoms, origin, &s.content));
            children::with_images(tree, styles, (have, s), text, media, &mut images)
        });
        // Keep the generated element's identity when its text changes, so its animation keeps playing.
        if let (Some(n), Some(text)) = (have, &text) {
            let style = want.expect("a style with the text");
            if changed.is_some()
                && let Some(old) = styles.get(n)
                && old != style
                && (old.transitions.is_some() || style.transitions.is_some())
                && !tree.is_new_part(n)
            {
                let from = AnimatedValues::of(old);
                styles.transition_from.push((n, from));
            }
            let (differs, layout, recolor) = styles.set_own(n, style);
            if let Some(c) = changed.as_mut().filter(|_| differs) {
                c.changes.push(StyleChange {
                    node: n,
                    layout,
                    recolor,
                });
            }
            if tag != GROUP {
                children::sync(tree, atoms, styles, n, text, &images, changed);
            }
            return Some(n);
        }
        if let Some(n) = have {
            let mut pending = vec![n];
            while let Some(d) = pending.pop() {
                pending.extend(tree.rendered(d));
                styles.forget(d);
                if let Some(c) = changed.as_mut() {
                    c.splices.removed.push(d);
                }
            }
            tree.remove(n);
            if let Some(c) = changed.as_mut() {
                c.splices.parent(holder);
            }
        }
        if let (Some(style), Some(text)) = (want, text) {
            let e = tree.create(NodeKind::Element(Element::new(atoms.intern(tag))), Span::default());
            if tag != GROUP {
                children::sync(tree, atoms, styles, e, &text, &images, changed);
            }
            place(tree, e);
            styles.set_own(e, style);
            if let Some(c) = changed.as_mut() {
                c.splices.parent(holder);
                c.changes.push(StyleChange {
                    node: e,
                    layout: true,
                    recolor: false,
                });
            }
            return Some(e);
        }
        None
    }
}

/// Where one of its images goes in a generated box's text. (A string in a sheet can't have this character, and an
/// attribute's is left out.)
const IMAGE: char = '\0';

/// Adds an attribute's value to a generated box's text.
fn push_attribute(out: &mut String, value: &str) {
    out.extend(value.split(IMAGE));
}

/// The text `content` shows for element `owner`, with [`IMAGE`] for each image: its strings, and the attributes it names (nothing for one the
/// element doesn't have).
fn content_text(tree: &Tree, atoms: &Atoms, owner: NodeId, content: &Content) -> String {
    let Content::Parts(parts) = content else {
        return String::new();
    };
    let shown = parts.iter().position(|p| *p == ContentPart::Alt).unwrap_or(parts.len());
    parts_text(tree, atoms, owner, &parts[..shown])
}

/// What a screen reader says for `node`, a scroll button or marker of `owner` with this `content`, in place of what's
/// shown, if that was given.
pub(crate) fn alt_text(
    (tree, atoms): (&Tree, &Atoms),
    context: &ContextState,
    (owner, node): (NodeId, NodeId),
    content: &Content,
) -> Option<String> {
    let slot = (tree.beside(owner)).and_then(|b| b.buttons.iter().position(|b| *b == Some(node)));
    let part = slot.map_or(context::MARKER, |slot| context::BUTTONS + slot);
    if let Some(text) = context.alternative(owner, part) {
        return Some(text.to_owned());
    }
    said_instead(tree, atoms, owner, content)
}

/// What `content`, of `owner` or a box of its, has a screen reader say in place of what's shown, if it gives that. (A
/// counter in it says nothing.)
pub(crate) fn said_instead(tree: &Tree, atoms: &Atoms, owner: NodeId, content: &Content) -> Option<String> {
    let Content::Parts(parts) = content else { return None };
    let at = parts.iter().position(|p| *p == ContentPart::Alt)?;
    Some(parts_text(tree, atoms, owner, &parts[at + 1..]))
}

fn parts_text(tree: &Tree, atoms: &Atoms, owner: NodeId, parts: &[ContentPart]) -> String {
    let mut out = String::new();
    for part in parts {
        match part {
            ContentPart::Text(s) => out.push_str(s),
            ContentPart::Image(_) => out.push(IMAGE),
            // Resolved in document order (see `context`).
            ContentPart::Quote(_) | ContentPart::Counter(_) | ContentPart::Alt => {}
            ContentPart::Attr(name) => {
                if let Some(a) = atoms.get(name)
                    && let Some(v) = tree.element(owner).and_then(|e| e.attr(a))
                {
                    push_attribute(&mut out, &v.value);
                }
            }
        }
    }
    out
}
