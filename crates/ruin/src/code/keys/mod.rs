//! Which keys do what in a code editor, as VS Code's `keybindings.json` says it.

use std::sync::OnceLock;

use super::Command;
use super::json::Json;
use crate::document::{KeyEvent, Modifiers, Platform};

mod usual;
mod when;

pub(crate) use when::Context;

/// The keys of a code editor: VS Code's own to begin with, which a `keybindings.json` of VS Code's can change.
///
/// ```
/// use ruin::code::Keymap;
/// use ruin::document::Platform;
///
/// let mut keys = Keymap::new(Platform::Linux);
/// let unknown = keys.add(
///     r#"[
///         // Ctrl+D copies the line, as in some other editors.
///         {"key": "ctrl+d", "command": "editor.action.copyLinesDownAction", "when": "editorTextFocus"},
///         {"key": "ctrl+p", "command": "workbench.action.quickOpen"}
///     ]"#,
/// )?;
/// assert_eq!(unknown, ["workbench.action.quickOpen"]);
/// # Ok::<(), String>(())
/// ```
#[derive(Clone, Debug)]
pub struct Keymap {
    /// A later one goes before those ahead of it.
    bindings: Vec<Binding>,
}

#[derive(Clone, Debug)]
struct Binding {
    /// The key, and the one that's pressed after it when it takes two.
    keys: (Chord, Option<Chord>),
    act: Act,
    /// VS Code's condition for it, which was read once without a fault. Empty is always.
    when: Box<str>,
}

/// What a key does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Act {
    Run(Command),
    Copy,
    Cut,
    Paste,
    /// Scrolls by so many lines, and the cursors stay.
    ScrollLines(i8),
    ScrollPages(i8),
    /// Tab moves the focus from now on, or indents again.
    TabMovesFocus,
    /// Shows what there's to say about the text at the cursor, or goes into the box that says it.
    ShowHover,
    HideHover,
    ScrollHover(Scroll),
    /// What it did before is taken away.
    Nothing,
}

/// How the box that says what something is scrolls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Scroll {
    Up,
    Down,
    Left,
    Right,
    PageUp,
    PageDown,
    Top,
    Bottom,
}

/// What [`Keymap::find`] found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Found {
    /// It does this.
    Act(Act),
    /// It's the first of two.
    First(Chord),
}

/// A key, by VS Code's name, with what's held down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Chord {
    key: &'static str,
    mods: Modifiers,
}

/// Keys with names: VS Code's, a browser's for what it types or does, and a browser's for where it is on a US keyboard.
const KEYS: &[(&str, &str, &str)] = &[
    ("left", "ArrowLeft", "ArrowLeft"),
    ("right", "ArrowRight", "ArrowRight"),
    ("up", "ArrowUp", "ArrowUp"),
    ("down", "ArrowDown", "ArrowDown"),
    ("pageup", "PageUp", "PageUp"),
    ("pagedown", "PageDown", "PageDown"),
    ("home", "Home", "Home"),
    ("end", "End", "End"),
    ("tab", "Tab", "Tab"),
    ("enter", "Enter", "Enter"),
    ("escape", "Escape", "Escape"),
    ("space", " ", "Space"),
    ("backspace", "Backspace", "Backspace"),
    ("delete", "Delete", "Delete"),
    ("insert", "Insert", "Insert"),
    ("`", "`", "Backquote"),
    ("-", "-", "Minus"),
    ("=", "=", "Equal"),
    ("[", "[", "BracketLeft"),
    ("]", "]", "BracketRight"),
    ("\\", "\\", "Backslash"),
    (";", ";", "Semicolon"),
    ("'", "'", "Quote"),
    (",", ",", "Comma"),
    (".", ".", "Period"),
    ("/", "/", "Slash"),
    ("0", "0", "Digit0"),
    ("1", "1", "Digit1"),
    ("2", "2", "Digit2"),
    ("3", "3", "Digit3"),
    ("4", "4", "Digit4"),
    ("5", "5", "Digit5"),
    ("6", "6", "Digit6"),
    ("7", "7", "Digit7"),
    ("8", "8", "Digit8"),
    ("9", "9", "Digit9"),
    ("a", "a", "KeyA"),
    ("b", "b", "KeyB"),
    ("c", "c", "KeyC"),
    ("d", "d", "KeyD"),
    ("e", "e", "KeyE"),
    ("f", "f", "KeyF"),
    ("g", "g", "KeyG"),
    ("h", "h", "KeyH"),
    ("i", "i", "KeyI"),
    ("j", "j", "KeyJ"),
    ("k", "k", "KeyK"),
    ("l", "l", "KeyL"),
    ("m", "m", "KeyM"),
    ("n", "n", "KeyN"),
    ("o", "o", "KeyO"),
    ("p", "p", "KeyP"),
    ("q", "q", "KeyQ"),
    ("r", "r", "KeyR"),
    ("s", "s", "KeyS"),
    ("t", "t", "KeyT"),
    ("u", "u", "KeyU"),
    ("v", "v", "KeyV"),
    ("w", "w", "KeyW"),
    ("x", "x", "KeyX"),
    ("y", "y", "KeyY"),
    ("z", "z", "KeyZ"),
    ("f1", "F1", "F1"),
    ("f2", "F2", "F2"),
    ("f3", "F3", "F3"),
    ("f4", "F4", "F4"),
    ("f5", "F5", "F5"),
    ("f6", "F6", "F6"),
    ("f7", "F7", "F7"),
    ("f8", "F8", "F8"),
    ("f9", "F9", "F9"),
    ("f10", "F10", "F10"),
    ("f11", "F11", "F11"),
    ("f12", "F12", "F12"),
    ("f13", "F13", "F13"),
    ("f14", "F14", "F14"),
    ("f15", "F15", "F15"),
    ("f16", "F16", "F16"),
    ("f17", "F17", "F17"),
    ("f18", "F18", "F18"),
    ("f19", "F19", "F19"),
];

impl Keymap {
    /// VS Code's keys on a system.
    pub fn new(platform: Platform) -> Keymap {
        Keymap::usual(platform).clone()
    }

    /// [`Keymap::new`], made once.
    pub(crate) fn usual(platform: Platform) -> &'static Keymap {
        static ALL: [OnceLock<Keymap>; 3] = [const { OnceLock::new() }; 3];
        let system = match platform {
            Platform::Windows => 0,
            Platform::MacOs | Platform::Ios => 2,
            _ => 1,
        };
        ALL[system].get_or_init(|| Keymap {
            bindings: usual::bindings(system),
        })
    }

    /// Adds the keys of a `keybindings.json`, which go before those there are, as the user's go before VS Code's own. Gives
    /// back the commands in it that Ruin doesn't have, whose keys do nothing here, or says what's wrong in the file.
    ///
    /// A command with a `-` ahead of it loses that key or, when there's none, all it has. A key with no command does
    /// nothing.
    pub fn add(&mut self, json: &str) -> Result<Vec<String>, String> {
        let mut unknown = Vec::new();
        let mut keys = self.clone();
        for entry in Json::read(json)?.list() {
            let chords = entry.text_of("key").map(read_keys).transpose()?;
            let name = entry.text_of("command").unwrap_or("");
            if let Some(name) = name.strip_prefix('-') {
                // Its condition is worded as in VS Code's own list, which isn't quite Ruin's: the key is enough.
                let act = act(name);
                keys.bindings
                    .retain(|b| Some(b.act) != act || chords.is_some_and(|c| c != b.keys));
                continue;
            }
            let chords = chords.ok_or("a binding has no `key`")?;
            let when = entry.text_of("when").unwrap_or("");
            when::check(when).map_err(|problem| format!("`{when}`: {problem}"))?;
            match act(name) {
                Some(act) => keys.bindings.push(Binding {
                    keys: chords,
                    act,
                    when: when.into(),
                }),
                None => unknown.push(name.to_owned()),
            }
        }
        *self = keys;
        Ok(unknown)
    }

    /// What a key does, after `first` when that was pressed before it.
    pub(crate) fn find(&self, first: Option<Chord>, key: &KeyEvent<'_>, context: &dyn Context) -> Option<Found> {
        chords(key).find_map(|chord| {
            let found = self.bindings.iter().rev().find(|b| {
                let same = match first {
                    Some(first) => b.keys == (first, Some(chord)),
                    None => b.keys.0 == chord,
                };
                same && when::holds(&b.when, context)
            })?;
            Some(match (first, found.keys.1) {
                (None, Some(_)) => Found::First(chord),
                _ => Found::Act(found.act),
            })
        })
    }
}

/// The chords that a key may be meant as, the likeliest first: by what it types, by where it is, and, for a sign that takes
/// Shift on this keyboard, by the sign alone.
fn chords(key: &KeyEvent<'_>) -> impl Iterator<Item = Chord> {
    let by_type = crate::document::command_letter(key.key, key.code)
        .and_then(|c| named(c.encode_utf8(&mut [0; 4])))
        .or_else(|| KEYS.iter().find(|k| k.1 == key.key).map(|k| k.0));
    let by_place = KEYS.iter().find(|k| k.2 == key.code).map(|k| k.0);
    let mods = key.mods;
    let sign = by_type.filter(|name| mods.shift && name.len() == 1 && !name.as_bytes()[0].is_ascii_alphabetic());
    // An input method has the key, or Alt Gr types with it.
    let typing = matches!(key.key, "Process" | "Compose" | "AllCandidates") || mods.alt_graph;
    [
        by_type.map(|key| Chord { key, mods }),
        by_place
            .filter(|_| by_type.is_none_or(|name| name.len() == 1 && !name.as_bytes()[0].is_ascii_alphabetic()))
            .map(|key| Chord { key, mods }),
        sign.map(|key| Chord {
            key,
            mods: mods.with_shift(false),
        }),
    ]
    .into_iter()
    .flatten()
    .filter(move |_| !typing)
}

fn named(name: &str) -> Option<&'static str> {
    KEYS.iter().find(|k| k.0 == name).map(|k| k.0)
}

/// Reads `ctrl+k ctrl+c`.
fn read_keys(text: &str) -> Result<(Chord, Option<Chord>), String> {
    let mut all = text.split_whitespace().map(read_chord);
    let first = all.next().ok_or("a binding's `key` is empty")??;
    let second = all.next().transpose()?;
    if all.next().is_some() {
        return Err(format!("`{text}` takes more than two keys"));
    }
    Ok((first, second))
}

fn read_chord(text: &str) -> Result<Chord, String> {
    let text = text.to_ascii_lowercase();
    let mut rest = text.as_str();
    let mut mods = Modifiers::NONE;
    while let Some((name, more)) = rest.split_once('+') {
        mods = match name {
            "ctrl" => mods.with_ctrl(true),
            "shift" => mods.with_shift(true),
            "alt" | "option" => mods.with_alt(true),
            "cmd" | "meta" | "win" => mods.with_meta(true),
            _ => return Err(format!("`{name}` in `{text}` is no key to hold down")),
        };
        rest = more;
    }
    // A key by where it is, as in `[KeyA]`.
    let place = rest.strip_prefix('[').and_then(|r| r.strip_suffix(']'));
    let key = match place.filter(|p| !p.is_empty()) {
        Some(place) => KEYS.iter().find(|k| k.2.eq_ignore_ascii_case(place)).map(|k| k.0),
        None => named(rest),
    };
    let key = key.ok_or_else(|| format!("`{rest}` is no key that Ruin knows"))?;
    Ok(Chord { key, mods })
}

/// What a command does, by VS Code's name for it.
fn act(name: &str) -> Option<Act> {
    Some(match name {
        "" | "noop" => Act::Nothing,
        "editor.action.clipboardCopyAction" => Act::Copy,
        "editor.action.clipboardCutAction" => Act::Cut,
        "editor.action.clipboardPasteAction" => Act::Paste,
        "scrollLineUp" => Act::ScrollLines(-1),
        "scrollLineDown" => Act::ScrollLines(1),
        "scrollPageUp" => Act::ScrollPages(-1),
        "scrollPageDown" => Act::ScrollPages(1),
        "editor.action.toggleTabFocusMode" => Act::TabMovesFocus,
        "editor.action.showHover" => Act::ShowHover,
        "editor.action.hideHover" => Act::HideHover,
        "editor.action.scrollUpHover" => Act::ScrollHover(Scroll::Up),
        "editor.action.scrollDownHover" => Act::ScrollHover(Scroll::Down),
        "editor.action.scrollLeftHover" => Act::ScrollHover(Scroll::Left),
        "editor.action.scrollRightHover" => Act::ScrollHover(Scroll::Right),
        "editor.action.pageUpHover" => Act::ScrollHover(Scroll::PageUp),
        "editor.action.pageDownHover" => Act::ScrollHover(Scroll::PageDown),
        "editor.action.goToTopHover" => Act::ScrollHover(Scroll::Top),
        "editor.action.goToBottomHover" => Act::ScrollHover(Scroll::Bottom),
        name => Act::Run(Command::named(name)?),
    })
}

#[cfg(test)]
mod tests;
