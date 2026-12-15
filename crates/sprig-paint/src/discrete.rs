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

/// Which properties `media`'s tracks animate, a bit for each ([`kind`]): worked out once a build, so that texts look
/// for a track they inherit (a stroke's width, a shadow, a fill's color) only when one of its kind runs, not
/// through every track for each glyph run.
pub(crate) fn kinds(media: &Media) -> u32 {
    media.tracks.iter().fold(0, |k, t| k | kind(t.property))
}

/// Property `p`'s bit in [`kinds`].
#[inline]
pub(crate) fn kind(p: Animatable) -> u32 {
    1 << p as u32
}

impl Builder<'_> {
    /// Whether a track animates property `p`.
    #[inline]
    pub(crate) fn animates(&self, p: Animatable) -> bool {
        self.kinds & kind(p) != 0
    }

    /// [`Media::track`], found without a search when no track animates `p`: a box looks for its tracks of several
    /// properties, and a page of many running animations has them in a long list.
    #[inline]
    pub(crate) fn track(&self, node: NodeId, p: Animatable) -> Option<usize> {
        if self.animates(p) {
            self.media.track(node, p)
        } else {
            None
        }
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
        (self.kinds & (kind(Animatable::TextFillColor) | kind(Animatable::Color)) != 0)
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
