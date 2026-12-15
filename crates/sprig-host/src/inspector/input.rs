use sprig_reflector::{InspectorOverlay, InspectorRoute};

use super::*;

impl Page {
    /// Gives the inspector first look at the window's input, through the routing every host shares
    /// ([`sprig_reflector::InspectorInput`]): Ctrl+Shift+W and Escape, the panel's pointer and keys, and Pick.
    /// True when the inspector took it.
    pub(crate) fn inspector_input(&mut self, input: &Input) -> bool {
        let now = self.now();
        let scale = self.scale;
        let mods = self.modifiers;
        let mods = Modifiers::new(mods.shift_key(), mods.control_key(), mods.alt_key(), mods.super_key());
        match input {
            Input::Cursor(at) => {
                self.cursor = *at;
                if let Some(at) = at {
                    self.last_cursor = *at;
                }
                self.route_inspector(match at {
                    Some((x, y)) => PageInput::PointerMove(Pointer::mouse(x / scale, y / scale).at_time(now)),
                    None => PageInput::PointerLeave(Pointer::mouse(0.0, 0.0).at_time(now)),
                })
            }
            Input::Button { button, down } => {
                let (x, y) = self.cursor.unwrap_or(self.last_cursor);
                let pointer = Pointer::mouse(x / scale, y / scale).at_time(now);
                let button = *button;
                self.route_inspector(if *down {
                    PageInput::PointerDown { pointer, button }
                } else {
                    PageInput::PointerUp { pointer, button }
                })
            }
            Input::Touch { id, phase, at, force } => {
                let mut p = Pointer::touch(*id, at.0 / scale, at.1 / scale).at_time(now);
                if let Some(f) = force {
                    p = p.with_pressure(*f);
                }
                let button = Button::Primary;
                self.route_inspector(match phase {
                    TouchPhase::Started => PageInput::PointerDown { pointer: p, button },
                    TouchPhase::Moved => PageInput::PointerMove(p),
                    TouchPhase::Ended => PageInput::PointerUp { pointer: p, button },
                    TouchPhase::Cancelled => PageInput::PointerCancel(p),
                })
            }
            Input::Wheel(delta) => {
                let (dx, dy) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (-x * LINE, -y * LINE),
                    MouseScrollDelta::PixelDelta(p) => (-p.x as f32 / scale, -p.y as f32 / scale),
                };
                self.route_inspector(PageInput::Wheel { dx, dy })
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
                let taken = self.route_inspector(PageInput::Key(event.with_mods(mods).repeated(*repeat)));
                // What the key types goes where the key went: into the panel's field, or nowhere.
                if taken
                    && *down
                    && !mods.shortcut()
                    && let Some(text) = text
                    && !text.chars().any(char::is_control)
                {
                    self.route_inspector(PageInput::Text(text));
                }
                taken
            }
            Input::Preedit(text, cursor) => self.route_inspector(PageInput::Compose { text, cursor: *cursor }),
            Input::Commit(text) => self.route_inspector(PageInput::Text(text)),
            Input::Gesture { .. } | Input::HoveredFile(_) | Input::DroppedFile(_) => {
                self.inspector.is_some() && self.inspector_input.captures_pointer()
            }
            Input::Blur => {
                self.route_inspector(PageInput::Blur);
                false
            }
            _ => false,
        }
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

    pub(super) fn toggle_inspector(&mut self) {
        self.doc.input(User::FIRST, PageInput::Blur);
        self.composing = false;
        self.inspector = if self.inspector.is_some() {
            None
        } else {
            Some(Inspector::new(&mut self.doc))
        };
        self.sync_window();
    }
}
