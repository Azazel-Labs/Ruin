//! Document-sampled properties share track timing with renderer-sampled animations.

use super::*;
use crate::style::navigation::NavigationTarget;
use crate::style::transition::AnimatedValue;
use std::cell::Cell;
use std::cmp::Ordering;

impl Media {
    /// The nearest live width track not hidden by an explicit declaration.
    pub(crate) fn text_stroke_width_track(&self, tree: &Tree, styles: &Styles, node: NodeId) -> Option<usize> {
        if self.tracks.is_empty() {
            return None;
        }
        let mut at = node;
        loop {
            if let Some(k) = self.track(at, Animatable::TextStrokeWidth) {
                return Some(k);
            }
            if styles.get(at).is_none_or(|s| s.text_stroke_width_set) {
                return None;
            }
            at = tree.node(at).parent()?;
        }
    }

    pub(crate) fn text_stroke_width(&self, tree: &Tree, styles: &Styles, node: NodeId) -> f32 {
        if let Some(k) = self.text_stroke_width_track(tree, styles, node)
            && let AnimatedValue::TextStrokeWidth(width) = self.tracks[k].at(self.time)
        {
            return width;
        }
        styles.get(node).map_or(0.0, |s| s.text_stroke_width)
    }

    /// A route at the input clock. Routes inherit only when explicitly requested.
    pub fn navigation_at(&self, tree: &Tree, styles: &Styles, node: NodeId, side: usize) -> Option<NavigationTarget> {
        let property = *Animatable::NAVIGATION.get(side)?;
        let mut at = node;
        loop {
            if let Some(k) = self.track(at, property)
                && let AnimatedValue::Navigation(target) = self.tracks[k].at(self.time)
            {
                return target;
            }
            let style = styles.get(at)?;
            if style.navigation_inherit & (1 << side) == 0 {
                return style.navigation.as_ref().and_then(|v| v[side].clone());
            }
            match tree.node(at).parent() {
                Some(parent) if styles.get(parent).is_some() => at = parent,
                _ => return style.navigation.as_ref().and_then(|v| v[side].clone()),
            }
        }
    }
}

/// The elements and properties of `media`'s running tracks, in the tracks' order, and which properties they animate,
/// a bit for each ([`kind`]): worked out once a build. A box looks for its tracks of several properties and a text
/// for a track it inherits, and on a page of many running animations a search through these short keys stays in
/// cache where one through the tracks doesn't; a property no track animates isn't searched for at all.
#[derive(Default)]
pub(crate) struct Running {
    pub(crate) kinds: u128,
    pub(crate) keys: Vec<(NodeId, Animatable)>,
    /// The last element looked for and where its keys are: a box looks for several of its properties in a row.
    last: Cell<Option<(NodeId, u32, u32)>>,
}

impl Running {
    /// `media`'s running tracks, listed in `keys`' memory.
    pub(crate) fn of(media: &Media, mut keys: Vec<(NodeId, Animatable)>) -> Running {
        keys.clear();
        keys.extend(media.tracks.iter().map(|t| (t.node, t.property)));
        let kinds = keys.iter().fold(0, |k, &(_, p)| k | kind(p));
        Running {
            kinds,
            keys,
            last: Cell::new(None),
        }
    }

    /// Where `node`'s keys are, searched for once for the properties looked for after.
    #[inline]
    fn of_node(&self, node: NodeId) -> Range<usize> {
        // Boxes are mostly drawn in their elements' order, so the next one's keys often come right after.
        let mut within = 0..self.keys.len();
        if let Some((n, start, end)) = self.last.get() {
            match n.cmp(&node) {
                Ordering::Equal => return start as usize..end as usize,
                Ordering::Less => within.start = end as usize,
                Ordering::Greater => within.end = start as usize,
            }
        }
        let keys = &self.keys[within.clone()];
        let next = keys.first().is_none_or(|&(n, _)| n >= node);
        let start = within.start
            + if next {
                0
            } else {
                keys.partition_point(|&(n, _)| n < node)
            };
        let end = start + self.keys[start..].iter().take_while(|&&(n, _)| n == node).count();
        self.last.set(Some((node, start as u32, end as u32)));
        start..end
    }

    /// Where `node`'s track of `p` is.
    #[inline]
    fn find(&self, node: NodeId, p: Animatable) -> Option<usize> {
        let r = self.of_node(node);
        let at = self.keys[r.clone()].iter().position(|&(_, q)| q == p)?;
        Some(r.start + at)
    }
}

/// Property `p`'s bit in [`Running::kinds`].
#[inline]
pub(crate) const fn kind(p: Animatable) -> u128 {
    p.bit()
}

/// The bits of all of `properties` in [`Running::kinds`].
pub(crate) const fn kinds(properties: &[Animatable]) -> u128 {
    let (mut all, mut k) = (0, 0);
    while k < properties.len() {
        all |= kind(properties[k]);
        k += 1;
    }
    all
}

impl Builder<'_> {
    /// Whether a track animates property `p`.
    #[inline]
    pub(crate) fn animates(&self, p: Animatable) -> bool {
        self.running.kinds & kind(p) != 0
    }

    /// Whether a track animates one of `node`'s `properties`. Asked of many boxes, look first whether any on the page
    /// is ([`kinds`]).
    pub(crate) fn tracks_any(&self, node: NodeId, properties: &[Animatable]) -> bool {
        properties.iter().any(|&p| self.track(node, p).is_some())
    }

    /// [`Media::track`], found without a search when no track animates `p`.
    #[inline]
    pub(crate) fn track(&self, node: NodeId, p: Animatable) -> Option<usize> {
        if self.animates(p) {
            self.find_track(node, p)
        } else {
            None
        }
    }

    fn find_track(&self, node: NodeId, p: Animatable) -> Option<usize> {
        // What paint draws at its value now isn't the renderers' to play ([`Builder::sampled`]).
        let moving = self.running.kinds & corners::SHAPE_KINDS != 0;
        self.running
            .find(node, p)
            .filter(|_| !samples_corners(|| self.styles.get(node), self.media, moving, node, p))
    }

    /// [`Media::animates`]: whether any track animates `node`.
    #[inline]
    pub(crate) fn has_tracks(&self, node: NodeId) -> bool {
        !self.running.keys.is_empty() && !self.running.of_node(node).is_empty()
    }

    /// Whether `node`'s opacity is transitioning: it's then painted, in a layer, whatever its opacity is.
    #[inline]
    pub(crate) fn fades(&self, node: NodeId) -> bool {
        self.track(node, Animatable::Opacity).is_some()
    }

    /// [`Media::text_shadow_track`], when a text shadow animates.
    #[inline]
    pub(crate) fn text_shadow_track(&self, node: NodeId) -> Option<usize> {
        self.animates(Animatable::TextShadow)
            .then(|| self.media.text_shadow_track(self.tree, self.styles, node))
            .flatten()
    }

    /// [`Media::text_fill_track`], when a text fill's color or a color animates (a fill can be `currentColor`).
    #[inline]
    pub(crate) fn text_fill_track(&self, node: NodeId) -> Option<usize> {
        (self.running.kinds & (kind(Animatable::TextFillColor) | kind(Animatable::Color)) != 0)
            .then(|| self.media.text_fill_track(self.tree, self.styles, node))
            .flatten()
    }

    /// [`Media::text_stroke_width`], looking for a track only when a stroke's width animates.
    #[inline]
    pub(crate) fn text_stroke_width(&self, node: NodeId) -> f32 {
        if self.animates(Animatable::TextStrokeWidth) {
            self.media.text_stroke_width(self.tree, self.styles, node)
        } else {
            self.styles.get(node).map_or(0.0, |s| s.text_stroke_width)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_elements_animations_are_found_in_any_order() {
        let mut tree = Tree::new();
        let mut text = || tree.create(crate::dom::NodeKind::Text("a".into()), crate::dom::Span::default());
        let nodes: Vec<NodeId> = (0..6).map(|_| text()).collect();
        let animates = |n: usize| [1, 2, 4].contains(&n);
        let keys = [
            (nodes[1], Animatable::Color),
            (nodes[2], Animatable::Color),
            (nodes[2], Animatable::Opacity),
            (nodes[4], Animatable::Opacity),
        ];
        for first in 0..6 {
            for second in 0..6 {
                for third in 0..6 {
                    let running = Running {
                        keys: keys.to_vec(),
                        ..Default::default()
                    };
                    for n in [first, second, third] {
                        let found = running.of_node(nodes[n]);
                        assert!(keys[found.clone()].iter().all(|k| k.0 == nodes[n]));
                        assert_eq!(found.len(), usize::from(animates(n)) + usize::from(n == 2));
                    }
                }
            }
        }
    }
}
