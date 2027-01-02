use std::sync::Arc;

use super::{CommandError, Registry, Source};
use crate::document::input::command_letter;
use crate::{Change, Document, Input, KeyEvent, Modifiers, PadButton, User};

/// A logical key and its exact modifiers. Use [`Shortcut::primary`] for Ctrl or Command.
/// ASCII letters match by layout, with a physical fallback on non-Latin layouts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shortcut {
    key: Arc<str>,
    mods: Modifiers,
    primary: bool,
}

impl Shortcut {
    /// Printable ASCII except space, Delete, Backspace, Insert, Enter or F1 through F24.
    /// Enter needs a modifier other than Shift. Ctrl+Alt and AltGr are reserved for typing.
    pub fn new(key: &str, mods: Modifiers) -> Self {
        let key = if key.len() == 1 {
            key.to_ascii_uppercase().into()
        } else {
            Arc::from(key)
        };
        Self {
            key,
            mods,
            primary: false,
        }
    }

    /// Match either Ctrl or Command, displaying Command on Apple targets.
    pub fn primary(key: &str) -> Self {
        let mods = if cfg!(target_vendor = "apple") {
            Modifiers::META
        } else {
            Modifiers::CTRL
        };
        Self {
            primary: true,
            ..Self::new(key, mods)
        }
    }

    pub fn shift(mut self) -> Self {
        self.mods.shift = true;
        self
    }

    fn chords(&self) -> Result<[Chord; 2], CommandError> {
        let key = Key::read(&self.key).ok_or(CommandError::InvalidShortcut)?;
        let mods = self.mods;
        if mods.alt_graph
            || (mods.ctrl && mods.alt)
            || key == Key::Enter && !(mods.ctrl || mods.alt || mods.meta)
            || key == Key::Function(10) && mods == Modifiers::SHIFT
        {
            return Err(CommandError::InvalidShortcut);
        }
        let mut other = mods;
        if self.primary {
            std::mem::swap(&mut other.ctrl, &mut other.meta);
        }
        Ok([Chord::new(key, mods), Chord::new(key, other)])
    }

    pub(super) fn aria(&self) -> String {
        self.format("Control", "Meta")
    }

    fn format(&self, control: &str, meta: &str) -> String {
        let mut label = String::new();
        let m = self.mods;
        for (on, key) in [(m.ctrl, control), (m.meta, meta), (m.alt, "Alt"), (m.shift, "Shift")] {
            if on {
                label.push_str(key);
                label.push('+');
            }
        }
        label.push_str(&self.key);
        label
    }
}

impl std::fmt::Display for Shortcut {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let meta = if cfg!(target_vendor = "apple") { "Cmd" } else { "Meta" };
        f.write_str(&self.format("Ctrl", meta))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Key {
    Character(char),
    Function(u8),
    Delete,
    Backspace,
    Insert,
    Enter,
}

impl Key {
    fn read(key: &str) -> Option<Self> {
        match key {
            "Delete" => Some(Self::Delete),
            "Backspace" => Some(Self::Backspace),
            "Insert" => Some(Self::Insert),
            "Enter" => Some(Self::Enter),
            _ if key.len() == 1 && key.as_bytes()[0].is_ascii_graphic() => {
                Some(Self::Character(key.chars().next()?.to_ascii_lowercase()))
            }
            _ => {
                let number = key.strip_prefix('F')?;
                if number.starts_with('0') || !number.bytes().all(|c| c.is_ascii_digit()) {
                    return None;
                }
                let n = number.parse::<u8>().ok()?;
                (1..=24).contains(&n).then_some(Self::Function(n))
            }
        }
    }

    fn event(k: KeyEvent<'_>) -> Option<Self> {
        match k.key {
            "" | "Unidentified" => Self::read(k.code).or_else(|| command_letter(k.key, k.code).map(Self::Character)),
            key if key.chars().count() == 1 => {
                Self::read(key).or_else(|| command_letter(key, k.code).map(Self::Character))
            }
            key => Self::read(key),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct Chord(Key, u8);

impl Chord {
    fn new(key: Key, m: Modifiers) -> Self {
        Self(
            key,
            m.ctrl as u8 | (m.meta as u8) << 1 | (m.shift as u8) << 2 | (m.alt as u8) << 3,
        )
    }
}

impl Registry {
    /// Validate both aliases before releasing either old binding.
    pub(super) fn install(
        &mut self,
        index: usize,
        shortcut: Option<&Shortcut>,
        pad: Option<PadButton>,
    ) -> Result<(), CommandError> {
        let keys = shortcut.map(Shortcut::chords).transpose()?;
        if matches!(
            pad,
            Some(
                PadButton::Up
                    | PadButton::Down
                    | PadButton::Left
                    | PadButton::Right
                    | PadButton::South
                    | PadButton::East
            )
        ) {
            return Err(CommandError::InvalidShortcut);
        }
        let conflicts = keys
            .iter()
            .flatten()
            .filter_map(|key| self.keys.get(key))
            .chain(pad.and_then(|b| self.pads.get(&(b as u8))));
        for &other in conflicts {
            if other != index {
                return Err(CommandError::Conflict(self.entries[other].command.id.clone()));
            }
        }
        if index < self.entries.len() {
            self.keys.retain(|_, i| *i != index);
            self.pads.retain(|_, i| *i != index);
        }
        if let Some(keys) = keys {
            for key in keys {
                self.keys.insert(key, index);
            }
        }
        if let Some(button) = pad {
            self.pads.insert(button as u8, index);
        }
        Ok(())
    }
}

impl Document {
    /// Replace the keyboard shortcut, or remove it with `None`.
    pub fn set_command_shortcut(&mut self, id: &str, shortcut: Option<Shortcut>) -> Change<CommandError> {
        let Some(reg) = self.input.commands.as_mut() else {
            return Change::Failed(CommandError::Unknown);
        };
        let Ok(index) = reg.index(id) else {
            return Change::Failed(CommandError::Unknown);
        };
        let command = &reg.entries[index].command;
        if command.shortcut == shortcut {
            return Change::Unchanged;
        }
        if let Err(e) = reg.install(index, shortcut.as_ref(), command.gamepad) {
            return Change::Failed(e);
        }
        reg.entries[index].command.shortcut = shortcut;
        self.refresh_command_keys(index);
        Change::Changed
    }

    /// Replace the gamepad shortcut. The d-pad, South (confirm) and East (back) stay with navigation.
    pub fn set_command_gamepad(&mut self, id: &str, button: Option<PadButton>) -> Change<CommandError> {
        let Some(reg) = self.input.commands.as_mut() else {
            return Change::Failed(CommandError::Unknown);
        };
        let Ok(index) = reg.index(id) else {
            return Change::Failed(CommandError::Unknown);
        };
        let command = &reg.entries[index].command;
        if command.gamepad == button {
            return Change::Unchanged;
        }
        if let Err(e) = reg.install(index, command.shortcut.clone().as_ref(), button) {
            return Change::Failed(e);
        }
        reg.entries[index].command.gamepad = button;
        Change::Changed
    }

    fn command_key(&self, user: User, k: KeyEvent<'_>) -> Option<Chord> {
        let m = k.mods;
        if m.alt_graph || (m.ctrl && m.alt) || self.composition(user).is_some() {
            return None;
        }
        #[cfg(feature = "code-editor")]
        if self.composes_in_code(user) {
            return None;
        }
        let key = Key::event(k)?;
        let editing = self.editing(user).is_some() || self.focused(user).is_some_and(|n| self.types_into(n));
        if editing || self.select_takes_text(user) {
            match key {
                Key::Character('a' | 'c' | 'x' | 'v' | 'z' | 'y') if m.shortcut() => return None,
                Key::Character(_) if !m.shortcut() => return None,
                Key::Delete | Key::Backspace | Key::Insert | Key::Enter => return None,
                _ => {}
            }
        }
        if matches!(key, Key::Character(_)) && !m.shortcut() && self.focused(user).is_some_and(|n| self.app_keys(n)) {
            return None; // menu type-ahead
        }
        if matches!(key, Key::Character('c' | 'x') | Key::Insert) && m.shortcut() && self.has_page_selection(user) {
            return None;
        }
        Some(Chord::new(key, m))
    }

    pub(in crate::document) fn command_input(&mut self, user: User, input: &Input<'_>) -> bool {
        let Some(reg) = &self.input.commands else { return false };
        let (index, source) = match *input {
            Input::Key(k) if k.down => {
                let Some(key) = self.command_key(user, k) else {
                    return false;
                };
                let Some(&i) = reg.keys.get(&key) else { return false };
                // If the host opens a field in response to a plain key, the following
                // text belongs to the command. Use the same guard as an accesskey.
                if matches!(key.0, Key::Character(_)) && !k.mods.shortcut() {
                    self.users[user.index()].access_key_down = true;
                }
                if k.repeat && !reg.entries[i].command.repeat {
                    return true;
                }
                (i, Source::Shortcut)
            }
            Input::Pad { button, down: true } => {
                let Some(&i) = reg.pads.get(&(button as u8)) else {
                    return false;
                };
                if self.editing(user).is_some() && matches!(button, PadButton::West | PadButton::North) {
                    return false;
                }
                (i, Source::Gamepad(button))
            }
            _ => return false,
        };
        // A disabled local handler still owns the binding. Don't accidentally send it to
        // the game underneath, another scope, an accesskey or the built-in navigation.
        self.queue_command(user, index, source, None);
        true
    }
}
