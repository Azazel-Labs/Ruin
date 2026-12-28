//! What a copy of the page needs besides its tree ([`crate::cast`]): the style sheets' text, how far along each
//! animation is, and scrolling to where the original is before the copy is laid out.

use super::animate::event_target;
use super::*;
use crate::style::Origin;
use crate::style::selector::PseudoElement;

/// How long ago a keyframe animation began, its delay included.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Age {
    /// The element it's on, or whose `pseudo` it's on.
    pub node: NodeId,
    pub pseudo: PseudoElement,
    pub name: Arc<str>,
    /// How many more of that name the element has after it.
    pub nth: u32,
    /// Seconds: past its whole length once it has ended.
    pub seconds: f64,
}

/// An animation yet to be made, and when it began.
#[derive(Clone, Debug)]
pub(crate) struct Begun {
    pub age: Age,
    pub at: f64,
}

impl Document {
    /// Whether field `node` is a password's, or was before something showed what's in it (`type="text"`).
    pub(crate) fn was_password(&self, node: NodeId) -> bool {
        let is = |t: &str| t.trim().eq_ignore_ascii_case("password");
        self.attr(node, "type").is_some_and(is) || self.passwords.contains(&node)
    }

    /// Before `node`'s type changes: a password's field is remembered as one.
    pub(super) fn type_changes(&mut self, node: NodeId) {
        if self.was_password(node) {
            self.passwords.insert(node);
        }
    }

    /// Has `copy`, made of `node` and all in it, remember the same.
    pub(super) fn copy_passwords(&mut self, node: NodeId, copy: NodeId) {
        if !self.passwords.is_empty() {
            let pairs = self.tree.descendants(node).zip(self.tree.descendants(copy));
            let shown: Vec<NodeId> = pairs
                .filter(|(n, _)| self.passwords.contains(n))
                .map(|(_, c)| c)
                .collect();
            self.passwords.extend(shown);
        }
    }

    /// Has the tree remember what changes: see [`Tree::watch`].
    pub(crate) fn watch(&mut self) -> crate::dom::Place {
        self.tree.watch()
    }

    /// Which author sheets apply, in order: each one's source, and where its text is in it.
    pub(crate) fn author_sheets(&self) -> impl Iterator<Item = (SourceId, Option<Range<usize>>, Option<NodeId>)> + '_ {
        self.sheets
            .iter()
            .zip(&self.sheet_info)
            .filter(|(s, i)| s.origin == Origin::Author && !i.name.starts_with('<'))
            .map(|(s, i)| (s.source, i.within.clone(), i.owner))
    }

    /// The text of a sheet of [`Document::author_sheets`].
    pub(crate) fn sheet_text(&self, source: SourceId, within: Option<Range<usize>>) -> &str {
        let text = &self.sources.get(source).text;
        within.map_or(&**text, |r| text.get(r).unwrap_or(""))
    }

    /// How far along the page's own keyframe animations are, in order of element. Those that follow scrolling aren't
    /// here: they're where the page is scrolled.
    pub(crate) fn animation_ages(&self) -> Vec<Age> {
        self.animating.ages(&self.tree, self.media.time)
    }

    /// Has the animation `age` names, once its element's style starts it, be as far along as `age` says now.
    pub(crate) fn begin_animation(&mut self, age: Age) {
        let at = self.media.time - age.seconds;
        self.animating.begun.push(Begun { age, at });
    }

    /// Forgets what [`Document::begin_animation`] was told of animations that never came.
    pub(crate) fn forget_begun(&mut self) {
        self.animating.begun.clear();
    }

    /// Scrolls `node` to where it will be once what was put in it is laid out: the next update fits it to its range.
    pub(crate) fn scroll_ahead(&mut self, node: NodeId, to: (f32, f32)) {
        if self.tree.element(node).is_none() || self.media.scroll_offset(node) == to {
            return;
        }
        if to == (0.0, 0.0) {
            self.media.scroll.remove(&node);
        } else {
            self.media.scroll.insert(node, to);
        }
        self.tree.touch(node, crate::dom::Touch::Changed);
        if !self.scrolled.contains(&node) {
            self.scrolled.push(node);
        }
    }
}

/// `node`, or the element whose generated box it is, and which box.
pub(crate) fn whose(tree: &Tree, node: NodeId) -> (NodeId, PseudoElement) {
    event_target(tree, node)
}
