use super::*;

impl Page {
    pub(crate) fn inspector_input(&mut self, input: &Input) -> bool {
        if matches!(input, Input::Blur) {
            self.inspector_shortcut = false;
            self.inspector_escape = false;
        }
        if let Input::Key {
            key,
            code,
            down,
            repeat,
            ..
        } = input
        {
            let w = code == "KeyW" || key.eq_ignore_ascii_case("w");
            let shortcut = w
                && self.modifiers.control_key()
                && self.modifiers.shift_key()
                && !self.modifiers.alt_key()
                && !self.modifiers.super_key();
            if (shortcut && *down) || (w && self.inspector_shortcut) {
                if *down && !repeat && !self.inspector_shortcut {
                    self.toggle_inspector();
                }
                self.inspector_shortcut = *down;
                return true;
            }
            // Escape while picking stops picking, keeping what's under the pointer; otherwise it closes.
            if key == "Escape"
                && *down
                && !self.inspector_escape
                && let Some(i) = &mut self.inspector
                && i.panel.picking()
            {
                i.panel.stop_picking();
                self.inspector_escape = true;
                return true;
            }
            if key == "Escape" && (self.inspector_escape || (*down && self.inspector.is_some())) {
                if *down && !repeat && !self.inspector_escape {
                    self.toggle_inspector();
                }
                self.inspector_escape = *down;
                return true;
            }
        }
        let now = self.now();
        let scale = self.scale;
        let mods = self.modifiers;
        let Some(i) = &mut self.inspector else { return false };
        match input {
            Input::Cursor(at) => {
                self.cursor = *at;
                if let Some(at) = at {
                    self.last_cursor = *at;
                }
                let p = at.map(|(x, y)| Pointer::mouse(x / scale, y / scale).at_time(now));
                let over = p.is_some_and(|p| i.contains(p.x, p.y));
                let owner = i.mouse_owner.unwrap_or(if over { Owner::Panel } else { Owner::Page });
                if let Some(p) = p
                    && i.mouse_owner.is_none()
                    && !over
                    && i.panel.picking()
                {
                    // Picking: what's under the pointer is selected as it moves, and the page doesn't see it.
                    i.panel.hover(&self.doc, p.x, p.y + self.scroll);
                    self.doc.input(User::FIRST, PageInput::PointerLeave(p));
                    i.over = false;
                    return true;
                }
                if over != i.over {
                    let leave = PageInput::PointerLeave(Pointer::mouse(0.0, 0.0));
                    if owner == Owner::Panel {
                        self.doc.input(User::FIRST, leave);
                    } else {
                        i.doc.input(User::FIRST, leave);
                    }
                }
                i.over = over;
                if owner != Owner::Page {
                    i.doc.input(
                        User::FIRST,
                        match p {
                            Some(p) if owner == Owner::Panel => PageInput::PointerMove(p),
                            _ => PageInput::PointerLeave(Pointer::mouse(0.0, 0.0)),
                        },
                    );
                    return true;
                }
            }
            Input::Button { button, down } => {
                let (x, y) = self.cursor.unwrap_or(self.last_cursor);
                let p = Pointer::mouse(x / scale, y / scale).at_time(now);
                let owner = i.mouse_owner.unwrap_or_else(|| i.owner_at(p.x, p.y));
                if *down {
                    if !i.mouse_buttons.contains(button) {
                        i.mouse_buttons.push(*button);
                    }
                    i.mouse_owner = Some(owner);
                    i.keyboard = owner != Owner::Page;
                    if owner == Owner::Panel {
                        self.doc.input(User::FIRST, PageInput::Blur);
                    } else {
                        i.doc.input(User::FIRST, PageInput::Blur);
                    }
                } else {
                    i.mouse_buttons.retain(|b| b != button);
                    if i.mouse_buttons.is_empty() {
                        i.mouse_owner = None;
                    }
                }
                if owner == Owner::Pick && *down && *button == Button::Primary {
                    i.panel.pick(&self.doc, p.x, p.y + self.scroll);
                } else if owner == Owner::Panel {
                    i.doc.input(
                        User::FIRST,
                        if *down {
                            PageInput::PointerDown {
                                pointer: p,
                                button: *button,
                            }
                        } else {
                            PageInput::PointerUp {
                                pointer: p,
                                button: *button,
                            }
                        },
                    );
                }
                return owner != Owner::Page;
            }
            Input::Touch { id, phase, at, force } => {
                let mut p = Pointer::touch(*id, at.0 / scale, at.1 / scale).at_time(now);
                if let Some(f) = force {
                    p = p.with_pressure(*f);
                }
                let start_owner = i.owner_at(p.x, p.y);
                let owner = *i.touches.entry(*id).or_insert(start_owner);
                let button = Button::Primary;
                if *phase == TouchPhase::Started {
                    i.keyboard = owner != Owner::Page;
                    if owner != Owner::Page {
                        self.doc.input(User::FIRST, PageInput::Blur);
                    }
                    if owner == Owner::Pick {
                        i.panel.pick(&self.doc, p.x, p.y + self.scroll);
                    }
                }
                if owner == Owner::Panel {
                    i.doc.input(
                        User::FIRST,
                        match phase {
                            TouchPhase::Started => PageInput::PointerDown { pointer: p, button },
                            TouchPhase::Moved => PageInput::PointerMove(p),
                            TouchPhase::Ended => PageInput::PointerUp { pointer: p, button },
                            TouchPhase::Cancelled => PageInput::PointerCancel(p),
                        },
                    );
                }
                if matches!(phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                    i.touches.remove(id);
                }
                return owner != Owner::Page;
            }
            Input::Wheel(delta) if i.over => {
                let (dx, dy) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (-x * LINE, -y * LINE),
                    MouseScrollDelta::PixelDelta(p) => (-p.x as f32 / scale, -p.y as f32 / scale),
                };
                i.doc.input(User::FIRST, PageInput::Wheel { dx, dy });
                return true;
            }
            Input::Key {
                key,
                code,
                text,
                down,
                repeat,
            } if i.keyboard => {
                let mods = Modifiers::new(mods.shift_key(), mods.control_key(), mods.alt_key(), mods.super_key());
                let event = if *down {
                    KeyEvent::down(key, code)
                } else {
                    KeyEvent::up(key, code)
                };
                i.doc
                    .input(User::FIRST, PageInput::Key(event.with_mods(mods).repeated(*repeat)));
                if *down
                    && !mods.shortcut()
                    && let Some(text) = text
                    && !text.chars().any(char::is_control)
                {
                    i.doc.input(User::FIRST, PageInput::Text(text));
                }
                return true;
            }
            Input::Commit(_) | Input::Preedit(_, _) if i.keyboard => return true,
            Input::Gesture { .. } | Input::HoveredFile(_) | Input::DroppedFile(_) if i.over => return true,
            Input::Blur => {
                i.doc.input(User::FIRST, PageInput::Blur);
                i.mouse_owner = None;
                i.mouse_buttons.clear();
                i.touches.clear();
                self.inspector_shortcut = false;
            }
            _ => {}
        }
        false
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

impl Inspector {
    fn owner_at(&self, x: f32, y: f32) -> Owner {
        if self.contains(x, y) {
            Owner::Panel
        } else if self.panel.picking() {
            Owner::Pick
        } else {
            Owner::Page
        }
    }
}
