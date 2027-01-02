use super::{CommandError, Registry, Source, State};
use crate::{Change, Document, NodeId, User};

#[derive(Debug, Clone, Copy)]
pub(super) struct Binding {
    pub(super) button: NodeId,
    index: usize,
    target: Option<NodeId>,
    shown: Option<State>,
}

impl Registry {
    pub(in crate::document) fn moved(&mut self, user: User, old: Option<NodeId>, new: Option<NodeId>) {
        // Toolbar focus mustn't redirect the edit to the toolbar itself. Crossing several
        // bound buttons (e.g. by Tab) retains the original target.
        if old != new {
            let bound = |n: NodeId| self.buttons.iter().any(|b| b.button == n);
            let previous = &mut self.previous[user.index()];
            if !new.is_some_and(bound) {
                *previous = None;
            } else if !old.is_some_and(bound) {
                *previous = old;
            }
        }
    }
}

impl Document {
    /// Connect an existing button to a command, including its label, disabled, pressed and
    /// accessibility state. An empty button gets the label directly. For a composed button use
    /// `<span class=ru-label>` and optionally `<span class=ru-keys>` as direct children.
    /// An icon-only button keeps its markup and gains an accessible name.
    ///
    /// After a focus change, call [`Self::sync_commands`] for the user viewing the toolbar.
    /// Invocation always checks the acting user's live route.
    pub fn bind_command(&mut self, button: NodeId, id: &str) -> Result<(), CommandError> {
        self.connect_command(button, id, None)
    }

    /// Bind a context action to a particular row or component even if another one has focus.
    /// Removing that target makes the action unavailable until rebound.
    pub fn bind_command_at(&mut self, button: NodeId, id: &str, target: NodeId) -> Result<(), CommandError> {
        if self.tree.element(target).is_none() {
            return Err(CommandError::InvalidTarget);
        }
        self.connect_command(button, id, Some(target))
    }

    fn connect_command(&mut self, button: NodeId, id: &str, target: Option<NodeId>) -> Result<(), CommandError> {
        if self.tag_name(button) != Some("button") {
            return Err(CommandError::NotButton);
        }
        let index = self.command_index(id)?;
        let reg = self.input.commands.as_mut().unwrap();
        let binding = Binding {
            button,
            index,
            target,
            shown: None,
        };
        let i = if let Some(i) = reg.buttons.iter().position(|b| b.button == button) {
            reg.buttons[i] = binding;
            i
        } else {
            reg.buttons.push(binding);
            reg.buttons.len() - 1
        };
        self.show_command(i);
        Ok(())
    }

    /// Disconnect an action, leaving the button's current presentation for the host to reuse.
    pub fn unbind_command(&mut self, button: NodeId) -> bool {
        let Some(reg) = &mut self.input.commands else {
            return false;
        };
        let Some(i) = reg.buttons.iter().position(|b| b.button == button) else {
            return false;
        };
        reg.buttons.swap_remove(i);
        for u in User::ALL {
            if self.held_focus(u) == Some(button) {
                self.input.commands.as_mut().unwrap().previous[u.index()] = None;
            }
        }
        true
    }

    /// Bring a shared toolbar or menu up to date for this user's focus. Returns whether
    /// anything visible changed. State changes refresh the same controls automatically.
    pub fn sync_commands(&mut self, user: User) -> Change {
        let Some(reg) = &mut self.input.commands else {
            return Change::Unchanged;
        };
        reg.showing = Some(user);
        let mut changed = false;
        for i in 0..reg.buttons.len() {
            changed |= self.show_command(i);
        }
        Change::when(changed)
    }

    pub(super) fn refresh_command_keys(&mut self, index: usize) {
        if let Some(reg) = &mut self.input.commands {
            for b in &mut reg.buttons {
                if b.index == index {
                    b.shown = None;
                }
            }
        }
        self.refresh_command(index);
    }

    pub(super) fn refresh_command(&mut self, index: usize) {
        let Some(reg) = &self.input.commands else { return };
        for i in 0..reg.buttons.len() {
            if self.input.commands.as_ref().unwrap().buttons[i].index == index {
                self.show_command(i);
            }
        }
    }

    /// Refresh the shared markup used by the retained and immediate menus too.
    fn show_command(&mut self, i: usize) -> bool {
        let reg = self.input.commands.as_ref().unwrap();
        let b = reg.buttons[i];
        let e = &reg.entries[b.index];
        let target = b
            .target
            .or_else(|| reg.target(self, reg.showing.unwrap_or(User::FIRST)));
        let (_, mut state) = e.resolve(self, target);
        if target.is_some_and(|n| self.tree.element(n).is_none()) {
            state = state.disabled();
        }
        if b.shown == Some(state) {
            return false;
        }
        let label = e.command.label.clone();
        let shortcut = e.command.shortcut.clone();
        let n = b.button;
        self.input.commands.as_mut().unwrap().buttons[i].shown = Some(state);
        let mut changed = self.set_attr(n, "disabled", (!state.enabled()).then_some("")).changed();
        let pressed = state.checked().map(|checked| if checked { "true" } else { "false" });
        changed |= self.set_attr(n, "aria-pressed", pressed).changed();
        if self.element(n).has_class("ru-mitem") {
            changed |= self.set_class(n, "on", state.checked() == Some(true)).changed();
        }
        if b.shown.is_none() {
            let aria = shortcut.as_ref().map(|s| s.aria());
            changed |= self.set_attr(n, "aria-label", Some(&label)).changed();
            changed |= self.set_attr(n, "aria-keyshortcuts", aria.as_deref()).changed();
            let child = |class: &str| {
                self.tree.children(n).find(|&c| {
                    self.attr(c, "class")
                        .is_some_and(|v| v.split_ascii_whitespace().any(|name| name == class))
                })
            };
            let label_slot = child("ru-label");
            let key_slot = child("ru-keys");
            if let Some(slot) = label_slot {
                changed |= self.set_text(slot, &label).changed();
            } else if !self.tree.children(n).any(|c| self.tree.element(c).is_some()) {
                changed |= self.set_text(n, &label).changed();
            }
            if let Some(slot) = key_slot {
                let caption = shortcut.map(|s| s.to_string()).unwrap_or_default();
                changed |= self.set_text(slot, &caption).changed();
            }
        }
        changed
    }

    pub(in crate::document) fn command_button(&mut self, user: User, button: NodeId) {
        let Some(reg) = &self.input.commands else { return };
        if let Some(&b) = reg.buttons.iter().find(|b| b.button == button) {
            self.queue_command(user, b.index, Source::Button(button), b.target);
        }
    }
}
