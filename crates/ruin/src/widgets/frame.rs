//! The frame of a tool's window: the app, split panes, panels, tabs, toolbars, the status bar, tooltips and
//! property grids.

use std::cell::Cell;
use std::fmt::Write as _;

use crate::bind::Var;
use crate::components::{self as c, PopupSide, TOOLTIP_FRAMES, place_popup, set_icon, split_fraction, split_percent};
use crate::document::{Document, ElementState, EventKind, NodeId};

use crate::widgets::basic::set_label;
use crate::widgets::{Reply, Ui};

impl Ui {
    /// An app's frame, filling the view: build its menu bar, toolbar, panes and status bar in it, top to bottom.
    #[track_caller]
    pub fn app(&mut self, doc: &mut Document, parent: NodeId) -> NodeId {
        self.component(doc, parent, &c::APP).node
    }

    /// Two panes side by side, returned to build them in: the first on the left taking `fraction` (0 to 1) of the
    /// width, with a bar between them that's dragged to change it.
    #[track_caller]
    pub fn split_h(&mut self, doc: &mut Document, parent: NodeId, fraction: &Var<f32>) -> (NodeId, NodeId) {
        self.split(doc, parent, false, fraction)
    }

    /// Two panes one over the other, returned to build them in: the first on top taking `fraction` (0 to 1) of the
    /// height.
    #[track_caller]
    pub fn split_v(&mut self, doc: &mut Document, parent: NodeId, fraction: &Var<f32>) -> (NodeId, NodeId) {
        self.split(doc, parent, true, fraction)
    }

    #[track_caller]
    pub(crate) fn split(
        &mut self,
        doc: &mut Document,
        parent: NodeId,
        vertical: bool,
        fraction: &Var<f32>,
    ) -> (NodeId, NodeId) {
        let split = self.component(doc, parent, &c::SPLIT).node;
        if vertical {
            doc.set_class(split, "v", true);
        }
        let first = self.component(doc, split, &c::PANE).node;
        doc.set_class(first, "first", true);
        let bar = self.component(doc, split, &c::SPLITTER).node;
        let second = self.component(doc, split, &c::PANE).node;
        doc.set_class(second, "second", true);
        // The first pane's share.
        let f = fraction.clone();
        let mut buf = String::new();
        self.effect(doc, move |doc| {
            buf.clear();
            _ = write!(buf, "flex-basis: {}%", split_percent(f.get()));
            doc.set_attr(first, "style", Some(&buf));
        });
        let held = self.var(false);
        let h = held.clone();
        self.bind_class(doc, bar, "held", move || h.get());
        let f = fraction.clone();
        self.on(bar, move |doc, e| {
            let (x, y) = match e.kind {
                EventKind::Press { x, y } => {
                    held.set(true);
                    (x, y)
                }
                EventKind::Drag { x, y } if held.peek() => (x, y),
                EventKind::Release => {
                    held.set(false);
                    return Reply::Unhandled;
                }
                _ => return Reply::Unhandled,
            };
            if let (Some((across, down)), Some(r)) = (doc.fraction_in(split, x, y), doc.element_rect(split)) {
                let (at, len) = if vertical { (down, r.h) } else { (across, r.w) };
                if let Some(share) = split_fraction(at, len) {
                    f.set(share);
                }
            }
            Reply::Handled
        });
        (first, second)
    }

    /// A pane that fills the room it's given, outside a split: returns it, to build in.
    #[track_caller]
    pub fn pane(&mut self, doc: &mut Document, parent: NodeId) -> NodeId {
        self.component(doc, parent, &c::PANE).node
    }

    /// A docked panel: a title strip, and a body that scrolls, which this returns to build in.
    #[track_caller]
    pub fn panel(&mut self, doc: &mut Document, parent: NodeId, title: &str) -> NodeId {
        let made = self.component(doc, parent, &c::PANEL);
        set_label(doc, &made, title);
        made.body.expect("a panel has a body")
    }

    /// A strip of tabs, one for each of `labels`, setting `current` to the index of the one clicked. Build the
    /// tabs' content after it ([`Ui::show_if`] on `current`).
    #[track_caller]
    pub fn tabs<S: AsRef<str>>(
        &mut self,
        doc: &mut Document,
        parent: NodeId,
        labels: &[S],
        current: &Var<usize>,
    ) -> NodeId {
        let strip = self.component(doc, parent, &c::TABS).node;
        for (i, label) in labels.iter().enumerate() {
            let made = self.component(doc, strip, &c::TAB);
            set_label(doc, &made, label.as_ref());
            let c = current.clone();
            self.bind_class(doc, made.node, "on", move || c.get() == i);
            let c = current.clone();
            self.on_click(made.node, move |_| c.set(i));
        }
        strip
    }

    /// Breadcrumbs: `path`, the names on the way to where someone is, each a button but the last, which is here. A
    /// click calls `go` with which one it was, to go back to. `label` names it for a screen reader.
    ///
    /// ```
    /// # let mut doc = ruin::Document::new();
    /// # let mut ui = ruin::widgets::Ui::new(&mut doc);
    /// # let app = ui.root();
    /// let path = ui.var(["Assets", "Textures", "Rocks"].map(String::from).to_vec());
    /// let to = path.clone();
    /// ui.breadcrumbs(&mut doc, app, "Folder", &path, move |i| to.update(|p| p.truncate(i + 1)));
    /// ```
    #[track_caller]
    pub fn breadcrumbs(
        &mut self,
        doc: &mut Document,
        parent: NodeId,
        label: &str,
        path: &Var<Vec<String>>,
        mut go: impl FnMut(usize) + 'static,
    ) -> NodeId {
        let made = self.component(doc, parent, &c::BREADCRUMBS);
        let list = made.body.expect("breadcrumbs have a list");
        doc.set_attr(made.node, "aria-label", Some(label).filter(|t| !t.is_empty()));
        let p = path.clone();
        self.effect(doc, move |doc| p.with(|p| c::show_crumbs(doc, list, p)));
        self.on(made.node, move |doc, e| {
            if e.kind == EventKind::Activated
                && let Some(i) = c::crumb_of(doc.tree(), list, e.node)
            {
                go(i);
                return Reply::Handled;
            }
            Reply::Unhandled
        });
        made.node
    }

    /// A toolbar: build its [`Ui::tool`]s and [`Ui::tool_separator`]s in it, side by side.
    #[track_caller]
    pub fn toolbar(&mut self, doc: &mut Document, parent: NodeId) -> NodeId {
        self.component(doc, parent, &c::TOOLBAR).node
    }

    /// Gives the next tool or tree item an icon: a short text, a glyph of the page's font, or an inline `<svg>`'s
    /// markup, such as one of [`ruin::components::icons`].
    pub fn icon(&mut self, icon: &str) -> &mut Self {
        self.icon = Some(icon.to_owned());
        self
    }

    /// Shows the icon [`Ui::icon`] gave, if it gave one, in `made`'s icon part.
    #[track_caller]
    pub(crate) fn take_icon(&mut self, doc: &mut Document, made: &c::Made) {
        if let (Some(icon), Some(part)) = (self.icon.take(), made.icon) {
            set_icon(doc, part, &icon);
            doc.set_class(made.node, "with-icon", true);
        }
    }

    /// A toolbar's button, shown pressed while `on` returns true, running `click` when it's clicked: give it an
    /// icon with [`Ui::icon`] first, and an empty label to show the icon alone.
    #[track_caller]
    pub fn tool(
        &mut self,
        doc: &mut Document,
        parent: NodeId,
        label: &str,
        on: impl FnMut() -> bool + 'static,
        click: impl FnMut(&mut Document) + 'static,
    ) -> NodeId {
        let made = self.component(doc, parent, &c::TOOL);
        set_label(doc, &made, label);
        self.take_icon(doc, &made);
        self.bind_class(doc, made.node, "on", on);
        self.on_click(made.node, click);
        made.node
    }

    /// A line between a toolbar's tools.
    #[track_caller]
    pub fn tool_separator(&mut self, doc: &mut Document, parent: NodeId) -> NodeId {
        self.component(doc, parent, &c::TOOL_SEPARATOR).node
    }

    /// A status bar along the bottom of an [`Ui::app`]: build its texts in it, side by side.
    #[track_caller]
    pub fn status_bar(&mut self, doc: &mut Document, parent: NodeId) -> NodeId {
        self.component(doc, parent, &c::STATUS_BAR).node
    }

    /// A tooltip of `text` for element `of`, put in `parent`: shown under `of` once the pointer has rested on it
    /// for [`TOOLTIP_FRAMES`] updates.
    #[track_caller]
    pub fn tooltip(&mut self, doc: &mut Document, parent: NodeId, of: NodeId, text: &str) -> NodeId {
        let made = self.component(doc, parent, &c::TOOLTIP);
        set_label(doc, &made, text);
        let node = made.node;
        let shown = self.var(false);
        let s = shown.clone();
        self.bind_class(doc, node, "open", move || s.get());
        let rested = Cell::new(0u32);
        self.tick(move |doc| {
            let hovered = doc
                .tree()
                .get(of)
                .is_some_and(|n| n.state.contains(ElementState::HOVER));
            if !hovered {
                rested.set(0);
                if shown.peek() {
                    shown.set(false);
                }
                return;
            }
            rested.set(rested.get().saturating_add(1));
            if rested.get() >= TOOLTIP_FRAMES {
                if !shown.peek() {
                    shown.set(true);
                }
                if let Some(r) = doc.drawn_rect(of) {
                    place_popup(doc, node, r, PopupSide::Below, 4.0, &[]);
                }
            }
        });
        node
    }
}
