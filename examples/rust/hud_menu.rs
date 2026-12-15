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
                EventKind::Activated => self.activated(doc, e.node),
                EventKind::Edited => self.edited(doc, e.node),
                // The pad's Left and Right walk the tabs, and a tab shows its pane as the focus lands on it.
                EventKind::Focused if self.menu.open => {
                    if let Some(i) = self.menu.tabs.iter().position(|&t| t == e.node) {
                        self.show_tab(doc, i);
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
