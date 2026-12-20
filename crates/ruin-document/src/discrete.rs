//! Repaint inherited geometry only when a discrete width's sampled value changes.

use super::*;

pub(crate) fn repaint_widths(
    tree: &Tree,
    styles: &Styles,
    media: &Media,
    previous: &[Track],
    changed: &[NodeId],
    repaint: &mut Vec<NodeId>,
) {
    let mut roots = Vec::new();
    for track in media.tracks.iter().chain(previous) {
        if track.property == Animatable::TextStrokeWidth && changed.contains(&track.node) {
            roots.push(track.node);
        }
    }
    roots.sort_unstable();
    roots.dedup();
    let mut pending = Vec::new();
    for root in roots {
        if tree.get(root).is_none() {
            continue;
        }
        pending.extend(tree.rendered(root));
        while let Some(node) = pending.pop() {
            if styles.get(node).is_some_and(|s| s.text_stroke_width_set)
                || media.track(node, Animatable::TextStrokeWidth).is_some()
            {
                continue;
            }
            repaint.push(node);
            pending.extend(tree.rendered(node));
        }
    }
}
