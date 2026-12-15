//! The HUD sample's input and pause menu: clicks and keys, the menu's controls, and what its settings change.

use super::*;

impl HudDemo {
    /// What the user did since the last frame: clicks, keys, and the menu's controls.
    pub(super) fn input(&mut self, doc: &mut Document) {
        let mut events = std::mem::take(&mut self.events);
        events.clear();
        events.extend_from_slice(self.cursor.read(doc));
        for e in &events {
            match &e.kind {
                EventKind::Key { key: Key::Escape, .. } => {
                    if self.menu.open {
                        if !self.menu.picker_open {
                            self.close_menu(doc);
                        }
                    } else {
                        self.open_menu(doc);
                    }
                }
                &EventKind::Key { key, .. } if self.menu.open => self.menu_key(doc, key),
                EventKind::Activated => self.activated(doc, e.node),
                EventKind::Edited => {
                    self.edited(doc, e.node);
                    // A control the pointer changed hands the keys back to its row, for the arrows to move on.
                    if doc.focused(User::FIRST) == Some(e.node)
                        && let Some(&(row, _)) = self.menu.rows.iter().flatten().find(|r| r.1 == Some(e.node))
                        && doc.is_open(e.node) != Some(true)
                    {
                        doc.focus(User::FIRST, Some(row), FocusFrom::Script);
                    }
                }
                // A press on the scene, past the HUD's panels and buttons, is a shot.
                &EventKind::Press { x, y } if !self.menu.open && (e.node == self.game || e.node == self.hud) => {
                    self.shoot(doc, x, y);
                }
                _ => {}
            }
        }
        self.events = events;
    }

    pub(super) fn activated(&mut self, doc: &mut Document, node: NodeId) {
        if let Some(i) = self.slots.iter().position(|s| s.node == node) {
            self.use_ability(doc, i);
        } else if let Some(i) = self.scale_buttons.iter().position(|&b| b == node) {
            self.set_level(doc, i);
        } else if Some(node) == doc.element_by_id("open-menu") {
            self.open_menu(doc);
        } else if node == self.menu.resume {
            self.close_menu(doc);
        } else if node == self.menu.settings {
            let on = self
                .menu
                .tabs
                .iter()
                .position(|&t| doc.has_class_id(t, self.c.on) == Ok(true));
            doc.focus(User::FIRST, Some(self.menu.tabs[on.unwrap_or(0)]), FocusFrom::Keyboard);
        } else if node == self.menu.restart {
            self.restart(doc);
            self.close_menu(doc);
            self.say("Encounter", "The rift stirs again");
        } else if let Some(i) = self.menu.tabs.iter().position(|&t| t == node) {
            self.show_tab(doc, i);
        }
    }

    fn show_tab(&mut self, doc: &mut Document, i: usize) {
        for k in 0..3 {
            doc.set_class_id(self.menu.tabs[k], self.c.on, k == i).expect("a tab");
            doc.set_class_id(self.menu.panes[k], self.c.on, k == i).expect("a pane");
        }
    }

    /// The menu's keys past the side's buttons (`navkeys="app"` hands them over): left and right switch tabs on
    /// the tabs and adjust a row's control on a row, up and down walk the rows, and Enter toggles a switch or
    /// steps through a drop-down's options.
    fn menu_key(&mut self, doc: &mut Document, key: Key) {
        let Some(focused) = doc.focused(User::FIRST) else {
            return;
        };
        let tab = self
            .menu
            .tabs
            .iter()
            .position(|&t| doc.has_class_id(t, self.c.on) == Ok(true))
            .unwrap_or(0);
        let rows = &self.menu.rows[tab];
        let to = |doc: &mut Document, n: NodeId| {
            doc.focus(User::FIRST, Some(n), FocusFrom::Keyboard);
            doc.scroll_into_view(n);
        };
        if let Some(i) = self.menu.tabs.iter().position(|&t| t == focused) {
            match key {
                Key::Left | Key::Right => {
                    let i = if key == Key::Left { (i + 2) % 3 } else { (i + 1) % 3 };
                    self.show_tab(doc, i);
                    to(doc, self.menu.tabs[i]);
                }
                Key::Down => {
                    if let Some(&(row, _)) = rows.first() {
                        to(doc, row);
                    }
                }
                Key::Up => to(doc, self.menu.settings),
                _ => {}
            }
            return;
        }
        let Some(at) = rows.iter().position(|r| r.0 == focused) else {
            return;
        };
        let control = rows[at].1;
        match key {
            Key::Up if at == 0 => to(doc, self.menu.tabs[tab]),
            Key::Up => to(doc, rows[at - 1].0),
            Key::Down => {
                if let Some(&(row, _)) = rows.get(at + 1) {
                    to(doc, row);
                }
            }
            Key::Left | Key::Right | Key::Enter => {
                let Some(c) = control else { return };
                let back = key == Key::Left;
                let changed = if let Some((min, max, step, value)) = doc.range(c) {
                    if key == Key::Enter {
                        return;
                    }
                    let step = if step > 0.0 { step } else { (max - min) / 100.0 };
                    let v = if back { value - step } else { value + step };
                    doc.set_value(c, &v.clamp(min, max).to_string())
                } else if let Some(on) = doc.checked(c) {
                    let on = match key {
                        Key::Left => false,
                        Key::Right => true,
                        _ => !on,
                    };
                    doc.set_checked(c, on)
                } else {
                    // A drop-down: the option before or after the chosen one; Enter goes round.
                    let tree = doc.tree();
                    let options: Vec<NodeId> = tree.children(c).filter(|&n| tree.element(n).is_some()).collect();
                    let now = doc
                        .selected_option(c)
                        .and_then(|o| options.iter().position(|&n| n == o));
                    let n = options.len();
                    let next = match (now, key) {
                        (Some(i), Key::Left) => i.checked_sub(1),
                        (Some(i), Key::Enter) => Some((i + 1) % n),
                        (Some(i), _) => (i + 1 < n).then_some(i + 1),
                        (None, _) => Some(0),
                    };
                    next.and_then(|i| options.get(i)).is_some_and(|&o| doc.select_option(o))
                };
                if changed {
                    self.edited(doc, c);
                }
            }
            _ => {}
        }
    }

    /// A control of the menu changed: some settings change the HUD, the rest show their value.
    pub(super) fn edited(&mut self, doc: &mut Document, node: NodeId) {
        let Some(name) = doc
            .tree()
            .element(node)
            .and_then(|e| e.id)
            .map(|a| doc.atoms().name(a).to_owned())
        else {
            return;
        };
        let value = doc.value(node).unwrap_or("").to_owned();
        let checked = doc.checked(node) == Some(true);
        let label = |doc: &mut Document, text: &str| {
            if let Some(n) = doc.element_by_id(&format!("{name}-value")) {
                doc.set_text(n, text);
            }
        };
        match name.as_str() {
            "fov" => label(doc, &format!("{value}°")),
            "hud-scale" => {
                self.hud_scale = value.parse::<f32>().unwrap_or(100.0) / 100.0;
                label(doc, &format!("{value}%"));
            }
            "numbers-on" => _ = doc.set_class(self.app, "no-numbers", !checked),
            "rotate" => self.rotate = checked,
            "safe-colors" => _ = doc.set_class(self.app, "safe-colors", checked),
            "stress" => {
                let level = match value.as_str() {
                    "×4" => 1,
                    "×16" => 2,
                    _ => 0,
                };
                if level != self.level {
                    self.set_level(doc, level);
                }
            }
            _ if name.starts_with("vol-") || name == "sens" => label(doc, &value),
            _ => {}
        }
    }

    pub(super) fn open_menu(&mut self, doc: &mut Document) {
        if self.menu.open {
            return;
        }
        self.menu.open = true;
        self.menu.closing = 0.0;
        let m = self.menu.root;
        doc.set_class(m, "gone", false);
        doc.set_class(m, "closing", false);
        doc.set_class(m, "open", true);
        doc.set_class(self.app, "menu-open", true);
        for &b in &self.hud_buttons {
            doc.set_attr(b, "disabled", Some(""));
        }
        doc.set_attr(self.game, "tabindex", None);
        // Shown by the classes above, which the next update styles: it takes the focus now.
        doc.focus(User::FIRST, Some(self.menu.resume), FocusFrom::Keyboard);
        self.text.clear();
        let t = self.clock as u32;
        let _ = write!(self.text, "{}:{:02}", t / 60, t % 60);
        doc.set_text(self.played, &self.text);
        doc.set_text(self.defeated_text, &self.defeated.to_string());
    }

    pub(super) fn close_menu(&mut self, doc: &mut Document) {
        if !self.menu.open {
            return;
        }
        self.menu.open = false;
        self.menu.closing = 0.22;
        let m = self.menu.root;
        doc.set_class(m, "open", false);
        doc.set_class(m, "closing", true);
        doc.set_class(self.app, "menu-open", false);
        for &b in &self.hud_buttons {
            doc.set_attr(b, "disabled", None);
        }
        doc.set_attr(self.game, "tabindex", Some("-1"));
        doc.focus(User::FIRST, None, FocusFrom::Script);
    }

    pub(super) fn step_menu(&mut self, doc: &mut Document, dt: f32) {
        if self.menu.closing > 0.0 {
            self.menu.closing -= dt;
            if self.menu.closing <= 0.0 {
                doc.set_class(self.menu.root, "closing", false);
                doc.set_class(self.menu.root, "gone", true);
            }
        }
        // Escape closes an open drop-down before it closes the menu: remembered for the next frame's keys.
        self.menu.picker_open = self.menu.selects.iter().any(|&s| doc.is_open(s) == Some(true));
    }

    /// Puts the encounter back as it began.
    pub(super) fn restart(&mut self, doc: &mut Document) {
        self.boss_hp = 1.0;
        self.enrage_left = 300.0;
        self.victory = None;
        self.anchors = 0;
        self.shards = 0;
        self.health = 0.84;
        doc.set_class_id(self.boss, self.c.enraged, false).expect("the boss");
        for (node, _, _) in &self.goals {
            doc.set_class_id(*node, self.c.done, false).expect("a goal");
        }
    }
}
