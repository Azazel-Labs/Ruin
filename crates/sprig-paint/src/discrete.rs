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

/// Whether any of `media`'s tracks animates `-webkit-text-stroke-width`: once a build, so that texts look for their
/// own only when one does.
pub(crate) fn strokes(media: &Media) -> bool {
    media.tracks.iter().any(|t| t.property == Animatable::TextStrokeWidth)
}
