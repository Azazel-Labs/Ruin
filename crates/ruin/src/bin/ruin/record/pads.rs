//! Gamepads in a recording: `pad` presses a button, and `spell` types on a player's own on-screen keyboard as
//! they would with a d-pad, stepping the focus toward each key and pressing South on it.

use std::collections::VecDeque;

use ruin::{Document, NodeId, PadButton, User};

/// The button a script names: `south`, `a`, `up`...
pub(super) fn button(name: &str) -> Option<PadButton> {
    Some(match name.to_ascii_lowercase().as_str() {
        "south" | "a" | "cross" => PadButton::South,
        "east" | "b" | "circle" => PadButton::East,
        "west" | "x" | "square" => PadButton::West,
        "north" | "y" | "triangle" => PadButton::North,
        "lb" | "l1" => PadButton::LeftBumper,
        "rb" | "r1" => PadButton::RightBumper,
        "lt" | "l2" => PadButton::LeftTrigger,
        "rt" | "r2" => PadButton::RightTrigger,
        "select" | "back" | "view" => PadButton::Select,
        "start" | "menu" | "options" => PadButton::Start,
        "up" => PadButton::Up,
        "down" => PadButton::Down,
        "left" => PadButton::Left,
        "right" => PadButton::Right,
        "home" => PadButton::Home,
        _ => return None,
    })
}

/// An attribute of `node`'s.
fn attr<'a>(doc: &'a Document, node: NodeId, name: &str) -> Option<&'a str> {
    let name = doc.atoms().get(name)?;
    Some(doc.tree().element(node)?.attr(name)?.value.as_str())
}

/// `user`'s on-screen key named `name` (its `data-key`), when their keyboard has one.
fn key(doc: &Document, user: User, name: &str) -> Option<NodeId> {
    let tree = doc.tree();
    let number = user.number().to_string();
    let keyboard = tree
        .descendants(tree.root())
        .find(|&n| attr(doc, n, "data-user") == Some(&number) && attr(doc, n, "data-layout").is_some())?;
    tree.descendants(keyboard)
        .find(|&n| attr(doc, n, "data-key") == Some(name))
}

/// How many d-pad steps toward one key a spelling takes before it gives up on reaching it.
const MOST_STEPS: usize = 40;

/// Typing under way on a player's on-screen keyboard.
pub(super) struct Spell {
    /// The keys still to press, by `data-key`.
    keys: VecDeque<String>,
    /// The seconds a press takes, and when the next is due.
    pub(super) per: f64,
    pub(super) next_at: f64,
    steps: usize,
}

impl Spell {
    /// Spelling `text` on `user`'s keyboard, which is open: a space is the space key, and a capital with no key
    /// of its own is Shift and then its letter.
    pub(super) fn new(doc: &Document, user: User, text: &str, per: f64, at: f64) -> Result<Spell, String> {
        let mut keys = VecDeque::new();
        for c in text.chars() {
            let name = if c == ' ' { "space".to_string() } else { c.to_string() };
            if key(doc, user, &name).is_some() {
                keys.push_back(name);
                continue;
            }
            let lower: String = c.to_lowercase().collect();
            if lower != name && key(doc, user, &lower).is_some() {
                keys.push_back("shift".into());
                keys.push_back(lower);
                continue;
            }
            return Err(format!(
                "player {}'s on-screen keyboard has no key for `{c}`: open it first, on a field that wants it",
                user.number()
            ));
        }
        Ok(Spell {
            keys,
            per,
            next_at: at,
            steps: 0,
        })
    }

    /// The button to press next: South on the key wanted when the focus is on it, else the d-pad's way toward
    /// it. `None` once every key is pressed.
    pub(super) fn next(&mut self, doc: &Document, user: User) -> Result<Option<PadButton>, String> {
        let Some(name) = self.keys.front() else {
            return Ok(None);
        };
        let to = key(doc, user, name).ok_or_else(|| format!("player {}'s key `{name}` went", user.number()))?;
        let Some(from) = doc.focused(user) else {
            return Err(format!("player {} has no focus to spell with", user.number()));
        };
        if from == to {
            self.keys.pop_front();
            self.steps = 0;
            return Ok(Some(PadButton::South));
        }
        self.steps += 1;
        if self.steps > MOST_STEPS {
            return Err(format!(
                "player {}'s focus didn't reach the key `{name}` in {MOST_STEPS} steps",
                user.number()
            ));
        }
        let (Some(a), Some(b)) = (doc.drawn_rect(from), doc.drawn_rect(to)) else {
            return Err(format!("player {}'s key `{name}` isn't drawn", user.number()));
        };
        let dx = (b.x + b.w / 2.0) - (a.x + a.w / 2.0);
        let dy = (b.y + b.h / 2.0) - (a.y + a.h / 2.0);
        // Rows first, then along the row.
        Ok(Some(if dy.abs() > a.h.min(b.h) / 2.0 {
            if dy < 0.0 { PadButton::Up } else { PadButton::Down }
        } else if dx < 0.0 {
            PadButton::Left
        } else {
            PadButton::Right
        }))
    }

    /// About how long it takes: a few steps a key.
    pub(super) fn estimate(text: &str, per: f64) -> f64 {
        text.chars().count() as f64 * per * 4.0
    }
}
