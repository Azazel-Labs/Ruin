//! `aria-owns`: the elements a page says belong in another than the one they're in, a menu's items in the button that
//! opens it, or a list's rows spread over the page. The tree has each under its owner, after what's in the owner itself,
//! and not where it is.
//!
//! What can own and be owned is what Chrome lets: the first owner in document order has it, nothing owns itself or
//! what it's in, and a hidden owner, a text field or an owner with nothing in it (a button, an image) has none, so that
//! what it names stays where it is. Owning also stops where it would make the tree [`DEEPEST`] deep, which no page needs:
//! one can name element after element, each owning the next, and every reader goes down the tree a call for each level.

use crate::dom::NodeId;
use crate::hash::{FastSet, SlimMap};
use crate::style::computed::Visibility;

use crate::document::Document;

/// How many levels of the tree what's owned may be under, and hold, in all.
const DEEPEST: u32 = 128;

/// Which elements of a page are owned by which: empty for a page without `aria-owns`.
#[derive(Default)]
pub(crate) struct Owned {
    owner: SlimMap<NodeId, NodeId>,
    owns: SlimMap<NodeId, Vec<NodeId>>,
}

impl Owned {
    /// The nodes in `node` as assistive technology has them: those in it that nothing else owns, then those it owns.
    pub(super) fn children<'a>(&'a self, doc: &'a Document, node: NodeId) -> impl Iterator<Item = NodeId> + 'a {
        doc.tree
            .children_beside(node)
            .filter(|c| self.owner.is_empty() || !self.owner.contains_key(c))
            .chain(self.owns.get(&node).into_iter().flatten().copied())
    }

    /// `node` and what it's in, outward, through owners.
    pub(super) fn chain<'a>(&'a self, doc: &'a Document, node: NodeId) -> impl Iterator<Item = NodeId> + 'a {
        std::iter::successors(Some(node), |n| {
            self.owner.get(n).copied().or_else(|| doc.tree.node(*n).parent())
        })
    }
}

impl Document {
    /// The page's `aria-owns`, resolved.
    pub(crate) fn owned(&self) -> Owned {
        let mut owned = Owned::default();
        // A page that never had the attribute isn't walked.
        let Some(name) = self.atoms().get("aria-owns") else {
            return owned;
        };
        // How many levels are in each element, at most: what's owned goes where it's counted, and isn't taken off where it
        // was.
        let mut levels: SlimMap<NodeId, u32> = SlimMap::default();
        let all: Vec<NodeId> = self.tree.descendants(self.tree.root()).collect();
        for &n in all.iter().rev() {
            let own = levels.get(&n).copied().unwrap_or(0);
            if let Some(p) = self.tree.node(n).parent() {
                let up = levels.entry(p).or_default();
                *up = (*up).max(own + 1);
            }
        }
        let mut above: FastSet<NodeId> = FastSet::default();
        for owner in all {
            let Some(ids) = self.tree.element(owner).and_then(|e| e.attr(name)) else {
                continue;
            };
            if !self.can_own(owner) {
                continue;
            }
            above.clear();
            above.extend(owned.chain(self, owner));
            let deep = above.len() as u32;
            for id in ids.value.split_ascii_whitespace() {
                let Some(child) = self.element_by_id(id) else { continue };
                let inside = levels.get(&child).copied().unwrap_or(0);
                let fits = !owned.owner.contains_key(&child)
                    && !above.contains(&child)
                    && deep + 1 + inside <= DEEPEST
                    && self.can_be_owned(child);
                if !fits {
                    continue;
                }
                let mut under = inside;
                for n in owned.chain(self, owner) {
                    under += 1;
                    let own = levels.entry(n).or_default();
                    if *own >= under {
                        break;
                    }
                    *own = under;
                }
                owned.owner.insert(child, owner);
                owned.owns.entry(owner).or_default().push(child);
            }
        }
        owned
    }

    fn can_own(&self, node: NodeId) -> bool {
        let Some(tag) = self.tag_name(node) else { return false };
        let shown = self
            .current
            .as_ref()
            .is_none_or(|(f, _)| (f.styles.get(node)).is_some_and(|s| s.visibility == Visibility::Visible));
        shown
            && !self.access_hidden(node)
            && !matches!(
                tag,
                "input" | "textarea" | "code-editor" | "select" | "option" | "img" | "br"
            )
            && self.element_role(node, tag).is_none_or(|r| !r.hides_content())
    }

    fn can_be_owned(&self, node: NodeId) -> bool {
        !self.access_hidden(node)
            && !matches!(
                self.tag_name(node),
                None | Some("option" | "optgroup" | "html" | "body")
            )
    }
}
