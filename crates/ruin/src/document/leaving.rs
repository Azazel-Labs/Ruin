//! What's taken out of the page and has an `@-ruin-exit-style` animates out: [`Document::remove`] lets go of the element at
//! once, and a picture of it, the commands that drew it ([`Snapshot`]), is shown where it was until its transitions
//! end.
//!
//! The picture is in a box of Ruin's own in the element that held it, generated as a `::before` is: in the tree for
//! layout, paint and the clock, and in no list of children, so nothing else has to know. Nothing makes room for it,
//! and it moves, scrolls and is clipped with what holds it.
//!
//! The box has the transform, opacity, filter and clip path the element was drawn through, its transitions of them on
//! their way, and goes to those of the element's `@-ruin-exit-style`.

use super::*;
use crate::paint::Snapshot;
use crate::style::StyleChange;
use crate::style::computed::{BoxSizing, ClipPathValue, Display, PointerEvents, Position, Visibility};
use crate::style::values::{Length, LengthAuto, Size};
use ruin_css::sort::Sort as _;

/// What the picture's box takes over from the element.
const OWN: [Animatable; 4] = [
    Animatable::Opacity,
    Animatable::Transform,
    Animatable::Filter,
    Animatable::ClipPath,
];

/// Something on its way out.
pub(crate) struct Leaving {
    /// The box that shows it.
    pub node: NodeId,
    /// What it goes to.
    style: ComputedStyle,
    /// What it goes from, until the update that starts it.
    pub from: Option<AnimatedValues>,
}

/// What an element about to be taken out leaves behind.
pub(crate) struct Leaves {
    /// The element that's drawn: the one that's taken out, or a component's only one.
    of: NodeId,
    holder: NodeId,
    picture: Snapshot,
    style: ComputedStyle,
    from: AnimatedValues,
    /// Whether its running transitions go on in the picture's box.
    goes_on: bool,
}

impl Document {
    /// What `node`, still in the page, leaves behind as it's taken out: `None` when it goes at once, as it does without
    /// a rule in `@-ruin-exit-style` for it, a transition or animation to go by, or a box that's drawn.
    ///
    /// A component's own element, `<item-card>`, mostly says nothing about how it leaves, and the one element that the
    /// component draws does: then it's that one that leaves.
    pub(crate) fn leaves(&mut self, node: NodeId) -> Option<Leaves> {
        if !self.index.as_ref().is_some_and(|index| index.exits()) {
            return None;
        }
        let mut of = node;
        loop {
            if let Some(leaves) = self.leaves_as(of, node) {
                return Some(leaves);
            }
            of = self.drawn_by_component(of)?;
        }
    }

    /// The only thing in a component's own element, when that's an element.
    fn drawn_by_component(&self, node: NodeId) -> Option<NodeId> {
        if !self.tag_name(node)?.contains('-') {
            return None;
        }
        let mut only = None;
        for child in self.tree.children(node) {
            match &self.tree.node(child).kind {
                NodeKind::Element(_) if only.is_none() => only = Some(child),
                NodeKind::Element(_) => return None,
                NodeKind::Text(text) if !text.trim().is_empty() => return None,
                _ => {}
            }
        }
        only
    }

    /// What's left of `node` when `removed`, it or something around it, is taken out.
    fn leaves_as(&mut self, node: NodeId, removed: NodeId) -> Option<Leaves> {
        let element = self.tree.element(node)?;
        if !self.index.as_ref().is_some_and(|index| index.may_exit(element)) {
            return None;
        }
        if self.leaving.iter().any(|l| l.node == node) || self.tag_name(node)?.starts_with("ruin-") {
            return None;
        }
        let (frame, index) = self.current.as_mut()?;
        let rect = frame.layout.box_of(node)?.rect;
        let was = frame.styles.get(node)?.clone();
        let holder = self
            .tree
            .ancestors(removed)
            .find_map(|a| Some((a, frame.layout.box_of(a)?.clone())));
        let exit = crate::style::exit_style(
            CascadeInput {
                tree: &self.tree,
                atoms: &mut self.atoms,
                sheets: &self.sheets,
                index: self.index.as_ref()?,
                source: self.page,
                viewport: (frame.viewport.width, frame.viewport.height),
                fonts: Some(&mut |s| self.engine.font_units(s)),
            },
            &mut frame.styles,
            node,
            &mut frame.diagnostics,
        )?;
        let animates = exit.animations.is_some() && exit.animations != was.animations;
        let runs = |p: Animatable| exit.transitions.as_ref().is_some_and(|t| t.of(p).is_some());
        if !animates && !OWN.into_iter().any(runs) {
            return None;
        }
        // One whose keyframes move it now, or that's drawn in perspective, is a picture with all that in it, and goes
        // from there by what its `@-ruin-exit-style` changes.
        let animated = |t: &Track| t.node == node && t.animation.is_some() && OWN.contains(&t.property);
        let whole = Snapshot::projected(index, &frame.layout, node)
            || was.motion.is_some()
            || self.media.tracks.iter().any(animated);
        let list = &frame.display_list;
        let (picture, filtered) = match whole {
            true => (
                Snapshot::of(list, index, &frame.layout, Some(node), &[], (0.0, 0.0))?,
                false,
            ),
            false => Snapshot::bare(list, index, &frame.layout, node)?,
        };
        let mut style = ComputedStyle::initial();
        style.display = Display::Block;
        style.visibility = Visibility::Visible;
        style.pointer_events = PointerEvents::None;
        style.box_sizing = BoxSizing::BorderBox;
        (style.width, style.height) = (Size::Length(Length::Px(rect.w)), Size::Length(Length::Px(rect.h)));
        style.z_index = was.z_index;
        style.mix_blend_mode = was.mix_blend_mode;
        style.isolation = was.isolation;
        style.transitions = exit.transitions.clone();
        style.animations = exit.animations.clone().filter(|_| animates);
        // What its lengths are of.
        (style.font_size, style.line_height, style.cq) = (exit.font_size, exit.line_height, exit.cq);
        style.color = exit.color;
        style.opacity = exit.opacity;
        style.transform_origin = exit.transform_origin;
        style.transform = exit.transform.clone();
        style.individual_transforms = exit.individual_transforms.clone();
        style.clip_path = exit.clip_path.clone();
        // It leaves out of flow, where a `clip` that did nothing would start to.
        if !was.position.out_of_flow() {
            style.clip_path.set_rect(None);
        }
        style.filter = exit.filter.clone();
        let from = if whole {
            if style.transform == was.transform {
                style.transform = Arc::from([]);
            }
            if style.individual_transforms == was.individual_transforms {
                style.individual_transforms = None;
            }
            if style.clip_path == was.clip_path {
                style.clip_path = ClipPathValue::None;
            }
            if style.filter == was.filter {
                style.filter = Arc::from([]);
            }
            AnimatedValues::of(&ComputedStyle::initial())
        } else {
            let mut from = AnimatedValues::of(&was);
            if filtered {
                style.filter = Arc::from([]);
                from.filter = Arc::from([]);
            }
            from
        };
        // Where the host moved it, or its anchor, is where it leaves from.
        let moved = self.media.translate.get(&node).filter(|_| !whole);
        let mut at = moved.map_or((0.0, 0.0), |t| {
            (t.x + t.x_percent / 100.0 * rect.w, t.y + t.y_percent / 100.0 * rect.h)
        });
        if let Some(f) = self.media.follow.get(&node).filter(|_| !whole) {
            at = (at.0 + f.0, at.1 + f.1);
        }
        at = (at.0 + rect.x, at.1 + rect.y);
        let holder = match holder {
            // The viewport's, unless something around it holds it.
            Some((root, _)) if was.position == Position::Fixed && !self.held_fixed(node) => {
                style.position = Position::Fixed;
                root
            }
            Some((holder, b)) => {
                style.position = Position::Held;
                at = (at.0 - b.rect.x - b.border[3], at.1 - b.rect.y - b.border[0]);
                holder
            }
            None => {
                style.position = Position::Held;
                self.tree.root()
            }
        };
        let px = |v: f32| LengthAuto::Length(Length::Px(v));
        (style.inset[3], style.inset[0]) = (px(at.0), px(at.1));
        // Nothing else of the box changes, whatever the element was: a `transition: all` has only these to run.
        let was = from;
        let mut from = AnimatedValues::of(&style);
        from.opacity = was.opacity;
        from.transform = was.transform;
        from.filter = was.filter;
        from.clip_path = was.clip_path;
        Some(Leaves {
            of: node,
            holder,
            picture,
            style,
            from,
            goes_on: !whole,
        })
    }

    /// Whether something around `node` holds the `position: fixed` boxes in it.
    fn held_fixed(&self, node: NodeId) -> bool {
        let Some((frame, _)) = &self.current else { return false };
        self.tree
            .ancestors(node)
            .any(|a| frame.styles.get(a).is_some_and(crate::style::computed::holds_fixed))
    }

    /// Shows what an element, just taken out, left behind.
    pub(crate) fn send_off(&mut self, leaves: Leaves) {
        let Leaves {
            of,
            holder,
            picture,
            style,
            from,
            goes_on,
        } = leaves;
        if self.tree.get(holder).is_none() {
            return;
        }
        let tag = self.atoms.intern("::leaving");
        let shows = self
            .tree
            .create(NodeKind::Element(crate::dom::Element::new(tag)), Span::default());
        self.tree.set_leaving(holder, shows);
        self.splices.parent(holder);
        if goes_on {
            for t in &mut self.media.tracks {
                if t.node == of && (OWN.contains(&t.property) || t.property == Animatable::Place) {
                    t.node = shows;
                }
            }
            self.media.tracks.order_by_key(|t| (t.node, t.property));
        }
        self.media.leaving.insert(shows, Arc::new(picture));
        self.leaving.push(Leaving {
            node: shows,
            style,
            from: Some(from),
        });
    }

    /// Lets go of the pictures of what has left.
    pub(crate) fn finish_leaving(&mut self) {
        if self.leaving.is_empty() {
            return;
        }
        let time = self.media.time;
        // An animation without an end doesn't keep it.
        let running = |t: &Track| match &t.animation {
            Some(a) => a.iterations.is_finite() && t.moving(time),
            None => time < t.end(),
        };
        let gone: Vec<NodeId> = (self.leaving.iter())
            .filter(|l| l.from.is_none() && !self.media.tracks.iter().any(|t| t.node == l.node && running(t)))
            .map(|l| l.node)
            .collect();
        for node in gone {
            self.remove(node).expect("a box of what's leaving");
        }
    }
}

/// Gives the boxes of what just left their styles in a live page, to start their transitions from.
pub(crate) fn start(
    leaving: &mut [Leaving],
    tree: &Tree,
    styles: &mut Styles,
    changes: &mut Vec<StyleChange>,
    splices: &mut edit::Splices,
) {
    for l in leaving {
        let Some(from) = l.from.take() else { continue };
        styles.set_own(l.node, &l.style);
        styles.transition_from.push((l.node, from));
        if let Some(p) = tree.get(l.node).and_then(|n| n.parent()) {
            splices.parent(p);
        }
        changes.push(StyleChange::rendered(l.node));
    }
}

/// Gives the boxes of what's leaving their styles in a page styled afresh. What a `live` one hasn't started yet starts;
/// a frame aside doesn't have it.
pub(crate) fn style(leaving: &[Leaving], styles: &mut Styles, live: bool) {
    for l in leaving {
        match &l.from {
            None => {}
            Some(from) if live => styles.transition_from.push((l.node, from.clone())),
            Some(_) => continue,
        }
        styles.set_own(l.node, &l.style);
    }
}
