//! Shared inspector routing for engine adapters and the C API. The host owns the overlay and rendering.
use crate::document::{Button, Document, Input, Pointer, PointerKind, User};
use crate::reflector::{InspectorPanel, PanelPlace};
use crate::{Change, Toward};

/// Borrow the visible inspector's document and panel for one input.
pub struct InspectorOverlay<'a> {
    pub document: &'a mut Document,
    pub panel: &'a mut InspectorPanel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InspectorRoute {
    Page,
    Consumed,
    Toggle,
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
pub struct InspectorInput {
    shortcut: bool,
    escape: bool,
    keyboard: bool,
    over: bool,
    presses: Vec<Press>,
    /// Where the overlay's top left is on the page: see [`InspectorInput::set_page_offset`].
    offset: (f32, f32),
}

fn family(p: Pointer) -> u8 {
    match p.kind {
        PointerKind::Mouse => 0,
        PointerKind::Touch => 1,
        PointerKind::Pen | PointerKind::Eraser => 2,
        _ => 3,
    }
}

impl InspectorInput {
    /// Whether keyboard input belongs to the visible inspector.
    pub fn captures_keyboard(&self) -> bool {
        self.keyboard
    }

    /// Says where the overlay's top left corner is on the page, in the page's CSS pixels, for a host that scrolls
    /// the page itself (the page's document lays out taller than the window): a pick at a pointer's position on
    /// the overlay is at that position plus this on the page. Zero, the default, when they line up.
    pub fn set_page_offset(&mut self, x: f32, y: f32) -> Change {
        Change::set(&mut self.offset, (x, y))
    }

    /// Whether the visible inspector owns the pointer cursor.
    pub fn captures_pointer(&self) -> bool {
        self.over || self.presses.iter().any(|p| p.owner == Owner::Panel)
    }

    /// Whether a key that opened, closed or stopped something is still down: its release goes here too.
    pub fn holds_keys(&self) -> bool {
        self.shortcut || self.escape
    }

    /// Whether a pointer that went down is still down, whoever has it.
    pub fn holds_pointer(&self) -> bool {
        !self.presses.is_empty()
    }

    fn toggle(&mut self, page: &mut Document) {
        page.input(User::FIRST, Input::Blur);
        for press in &mut self.presses {
            press.owner = Owner::Suppressed;
        }
        self.keyboard = true;
        self.over = false;
    }

    fn contains(&self, overlay: &Option<InspectorOverlay<'_>>, x: f32, y: f32) -> bool {
        overlay.as_ref().is_some_and(|o| o.panel.contains(o.document, x, y))
    }

    fn at(&self, overlay: &Option<InspectorOverlay<'_>>, p: Pointer) -> Owner {
        if self.contains(overlay, p.x, p.y) {
            Owner::Panel
        } else if overlay.as_ref().is_some_and(|o| o.panel.picking()) {
            Owner::Pick
        } else {
            Owner::Page
        }
    }

    fn press(&self, p: Pointer) -> Option<usize> {
        self.presses.iter().position(|v| v.family == family(p) && v.id == p.id)
    }

    fn deliver(&mut self, overlay: &mut Option<InspectorOverlay<'_>>, owner: Owner, input: Input<'_>) -> bool {
        if owner == Owner::Panel
            && let Some(overlay) = overlay.as_mut()
        {
            overlay.document.input(User::FIRST, input);
        }
        owner != Owner::Page
    }

    /// Route one input for the primary user, from the window that shows the page. Supply the visible overlay, if
    /// any. A Toggle result requires the host to create/drop its overlay before routing another input. Page leaves
    /// delivery to the inspected document; Consumed must never be forwarded as a page activation. With the panel
    /// in a window of its own ([`crate::reflector::PanelPlace::Window`]), its input goes through
    /// [`InspectorInput::route_panel`] and the page's window keeps its keys.
    pub fn route(
        &mut self,
        page: &mut Document,
        mut overlay: Option<InspectorOverlay<'_>>,
        input: Input<'_>,
    ) -> InspectorRoute {
        if overlay.as_ref().is_some_and(|o| o.panel.place() == PanelPlace::Window) {
            self.keyboard = false;
        }
        if let Some(route) = self.keys(page, &mut overlay, input) {
            return route;
        }
        if self.forward(page, &mut overlay, input) {
            InspectorRoute::Consumed
        } else {
            InspectorRoute::Page
        }
    }

    /// Route one input for the primary user from the panel's own window, when the host shows it in one
    /// ([`crate::reflector::PanelPlace::Window`]): the shortcut, Escape and Ctrl+Tab act as they do over the page, and the
    /// rest goes to the panel, in the window's CSS pixels.
    pub fn route_panel(
        &mut self,
        page: &mut Document,
        mut overlay: Option<InspectorOverlay<'_>>,
        input: Input<'_>,
    ) -> InspectorRoute {
        self.keyboard = true;
        self.over = false;
        if let Some(route) = self.keys(page, &mut overlay, input) {
            return route;
        }
        let Some(o) = overlay.as_mut() else {
            return InspectorRoute::Consumed;
        };
        match input {
            Input::PointerDown { .. } => {
                page.input(User::FIRST, Input::Blur);
            }
            Input::Blur => {
                self.shortcut = false;
                self.escape = false;
            }
            Input::Text(_) | Input::Compose { .. } if self.shortcut || self.escape => {
                return InspectorRoute::Consumed;
            }
            _ => {}
        }
        o.document.input(User::FIRST, input);
        InspectorRoute::Consumed
    }

    /// The keys the inspector takes wherever they're pressed: Ctrl+Shift+W, Ctrl+Tab and Escape.
    fn keys(
        &mut self,
        page: &mut Document,
        overlay: &mut Option<InspectorOverlay<'_>>,
        input: Input<'_>,
    ) -> Option<InspectorRoute> {
        let Input::Key(e) = input else { return None };
        let w = e.code == "KeyW" || e.key.eq_ignore_ascii_case("w");
        let chord = w && e.mods.ctrl && e.mods.shift && !e.mods.alt && !e.mods.meta && !e.mods.alt_graph;
        if (chord && e.down) || (w && self.shortcut) {
            if e.down && !e.repeat && !self.shortcut {
                self.toggle(page);
                self.shortcut = true;
                return Some(InspectorRoute::Toggle);
            }
            self.shortcut = e.down;
            return Some(InspectorRoute::Consumed);
        }
        // Ctrl+Tab and Ctrl+Page Down show the next section, with Shift or Page Up the one before.
        let tab = e.key == "Tab" || e.code == "Tab";
        let page_key = matches!(e.key, "PageDown" | "PageUp");
        if (tab || page_key)
            && e.mods.ctrl
            && !e.mods.alt
            && !e.mods.meta
            && self.keyboard
            && let Some(o) = overlay.as_mut()
        {
            if e.down {
                let forward = if tab { !e.mods.shift } else { e.key == "PageDown" };
                o.panel
                    .next_section(if forward { Toward::Next } else { Toward::Previous });
            }
            return Some(InspectorRoute::Consumed);
        }
        // Escape while picking stops picking, keeping what's under the pointer; otherwise it closes.
        if e.key == "Escape"
            && e.down
            && !self.escape
            && let Some(o) = overlay.as_mut()
            && o.panel.picking()
        {
            o.panel.stop_picking();
            self.escape = true;
            return Some(InspectorRoute::Consumed);
        }
        if e.key == "Escape" && (self.escape || (e.down && overlay.is_some())) {
            if e.down && !e.repeat && !self.escape {
                self.toggle(page);
                self.escape = true;
                return Some(InspectorRoute::Toggle);
            }
            self.escape = e.down;
            return Some(InspectorRoute::Consumed);
        }
        None
    }

    fn forward(&mut self, page: &mut Document, overlay: &mut Option<InspectorOverlay<'_>>, input: Input<'_>) -> bool {
        match input {
            Input::PointerDown { pointer: p, button } => {
                let owner = self
                    .press(p)
                    .map_or_else(|| self.at(overlay, p), |i| self.presses[i].owner);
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
                if let Some(o) = overlay.as_mut() {
                    if owner == Owner::Page {
                        o.document.input(User::FIRST, Input::Blur);
                    } else {
                        page.input(User::FIRST, Input::Blur);
                    }
                    if owner == Owner::Pick && button == Button::Primary {
                        o.panel.pick(page, p.x + self.offset.0, p.y + self.offset.1);
                    }
                }
                self.deliver(overlay, owner, input)
            }
            Input::PointerUp { pointer: p, button } => {
                let owner = self
                    .press(p)
                    .map_or_else(|| self.at(overlay, p), |i| self.presses[i].owner);
                if let Some(i) = self.press(p) {
                    self.presses[i].buttons.retain(|b| *b != button);
                    if self.presses[i].buttons.is_empty() {
                        self.presses.remove(i);
                    }
                }
                self.deliver(overlay, owner, input)
            }
            Input::PointerMove(p) => {
                let over = self.contains(overlay, p.x, p.y);
                let owner = self
                    .press(p)
                    .map_or_else(|| self.at(overlay, p), |i| self.presses[i].owner);
                if owner == Owner::Pick {
                    // Picking: what's under the pointer is selected as it moves, and the page doesn't see it.
                    if let Some(o) = overlay.as_mut() {
                        o.panel.hover(page, p.x + self.offset.0, p.y + self.offset.1);
                    }
                    page.input(User::FIRST, Input::PointerLeave(p));
                    self.over = false;
                    return true;
                }
                if over != self.over {
                    if owner == Owner::Panel {
                        page.input(User::FIRST, Input::PointerLeave(p));
                    } else if let Some(o) = overlay.as_mut() {
                        o.document.input(User::FIRST, Input::PointerLeave(p));
                    }
                }
                self.over = over;
                self.deliver(overlay, owner, input)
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
                self.deliver(overlay, owner, input)
            }
            Input::Blur => {
                if let Some(o) = overlay.as_mut() {
                    o.document.input(User::FIRST, input);
                }
                self.presses.clear();
                self.shortcut = false;
                self.escape = false;
                self.over = false;
                false
            }
            Input::Text(_) | Input::Compose { .. } if self.shortcut || self.escape => true,
            Input::Wheel { .. } | Input::Gesture(_) if self.over => self.deliver(overlay, Owner::Panel, input),
            Input::Key(_)
            | Input::Nav { .. }
            | Input::Text(_)
            | Input::Compose { .. }
            | Input::Pad { .. }
            | Input::Axis { .. }
            | Input::Swipe(_)
                if overlay.is_some() && self.keyboard =>
            {
                self.deliver(overlay, Owner::Panel, input)
            }
            Input::DragEnter { x, y, .. } | Input::DragOver { x, y } | Input::Drop { x, y, .. }
                if self.contains(overlay, x, y) =>
            {
                page.input(User::FIRST, Input::DragLeave);
                true
            }
            _ => false,
        }
    }
}
