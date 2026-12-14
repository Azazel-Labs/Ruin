//! Docked panels: [`Ui::dock`] draws a [`DockLayout`] and changes it as the user drags tabs and splitters.

use sprig_components::DRAG_THRESHOLD;
use sprig_components::dock::{Dock, DockLayout, StackAt, drop_target, show_drop, show_ghost};

use crate::{Kind, Response, Ui, hash_str, mix, shown_part};

/// The tab being dragged: its panel's number, where the pointer is, and whether it was let go this frame.
#[derive(Clone, Copy, Debug)]
struct Dragging {
    panel: usize,
    at: (f32, f32),
    dropped: bool,
}

/// What a dock walk carries down: the panels counted so far, the tab being dragged, whether anything changed,
/// and what builds a panel.
struct Walk<'f, 'd> {
    /// The dock's id: a panel's body's is made from it and the panel's name alone, so the panel's widgets keep
    /// their state in whichever stack it's in.
    seed: u64,
    count: usize,
    drag: Option<Dragging>,
    changed: bool,
    build: &'f mut dyn FnMut(&mut Ui<'d>, &str),
}

impl<'d> Ui<'d> {
    /// Panels docked as `layout` says, filling the room it's given: stacks of tabs in splits. `build` builds the
    /// shown panel of each stack, given its name (a label: `"Scene##2"` shows "Scene"). A tab's click shows its
    /// panel; dragged onto another stack, it joins it as a tab (let go over its middle or tabs) or splits it
    /// (over an edge), with a hint of where while it's dragged; dragging a splitter shares the room out. The
    /// changes are made to `layout`, which the app keeps (and saves, as [`DockLayout`]'s text): the response is
    /// `changed` when it changed.
    ///
    /// ```ignore
    /// ui.dock("editor", &mut app.layout, |ui, panel| match panel {
    ///     "Hierarchy" => app.hierarchy(ui),
    ///     "Scene" => app.scene(ui),
    ///     _ => app.log(ui),
    /// });
    /// ```
    #[track_caller]
    pub fn dock(&mut self, id: &str, layout: &mut DockLayout, mut build: impl FnMut(&mut Self, &str)) -> Response {
        let s = self.widget(Kind::Dock, Some(id));
        let start = self.cx.dock_stacks.len();
        let mut walk = Walk {
            seed: self.slot(s).id,
            count: 0,
            drag: None,
            changed: false,
            build: &mut build,
        };
        let ghost = self.inside(s, |ui| {
            ui.dock_part(layout.root_mut(), &mut walk);
            let g = ui.widget(Kind::DockGhost, None);
            if let Some(d) = walk.drag {
                ui.set_label(g, shown_part(layout.panel(d.panel).unwrap_or_default()));
            }
            ui.slot(g).node
        });
        let dock = self.slot(s).node;
        let drag = walk.drag;
        let mut changed = walk.changed;

        // The ghost follows the pointer; where the tab would go is hinted on the stack under it, and it's docked
        // there when let go.
        show_ghost(self.doc, dock, ghost, drag.filter(|d| !d.dropped).map(|d| d.at));
        let stacks = &self.cx.dock_stacks[start..];
        let target = drag.and_then(|d| drop_target(self.doc, stacks, d.panel, d.at));
        show_drop(self.doc, stacks, target.filter(|_| drag.is_some_and(|d| !d.dropped)));
        if let (Some(d), Some(target)) = (drag, target)
            && d.dropped
        {
            changed |= layout.drop_at(stacks, d.panel, target);
        }
        self.cx.dock_stacks.truncate(start);
        self.response(s, false, changed)
    }

    /// Builds one part of a dock: a split of two parts, or a stack.
    fn dock_part(&mut self, d: &mut Dock, walk: &mut Walk<'_, 'd>) {
        match d {
            Dock::Split {
                vertical,
                fraction,
                first,
                second,
            } => {
                let before = *fraction;
                self.split("dock", *vertical, fraction, |ui| {
                    ui.pane(|ui| ui.dock_part(first, walk));
                    ui.pane(|ui| ui.dock_part(second, walk));
                });
                walk.changed |= *fraction != before;
            }
            Dock::Stack { panels, current } => {
                let s = self.widget(Kind::DockStack, None);
                let first = walk.count;
                let (tabs, hint) = self.inside(s, |ui| {
                    let t = ui.widget(Kind::Tabs, None);
                    ui.inside(t, |ui| {
                        for (i, panel) in panels.iter().enumerate() {
                            ui.id(panel.as_str());
                            if ui.dock_tab(panel, first + i, &mut walk.drag) {
                                walk.changed |= *current != i;
                                *current = i;
                            }
                        }
                    });
                    for i in 0..ui.slot(t).children.len() {
                        let node = ui.slot(ui.slot(t).children[i]).node;
                        ui.doc.set_class(node, "on", i == *current);
                    }
                    if let Some(panel) = panels.get(*current) {
                        let id = mix(walk.seed, hash_str(panel));
                        let b = ui.cx.place(ui.doc, Kind::DockBody, id, std::panic::Location::caller());
                        ui.inside(b, |ui| (walk.build)(ui, panel));
                    }
                    let h = ui.widget(Kind::DockHint, None);
                    (ui.slot(t).node, ui.slot(h).node)
                });
                self.cx.dock_stacks.push(StackAt {
                    node: self.slot(s).node,
                    tabs,
                    hint,
                    first,
                    len: panels.len(),
                });
                walk.count += panels.len();
            }
        }
    }

    /// A dock's tab, panel number `n`: true when it's clicked. A press on it that moves past
    /// [`DRAG_THRESHOLD`] drags it: `drag` says where, until it's let go.
    #[track_caller]
    fn dock_tab(&mut self, label: &str, n: usize, drag: &mut Option<Dragging>) -> bool {
        let t = self.widget(Kind::DockTab, Some(label));
        self.set_label(t, shown_part(label));
        let slot = self.slot(t);
        let (node, held, input) = (slot.node, slot.held, slot.input);
        let st = self.stored(t);
        if let Some(p) = input.press {
            st.grab = Some((p, p));
            st.moved = false;
        }
        if let (Some(p), Some((from, _))) = (input.drag, st.grab) {
            st.moved |= (p.0 - from.0).hypot(p.1 - from.1) > DRAG_THRESHOLD;
            st.grab = Some((from, p));
        }
        let moved = st.moved;
        let dropped = input.released || !held;
        if moved && let Some((_, at)) = st.grab {
            *drag = Some(Dragging { panel: n, at, dropped });
        }
        if dropped {
            st.grab = None;
            st.moved = false;
        }
        self.doc.set_class(node, "dragging", moved && !dropped);
        input.clicks > 0 && !moved
    }
}
