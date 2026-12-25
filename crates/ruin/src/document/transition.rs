//! Starting transitions from a restyle, and the moves and inputs they animate.

use super::*;

/// Adds to `nodes` the boxes whose geometry changed from `old` to `new`, and to `texts` the texts whose layout
/// did, when the two have the same shape: the same boxes and texts in the same order, styled by the same
/// elements, so a display list built from `old` can be patched. Returns `false` when the shape changed, or when
/// so much moved that building the list again is cheaper.
pub(crate) fn layout_moves(
    old: &LayoutResult,
    new: &LayoutResult,
    paint: &PaintIndex,
    styles: &Styles,
    nodes: &mut Vec<NodeId>,
    texts: &mut Vec<usize>,
) -> bool {
    if old.root() != new.root() || old.boxes.len() != new.boxes.len() || old.texts.len() != new.texts.len() {
        return false;
    }
    let budget = (new.boxes.len() + new.texts.len()) / 2;
    let mut moved = 0;
    let mut spaces = crate::paint::Spaces::default();
    for (i, (a, b)) in old.boxes.iter().zip(&new.boxes).enumerate() {
        if a.node != b.node || old.children(a) != new.children(b) {
            return false;
        }
        // Drawn in a group that moved with it, a box that moved is drawn the same.
        if paint.box_moved_in(old, new, i, &mut spaces) {
            nodes.push(b.node);
            moved += 1;
        }
    }
    for (i, (a, b)) in old.texts.iter().zip(&new.texts).enumerate() {
        if a.owner != b.owner {
            return false;
        }
        let same_content = crate::layout::Held::ptr_eq(&a.content, &b.content);
        // Another content, styled by the same nodes; one lent on to another text isn't known.
        if !same_content
            && !a
                .content
                .get()
                .is_some_and(|x| crate::layout::same_nodes(x, &b.content))
        {
            return false;
        }
        if !same_content || paint.text_moved_in(old, new, i, &mut spaces) {
            texts.push(i);
            moved += 1;
        }
    }
    // A box on a motion path is placed against the box holding it, which may have moved or resized without it
    // (even one that draws nothing): when any box's geometry changed, those boxes are drawn again.
    let resized = |(a, b): (&BoxLayout, &BoxLayout)| a.rect != b.rect || a.border != b.border || a.padding != b.padding;
    let mut on_paths = new
        .boxes
        .iter()
        .filter(|b| styles.get(b.node).is_some_and(|s| s.has_motion_path()))
        .peekable();
    if on_paths.peek().is_some() && old.boxes.iter().zip(&new.boxes).any(resized) {
        for b in on_paths {
            if !nodes.contains(&b.node) {
                nodes.push(b.node);
                moved += 1;
            }
        }
    }
    moved <= budget
}

/// Shared before/after style context for full and incremental transition reconciliation.
pub(crate) struct TransitionCtx<'a> {
    pub tree: &'a Tree,
    pub styles: &'a Styles,
    pub layout: &'a LayoutResult,
    pub viewport: (f32, f32),
    /// The registered custom properties, which transition by restyling (see `crate::document::property`), not as effects'
    /// inputs.
    pub registry: &'a crate::style::property::Registry,
}

/// A running track of a node's property: one there was, at its index, or one this restyle started.
#[derive(Clone, Copy)]
enum Slot {
    Kept(usize),
    Added(usize),
}

pub(crate) fn rendered(tree: &Tree, styles: &Styles, node: NodeId) -> bool {
    tree.get(node).is_some()
        && std::iter::once(node).chain(tree.ancestors(node)).all(|n| {
            styles
                .get(n)
                .is_none_or(|s| s.display != crate::style::computed::Display::None)
        })
}

/// Starts, turns and stops transitions after restyling. `from` is consumed; `repaint` receives changed targets.
/// Transform lengths resolve against the previous layout; what `@starting-style` starts that has no box in it goes in
/// `entering`, for [`enter`]. Returns whether any targets were added.
pub(crate) fn transition(
    media: &mut Media,
    cx: TransitionCtx<'_>,
    from: &mut Vec<(NodeId, AnimatedValues)>,
    restyled: bool,
    repaint: &mut Vec<NodeId>,
    entering: &mut Vec<(NodeId, Arc<[crate::style::values::TransformFn]>)>,
) -> bool {
    profiling::scope!("ruin transitions");
    let TransitionCtx {
        tree,
        styles,
        layout,
        viewport,
        registry,
    } = cx;
    let time = media.time;
    let before = repaint.len();
    // The size of the box a transform's percentages are of (its `transform-box`).
    let size = |node: NodeId| match (layout.box_of(node), styles.get(node)) {
        (Some(b), Some(s)) => {
            let r = crate::paint::transform_rect(s, b);
            (r.w, r.h)
        }
        (Some(b), None) => (b.rect.w, b.rect.h),
        // Not laid out yet: of any size, so that two transforms that differ in percentages alone differ, until
        // [`enter`] knows the box.
        _ => (1.0, 1.0),
    };
    // New tracks and the indices of those that stop wait to the end, to be put in and taken out in one pass: one
    // at a time, each moved every track after it, which made a theme switch's thousands of tracks quadratic. In
    // node order, an element's waiting tracks are the last ones, so it finds its own there.
    let mut added: Vec<Track> = Vec::new();
    let mut gone: Vec<usize> = Vec::new();
    from.sort_by_key(|(node, _)| *node);
    for (node, was) in from.drain(..) {
        if !rendered(tree, styles, node) {
            continue;
        }
        let Some(style) = styles.get(node) else { continue };
        ramp_inputs(
            media,
            style,
            node,
            &was,
            &style.length_ctx(styles.root, viewport),
            registry,
            repaint,
        );
        let now = AnimatedValues::of(style);
        let ctx = style.length_ctx(styles.root, viewport);
        let size = size(node);
        for p in Animatable::ALL.into_iter().filter(|p| p.applies_to(style)) {
            // Most of a restyled element's properties stay as they were: nothing starts, turns or stops.
            if was.unchanged(&now, p) {
                continue;
            }
            let running = added
                .iter()
                .rev()
                .take_while(|t| t.node == node)
                .position(|t| t.property == p)
                .map(|i| Slot::Added(added.len() - 1 - i))
                .or_else(|| {
                    let k = media.track(node, p)?;
                    let stopped = gone
                        .iter()
                        .rev()
                        .take_while(|&&g| media.tracks[g].node == node)
                        .any(|&g| g == k);
                    (!stopped).then_some(Slot::Kept(k))
                });
            let old = running.map(|s| match s {
                Slot::Kept(k) => &media.tracks[k],
                Slot::Added(j) => &added[j],
            });
            // A keyframe animation of the property is drawn over any transition of it.
            if old.is_some_and(|t| t.animation.is_some()) {
                continue;
            }
            // The ends, from where it is (a running transition's value now, or the value before), and whether a
            // running one is going back to where it started.
            let ends = match (was.resolved(p, size, &ctx), now.resolved(p, size, &ctx)) {
                (Some(a), Some(b)) => {
                    if a == b {
                        continue;
                    }
                    let start = old.map_or(a, |t| t.at(time));
                    let back = old.is_some_and(|t| t.from == b);
                    (start != b).then_some((start, b, back))
                }
                _ => {
                    if was.transform == now.transform {
                        continue;
                    }
                    let to = Ops::of(&now.transform, size, &ctx);
                    let start = match old.map(|t| t.at(time)) {
                        Some(AnimatedValue::Transform(v)) => Ops::from_value(&v),
                        _ => Ops::of(&was.transform, size, &ctx),
                    };
                    let (a, b) = transform_pair(&start, &to);
                    let back = old.is_some_and(
                        |t| matches!(t.from, AnimatedValue::Transform(f) if same_matrix(&f.matrix4(), &to.matrix())),
                    );
                    (a != b).then_some((AnimatedValue::Transform(a), AnimatedValue::Transform(b), back))
                }
            };
            // Incompatible shadow/filter/layout pairs need allow-discrete, just like discrete properties.
            // Their existing evaluators switch the entire pair at halfway eased progress.
            let timing = style.transitions.as_ref().and_then(|t| t.of(p));
            let allow_discrete = timing
                .as_ref()
                .is_some_and(|t| t.behavior == crate::style::transition::TransitionBehavior::AllowDiscrete);
            let ends = ends.filter(|(a, b, _)| {
                allow_discrete
                    || match (a, b) {
                        (AnimatedValue::Shadows(a), AnimatedValue::Shadows(b)) => {
                            crate::style::transition::shadow::compatible(a, b)
                        }
                        (AnimatedValue::Filters(a), AnimatedValue::Filters(b)) => {
                            crate::style::transition::filter::compatible(a, b)
                        }
                        // `auto`, a keyword or a nonlinear math function with a percentage, against anything else.
                        (AnimatedValue::Layout(a), AnimatedValue::Layout(b)) => a.interpolates(b),
                        (AnimatedValue::OffsetDistance(a), AnimatedValue::OffsetDistance(b)) => a.interpolates(b),
                        (AnimatedValue::OffsetRotate(a), AnimatedValue::OffsetRotate(b)) => a.interpolates(b),
                        (AnimatedValue::ClipPath(a), AnimatedValue::ClipPath(b)) => a.interpolates(b),
                        (AnimatedValue::Images(a), AnimatedValue::Images(b)) => a.interpolates(b),
                        _ => true,
                    }
            });
            let track = timing.zip(ends).map(|(tm, (start, to, back))| {
                // Going back to where a running transition started takes as long as it took to get here (CSS's
                // reversing shortening).
                let factor = match old {
                    Some(t) if back && time >= t.start => t.progress(time).clamp(0.0, 1.0),
                    _ => 1.0,
                };
                let delay = if tm.delay < 0.0 { tm.delay * factor } else { tm.delay };
                Track {
                    node,
                    property: p,
                    from: start,
                    to,
                    start: time + f64::from(delay),
                    duration: tm.duration * factor,
                    easing: tm.easing,
                    pivot: [0.0; 4],
                    perspective: [0.0; 3],
                    radii_mask: 15,
                    scale: 1.0,
                    animation: None,
                }
            });
            if track.is_some() && p == Animatable::Transform && layout.box_of(node).is_none() {
                entering.push((node, was.transform.clone()));
            }
            match (running, track) {
                (Some(Slot::Kept(k)), Some(t)) => media.tracks[k] = t,
                (Some(Slot::Added(j)), Some(t)) => added[j] = t,
                (None, Some(t)) => added.push(t),
                (Some(Slot::Kept(k)), None) => gone.push(k),
                (Some(Slot::Added(j)), None) => {
                    added.remove(j);
                }
                (None, None) => continue,
            }
            repaint.push(node);
        }
    }
    // Over, or no longer what the element's style says (its style changed without a transition of it, it no
    // longer transitions the property, or it's no longer drawn): the style's value is drawn from now on.
    // Keyframe animations are kept up to date by `animate::sync`. Tracks are sorted by node, so what an element's
    // tracks check against (its values, whether it's drawn) is read once for all of them.
    let mut element: Option<(NodeId, AnimatedValues, bool)> = None;
    gone.sort_unstable();
    let mut gone = gone.into_iter().peekable();
    let mut index = 0;
    let sort = !added.is_empty();
    media.tracks.append(&mut added);
    let view = media.view_transition.clone();
    media.tracks.retain(|t| {
        index += 1;
        if gone.next_if_eq(&(index - 1)).is_some() {
            return false;
        }
        let stays = t.animation.is_some()
            // Those of a view transition's boxes are its own.
            || view.as_ref().is_some_and(|v| time < t.end() && v.drives(t.node))
            // A box's way to where it's laid out is started and turned by the layout (see [`glide`]).
            || t.property == Animatable::Place
                && time < t.end()
                && styles
                    .get(t.node)
                    .is_some_and(|s| s.transitions.as_ref().is_some_and(|tr| tr.covers(t.property)))
                && (!restyled || rendered(tree, styles, t.node))
            || t.property != Animatable::Place
                && time < t.end()
                && (!restyled
                    || styles.get(t.node).is_some_and(|s| {
                        let (_, values, shown) = match &mut element {
                            Some(e) if e.0 == t.node => e,
                            e => e.insert((t.node, AnimatedValues::of(s), rendered(tree, styles, t.node))),
                        };
                        let ctx = s.length_ctx(styles.root, viewport);
                        let target = match values.resolved(t.property, size(t.node), &ctx) {
                            Some(v) => v == t.to,
                            None => match t.to {
                                AnimatedValue::Transform(to) => {
                                    same_matrix(&Ops::of(&s.transforms(), size(t.node), &ctx).matrix(), &to.matrix4())
                                }
                                _ => false,
                            },
                        };
                        target
                            && *shown
                            && t.property.applies_to(s)
                            && s.transitions.as_ref().is_none_or(|tr| tr.covers(t.property))
                    }));
        if !stays {
            repaint.push(t.node);
        }
        stays
    });
    if sort {
        // Two sorted runs, the tracks there were and the new ones: merged in one pass.
        media.tracks.sort_by_key(|t| (t.node, t.property));
    }
    // The same of effects' inputs.
    let effects = media.effects.clone();
    media.ramps.retain(|r| {
        let stays = time < r.ramp.end()
            && (!restyled
                || styles.get(r.node).is_some_and(|s| {
                    let ctx = s.length_ctx(styles.root, viewport);
                    rendered(tree, styles, r.node)
                        && input_target(&effects, s, &r.property, &ctx) == Some(r.to)
                        && s.transitions.as_ref().is_none_or(|tr| tr.covers_custom(&r.property))
                }));
        if !stays {
            repaint.push(r.node);
        }
        stays
    });
    repaint.len() > before
}

/// Works out again the transform transitions of `entering`, elements that had no box when they started, whose
/// percentages are of the boxes `layout` gave them: a toast that comes in from `translateY(100%)`, say.
pub(crate) fn enter(
    media: &mut Media,
    styles: &Styles,
    layout: &LayoutResult,
    viewport: (f32, f32),
    entering: &mut Vec<(NodeId, Arc<[crate::style::values::TransformFn]>)>,
) {
    for (node, from) in entering.drain(..) {
        let (Some(b), Some(style)) = (layout.box_of(node), styles.get(node)) else {
            continue;
        };
        let Some(k) = media.track(node, Animatable::Transform) else {
            continue;
        };
        let r = crate::paint::transform_rect(style, b);
        let ctx = style.length_ctx(styles.root, viewport);
        let to = Ops::of(&style.transforms(), (r.w, r.h), &ctx);
        let (from, to) = transform_pair(&Ops::of(&from, (r.w, r.h), &ctx), &to);
        let t = &mut media.tracks[k];
        if t.animation.is_none() {
            (t.from, t.to) = (AnimatedValue::Transform(from), AnimatedValue::Transform(to));
        }
    }
}

/// Starts, turns and stops transitions of the inputs of `node`'s effects after a restyle: those whose custom
/// properties changed from `was` to what `style` has now, read as their params' kinds (lengths with `ctx`).
pub(crate) fn ramp_inputs(
    media: &mut Media,
    style: &ComputedStyle,
    node: NodeId,
    was: &AnimatedValues,
    ctx: &crate::style::values::LengthCtx,
    registry: &crate::style::property::Registry,
    repaint: &mut Vec<NodeId>,
) {
    if Arc::ptr_eq(&was.custom, &style.custom) || media.effects.is_empty() {
        return;
    }
    let Some(names) = &style.effect else { return };
    let effects = media.effects.clone();
    let time = media.time;
    for name in names.iter() {
        let Some(e) = effects.get(name) else { continue };
        for (i, param) in e.params().iter().enumerate() {
            let property = e.property(i);
            // A registered property's value transitions itself, and the effect reads it as it goes.
            if registry.get(property).is_some() {
                continue;
            }
            let before = was
                .custom
                .iter()
                .rev()
                .find(|(n, _)| &**n == property)
                .map(|(_, v)| &**v);
            let after = style.custom_property(property);
            if before == after {
                continue;
            }
            let value = |text: Option<&str>| {
                text.and_then(|t| param.parse(t, ctx, style.color))
                    .unwrap_or(param.default)
            };
            let to = value(after);
            let running = media.ramp(node, property);
            let old = running.map(|k| &media.ramps[k]);
            // From where it is: a running transition's value now, or the value before.
            let start = old.map_or_else(|| value(before), |r| r.ramp.at(r.to, time));
            let timing = style.transitions.as_ref().and_then(|t| t.of_custom(property));
            let ramp = timing.filter(|_| start != to).map(|tm| {
                // Going back to where a running transition started takes as long as it took to get here.
                let factor = match old {
                    Some(r) if r.ramp.from == to && time >= r.ramp.start => r.ramp.progress(time).clamp(0.0, 1.0),
                    _ => 1.0,
                };
                let delay = if tm.delay < 0.0 { tm.delay * factor } else { tm.delay };
                ParamRamp {
                    node,
                    property: Arc::from(property),
                    to,
                    ramp: crate::fx::effect::Ramp {
                        from: start,
                        start: time + f64::from(delay),
                        duration: tm.duration * factor,
                        easing: tm.easing,
                    },
                }
            });
            match (running, ramp) {
                (Some(k), Some(r)) => media.ramps[k] = r,
                (None, Some(r)) => {
                    let at = media
                        .ramps
                        .partition_point(|x| (x.node, &*x.property) < (node, property));
                    media.ramps.insert(at, r);
                }
                (Some(k), None) => {
                    media.ramps.remove(k);
                }
                (None, None) => continue,
            }
            repaint.push(node);
        }
    }
}

/// The value custom property `property` gives the input of one of `style`'s effects that reads it, or that
/// input's default where it's unset: `None` if none of its effects reads it.
pub(crate) fn input_target(
    effects: &crate::fx::effect::Effects,
    style: &ComputedStyle,
    property: &str,
    ctx: &crate::style::values::LengthCtx,
) -> Option<crate::fx::effect::Value> {
    let names = style.effect.as_ref()?;
    names.iter().filter_map(|n| effects.get(n)).find_map(|e| {
        let i = (0..e.params().len()).find(|&i| e.property(i) == property)?;
        let param = &e.params()[i];
        Some(
            style
                .custom_property(property)
                .and_then(|t| param.parse(t, ctx, style.color))
                .unwrap_or(param.default),
        )
    })
}

/// Whether two transforms are the same but for rounding.
pub(crate) fn same_matrix(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| (x - y).abs() <= 1e-4 * x.abs().max(y.abs()).max(1.0))
}

// A document runs on a thread of its own (a window's page thread): whatever it holds has to let it move there.
const _: () = {
    const fn send<T: Send>() {}
    send::<Document>();
};
