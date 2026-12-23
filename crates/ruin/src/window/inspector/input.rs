use crate::reflector::{InspectorOverlay, InspectorRoute};

use super::*;

impl Page {
    /// Gives the inspector first look at the window's input, through the routing every host shares
    /// ([`ruin::reflector::InspectorInput`]): Ctrl+Shift+W and Escape, the panel's pointer and keys, and Pick.
    /// True when the inspector took it.
    pub(crate) fn inspector_input(&mut self, input: &Input) -> bool {
        let (mut cursor, mut last) = (self.cursor, self.last_cursor);
        let at = self.scale;
        let taken = self.through(input, at, (&mut cursor, &mut last), Self::route_inspector);
        (self.cursor, self.last_cursor) = (cursor, last);
        match (taken, input) {
            (Some(taken), _) => taken,
            // A capture dropped with the inspector open opens in it.
            (None, Input::DroppedFile(path))
                if self.inspector.is_some() && path.extension().is_some_and(|e| e == "ruincap") =>
            {
                self.open_capture_file(path);
                true
            }
            (None, Input::Gesture { .. } | Input::HoveredFile(_) | Input::DroppedFile(_)) => {
                self.inspector.is_some() && self.inspector_input.captures_pointer()
            }
            (None, Input::Blur) => {
                self.route_inspector(PageInput::Blur);
                false
            }
            (None, _) => false,
        }
    }

    /// Takes the input of the inspector's own window: all of it goes to the panel, Ctrl+Shift+W and Escape
    /// acting as they do over the page.
    pub(crate) fn inspector_window_input(&mut self, input: Input) {
        self.redraw = true;
        let Some(own) = self.inspector.as_mut().and_then(|i| i.own.as_mut()) else {
            return;
        };
        match input {
            Input::Resized { size, scale, .. } => {
                own.size = size;
                own.scale = scale;
                return;
            }
            Input::Modifiers(m) => {
                self.modifiers = m;
                return;
            }
            Input::Blur => {
                self.route_panel(PageInput::Blur);
                return;
            }
            _ => {}
        }
        let (mut cursor, mut last, at) = (own.cursor, own.last_cursor, own.scale);
        self.through(&input, at, (&mut cursor, &mut last), Self::route_panel);
        if let Some(own) = self.inspector.as_mut().and_then(|i| i.own.as_mut()) {
            (own.cursor, own.last_cursor) = (cursor, last);
        }
        self.sync_window();
    }

    /// Sends a window's `input` through `route` as the page's input, in CSS pixels at `scale` device pixels each:
    /// the pointer (whose place `cursor` keeps, with where it was `last`), touch, the wheel, keys and what they
    /// type, and the input method's. None for the rest.
    fn through(
        &mut self,
        input: &Input,
        scale: f32,
        (cursor, last): (&mut Option<(f32, f32)>, &mut (f32, f32)),
        route: fn(&mut Page, PageInput<'_>) -> bool,
    ) -> Option<bool> {
        let now = self.now();
        let mods = self.modifiers;
        let mods = Modifiers::new(mods.shift_key(), mods.control_key(), mods.alt_key(), mods.super_key());
        Some(match input {
            Input::Cursor(at) => {
                *cursor = *at;
                if let Some(at) = at {
                    *last = *at;
                }
                route(
                    self,
                    match at {
                        Some((x, y)) => PageInput::PointerMove(Pointer::mouse(x / scale, y / scale).at_time(now)),
                        None => PageInput::PointerLeave(Pointer::mouse(0.0, 0.0).at_time(now)),
                    },
                )
            }
            Input::Button { button, down } => {
                let (x, y) = cursor.unwrap_or(*last);
                let pointer = Pointer::mouse(x / scale, y / scale).at_time(now);
                let button = *button;
                route(
                    self,
                    if *down {
                        PageInput::PointerDown { pointer, button }
                    } else {
                        PageInput::PointerUp { pointer, button }
                    },
                )
            }
            Input::Touch { id, phase, at, force } => {
                let mut p = Pointer::touch(*id, at.0 / scale, at.1 / scale).at_time(now);
                if let Some(f) = force {
                    p = p.with_pressure(*f);
                }
                let button = Button::Primary;
                route(
                    self,
                    match phase {
                        TouchPhase::Started => PageInput::PointerDown { pointer: p, button },
                        TouchPhase::Moved => PageInput::PointerMove(p),
                        TouchPhase::Ended => PageInput::PointerUp { pointer: p, button },
                        TouchPhase::Cancelled => PageInput::PointerCancel(p),
                    },
                )
            }
            Input::Wheel(delta) => {
                let (dx, dy) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (-x * LINE, -y * LINE),
                    MouseScrollDelta::PixelDelta(p) => (-p.x as f32 / scale, -p.y as f32 / scale),
                };
                route(self, PageInput::Wheel { dx, dy })
            }
            Input::Key {
                key,
                code,
                text,
                down,
                repeat,
            } => {
                let event = if *down {
                    KeyEvent::down(key, code)
                } else {
                    KeyEvent::up(key, code)
                };
                let taken = route(self, PageInput::Key(event.with_mods(mods).repeated(*repeat)));
                // What the key types goes where the key went: into the panel's field, or nowhere.
                if taken
                    && *down
                    && !mods.shortcut()
                    && let Some(text) = text
                    && !text.chars().any(char::is_control)
                {
                    route(self, PageInput::Text(text));
                }
                taken
            }
            Input::Preedit(text, cursor) => route(self, PageInput::Compose { text, cursor: *cursor }),
            Input::Commit(text) => route(self, PageInput::Text(text)),
            _ => return None,
        })
    }

    /// Routes one input of the page's user through the inspector, opening or closing it when that's what it
    /// asked. True when the inspector took it.
    fn route_inspector(&mut self, input: PageInput<'_>) -> bool {
        // The window scrolls the page itself: the overlay sits over the part of it showing.
        self.inspector_input.set_page_offset(0.0, self.scroll);
        let overlay = self.inspector.as_mut().map(|i| InspectorOverlay {
            document: &mut i.doc,
            panel: &mut i.panel,
        });
        match self.inspector_input.route(&mut self.doc, overlay, input) {
            InspectorRoute::Page => false,
            InspectorRoute::Consumed => true,
            InspectorRoute::Toggle => {
                self.toggle_inspector();
                true
            }
        }
    }

    /// Routes one input of the inspector's own window to the panel.
    fn route_panel(&mut self, input: PageInput<'_>) -> bool {
        let overlay = self.inspector.as_mut().map(|i| InspectorOverlay {
            document: &mut i.doc,
            panel: &mut i.panel,
        });
        if self.inspector_input.route_panel(&mut self.doc, overlay, input) == InspectorRoute::Toggle {
            self.toggle_inspector();
        }
        true
    }

    /// Opens the inspector where it last was (at first, in a window of its own unless the options say
    /// otherwise), or closes it.
    pub(super) fn toggle_inspector(&mut self) {
        self.doc.input(User::FIRST, PageInput::Blur);
        self.composing = false;
        self.inspector = match self.inspector.take() {
            Some(inspector) => {
                self.inspector_place = inspector.panel.place();
                None
            }
            None => Some(Inspector::new(&mut self.doc, self.inspector_place)),
        };
        self.sync_window();
    }
}
