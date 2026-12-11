use crate::document::SprigDocument;
use sprig::reflector::InspectorPanel;
use sprig::{Button, Document, Input, Pointer, PointerKind, User};

pub(crate) struct Overlay {
    pub(crate) doc: Box<SprigDocument>,
    pub(crate) panel: InspectorPanel,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Owner {
    Page,
    Panel,
    Pick,
    Suppressed,
}

struct Press {
    family: u8,
    id: u64,
    owner: Owner,
    buttons: Vec<Button>,
}

#[derive(Default)]
pub(crate) struct State {
    pub(crate) overlay: Option<Overlay>,
    shortcut: bool,
    escape: bool,
    keyboard: bool,
    over: bool,
    presses: Vec<Press>,
}

fn family(p: Pointer) -> u8 {
    match p.kind {
        PointerKind::Mouse => 0,
        PointerKind::Touch => 1,
        PointerKind::Pen | PointerKind::Eraser => 2,
        _ => 3,
    }
}

impl State {
    pub(crate) fn captures_keyboard(&self) -> bool {
        self.overlay.is_some() && self.keyboard
    }

    pub(crate) fn cursor(&self) -> Option<&str> {
        if self.over || self.presses.iter().any(|p| p.owner == Owner::Panel) {
            self.overlay.as_ref().map(|o| o.doc.doc.cursor(User::FIRST))
        } else {
            None
        }
    }

    fn toggle(&mut self, page: &mut Document) {
        page.input(User::FIRST, Input::Blur);
        // Held gestures cannot change destination when the overlay opens/closes.
        for press in &mut self.presses {
            press.owner = Owner::Suppressed;
        }
        self.overlay = if self.overlay.is_some() {
            None
        } else {
            let (doc, panel) = InspectorPanel::create();
            Some(Overlay {
                doc: Box::new(SprigDocument::new(doc)),
                panel,
            })
        };
        self.keyboard = true;
        self.over = false;
    }

    fn contains(&self, x: f32, y: f32) -> bool {
        self.overlay
            .as_ref()
            .is_some_and(|o| o.panel.contains(&o.doc.doc, x, y))
    }

    fn at(&self, p: Pointer) -> Owner {
        if self.contains(p.x, p.y) {
            Owner::Panel
        } else if self.overlay.as_ref().is_some_and(|o| o.panel.picking()) {
            Owner::Pick
        } else {
            Owner::Page
        }
    }

    fn press(&self, p: Pointer) -> Option<usize> {
        self.presses.iter().position(|v| v.family == family(p) && v.id == p.id)
    }

    fn deliver(&mut self, owner: Owner, input: Input<'_>) -> bool {
        if owner == Owner::Panel
            && let Some(overlay) = self.overlay.as_mut()
        {
            overlay.doc.doc.input(User::FIRST, input);
        }
        owner != Owner::Page
    }

    /// true consumes the event; false leaves delivery to the inspected document.
    pub(crate) fn input(&mut self, page: &mut Document, input: Input<'_>) -> bool {
        if let Input::Key(e) = input {
            let w = e.code == "KeyW" || e.key.eq_ignore_ascii_case("w");
            let chord = w && e.mods.ctrl && e.mods.shift && !e.mods.alt && !e.mods.meta && !e.mods.alt_graph;
            if (chord && e.down) || (w && self.shortcut) {
                if e.down && !e.repeat && !self.shortcut {
                    self.toggle(page);
                }
                self.shortcut = e.down;
                return true;
            }
            if e.key == "Escape" && (self.escape || (e.down && self.overlay.is_some())) {
                if e.down && !e.repeat && !self.escape {
                    self.toggle(page);
                }
                self.escape = e.down;
                return true;
            }
        }
        match input {
            Input::PointerDown { pointer: p, button } => {
                let owner = self.press(p).map_or_else(|| self.at(p), |i| self.presses[i].owner);
                if let Some(i) = self.press(p) {
                    if !self.presses[i].buttons.contains(&button) {
                        self.presses[i].buttons.push(button);
                    }
                } else {
                    self.presses.push(Press {
                        family: family(p),
                        id: p.id,
                        owner,
                        buttons: vec![button],
                    });
                }
                self.keyboard = owner != Owner::Page;
                if let Some(o) = self.overlay.as_mut() {
                    if owner == Owner::Page {
                        o.doc.doc.input(User::FIRST, Input::Blur);
                    } else {
                        page.input(User::FIRST, Input::Blur);
                    }
                    if owner == Owner::Pick && button == Button::Primary {
                        o.panel.pick(page, p.x, p.y);
                    }
                }
                self.deliver(owner, input)
            }
            Input::PointerUp { pointer: p, button } => {
                let owner = self.press(p).map_or_else(|| self.at(p), |i| self.presses[i].owner);
                if let Some(i) = self.press(p) {
                    self.presses[i].buttons.retain(|b| *b != button);
                    if self.presses[i].buttons.is_empty() {
                        self.presses.remove(i);
                    }
                }
                self.deliver(owner, input)
            }
            Input::PointerMove(p) => {
                let over = self.contains(p.x, p.y);
                let owner = self
                    .press(p)
                    .map_or(if over { Owner::Panel } else { Owner::Page }, |i| self.presses[i].owner);
                if over != self.over {
                    if owner == Owner::Panel {
                        page.input(User::FIRST, Input::PointerLeave(p));
                    } else if let Some(o) = self.overlay.as_mut() {
                        o.doc.doc.input(User::FIRST, Input::PointerLeave(p));
                    }
                }
                self.over = over;
                self.deliver(owner, input)
            }
            Input::PointerLeave(p) | Input::PointerCancel(p) => {
                let owner = self
                    .press(p)
                    .map_or(if self.over { Owner::Panel } else { Owner::Page }, |i| {
                        self.presses[i].owner
                    });
                if matches!(input, Input::PointerCancel(_))
                    && let Some(i) = self.press(p)
                {
                    self.presses.remove(i);
                }
                self.over = false;
                self.deliver(owner, input)
            }
            Input::Blur => {
                if let Some(o) = self.overlay.as_mut() {
                    o.doc.doc.input(User::FIRST, input);
                }
                self.presses.clear();
                self.shortcut = false;
                self.escape = false;
                self.over = false;
                false
            }
            Input::Text(_) | Input::Compose { .. } if self.shortcut || self.escape => true,
            Input::Wheel { .. } | Input::Gesture(_) if self.over => self.deliver(Owner::Panel, input),
            Input::Key(_)
            | Input::Nav { .. }
            | Input::Text(_)
            | Input::Compose { .. }
            | Input::Pad { .. }
            | Input::Axis { .. }
                if self.overlay.is_some() && self.keyboard =>
            {
                self.deliver(Owner::Panel, input)
            }
            Input::DragEnter { x, y, .. } | Input::DragOver { x, y } | Input::Drop { x, y, .. }
                if self.contains(x, y) =>
            {
                page.input(User::FIRST, Input::DragLeave);
                true
            }
            _ => false,
        }
    }

    pub(crate) fn update(&mut self, page: &Document, size: (u32, u32), scale: f32, changed: bool) {
        if let Some(o) = self.overlay.as_mut() {
            o.panel.sync(&mut o.doc.doc, page, changed, 0.0);
            o.doc.update_frame(size.0, size.1, scale);
        }
    }
}
