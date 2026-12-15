//! Document-sampled properties share track timing with renderer-sampled animations.

use super::*;
use sprig_style::navigation::NavigationTarget;
use sprig_style::transition::AnimatedValue;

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
    pub(crate) kinds: u64,
    pub(crate) keys: Vec<(NodeId, Animatable)>,
}

impl Running {
    /// `media`'s running tracks, listed in `keys`' memory.
    pub(crate) fn of(media: &Media, mut keys: Vec<(NodeId, Animatable)>) -> Running {
        keys.clear();
        keys.extend(media.tracks.iter().map(|t| (t.node, t.property)));
        let kinds = keys.iter().fold(0, |k, &(_, p)| k | kind(p));
        Running { kinds, keys }
    }
}

/// Property `p`'s bit in [`Running::kinds`].
#[inline]
pub(crate) fn kind(p: Animatable) -> u64 {
    1 << p as u32
}

impl Builder<'_> {
    /// Whether a track animates property `p`.
    #[inline]
    pub(crate) fn animates(&self, p: Animatable) -> bool {
        self.running.kinds & kind(p) != 0
    }

    /// [`Media::track`], found without a search when no track animates `p`.
    #[inline]
    pub(crate) fn track(&self, node: NodeId, p: Animatable) -> Option<usize> {
        if self.animates(p) {
            self.running.keys.binary_search(&(node, p)).ok()
        } else {
            None
        }
    }

    /// [`Media::animates`]: whether any track animates `node`.
    #[inline]
    pub(crate) fn has_tracks(&self, node: NodeId) -> bool {
        let keys = &self.running.keys;
        let at = keys.partition_point(|&(n, _)| n < node);
        keys.get(at).is_some_and(|&(n, _)| n == node)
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
