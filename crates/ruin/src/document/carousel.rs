//! Scrolling with CSS alone: what a scroll container's `::scroll-button()`s and `::scroll-marker`s do and which are
//! disabled or current (CSS Overflow 5), the links of a `scroll-target-group`, and where `scroll-initial-target` has
//! a scroll container start.
//!
//! The boxes are nodes the styles make (`generated::scroll`), laid out beside their scroll container. Their
//! states depend on where that is scrolled, so once a frame is laid out they're worked out, and what changed is
//! styled again in the same update. A smooth scroll counts as where it's going: a marker is current as soon as it's
//! chosen.

use super::*;
use crate::document::access::Role;
use crate::document::snap::pick;
use crate::dom::{ElementState, Side};
use crate::hash::{FastMap, FastSet, SlimMap};
use crate::style::computed::SnapAlign;
use ruin_css::sort::Sort as _;

/// The most times an update styles these boxes again: a layout that a button's or marker's new look changes can
/// change how far there is to scroll.
pub(crate) const PASSES: usize = 3;

/// How much of what shows a scroll button scrolls by, as Page Down does.
const PAGE: f32 = 0.875;
/// Nearer an end than this, in pixels, there's nothing more to scroll to.
const END: f32 = 0.5;

/// Which way each scroll container was last scrolled, across and down.
pub(crate) type Ways = SlimMap<NodeId, [Option<Side>; 2]>;
/// Where every scroll container is, where those that glide are going, and which way each last went.
pub(crate) type Scrolls = (FastMap<NodeId, (f32, f32)>, Vec<(NodeId, [f32; 2])>, Ways);

/// What scroll navigation keeps between updates.
#[derive(Debug, Default)]
pub(crate) struct Carousels {
    /// Whether the states are to be worked out though nothing drawn changed: a scroll container was sent somewhere.
    pub stale: bool,
    /// What a marker sent each scroll container to, and the offset that was: that's current while it's still headed
    /// there, though it may not reach the start (the last of several that show at once).
    sent: Vec<(NodeId, NodeId, (f32, f32))>,
    /// The elements with `scroll-target-group: auto`, and with `scroll-initial-target: nearest`, as last styled.
    link_groups: Vec<NodeId>,
    initial: FastSet<NodeId>,
    /// The scroll containers put at their initial target and where; `None` once scrolled on from there.
    started: Vec<(NodeId, Option<(f32, f32)>)>,
    /// Where everything was scrolled when the states were last worked out and nothing changed; `None` once something is
    /// styled or laid out. What's painted on its own, as an animation is, leaves the states as they are.
    settled: Option<FastMap<NodeId, (f32, f32)>>,
    /// What the scroll-state queries last answered were asked of ([`Scrolls`], empty when there are none); `None` once
    /// something is styled or laid out, as with `settled`.
    pub answered: Option<Scrolls>,
    /// Which way each scroll container was last scrolled by an amount, across and down: what `@container
    /// scroll-state(scrolled)` asks. Being sent somewhere, as `scroll_to` does, leaves it.
    pub scrolled: Ways,
}

impl Carousels {
    /// Takes in the styles of `nodes`, which changed: which of them group links, and which are initial targets.
    pub(crate) fn styled(&mut self, tree: &Tree, styles: &Styles, nodes: impl Iterator<Item = NodeId>) {
        let mut nodes = nodes.peekable();
        if nodes.peek().is_some() {
            (self.settled, self.answered) = (None, None);
        }
        if styles.none_of_many(&nodes, |s| s.scroll_snap.is_some()) {
            return;
        }
        for n in nodes {
            let Some(s) = styles.get(n) else { continue };
            let snap = s.snap();
            if !(snap.target_group || snap.initial_target) || tree.element(n).is_none() {
                continue;
            }
            if snap.initial_target {
                self.initial.insert(n);
            }
            if snap.target_group && !self.link_groups.contains(&n) {
                self.link_groups.push(n);
            }
        }
    }

    /// Something was laid out: where things scroll to may differ.
    pub(crate) fn laid_out(&mut self) {
        (self.settled, self.answered) = (None, None);
    }
}

impl Carousels {
    /// Whether any element groups links or is an initial target.
    pub(crate) fn any(&self) -> bool {
        !self.link_groups.is_empty() || !self.initial.is_empty()
    }
}

impl Document {
    /// Works out which scroll buttons are disabled and which markers are current from the live frame, and puts scroll
    /// containers at their initial targets. Returns whether any state changed, for the update to style again.
    pub(crate) fn sync_carousels(&mut self) -> bool {
        let stale = std::mem::take(&mut self.carousels.stale);
        if !self.tree.has_beside() && !self.carousels.any() {
            return false;
        }
        if !stale && self.carousels.settled.as_ref() == Some(&self.media.scroll) {
            return false;
        }
        profiling::scope!("ruin scroll navigation");
        self.forget_gone_boxes();
        let mut changed = self.start_at_targets();
        let mut owners: Vec<NodeId> = self.tree.beside_owners().collect();
        owners.sort_unstable();
        for scroller in owners {
            let Some(&beside) = self.tree.beside(scroller) else {
                continue;
            };
            let (w, h) = self.kept_scroll_range(scroller).unwrap_or((0.0, 0.0));
            let (x, y) = self.scroll_heading(scroller);
            for (button, side) in beside.buttons.into_iter().zip(beside.sides) {
                let left = match side {
                    Side::Up => y,
                    Side::Right => w - x,
                    Side::Down => h - y,
                    Side::Left => x,
                };
                if let Some(b) = button {
                    changed |= self.set_scroll_state(b, ElementState::DISABLED, left <= END);
                }
            }
            if let Some(group) = beside.group {
                let marks: Vec<(NodeId, NodeId)> = (self.tree.children(group))
                    .filter_map(|m| Some((m, self.tree.scroll_part_of(m)?)))
                    .collect();
                changed |= self.mark_current(scroller, &marks, Some(group));
            }
        }
        changed |= self.mark_links();
        self.carousels.settled = (!changed).then(|| self.media.scroll.clone());
        changed
    }

    /// Before `node` and what's in it are removed: the scroll buttons, marker groups and markers of theirs that are
    /// laid out elsewhere are let go of, and the next update takes in that they're gone.
    pub(crate) fn release_scroll_parts(&mut self, node: NodeId) {
        if !self.tree.has_beside() {
            return;
        }
        let mut parts: Vec<NodeId> = Vec::new();
        for n in self.tree.descendants(node) {
            if let Some(b) = self.tree.beside(n) {
                parts.extend(b.buttons.into_iter().chain([b.group]).flatten());
            }
            parts.extend(self.tree.scroll_marker(n));
        }
        for part in parts {
            self.release_inside(part);
            if let Some(p) = self.tree.node(part).parent() {
                self.splices.parent(p);
            }
            for d in self.tree.with_generated(part) {
                self.splices.removed.push(d);
                if let Some((frame, _)) = &mut self.current {
                    frame.styles.forget(d);
                }
            }
        }
    }

    /// Where scroll container `node` will be once it's done moving.
    pub(crate) fn scroll_heading(&self, node: NodeId) -> (f32, f32) {
        self.gliding_to(node).unwrap_or_else(|| self.media.scroll_offset(node))
    }

    /// Turns `state` on or off on `node`, a scroll button, a marker or a link, and has it styled again if that
    /// changes it.
    fn set_scroll_state(&mut self, node: NodeId, state: ElementState, on: bool) -> bool {
        let Some(n) = self.tree.get_mut(node).filter(|n| n.state.contains(state) != on) else {
            return false;
        };
        n.state.set(state, on);
        self.access_edits += 1;
        self.restyle_from(node, &[Feature::State]);
        true
    }

    /// Marks which of `marks`, markers with their targets, is current in `scroller`, which are before it and which
    /// after, and shows it in `group` if that scrolls.
    fn mark_current(&mut self, scroller: NodeId, marks: &[(NodeId, NodeId)], group: Option<NodeId>) -> bool {
        let Some(current) = self.current_target(scroller, marks) else {
            return false;
        };
        let mut changed = false;
        for (i, &(marker, _)) in marks.iter().enumerate() {
            let place = i.cmp(&current);
            let was = self.tree.node(marker).state.contains(ElementState::TARGET_CURRENT);
            for (state, is) in [
                (ElementState::TARGET_BEFORE, place.is_lt()),
                (ElementState::TARGET_CURRENT, place.is_eq()),
                (ElementState::TARGET_AFTER, place.is_gt()),
            ] {
                changed |= self.set_scroll_state(marker, state, is);
            }
            if place.is_eq()
                && !was
                && let Some(g) = group
            {
                self.show_in_group(g, marker);
            }
        }
        changed
    }

    /// Scrolls marker group `group`, if it scrolls, as little as shows `marker`.
    fn show_in_group(&mut self, group: NodeId, marker: NodeId) {
        let Some(range) = self.kept_scroll_range(group).filter(|&r| r != (0.0, 0.0)) else {
            return;
        };
        let Some((frame, _)) = self.current.as_ref() else {
            return;
        };
        let (Some(port), Some(b)) = (frame.layout.box_of(group), frame.layout.box_of(marker)) else {
            return;
        };
        let (port, r) = (port.padding_box(), b.rect);
        let (x, y) = self.media.scroll_offset(group);
        let near = |at: f32, start: f32, end: f32, size: f32, range: f32| {
            at.min(start).max(end - size).min(start.max(0.0)).clamp(0.0, range)
        };
        let to = (
            near(x, r.x - port.x, r.right() - port.x, port.w, range.0),
            near(y, r.y - port.y, r.bottom() - port.y, port.h, range.1),
        );
        self.scroll_snapped(group, to, SnapIntent::Nearest);
    }

    /// Which of `marks` is current: whose target `scroller`, or a scroll container in it, is scrolled to.
    fn current_target(&mut self, scroller: NodeId, marks: &[(NodeId, NodeId)]) -> Option<usize> {
        let mut left: Vec<usize> = (0..marks.len()).collect();
        let mut scroller = scroller;
        loop {
            // Each target, or the scroll container it's in that this one scrolls.
            let mut reps: Vec<(NodeId, usize)> = Vec::with_capacity(left.len());
            for &i in &left {
                reps.push((self.scrolled_by(scroller, marks[i].1), i));
            }
            let current = self.current_of(scroller, &reps)?;
            let rep = reps[current].0;
            if !reps.iter().any(|&(r, i)| r == rep && marks[i].1 != rep) {
                return Some(reps[current].1);
            }
            left = reps.iter().filter(|(r, _)| *r == rep).map(|&(_, i)| i).collect();
            if left.iter().any(|&i| marks[i].1 == rep) || rep == scroller {
                return left.into_iter().next();
            }
            scroller = rep;
        }
    }

    /// Whether `node` is a scroll container in the live frame: whether [`Document::scroll_range`] has one, without
    /// measuring it.
    fn is_scroll_box(&self, node: NodeId) -> bool {
        self.current.as_ref().is_some_and(|(f, _)| {
            f.styles.get(node).is_some_and(|s| s.is_scroller()) && f.layout.box_of(node).is_some()
        })
    }

    /// Element `target`, or the outermost scroll container it's in inside `scroller`.
    fn scrolled_by(&self, scroller: NodeId, target: NodeId) -> NodeId {
        let mut rep = target;
        for a in self.tree.ancestors(target) {
            if a == scroller {
                break;
            }
            if self.is_scroll_box(a) {
                rep = a;
            }
        }
        rep
    }

    /// Which of `reps`, in document order, `scroller` is scrolled to: the last at or before where it's scrolled, on
    /// the axis lines stack along and then the other, with those that can't be scrolled to spread over what's left
    /// to scroll (CSS Overflow 5, "Calculating the Active Scroll Marker").
    fn current_of(&mut self, scroller: NodeId, reps: &[(NodeId, usize)]) -> Option<usize> {
        if reps.is_empty() {
            return None;
        }
        let heading = self.scroll_heading(scroller);
        self.carousels
            .sent
            .retain(|&(n, _, to)| n != scroller || (to.0 - heading.0).abs() <= END && (to.1 - heading.1).abs() <= END);
        if let Some(&(_, target, _)) = self.carousels.sent.iter().find(|(n, ..)| *n == scroller)
            && let Some(i) = reps.iter().position(|&(r, _)| r == target)
        {
            return Some(i);
        }
        let range = self.kept_scroll_range(scroller)?;
        let (frame, _) = self.current.as_ref()?;
        let port = frame.layout.box_of(scroller)?.padding_box();
        let vertical = frame.styles.get(scroller)?.writing_mode.is_vertical();
        let axes = [(heading.0, range.0, port.w), (heading.1, range.1, port.h)];
        let targets: Vec<Option<[f32; 2]>> = reps.iter().map(|&(r, _)| self.target_offset(scroller, r)).collect();
        let mut left: Vec<usize> = (0..reps.len()).filter(|&i| targets[i].is_some()).collect();
        for axis in if vertical { [0, 1] } else { [1, 0] } {
            let (position, range, port) = axes[axis];
            if range <= END {
                continue;
            }
            let mut at: Vec<f32> = left.iter().map(|&i| targets[i].map_or(0.0, |t| t[axis])).collect();
            spread(&mut at, range, port);
            let picked = selected(&at, position, port)?;
            let mut k = 0;
            left.retain(|_| {
                k += 1;
                at[k - 1] == picked
            });
        }
        left.first().copied()
    }

    /// Where `scroller` scrolls to for `target`, in it, to be at its start, or where it snaps: not kept within how
    /// far it can go.
    fn target_offset(&self, scroller: NodeId, target: NodeId) -> Option<[f32; 2]> {
        let (frame, _) = self.current.as_ref()?;
        let port = frame.layout.box_of(scroller)?.padding_box();
        let rect = frame.layout.box_of(target).map(|b| b.rect).or_else(|| {
            // An inline element is where its text is.
            frame.layout.box_of(self.tree.node(target).parent()?).map(|b| b.rect)
        })?;
        let (style, area) = (frame.styles.get(scroller)?, frame.styles.get(target)?);
        let viewport = (frame.viewport.width, frame.viewport.height);
        let c = style.length_ctx(frame.styles.root, viewport);
        let m = area.length_ctx(frame.styles.root, viewport);
        let (snap, area) = (style.snap(), area.snap());
        let pad = |i: usize, of: f32| snap.padding[i].map_or(0.0, |l| l.resolve(of, &c));
        let margin = |i: usize| area.margin[i].resolve(0.0, &m);
        let align = |a: usize| match area.align[a] {
            SnapAlign::End if snap.axis.has(a) => 1,
            SnapAlign::Center if snap.axis.has(a) => 2,
            _ => 0,
        };
        Some([
            pick::aligned(
                align(0),
                [rect.x - port.x - margin(3), rect.right() - port.x + margin(1)],
                [pad(3, port.w), port.w - pad(1, port.w)],
            ),
            pick::aligned(
                align(1),
                [rect.y - port.y - margin(0), rect.bottom() - port.y + margin(2)],
                [pad(0, port.h), port.h - pad(2, port.h)],
            ),
        ])
    }

    /// Scrolls `scroller`, and the scroll containers in it that `target` is in, to have `target` at their starts, or
    /// where it snaps. Returns whether anything moved, or will.
    fn scroll_to_target(&mut self, scroller: NodeId, target: NodeId) -> bool {
        let mut moved = false;
        let mut rep = target;
        let mut at = self.tree.node(target).parent();
        while let Some(n) = at {
            at = self.tree.node(n).parent().filter(|_| n != scroller);
            let Some((w, h)) = self.kept_scroll_range(n) else {
                continue;
            };
            if let Some([x, y]) = self.target_offset(n, rep) {
                let to = (x.clamp(0.0, w), y.clamp(0.0, h));
                moved |= self.scroll_snapped(n, to, SnapIntent::Nearest);
                let heading = self.scroll_heading(n);
                self.carousels.sent.retain(|(s, ..)| *s != n);
                self.carousels.sent.push((n, rep, heading));
            }
            rep = n;
        }
        self.carousels.stale = true;
        moved
    }

    /// Activates scroll button or marker `node`: a button scrolls its scroll container most of what shows, on to the
    /// next snap position at least, and a marker scrolls to its element. `None` for any other node.
    pub(crate) fn activate_scroll_part(&mut self, node: NodeId) -> Option<KeyOutcome> {
        let owner = self.tree.scroll_part_of(node)?;
        if let Some(scroller) = self.tree.marker_scroller(node) {
            return Some(if self.scroll_to_target(scroller, owner) {
                KeyOutcome::Scrolled(scroller)
            } else {
                KeyOutcome::Pressed
            });
        }
        let b = *self.tree.beside(owner)?;
        let slot = b.buttons.iter().position(|&n| n == Some(node))?;
        let (frame, _) = self.current.as_ref()?;
        let port = frame.layout.box_of(owner)?.padding_box();
        let by = match b.sides[slot] {
            Side::Up => (0.0, -PAGE * port.h),
            Side::Right => (PAGE * port.w, 0.0),
            Side::Down => (0.0, PAGE * port.h),
            Side::Left => (-PAGE * port.w, 0.0),
        };
        self.carousels.sent.retain(|(n, ..)| *n != owner);
        self.carousels.stale = true;
        Some(if self.scroll_by(owner, by) {
            KeyOutcome::Scrolled(owner)
        } else {
            KeyOutcome::Pressed
        })
    }

    /// Whether `node` is a scroll button or marker, which presses as a button does.
    pub(crate) fn is_scroll_control(&self, node: NodeId) -> bool {
        self.tree
            .scroll_part_of(node)
            .is_some_and(|owner| self.tree.beside(owner).is_none_or(|b| b.group != Some(node)))
    }

    /// What a scroll button, marker or group is to a screen reader; `None` for any other node.
    pub(crate) fn scroll_part_role(&self, node: NodeId) -> Option<Role> {
        let owner = self.tree.scroll_part_of(node)?;
        let marker = self.tree.marker_scroller(node);
        let b = self.tree.beside(marker.unwrap_or(owner))?;
        Some(match (marker.is_some(), b.group == Some(node), b.tabs) {
            (true, _, true) => Role::Tab,
            (true, _, false) => Role::Link,
            (false, true, true) => Role::TabList,
            (false, true, false) => Role::Navigation,
            (false, false, _) => Role::Button,
        })
    }

    /// The name a scroll button's or marker's `content` gives it in place of its text: `"" / "Second slide"`.
    pub(crate) fn scroll_part_name(&self, node: NodeId) -> Option<String> {
        let owner = self.tree.scroll_part_of(node)?;
        let style = self.current.as_ref().and_then(|(f, _)| f.styles.get(node))?;
        generated::alt_text(
            (&self.tree, &self.atoms),
            &self.generated_context,
            (owner, node),
            &style.content,
        )
    }

    /// The tab index of a scroll button, marker or group, `None` when it can't be focused; the outer `None` for any
    /// other node. A button that comes to its end keeps the focus it has, so a pad's user isn't left without any.
    pub(crate) fn scroll_part_tab(&self, node: NodeId) -> Option<Option<i32>> {
        let owner = self.tree.scroll_part_of(node)?;
        let state = self.tree.node(node).state;
        if let Some(scroller) = self.tree.marker_scroller(node) {
            let tabs = self.tree.beside(scroller).is_some_and(|b| b.tabs);
            return Some(Some(if tabs && !state.contains(ElementState::TARGET_CURRENT) {
                -1
            } else {
                0
            }));
        }
        let group = self.tree.beside(owner).is_some_and(|b| b.group == Some(node));
        let off = state.contains(ElementState::DISABLED) && !state.contains(ElementState::FOCUS);
        Some((!group && !off).then_some(0))
    }

    /// An arrow, Home or End on a tab of a `scroll-marker-group: tabs`: the focus goes to the next tab that way and
    /// its panel is scrolled to. `None` when there's none that way, or `node` isn't one.
    pub(crate) fn scroll_tab_key(&mut self, user: User, node: NodeId, key: Key) -> Option<KeyOutcome> {
        let scroller = self.tree.marker_scroller(node)?;
        let b = *self.tree.beside(scroller)?;
        if !b.tabs {
            return None;
        }
        let tabs: Vec<NodeId> = self.tree.children(b.group?).collect();
        let to = match key {
            Key::Home => tabs.first().copied()?,
            Key::End => tabs.last().copied()?,
            Key::Up | Key::Down | Key::Left | Key::Right => {
                let at = tabs.iter().position(|&t| t == node)?;
                let center = |n: NodeId| self.element_rect(n).map(|r| (r.x + r.w / 2.0, r.y + r.h / 2.0));
                let (cx, cy) = center(node)?;
                // Beside it in the group, whichever way that runs on the page.
                [at.checked_sub(1), Some(at + 1)]
                    .into_iter()
                    .flatten()
                    .filter_map(|i| tabs.get(i).copied())
                    .find(|&t| {
                        center(t).is_some_and(|(x, y)| {
                            let across = (x - cx).abs() >= (y - cy).abs();
                            match key {
                                Key::Left => across && x < cx,
                                Key::Right => across && x > cx,
                                Key::Up => !across && y < cy,
                                _ => !across && y > cy,
                            }
                        })
                    })?
            }
            _ => return None,
        };
        if to != node {
            self.focus(user, Some(to), FocusFrom::Keyboard);
            self.activate_scroll_part(to);
        }
        Some(KeyOutcome::Focused(to))
    }

    /// The links of each `scroll-target-group`, with what they link to, and the scroll container around all of those.
    fn link_group(&self, group: NodeId) -> Option<(NodeId, Vec<(NodeId, NodeId)>)> {
        let href = self.atoms.get("href")?;
        let links: Vec<(NodeId, NodeId)> = (self.tree.descendants(group))
            .filter_map(|n| {
                let id = self.tree.element(n)?.attr(href)?.value.strip_prefix('#')?;
                Some((n, self.element_by_id(id)?))
            })
            .collect();
        let &(_, first) = links.first()?;
        let scroller = self
            .tree
            .ancestors(first)
            .find(|&a| self.is_scroll_box(a) && links.iter().all(|&(_, t)| self.tree.is_inside(t, a)))?;
        Some((scroller, links))
    }

    /// Marks the current link of each `scroll-target-group`.
    fn mark_links(&mut self) -> bool {
        let mut groups = std::mem::take(&mut self.carousels.link_groups);
        groups.retain(|&n| self.has_snap(n, |s| s.target_group));
        let mut changed = false;
        for &g in &groups {
            if let Some((scroller, links)) = self.link_group(g) {
                changed |= self.mark_current(scroller, &links, None);
            }
        }
        self.carousels.link_groups = groups;
        changed
    }

    /// Link `node`, in a `scroll-target-group`, activated: what it links to is scrolled to.
    pub(crate) fn follow_target_link(&mut self, node: NodeId) {
        let group = (self.carousels.link_groups.iter().copied()).find(|&g| self.tree.is_inside(node, g));
        if let Some((scroller, links)) = group.and_then(|g| self.link_group(g))
            && let Some(&(_, target)) = links.iter().find(|(l, _)| *l == node)
        {
            self.scroll_to_target(scroller, target);
        }
    }

    /// Whether `node` is styled with scroll properties that meet `is`.
    fn has_snap(&self, node: NodeId, is: impl Fn(&crate::style::computed::ScrollSnap) -> bool) -> bool {
        let style = self.current.as_ref().and_then(|(f, _)| f.styles.get(node));
        self.tree.get(node).is_some() && style.is_some_and(|s| is(s.snap()))
    }

    /// Puts each scroll container that nothing has scrolled yet at the first `scroll-initial-target: nearest` in it,
    /// and keeps it there as the page is laid out anew. Returns whether one moved.
    fn start_at_targets(&mut self) -> bool {
        if self.carousels.initial.is_empty() {
            return false;
        }
        // Only scrolled since: those scrolled on from their targets aren't put back.
        if self.carousels.settled.is_some() {
            for (s, at) in &mut self.carousels.started {
                *at = at.filter(|&at| at == self.media.scroll_offset(*s));
            }
            return false;
        }
        let mut initial = std::mem::take(&mut self.carousels.initial);
        initial.retain(|&n| self.has_snap(n, |s| s.initial_target));
        let tree = &self.tree;
        self.carousels.started.retain(|&(n, _)| tree.get(n).is_some());
        let mut moved = false;
        let mut seen = Vec::new();
        for n in self.in_document_order(&initial) {
            // Its nearest scroll container alone, and that for the first of its targets.
            let Some(s) = self.tree.ancestors(n).find(|&a| self.is_scroll_box(a)) else {
                continue;
            };
            if seen.contains(&s) {
                continue;
            }
            seen.push(s);
            let at = self.media.scroll_offset(s);
            let ours = match self.carousels.started.iter().find(|(o, _)| *o == s) {
                Some(&(_, was)) => was == Some(at),
                None => at == (0.0, 0.0),
            };
            self.carousels.started.retain(|(o, _)| *o != s);
            let mut put = None;
            if ours && let Some([x, y]) = self.target_offset(s, n) {
                moved |= self.scroll_set(s, (x, y));
                put = Some(self.media.scroll_offset(s));
            }
            self.carousels.started.push((s, put));
        }
        self.carousels.initial = initial;
        moved
    }

    /// `nodes` as they come in the document.
    fn in_document_order(&self, nodes: &FastSet<NodeId>) -> Vec<NodeId> {
        if nodes.len() < 2 {
            return nodes.iter().copied().collect();
        }
        let all = self.tree.descendants(self.tree.root());
        all.filter(|n| nodes.contains(n)).collect()
    }
}

/// Spreads the targets in `at` that can't be scrolled to the start over the last stretch there is to scroll, at each
/// end, so each is current somewhere.
fn spread(at: &mut [f32], range: f32, port: f32) {
    let stretch = (port / 8.0).min(range / 2.0);
    let first = at.iter().copied().fold(f32::INFINITY, f32::min);
    if first < stretch {
        for a in at.iter_mut().filter(|a| **a < stretch) {
            *a = (*a - first) / (stretch - first) * stretch;
        }
    }
    let end = range - stretch;
    let last = at.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    if last > end {
        for a in at.iter_mut().filter(|a| **a > end) {
            *a = (*a - end) / (last - end) * stretch + end;
        }
    }
}

/// The target current at `position`: the last at or before it, or one it's within half of what shows of when the one
/// before is further than that. The first when there's none.
fn selected(at: &[f32], position: f32, port: f32) -> Option<f32> {
    let mut sorted = at.to_vec();
    sorted.order_by(f32::total_cmp);
    sorted.dedup();
    let half = port / 2.0;
    let found = (0..sorted.len()).rev().find(|&i| {
        let near = i > 0 && sorted[i - 1] < position - half && sorted[i] < position + half;
        sorted[i] <= position + END || near
    });
    sorted.get(found.unwrap_or(0)).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets_past_the_end_share_the_last_stretch() {
        // Four slides, two showing at once: the last can't come to the start.
        let mut at = [0.0, 100.0, 200.0, 300.0];
        spread(&mut at, 200.0, 200.0);
        assert_eq!(at[..2], [0.0, 100.0]);
        assert!(at[2] < 200.0 && at[3] == 200.0, "{at:?}");
        assert_eq!(selected(&at, 0.0, 200.0), Some(0.0));
        assert_eq!(selected(&at, 100.0, 200.0), Some(100.0));
        assert_eq!(selected(&at, 200.0, 200.0), Some(200.0));
        assert_eq!(selected(&[50.0, 90.0], 0.0, 20.0), Some(50.0));
    }
}
