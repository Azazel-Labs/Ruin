//! An application action, shared by buttons, menus, palettes, keyboard and gamepad.
//!
//! Register once. A button bound to it takes the action's label, keys and current state.
//! Drain invocations in input order and update the model in the host. Ordinary activation
//! events are still available, so use just the command queue to perform the action.
//!
//! ```
//! use ruin::{Document, Input, KeyEvent, Modifiers, User};
//! use ruin::commands::{Command, Scope, Shortcut, State};
//!
//! let mut doc = Document::from_html("editor", "<button id=save></button>");
//! doc.register_command(Command::new("save", "Save").shortcut(Shortcut::primary("s"))).unwrap();
//! doc.bind_command(doc.element_by_id("save").unwrap(), "save").unwrap();
//!
//! let key = KeyEvent::down("s", "KeyS").with_mods(Modifiers::CTRL);
//! assert!(doc.input(User::FIRST, Input::Key(key)).taken);
//! let requests = doc.take_commands();
//! assert_eq!(&*requests[0].command, "save");
//! doc.set_command_state("save", Scope::Application, State::Disabled).unwrap();
//! assert!(!doc.invoke_command(User::FIRST, "save"));
//! ```

mod buttons;
mod shortcut;
#[cfg(test)]
mod tests;

use std::sync::Arc;

use crate::dom::USERS;
use crate::hash::FastMap;
use crate::{Change, Document, NodeId, PadButton, User};

pub use shortcut::Shortcut;

/// An action's default presentation and shortcuts. Register a clone in each document
/// that should dispatch it. The host owns its data and handles invocations.
#[derive(Clone, Debug)]
pub struct Command {
    id: Arc<str>,
    label: Arc<str>,
    shortcut: Option<Shortcut>,
    gamepad: Option<PadButton>,
    repeat: bool,
    state: State,
}

impl Command {
    /// A unique stable identifier and a display label (which may be localized).
    pub fn new(id: impl Into<Arc<str>>, label: impl Into<Arc<str>>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            shortcut: None,
            gamepad: None,
            repeat: false,
            state: State::Enabled,
        }
    }

    pub fn shortcut(mut self, shortcut: Shortcut) -> Self {
        self.shortcut = Some(shortcut);
        self
    }

    pub fn gamepad(mut self, button: PadButton) -> Self {
        self.gamepad = Some(button);
        self
    }

    /// Whether a held key invokes again on each auto-repeat. Off by default.
    pub fn repeat(mut self, repeat: bool) -> Self {
        self.repeat = repeat;
        self
    }

    /// Initial application state. A local action can start disabled until a target handles it.
    pub fn state(mut self, state: State) -> Self {
        self.state = state;
        self
    }
}

/// The first scope with a state wins, even when that state disables the command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Scope {
    /// The target first, then each ancestor, e.g. a component containing the focused cell.
    Node(NodeId),
    Document,
    Window,
    /// The fallback, installed by [`Document::register_command`].
    Application,
}

/// Whether the action can run and whether it has a checkmark. A disabled toggle keeps its mark.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Enabled,
    Disabled,
    Checked,
    Unchecked,
    DisabledChecked,
    DisabledUnchecked,
}

impl State {
    pub fn enabled(self) -> bool {
        matches!(self, Self::Enabled | Self::Checked | Self::Unchecked)
    }

    /// `None` for an ordinary action.
    pub fn checked(self) -> Option<bool> {
        match self {
            Self::Enabled | Self::Disabled => None,
            Self::Checked | Self::DisabledChecked => Some(true),
            Self::Unchecked | Self::DisabledUnchecked => Some(false),
        }
    }

    fn disabled(self) -> Self {
        match self.checked() {
            None => Self::Disabled,
            Some(true) => Self::DisabledChecked,
            Some(false) => Self::DisabledUnchecked,
        }
    }
}

/// How an invocation reached the host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// Any activation of this button, including a screen reader, Enter or a pointer.
    Button(NodeId),
    Shortcut,
    Gamepad(PadButton),
    /// [`Document::invoke_command`], e.g. from a command palette or native menu.
    Programmatic,
}

/// A request to run a command. The destination is fixed at dispatch, even if focus changes
/// before the host drains the queue. A target removed in the meantime may be stale.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Invocation {
    pub command: Arc<str>,
    pub user: User,
    pub source: Source,
    pub target: Option<NodeId>,
    pub scope: Scope,
}

/// The same resolved presentation a bound control gets, for custom UI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandView {
    pub command: Arc<str>,
    pub label: Arc<str>,
    pub shortcut: Option<Shortcut>,
    pub gamepad: Option<PadButton>,
    pub state: State,
    pub target: Option<NodeId>,
    pub scope: Scope,
}

/// A late or invalid binding leaves the previous definition in place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandError {
    EmptyId,
    EmptyLabel,
    Duplicate,
    Unknown,
    InvalidTarget,
    NotButton,
    InvalidShortcut,
    /// The command that already owns the shortcut or gamepad button.
    Conflict(Arc<str>),
}

impl std::fmt::Display for CommandError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::EmptyId => "a command needs an identifier",
            Self::EmptyLabel => "a command needs a label",
            Self::Duplicate => "that command is already registered",
            Self::Unknown => "no command has that identifier",
            Self::InvalidTarget => "command target is missing or is not an element",
            Self::NotButton => "bind the command to a button",
            Self::InvalidShortcut => "invalid or reserved command shortcut",
            Self::Conflict(id) => return write!(f, "shortcut already bound to {id}"),
        })
    }
}

impl std::error::Error for CommandError {}

#[derive(Debug)]
struct Entry {
    command: Command,
    overrides: FastMap<Scope, State>,
}

impl Entry {
    fn resolve(&self, doc: &Document, target: Option<NodeId>) -> (Scope, State) {
        if self.overrides.is_empty() {
            return (Scope::Application, self.command.state);
        }
        let mut node = target;
        while let Some(n) = node {
            let scope = Scope::Node(n);
            if let Some(&state) = self.overrides.get(&scope) {
                return (scope, state);
            }
            node = doc.tree.get(n).and_then(|n| n.parent());
        }
        for scope in [Scope::Document, Scope::Window] {
            if let Some(&state) = self.overrides.get(&scope) {
                return (scope, state);
            }
        }
        (Scope::Application, self.command.state)
    }

    fn view(&self, doc: &Document, target: Option<NodeId>) -> CommandView {
        let (scope, state) = self.resolve(doc, target);
        CommandView {
            command: self.command.id.clone(),
            label: self.command.label.clone(),
            shortcut: self.command.shortcut.clone(),
            gamepad: self.command.gamepad,
            state,
            target,
            scope,
        }
    }
}

#[derive(Debug, Default)]
pub(super) struct Registry {
    // In registration order for palette results. Entries never move relative to each other.
    entries: Vec<Entry>,
    ids: FastMap<Arc<str>, usize>,
    keys: FastMap<shortcut::Chord, usize>,
    pads: FastMap<u8, usize>,
    buttons: Vec<buttons::Binding>,
    previous: [Option<NodeId>; USERS as usize],
    pinned: [Option<NodeId>; USERS as usize],
    showing: Option<User>,
    pending: Vec<Invocation>,
}

impl Registry {
    pub(super) fn retain(&mut self, live: impl Fn(&NodeId) -> bool) {
        for e in &mut self.entries {
            e.overrides.retain(|s, _| !matches!(s, Scope::Node(n) if !live(n)));
        }
        self.buttons.retain(|b| live(&b.button));
        for target in self.previous.iter_mut().chain(&mut self.pinned) {
            if target.is_some_and(|n| !live(&n)) {
                *target = None;
            }
        }
    }

    fn index(&self, id: &str) -> Result<usize, CommandError> {
        self.ids.get(id).copied().ok_or(CommandError::Unknown)
    }

    fn target(&self, doc: &Document, user: User) -> Option<NodeId> {
        let u = user.index();
        self.pinned[u].or_else(|| {
            let node = doc.focused(user)?;
            self.previous[u].or(Some(node))
        })
    }
}

impl Document {
    /// Registers one definition. Duplicate identifiers and overlapping shortcuts fail atomically.
    pub fn register_command(&mut self, command: Command) -> Result<(), CommandError> {
        if command.id.trim().is_empty() {
            return Err(CommandError::EmptyId);
        }
        if command.label.trim().is_empty() {
            return Err(CommandError::EmptyLabel);
        }
        let reg = self.input.commands.get_or_insert_with(Box::default);
        if reg.ids.contains_key(&command.id) {
            return Err(CommandError::Duplicate);
        }
        let index = reg.entries.len();
        reg.install(index, command.shortcut.as_ref(), command.gamepad)?;
        reg.ids.insert(command.id.clone(), index);
        reg.entries.push(Entry {
            command,
            overrides: FastMap::default(),
        });
        Ok(())
    }

    fn command_index(&self, id: &str) -> Result<usize, CommandError> {
        self.input.commands.as_ref().ok_or(CommandError::Unknown)?.index(id)
    }

    /// Install or replace a handler's state. The scope on the invocation tells the host which
    /// handler to call. Bound controls are refreshed for the last user of [`Self::sync_commands`].
    pub fn set_command_state(&mut self, id: &str, scope: Scope, state: State) -> Change<CommandError> {
        let Some(reg) = self.input.commands.as_mut() else {
            return Change::Failed(CommandError::Unknown);
        };
        let Ok(index) = reg.index(id) else {
            return Change::Failed(CommandError::Unknown);
        };
        if let Scope::Node(n) = scope
            && self.tree.element(n).is_none()
        {
            return Change::Failed(CommandError::InvalidTarget);
        }
        let e = &mut reg.entries[index];
        if scope == Scope::Application {
            if !Change::<CommandError>::set(&mut e.command.state, state).changed() {
                return Change::Unchanged;
            }
        } else if e.overrides.insert(scope, state) == Some(state) {
            return Change::Unchanged;
        }
        self.refresh_command(index);
        Change::Changed
    }

    /// Remove a local state to delegate to the next scope. At application level, reset to Enabled.
    pub fn clear_command_state(&mut self, id: &str, scope: Scope) -> Change<CommandError> {
        if scope == Scope::Application {
            return self.set_command_state(id, scope, State::Enabled);
        }
        let Some(reg) = self.input.commands.as_mut() else {
            return Change::Failed(CommandError::Unknown);
        };
        let Ok(index) = reg.index(id) else {
            return Change::Failed(CommandError::Unknown);
        };
        if reg.entries[index].overrides.remove(&scope).is_none() {
            return Change::Unchanged;
        }
        self.refresh_command(index);
        Change::Changed
    }

    /// Keep targeting a selection while a menu or palette owns focus. `None` restores focus routing.
    pub fn set_command_target(&mut self, user: User, target: Option<NodeId>) -> Change<CommandError> {
        if target.is_some_and(|n| self.tree.element(n).is_none()) {
            return Change::Failed(CommandError::InvalidTarget);
        }
        let reg = self.input.commands.get_or_insert_with(Box::default);
        let change = Change::set(&mut reg.pinned[user.index()], target);
        if change.changed() {
            self.sync_commands(user);
        }
        change
    }

    /// Resolve an action for the same target a keyboard shortcut would reach.
    pub fn command_view(&self, user: User, id: &str) -> Option<CommandView> {
        let reg = self.input.commands.as_ref()?;
        let index = reg.index(id).ok()?;
        Some(reg.entries[index].view(self, reg.target(self, user)))
    }

    /// Case-insensitive substring search by label or identifier. All whitespace-separated
    /// terms must match, in any order. Empty search includes every action in registration order.
    pub fn command_palette(&self, user: User, query: &str) -> Vec<CommandView> {
        let Some(reg) = &self.input.commands else {
            return Vec::new();
        };
        let query = query.to_lowercase();
        let target = reg.target(self, user);
        reg.entries
            .iter()
            .filter(|e| {
                if query.trim().is_empty() {
                    return true;
                }
                let label = e.command.label.to_lowercase();
                let id = e.command.id.to_lowercase();
                query
                    .split_whitespace()
                    .all(|part| label.contains(part) || id.contains(part))
            })
            .map(|e| e.view(self, target))
            .collect()
    }

    /// Request an action, checking its current state even for stale palette results.
    /// Returns false for unknown or disabled actions.
    pub fn invoke_command(&mut self, user: User, id: &str) -> bool {
        let Ok(index) = self.command_index(id) else {
            return false;
        };
        self.queue_command(user, index, Source::Programmatic, None)
    }

    fn queue_command(&mut self, user: User, index: usize, source: Source, target: Option<NodeId>) -> bool {
        let Some(reg) = &self.input.commands else { return false };
        let target = target.or_else(|| reg.target(self, user));
        if target.is_some_and(|n| self.tree.element(n).is_none()) {
            return false;
        }
        let e = &reg.entries[index];
        let (scope, state) = e.resolve(self, target);
        if !state.enabled() {
            return false;
        }
        let command = e.command.id.clone();
        self.input.commands.as_mut().unwrap().pending.push(Invocation {
            command,
            user,
            source,
            target,
            scope,
        });
        true
    }

    /// Drain all sources once, in the order the document received them.
    pub fn take_commands(&mut self) -> Vec<Invocation> {
        self.input
            .commands
            .as_mut()
            .map_or_else(Vec::new, |reg| std::mem::take(&mut reg.pending))
    }
}
