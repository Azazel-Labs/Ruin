//! Generated boxes: `::before`, `::after`, `::first-letter` and list markers (including nested markers), made nodes so layout,
//! paint and hit testing take them as they take any element. They're in the tree as the element's
//! [`Tree::generated`] boxes, never among its children, so the document's structure doesn't have them.

use super::*;
mod children;
mod context;
mod counters;
mod letters;
mod lines;
use crate::dom::{BACKDROP, Element};
use crate::style::StyleChange;
use crate::style::computed::{Content, ContentPart};
pub(crate) use context::State as ContextState;
use edit::Splices;

/// Generated slots, in storage order: before, after, marker, first letter, first line, backdrop. Render order puts the
/// marker first.
const TAGS: [&str; crate::dom::GENERATED] = [
    "::before",
    "::after",
    "::marker",
    "::first-letter",
    "::first-line",
    "::backdrop",
];

/// What making generated boxes changed, for an update to take in. A fresh frame needs none of it.
pub(crate) struct Changed<'a> {
    pub splices: &'a mut Splices,
    /// Generated boxes whose style changed in place.
    pub changes: &'a mut Vec<StyleChange>,
    /// Their texts that changed.
    pub texts: &'a mut Vec<NodeId>,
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
    if styles.generated.is_empty() && !tree.has_generated() && context.is_idle() {
        context.clear();
        return;
    }
    context.sync(tree, atoms, styles, structural);
    let mut owners = std::mem::take(&mut styles.generated);
    owners.extend_from_slice(context.owners());
    owners.extend(
        restyled
            .iter()
            .filter(|&&n| tree.generated(n) != [None; crate::dom::GENERATED]),
    );
    owners.sort_unstable();
    owners.dedup();
    // Generated descendants are synchronized through their authored origin below, never twice.
    owners.retain(|&n| tree.get(n).is_some() && !tree.is_generated(n));
    let mut lettered = std::mem::take(&mut context.letters);
    let mut lined = std::mem::take(&mut context.lines);
    lettered.extend(&owners);
    lined.extend(&owners);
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
        // The letter's and the line's slots are filled below.
        for which in [0, 1, 2, BACKDROP] {
            let want = generated.as_deref().and_then(|g| match which {
                0 => g.before.as_ref(),
                1 => g.after.as_ref(),
                2 => g.marker.as_ref(),
                _ => g.backdrop.as_ref(),
            });
            // A marker of `::before` and of `::after` are parts 3 and 4.
            let part = if which == BACKDROP { 5 } else { which };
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
    let mut changed = sync.changed;
    letters::sync(tree, atoms, styles, &mut lettered, &mut changed);
    lines::sync(tree, atoms, styles, &mut lined, &mut changed);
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
        let Self {
            tree,
            atoms,
            styles,
            changed,
            context,
            media,
        } = self;
        let have = tree.generated(owner)[which];
        let old_image = have
            .and_then(|n| tree.node(n).first_child())
            .and_then(|n| styles.get(n));
        let image = want.and_then(|s| children::image(s, media, old_image));
        let want = want.filter(|s| image.is_some() || matches!(s.content, Content::Parts(_)));
        let text = want.map(|s| {
            if image.is_some() {
                return " ".to_string();
            }
            context
                .text(origin, part)
                .map(str::to_owned)
                .unwrap_or_else(|| content_text(tree, atoms, origin, &s.content))
        });
        // Keep the generated element's identity when its text changes, so its animation keeps playing.
        if let (Some(n), Some(text)) = (have, &text) {
            let style = want.expect("a style with the text");
            if changed.is_some()
                && let Some(old) = styles.get(n)
                && old != style
                && (old.transitions.is_some() || style.transitions.is_some())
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
            children::sync(tree, atoms, styles, n, text, image.as_ref(), changed);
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
                c.splices.parent(owner);
            }
        }
        if let (Some(style), Some(text)) = (want, text) {
            let e = tree.create(
                NodeKind::Element(Element::new(atoms.intern(TAGS[which]))),
                Span::default(),
            );
            children::sync(tree, atoms, styles, e, &text, image.as_ref(), changed);
            tree.set_generated(owner, which, e);
            styles.set_own(e, style);
            if let Some(c) = changed.as_mut() {
                c.splices.parent(owner);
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

/// The text `content` makes for element `owner`: its strings, and the attributes it names (nothing for one the
/// element doesn't have).
fn content_text(tree: &Tree, atoms: &Atoms, owner: NodeId, content: &Content) -> String {
    let mut out = String::new();
    let Content::Parts(parts) = content else { return out };
    for part in parts.iter() {
        match part {
            ContentPart::Text(s) => out.push_str(s),
            ContentPart::Quote(_) | ContentPart::Counter(_) => {
                unreachable!("context-dependent content is resolved in document order")
            }
            ContentPart::Attr(name) => {
                if let Some(a) = atoms.get(name)
                    && let Some(v) = tree.element(owner).and_then(|e| e.attr(a))
                {
                    out.push_str(&v.value);
                }
            }
        }
    }
    out
}
