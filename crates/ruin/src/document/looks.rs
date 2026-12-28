//! Controls the app draws itself. A page asks for a look by name, `appearance: host(brass-lever)`, on an ordinary
//! control; an app that [claims](Document::claim_look) the name draws it, in its own world with its own renderer,
//! while the control stays the page's: its layout, value, hover, press and focus, keys and gamepad, bindings and
//! accessibility. Where nobody claims the name, Ruin draws the control as any other.
//!
//! Each frame, after [`Document::update`], the app takes what changed ([`Document::take_look_changes`]) and moves its
//! geometry to match. It finds what its own pointer is on in its own way (a line trace, a physics query), and says so
//! with [`Document::point_on`]: which control, and how far along it. [`ControlTrack`] turns a ray into that. With
//! [`Document::place_control`] it says where the control is seen, so the arrow keys, anchored boxes and screen readers
//! know.

mod track;

use std::sync::Arc;

pub use track::ControlTrack;

use crate::dom::{Diagnostic, ElementState, NodeId};
use crate::fx::effect::{Param, Value};
use crate::hash::FastMap;
use crate::layout::Rect;
use crate::style::Styles;
use crate::style::values::Color;

use crate::document::focus::User;
use crate::document::input::{Button, Input, Pointer, Response};
use crate::document::{Document, Visibility};

/// A control the app draws, as the live frame has it: see [`Document::host_controls`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct HostControl {
    pub node: NodeId,
    /// The look the page asks for: the name in its `appearance: host(<name>)`.
    pub look: Arc<str>,
    /// How it's being used: `HOVER`, `ACTIVE`, `FOCUS`, `FOCUS_VISIBLE`, `CHECKED` and the rest.
    pub state: ElementState,
    pub disabled: bool,
    /// Its value, from 0 at its lowest to 1 at its highest: a slider's, or an `aria-valuenow` between
    /// its `aria-valuemin` and `aria-valuemax` (0 and 100 where it has none), as a gauge has; 0 or 1 for a checkbox or radio button. `None` for one without a value (a button), or that
    /// doesn't know it (a gauge without one).
    pub value: Option<f32>,
    /// Where it is on the page, in page pixels, as [`Document::drawn_rect`] has it.
    pub rect: Rect,
    /// The part of `rect` that scrolling and clipping leave to be seen; `None` when nothing of it is (it's scrolled
    /// out, or `visibility: hidden`).
    pub shown: Option<Rect>,
}

/// What became of a control the app draws, for [`Document::take_look_changes`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum LookChange {
    /// It's new, or something of it changed: its state, its value, where it is, or a custom property (`--lit`) the
    /// app may read with [`Document::custom_number`].
    Drawn(HostControl),
    /// It isn't the app's to draw any more: it was removed, `display: none` took it away, or it asks for another
    /// look. The app takes its geometry away.
    Gone(NodeId),
}

/// What an app's pointer does on a control it draws, for [`Document::point_on`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Pointing {
    /// It's there: it hovers, or drags what it pressed.
    Move,
    /// A button went down.
    Press(Button),
    /// It came up: a click, on what it pressed.
    Release(Button),
    /// It's gone, and what it pressed is let go unclicked.
    Cancel,
}

/// Where a pointer aimed at an element rather than a point is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Aim {
    /// `None` on nothing: off every control, or on one that doesn't take it.
    pub(crate) node: Option<NodeId>,
    pub(crate) across: f32,
    pub(crate) down: f32,
}

/// A control as the app was last told of it.
#[derive(Debug)]
struct Told {
    control: HostControl,
    custom: Arc<[(Arc<str>, Arc<str>)]>,
}

/// The elements that ask for a look, and what the app was told of those it draws. The looks it claimed are in
/// [`Media::looks`](crate::paint::Media::looks), for paint.
#[derive(Debug, Default)]
pub(crate) struct Looks {
    /// The live frame's elements that ask for a look, claimed or not, in order.
    nodes: Vec<NodeId>,
    told: Vec<Told>,
    /// Where the app sees controls: see [`Document::place_control`].
    pub(crate) placed: FastMap<NodeId, Rect>,
    /// Whether the warnings about looks nobody claims may be out of date.
    stale: bool,
}

impl Looks {
    /// Takes in what an update restyled (`changed`) or removed.
    pub(crate) fn sync(&mut self, tree: &crate::dom::Tree, styles: &Styles, changed: impl Iterator<Item = NodeId>) {
        // A theme that restyles the page: its elements share few styles, which are quicker to look through.
        let many = changed.size_hint().1.is_none_or(|n| n > 256);
        if many && self.nodes.is_empty() && !styles.any_look() {
            return;
        }
        let asks = |n: NodeId| tree.get(n).is_some() && styles.get(n).is_some_and(|s| s.look().is_some());
        if !self.nodes.is_empty() {
            let before = self.nodes.len();
            self.nodes.retain(|&n| asks(n));
            self.stale |= self.nodes.len() != before;
        }
        for n in changed.filter(|&n| asks(n)) {
            if let Err(at) = self.nodes.binary_search(&n) {
                self.nodes.insert(at, n);
            }
            self.stale = true;
        }
    }

    /// The elements `styles` has asking for a look, for a frame made from scratch.
    pub(crate) fn find(tree: &crate::dom::Tree, styles: &Styles) -> Vec<NodeId> {
        if !styles.any_look() {
            return Vec::new();
        }
        let mut nodes: Vec<NodeId> = tree
            .descendants(tree.root())
            .filter(|&n| styles.get(n).is_some_and(|s| s.look().is_some()))
            .collect();
        nodes.sort_unstable();
        nodes
    }

    pub(crate) fn set_nodes(&mut self, nodes: Vec<NodeId>) {
        self.nodes = nodes;
        self.stale = false;
    }

    /// Forgets where nodes that are gone were placed.
    pub(crate) fn retain(&mut self, live: impl Fn(&NodeId) -> bool) {
        self.placed.retain(|n, _| live(n));
    }
}

const UNDRAWN: &str = "undrawn-look";

impl Document {
    /// Says the app draws the look `name`: elements styled `appearance: host(name)` are its to draw from the next
    /// update. Ruin lays them out and paints nothing of them, nor of what's in them. Returns whether the name was
    /// new.
    ///
    /// ```
    /// use ruin::document::{Button, Document, LookChange, Pointing, User, Viewport};
    ///
    /// let mut doc = Document::from_html(
    ///     "cockpit",
    ///     r#"<input id="throttle" type="range" style="appearance: host(brass-lever)">"#,
    /// );
    /// doc.claim_look("brass-lever");
    /// let page = Viewport { width: 300.0, height: 100.0, auto_height: false };
    /// doc.update(page);
    /// let LookChange::Drawn(lever) = doc.take_look_changes().remove(0) else { panic!() };
    /// assert_eq!((&*lever.look, lever.value), ("brass-lever", Some(0.5)));
    ///
    /// // The app's line trace hit the lever's mesh, three quarters of the way up its swing.
    /// doc.point_on(User::FIRST, Some(lever.node), (0.75, 0.5), Pointing::Press(Button::Primary));
    /// doc.update(page);
    /// let LookChange::Drawn(lever) = doc.take_look_changes().remove(0) else { panic!() };
    /// assert_eq!((lever.value, doc.value(lever.node)), (Some(0.75), Some("75")));
    /// ```
    pub fn claim_look(&mut self, name: &str) -> bool {
        let new = self.media.looks.insert(Arc::from(name));
        if new {
            self.look_claim_changed(name);
        }
        new
    }

    /// Gives the look `name` back: Ruin draws its elements again from the next update. Returns whether it was
    /// claimed.
    pub fn release_look(&mut self, name: &str) -> bool {
        let had = self.media.looks.remove(name);
        if had {
            self.look_claim_changed(name);
        }
        had
    }

    /// Whether the app draws the look `name`: see [`Document::claim_look`].
    pub fn look_claimed(&self, name: &str) -> bool {
        self.media.looks.contains(name)
    }

    /// The look `node` asks for (`appearance: host(name)`), as the last update has it, whether the app draws it or not:
    /// what to claim to draw that element.
    pub fn look_of(&self, node: NodeId) -> Option<&str> {
        let (frame, _) = self.current.as_ref()?;
        frame.styles.get(node)?.look().map(|l| &**l)
    }

    /// The looks the app draws, in no order.
    pub fn claimed_looks(&self) -> impl Iterator<Item = &str> {
        self.media.looks.iter().map(|l| &**l)
    }

    /// The elements asking for `name` are painted, or no more.
    fn look_claim_changed(&mut self, name: &str) {
        self.looks.stale = true;
        let Some((frame, _)) = &self.current else { return };
        let asks = |n: &NodeId| {
            let look = frame.styles.get(*n).and_then(|s| s.look());
            look.is_some_and(|l| &**l == name)
        };
        self.repainted.extend(self.looks.nodes.iter().copied().filter(asks));
    }

    /// The controls the app draws, as the last update has them: those that ask for a look it claimed and that have a
    /// box. [`Document::take_look_changes`] has only what changed.
    pub fn host_controls(&self) -> Vec<HostControl> {
        self.looks.nodes.iter().filter_map(|&n| self.host_control(n)).collect()
    }

    /// Control `node`, when the app draws it: see [`Document::host_controls`].
    pub fn host_control(&self, node: NodeId) -> Option<HostControl> {
        let (frame, _) = self.current.as_ref()?;
        self.tree.get(node)?;
        let style = frame.styles.get(node).filter(|s| self.media.host_draws(s))?;
        let look = style.look()?.clone();
        frame.layout.box_of(node)?;
        let rect = self.drawn_rect(node)?;
        // A box with no size of its own (a gauge nothing sizes) is still somewhere, to be seen or not.
        let least = Rect::new(rect.x, rect.y, rect.w.max(1.0), rect.h.max(1.0));
        let shown = (style.visibility == Visibility::Visible)
            .then(|| self.shown_within(node, least))
            .flatten()
            .map(|s| Rect::new(s.x, s.y, s.w.min(rect.w), s.h.min(rect.h)));
        Some(HostControl {
            node,
            look,
            state: self.tree.node(node).state,
            disabled: self.attr(node, "disabled").is_some(),
            value: self.control_share(node),
            rect,
            shown,
        })
    }

    /// Takes what changed of the controls the app draws since it last took it, for the app to bring its geometry up
    /// to date: all of them the first time. Empty while nothing changes.
    pub fn take_look_changes(&mut self) -> Vec<LookChange> {
        profiling::scope!("ruin look changes");
        if self.looks.nodes.is_empty() && self.looks.told.is_empty() {
            return Vec::new();
        }
        let now: Vec<Told> = self
            .looks
            .nodes
            .iter()
            .filter_map(|&n| {
                let control = self.host_control(n)?;
                let custom = self.current.as_ref()?.0.styles.get(n)?.custom.clone();
                Some(Told { control, custom })
            })
            .collect();
        let before = std::mem::take(&mut self.looks.told);
        let find = |list: &[Told], n: NodeId| list.binary_search_by(|t| t.control.node.cmp(&n)).ok();
        let gone = before
            .iter()
            .filter(|t| find(&now, t.control.node).is_none())
            .map(|t| LookChange::Gone(t.control.node));
        let changed = now.iter().filter(|t| {
            find(&before, t.control.node).is_none_or(|i| {
                let was = &before[i];
                was.control != t.control || (!Arc::ptr_eq(&was.custom, &t.custom) && was.custom != t.custom)
            })
        });
        let changes = gone
            .chain(changed.map(|t| LookChange::Drawn(t.control.clone())))
            .collect();
        self.looks.told = now;
        changes
    }

    /// Where control `node`'s value is between its lowest and highest: see [`HostControl::value`].
    fn control_share(&self, node: NodeId) -> Option<f32> {
        if let Some(on) = self.checked(node) {
            return Some(f32::from(u8::from(on)));
        }
        let tag = self.atoms.name(self.tree.element(node)?.tag);
        let r = self.access_range(node, tag)?;
        // `<progress>` and `<meter>` go up to 1 unless they say; what `aria-valuenow` is of, to 100.
        let most = if matches!(tag, "progress" | "meter") {
            1.0
        } else {
            100.0
        };
        let (min, max) = (r.min.unwrap_or(0.0), r.max.unwrap_or(most));
        let share = if max > min { (r.value - min) / (max - min) } else { 0.0 };
        Some(share.clamp(0.0, 1.0) as f32)
    }

    /// Custom property `name` (`--` and all) of element `node` as a number, a length in pixels, as the last update
    /// computed it: part way through a transition, for one that's registered (`@property`) and transitions. `None`
    /// when it isn't set, or is neither.
    pub fn custom_number(&self, node: NodeId, name: &str) -> Option<f32> {
        match self.custom_value(node, name, |n| Param::length(n, 0.0))? {
            Value::Number(v) => Some(v),
            Value::Color(_) => None,
        }
    }

    /// Custom property `name` (`--` and all) of element `node` as a color: see [`Document::custom_number`].
    pub fn custom_color(&self, node: NodeId, name: &str) -> Option<Color> {
        match self.custom_value(node, name, |n| Param::color(n, Color::TRANSPARENT))? {
            Value::Color(c) => Some(c),
            Value::Number(_) => None,
        }
    }

    fn custom_value(&self, node: NodeId, name: &str, read_as: impl Fn(&str) -> Param) -> Option<Value> {
        let (frame, _) = self.current.as_ref()?;
        let style = frame.styles.get(node)?;
        let viewport = (frame.viewport.width, frame.viewport.height);
        let ctx = style.length_ctx(frame.styles.root, viewport);
        read_as(name).parse(style.custom_property(name)?, &ctx, style.color)
    }

    /// `user`'s pointer, on element `node` rather than at a point of the page: what an app that finds what it's on in
    /// its own world says, whatever the page's layout has where the element is. `at` is how far along it, `(across,
    /// down)`: a slider takes the first as its value, from 0 at its lowest to 1 at its highest, and an element with a
    /// [`Behavior`](crate::document::Behavior) gets both. On a button neither matters; 0.5 will do. `None` is on
    /// nothing.
    ///
    /// The element is hovered, pressed, focused, dragged and clicked as the mouse would, with the same
    /// [`Document::events`], and the [`Response`] is the same. A press holds the element until the release: a slider
    /// follows moves that name it, and a click is a release on what was pressed. The next [`Input`] with a pointer's
    /// position is at that position again.
    ///
    /// An element with no box, one that's `visibility: hidden`, and one behind an open `aria-modal="true"` dialog
    /// take nothing, whatever the app hit, and a disabled one isn't worked. One scrolled out of sight does: the app
    /// drew it, or not ([`HostControl::shown`]).
    pub fn point_on(&mut self, user: User, node: Option<NodeId>, at: (f32, f32), what: Pointing) -> Response {
        let node = node.filter(|&n| self.takes_aim(n));
        let share = |v: f32| if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 };
        let aim = Aim {
            node,
            across: share(at.0),
            down: share(at.1),
        };
        // For what tells where the pointer is: that place of the element's box.
        let r = node.and_then(|n| self.drawn_rect(n));
        let (x, y) = r.map_or((-1.0, -1.0), |r| (r.x + r.w * aim.across, r.y + r.h * aim.down));
        let pointer = Pointer::mouse(x, y);
        self.input.aiming = Some(aim);
        let r = self.input(
            user,
            match what {
                Pointing::Move => Input::PointerMove(pointer),
                Pointing::Press(button) => Input::PointerDown { pointer, button },
                Pointing::Release(button) => Input::PointerUp { pointer, button },
                Pointing::Cancel => Input::PointerCancel(pointer),
            },
        );
        self.input.aiming = None;
        r
    }

    /// Whether element `node` may take a pointer aimed at it.
    fn takes_aim(&self, node: NodeId) -> bool {
        let Some((frame, _)) = self.current.as_ref() else {
            return false;
        };
        let visible = self.tree.element(node).is_some()
            && frame
                .styles
                .get(node)
                .is_some_and(|s| s.visibility == Visibility::Visible)
            && self.element_rect(node).is_some();
        visible && self.modal().is_none_or(|m| self.tree.is_inside(node, m))
    }

    /// The dialog that keeps the user in it: the topmost modal one, or the last of the page that's shown with
    /// `aria-modal="true"`.
    fn modal(&self) -> Option<NodeId> {
        if let Some(modal) = self.overlays.modal() {
            return Some(modal);
        }
        let name = self.atoms.get("aria-modal")?;
        let modal = |&n: &NodeId| {
            let value = self.tree.element(n).and_then(|e| e.attr(name));
            value.is_some_and(|v| v.value.trim().eq_ignore_ascii_case("true")) && self.focus_shown(n)
        };
        self.tree.descendants(self.tree.root()).filter(modal).last()
    }

    /// What `user`'s pointer is on: the element it's aimed at ([`Document::point_on`]), or what's drawn at (`x`, `y`).
    pub(crate) fn under(&self, user: User, x: f32, y: f32) -> Option<NodeId> {
        match self.users[user.index()].aim {
            Some(aim) => aim.node.filter(|&n| self.tree.get(n).is_some()),
            None => self.hit_test(x, y),
        }
    }

    /// Whether `user`'s pointer is aimed at an element, not at a point of the page.
    pub(crate) fn aims(&self, user: User) -> bool {
        self.users[user.index()].aim.is_some()
    }

    /// How far across and down element `node` `user`'s pointer is, at (`x`, `y`): `None` for one aimed at something
    /// else.
    pub(crate) fn fraction_of(&self, user: User, node: NodeId, x: f32, y: f32) -> Option<(f32, f32)> {
        match self.users[user.index()].aim {
            Some(aim) => {
                let on = aim
                    .node
                    .is_some_and(|n| self.tree.get(n).is_some() && self.tree.is_inside(n, node));
                on.then_some((aim.across, aim.down))
            }
            None => self.fraction_in(node, x, y),
        }
    }

    /// Says where element `node` is seen, in page pixels, when that isn't where it's laid out: a control the app draws
    /// in its world. The arrow keys and the gamepad then go from it and to it by where it's seen, a box anchored to it
    /// (`position-anchor`) is beside it there, and a screen reader finds it there. `None` puts it back. An app says so
    /// again whenever its camera or the control moves.
    pub fn place_control(&mut self, node: NodeId, seen: Option<Rect>) {
        let seen = seen.filter(|r| [r.x, r.y, r.w, r.h].iter().all(|v| v.is_finite()));
        if self.tree.get(node).is_none() || self.looks.placed.get(&node).copied() == seen {
            return;
        }
        match seen {
            Some(r) => self.looks.placed.insert(node, r),
            None => self.looks.placed.remove(&node),
        };
        if self.movers.anchored.iter().any(|a| a.anchor == Some(node)) {
            self.follow_page();
        }
    }

    /// Where element `node` is seen: where the app says it is ([`Document::place_control`]), or `otherwise`.
    pub(crate) fn seen_rect(&self, node: NodeId, otherwise: impl FnOnce() -> Option<Rect>) -> Option<Rect> {
        match self.looks.placed.get(&node) {
            Some(&r) => Some(r),
            None => otherwise(),
        }
    }

    /// Brings the live frame's warnings about looks nobody claims up to date.
    pub(crate) fn sync_look_warnings(&mut self) {
        if !std::mem::take(&mut self.looks.stale) {
            return;
        }
        let Some((frame, _)) = &self.current else { return };
        let mut warnings = Vec::new();
        self.look_diagnostics(&self.looks.nodes, &frame.styles, &mut warnings);
        if let Some((frame, _)) = &mut self.current {
            frame.diagnostics.retain(|d| d.code != UNDRAWN);
            frame.diagnostics.append(&mut warnings);
        }
    }

    /// A warning for each look `nodes` ask for that nobody claims, on the first that asks.
    pub(crate) fn look_diagnostics(&self, nodes: &[NodeId], styles: &Styles, out: &mut Vec<Diagnostic>) {
        let mut warned: Vec<&str> = Vec::new();
        for &n in nodes {
            let Some(name) = styles.get(n).and_then(|s| s.look()) else {
                continue;
            };
            if self.media.looks.contains(name) || warned.contains(&&**name) {
                continue;
            }
            warned.push(name);
            let node = self.tree.node(n);
            let mut claimed: Vec<&str> = self.media.looks.iter().map(|l| &**l).collect();
            claimed.sort_unstable();
            let help = match claimed.is_empty() {
                true => "an app that draws it says so with `Document::claim_look` (`ruin_document_claim_look` in C)"
                    .to_owned(),
                false => format!(
                    "the looks the app draws are {}; it claims this one with `Document::claim_look`",
                    claimed.join(", ")
                ),
            };
            out.push(
                Diagnostic::warning(
                    UNDRAWN,
                    node.source.unwrap_or(self.page),
                    node.span,
                    format!(
                        "`{}` is `appearance: host({name})`, but the app draws no look named `{name}`: Ruin draws it \
                         as any other",
                        self.selector(n)
                    ),
                )
                .with_help(help),
            );
        }
    }
}
