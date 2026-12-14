//! Docking: panels in stacks of tabs, stacks in splits, a tab dropped on another stack's middle (to join it) or
//! edge (to split it), panels floated in windows of their own, and the layout saved as a line of text.
//!
//! A [`DockLayout`] is data the app owns, as it owns a split's fraction: `sprig-im`'s `Ui::dock` and the widget
//! toolkit's `dock` draw it and change it as the user drags tabs and splitters, and the app saves
//! its text (`layout.to_string()`) to open the same layout next time ([`str::parse`] reads it back).
//!
//! ```
//! use sprig_components::dock::{Dock, DockLayout, DropZone};
//!
//! let mut layout = DockLayout::new(Dock::h(0.25, Dock::stack(["Hierarchy"]), Dock::stack(["Scene", "Log"])));
//! // The log, dragged to the bottom edge of the scene, goes under it.
//! assert!(layout.dock("Log", "Scene", DropZone::Bottom));
//! assert_eq!(layout.to_string(), "h0.25([Hierarchy],v0.5([Scene],[Log]))");
//! assert_eq!(layout.to_string().parse::<DockLayout>(), Ok(layout));
//! ```

use std::fmt;
use std::str::FromStr;

mod drag;
pub use drag::{DockDrop, FLOAT_MIN, GHOST_OFFSET, StackAt, drop_target, float_at, show_drop, show_ghost};

/// One part of a [`DockLayout`]: a stack of panels behind tabs, or two parts split.
#[derive(Clone, Debug, PartialEq)]
pub enum Dock {
    /// Panels shown one at a time, chosen by a strip of tabs: `current` is the index of the one shown.
    Stack { panels: Vec<String>, current: usize },
    /// Two parts side by side, or one over the other when `vertical`: the first takes `fraction` (0 to 1) of the
    /// room, and the bar between them is dragged to change it.
    Split {
        vertical: bool,
        fraction: f32,
        first: Box<Dock>,
        second: Box<Dock>,
    },
}

impl Default for Dock {
    /// A stack with no panels.
    fn default() -> Self {
        Dock::Stack {
            panels: Vec::new(),
            current: 0,
        }
    }
}

impl Dock {
    /// A stack of `panels`, the first shown.
    pub fn stack<S: Into<String>>(panels: impl IntoIterator<Item = S>) -> Dock {
        Dock::Stack {
            panels: panels.into_iter().map(Into::into).collect(),
            current: 0,
        }
    }

    /// `first` on the left taking `fraction` of the width, `second` on the right.
    pub fn h(fraction: f32, first: Dock, second: Dock) -> Dock {
        Dock::split(false, fraction, first, second)
    }

    /// `first` on top taking `fraction` of the height, `second` under it.
    pub fn v(fraction: f32, first: Dock, second: Dock) -> Dock {
        Dock::split(true, fraction, first, second)
    }

    fn split(vertical: bool, fraction: f32, first: Dock, second: Dock) -> Dock {
        Dock::Split {
            vertical,
            fraction: fraction.clamp(0.0, 1.0),
            first: Box::new(first),
            second: Box::new(second),
        }
    }

    /// A stack with no panels in it.
    pub fn is_empty(&self) -> bool {
        matches!(self, Dock::Stack { panels, .. } if panels.is_empty())
    }

    /// The stack `panel` is in.
    fn stack_of(&mut self, panel: &str) -> Option<&mut Dock> {
        match self {
            Dock::Stack { panels, .. } => panels.iter().any(|p| p == panel).then_some(self),
            Dock::Split { first, second, .. } => first.stack_of(panel).or_else(|| second.stack_of(panel)),
        }
    }

    /// Takes `panel` out, and a split left with an empty side gives its place to the other side.
    fn remove(&mut self, panel: &str) -> bool {
        match self {
            Dock::Stack { panels, current } => {
                let Some(i) = panels.iter().position(|p| p == panel) else {
                    return false;
                };
                panels.remove(i);
                if i < *current || *current >= panels.len() {
                    *current = current.saturating_sub(1);
                }
                true
            }
            Dock::Split { first, second, .. } => {
                let found = first.remove(panel) || second.remove(panel);
                let kept = if first.is_empty() {
                    Some(std::mem::take(&mut **second))
                } else if second.is_empty() {
                    Some(std::mem::take(&mut **first))
                } else {
                    None
                };
                if let Some(kept) = kept {
                    *self = kept;
                }
                found
            }
        }
    }

    fn panels_has(&self, panel: &str) -> bool {
        match self {
            Dock::Stack { panels, .. } => panels.iter().any(|p| p == panel),
            Dock::Split { first, second, .. } => first.panels_has(panel) || second.panels_has(panel),
        }
    }

    fn panels<'a>(&'a self, out: &mut Vec<&'a str>) {
        match self {
            Dock::Stack { panels, .. } => out.extend(panels.iter().map(String::as_str)),
            Dock::Split { first, second, .. } => {
                first.panels(out);
                second.panels(out);
            }
        }
    }
}

/// Where on a stack a dragged tab is let go: its middle, to join the stack as a tab, or an edge, to split the
/// stack and go on that side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DropZone {
    Center,
    Left,
    Right,
    Top,
    Bottom,
}

impl DropZone {
    /// The zone a drop at `(across, down)`, fractions (0 to 1) of a stack's width and height, falls in: the
    /// nearest edge within a quarter of it, else the middle.
    pub fn at(across: f32, down: f32) -> DropZone {
        let edges = [
            (across, DropZone::Left),
            (1.0 - across, DropZone::Right),
            (down, DropZone::Top),
            (1.0 - down, DropZone::Bottom),
        ];
        let (near, zone) =
            edges.into_iter().fold(
                (f32::INFINITY, DropZone::Center),
                |best, e| {
                    if e.0 < best.0 { e } else { best }
                },
            );
        if near < 0.25 { zone } else { DropZone::Center }
    }

    /// The class the theme draws the zone's hint with, on a stack's `sp-dock-hint`.
    pub fn class(self) -> &'static str {
        match self {
            DropZone::Center => "center",
            DropZone::Left => "left",
            DropZone::Right => "right",
            DropZone::Top => "top",
            DropZone::Bottom => "bottom",
        }
    }

    /// Every zone, for turning their classes off.
    pub const ALL: [DropZone; 5] = [
        DropZone::Center,
        DropZone::Left,
        DropZone::Right,
        DropZone::Top,
        DropZone::Bottom,
    ];
}

/// Panels floating in a window of their own, over the dock: its place and size, in pixels from the dock's top
/// left, and what's in it, docked as in the dock itself.
#[derive(Clone, Debug, PartialEq)]
pub struct Floating {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub dock: Dock,
}

/// Panels docked in stacks and splits, and floating in windows over them: what the user arranged, for the app to
/// keep and save.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct DockLayout {
    root: Dock,
    floating: Vec<Floating>,
}

impl DockLayout {
    /// A layout of `root`, with any panel named twice kept only where it's first.
    pub fn new(root: Dock) -> Self {
        let mut layout = DockLayout {
            root,
            floating: Vec::new(),
        };
        let names: Vec<String> = layout.panels().into_iter().map(str::to_owned).collect();
        for (i, name) in names.iter().enumerate() {
            if names[..i].contains(name) {
                layout.remove_later(name);
            }
        }
        layout
    }

    /// Takes out every copy of `name` after the first.
    fn remove_later(&mut self, name: &str) {
        fn later(d: &mut Dock, name: &str, seen: &mut bool) -> bool {
            match d {
                Dock::Stack { panels, current } => {
                    let mut i = 0;
                    let mut removed = false;
                    while i < panels.len() {
                        if panels[i] == name {
                            if *seen {
                                panels.remove(i);
                                if i < *current || *current >= panels.len() {
                                    *current = current.saturating_sub(1);
                                }
                                removed = true;
                                continue;
                            }
                            *seen = true;
                        }
                        i += 1;
                    }
                    removed
                }
                Dock::Split { first, second, .. } => {
                    let a = later(first, name, seen);
                    let b = later(second, name, seen);
                    let kept = if first.is_empty() {
                        Some(std::mem::take(&mut **second))
                    } else if second.is_empty() {
                        Some(std::mem::take(&mut **first))
                    } else {
                        None
                    };
                    if let Some(kept) = kept {
                        *d = kept;
                    }
                    a || b
                }
            }
        }
        let mut seen = false;
        later(&mut self.root, name, &mut seen);
        for f in &mut self.floating {
            later(&mut f.dock, name, &mut seen);
        }
        self.floating.retain(|f| !f.dock.is_empty());
    }

    /// The dock and the floating windows' docks, in the order their panels are counted.
    fn docks(&self) -> impl Iterator<Item = &Dock> {
        std::iter::once(&self.root).chain(self.floating.iter().map(|f| &f.dock))
    }

    /// The stack `panel` is in, docked or floating.
    fn stack_of(&mut self, panel: &str) -> Option<&mut Dock> {
        if self.root.panels_has(panel) {
            return self.root.stack_of(panel);
        }
        self.floating.iter_mut().find_map(|f| f.dock.stack_of(panel))
    }

    /// Takes `panel` out wherever it is; a floating window left empty goes.
    fn take_out(&mut self, panel: &str) -> bool {
        let found = self.root.remove(panel) || self.floating.iter_mut().any(|f| f.dock.remove(panel));
        self.floating.retain(|f| !f.dock.is_empty());
        found
    }

    /// The layout's root, to draw.
    pub fn root(&self) -> &Dock {
        &self.root
    }

    /// The layout's root, for a front end to store what the user changed (a split's fraction, a stack's tab).
    pub fn root_mut(&mut self) -> &mut Dock {
        &mut self.root
    }

    /// The floating windows, bottom to top.
    pub fn floating(&self) -> &[Floating] {
        &self.floating
    }

    /// The floating windows, for a front end to store where the user moved one, or what changed in it.
    pub fn floating_mut(&mut self) -> &mut [Floating] {
        &mut self.floating
    }

    /// Every panel, left to right and top to bottom, the docked ones and then each floating window's.
    pub fn panels(&self) -> Vec<&str> {
        let mut out = Vec::new();
        for d in self.docks() {
            d.panels(&mut out);
        }
        out
    }

    /// The `n`th panel, counted as [`DockLayout::panels`] lists them.
    pub fn panel(&self, n: usize) -> Option<&str> {
        fn nth<'a>(d: &'a Dock, n: &mut usize) -> Option<&'a str> {
            match d {
                Dock::Stack { panels, .. } => {
                    let found = panels.get(*n).map(String::as_str);
                    *n = n.saturating_sub(panels.len());
                    found
                }
                Dock::Split { first, second, .. } => nth(first, n).or_else(|| nth(second, n)),
            }
        }
        let mut n = n;
        self.docks().find_map(|d| nth(d, &mut n))
    }

    /// Whether `panel` is docked or floating anywhere.
    pub fn contains(&self, panel: &str) -> bool {
        self.docks().any(|d| d.panels_has(panel))
    }

    /// Shows `panel` in its stack; false if it isn't in the layout.
    pub fn select(&mut self, panel: &str) -> bool {
        match self.stack_of(panel) {
            Some(Dock::Stack { panels, current }) => {
                *current = panels.iter().position(|p| p == panel).expect("the stack holds it");
                true
            }
            _ => false,
        }
    }

    /// Closes `panel`: a stack left empty goes, and its split or floating window with it. False if it isn't in
    /// the layout.
    pub fn remove(&mut self, panel: &str) -> bool {
        self.take_out(panel)
    }

    /// Floats `panel` in a window of its own, `w` by `h` pixels (at least [`FLOAT_MIN`]) with its top left `x`, `y`
    /// from the dock's, on top of the others. A panel that's docked or floating elsewhere moves; one that isn't is
    /// added.
    pub fn float(&mut self, panel: &str, x: f32, y: f32, w: f32, h: f32) {
        self.take_out(panel);
        self.floating.push(Floating {
            x,
            y,
            w: w.max(FLOAT_MIN.0),
            h: h.max(FLOAT_MIN.1),
            dock: Dock::stack([panel]),
        });
    }

    /// Puts floating window `i` on top of the others: false if it's on top already or isn't there.
    pub fn raise(&mut self, i: usize) -> bool {
        if i + 1 >= self.floating.len() {
            return false;
        }
        let f = self.floating.remove(i);
        self.floating.push(f);
        true
    }

    /// Docks `panel` into the dock when nothing is docked there (every panel floating or closed): false, changing
    /// nothing, when something is.
    pub fn dock_alone(&mut self, panel: &str) -> bool {
        if !self.root.is_empty() {
            return false;
        }
        self.take_out(panel);
        self.root = Dock::stack([panel]);
        true
    }

    /// Docks `panel` by the stack `beside` is in, where `zone` says: as its tab (shown), or splitting it, on that
    /// side, half and half. A panel that's docked or floating elsewhere moves; one that isn't is added. False,
    /// changing nothing, when `beside` isn't in the layout or is `panel`.
    pub fn dock(&mut self, panel: &str, beside: &str, zone: DropZone) -> bool {
        if panel == beside || !self.contains(beside) {
            return false;
        }
        self.take_out(panel);
        let stack = self.stack_of(beside).expect("what it docks beside stays");
        if zone == DropZone::Center {
            if let Dock::Stack { panels, current } = stack {
                panels.push(panel.to_owned());
                *current = panels.len() - 1;
            }
            return true;
        }
        let new = Dock::stack([panel]);
        let old = std::mem::take(stack);
        let vertical = matches!(zone, DropZone::Top | DropZone::Bottom);
        let (first, second) = if matches!(zone, DropZone::Left | DropZone::Top) {
            (new, old)
        } else {
            (old, new)
        };
        *stack = Dock::split(vertical, 0.5, first, second);
        true
    }

    /// Puts `panel` among the tabs of the stack `beside` is in, at `index` (counted without `panel`), shown: a tab
    /// dragged along its own strip, or onto another stack's. A panel that's docked elsewhere moves; one that isn't
    /// is added. False, changing nothing, when `beside` isn't docked, or is `panel` alone in its stack, or `panel`
    /// is already there.
    pub fn dock_at(&mut self, panel: &str, beside: &str, index: usize) -> bool {
        let anchor = match self.stack_of(beside) {
            Some(Dock::Stack { panels, .. }) => match panels.iter().find(|p| *p != panel) {
                Some(a) => a.clone(),
                None => return false,
            },
            _ => return false,
        };
        // Already there: nothing moves, and it's shown.
        if let Some(Dock::Stack { panels, .. }) = self.stack_of(panel)
            && panels.contains(&anchor)
        {
            let from = panels.iter().position(|p| p == panel).expect("its stack holds it");
            if index.min(panels.len() - 1) == from {
                self.select(panel);
                return false;
            }
        }
        self.take_out(panel);
        if let Some(Dock::Stack { panels, current }) = self.stack_of(&anchor) {
            let at = index.min(panels.len());
            panels.insert(at, panel.to_owned());
            *current = at;
        }
        true
    }

    /// Adds `panel` to the first stack (the top left), shown, if it isn't docked yet.
    pub fn add(&mut self, panel: &str) {
        if self.contains(panel) {
            return;
        }
        let mut d = &mut self.root;
        while let Dock::Split { first, .. } = d {
            d = first;
        }
        if let Dock::Stack { panels, current } = d {
            panels.push(panel.to_owned());
            *current = panels.len() - 1;
        }
    }
}

/// The layout as a line of text: a stack is its panels in brackets, the shown one marked with `*`
/// (`[Log|*Stats]`); a split is `h` (side by side) or `v`, the first part's fraction, and its two parts
/// (`h0.25([Hierarchy],[Scene])`). A floating window follows the dock after a `;`: `f`, its place and size, and
/// what's in it (`;f40,30,320,240[Log]`). In names, `\` escapes `[`, `]`, `|`, `*` and itself.
impl fmt::Display for DockLayout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fn write(d: &Dock, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match d {
                Dock::Stack { panels, current } => {
                    f.write_str("[")?;
                    for (i, p) in panels.iter().enumerate() {
                        if i > 0 {
                            f.write_str("|")?;
                        }
                        if i == *current && i > 0 {
                            f.write_str("*")?;
                        }
                        for c in p.chars() {
                            if matches!(c, '[' | ']' | '|' | '*' | '\\') {
                                f.write_str("\\")?;
                            }
                            write!(f, "{c}")?;
                        }
                    }
                    f.write_str("]")
                }
                Dock::Split {
                    vertical,
                    fraction,
                    first,
                    second,
                } => {
                    write!(f, "{}{}(", if *vertical { 'v' } else { 'h' }, fraction)?;
                    write(first, f)?;
                    f.write_str(",")?;
                    write(second, f)?;
                    f.write_str(")")
                }
            }
        }
        write(&self.root, f)?;
        for w in &self.floating {
            write!(f, ";f{},{},{},{}", w.x, w.y, w.w, w.h)?;
            write(&w.dock, f)?;
        }
        Ok(())
    }
}

/// Why a saved layout couldn't be read: what was wrong, and the byte it was found at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DockParseError {
    pub at: usize,
    pub what: &'static str,
}

impl fmt::Display for DockParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at byte {}", self.what, self.at)
    }
}

impl std::error::Error for DockParseError {}

impl FromStr for DockLayout {
    type Err = DockParseError;

    /// Reads a layout written by [`DockLayout`]'s `Display`. A panel named twice is an error.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut p = Parser { s: s.trim(), at: 0 };
        let root = p.dock(0)?;
        let mut floating = Vec::new();
        while p.peek() == Some(';') {
            p.at += 1;
            if p.peek() != Some('f') {
                return Err(p.error("expected `f` (a floating window)"));
            }
            p.at += 1;
            let x = p.number()?;
            p.eat(',')?;
            let y = p.number()?;
            p.eat(',')?;
            let w = p.number()?;
            p.eat(',')?;
            let h = p.number()?;
            let dock = p.dock(0)?;
            if dock.is_empty() {
                return Err(p.error("a floating window needs a panel"));
            }
            floating.push(Floating {
                x,
                y,
                w: w.max(FLOAT_MIN.0),
                h: h.max(FLOAT_MIN.1),
                dock,
            });
        }
        if p.at < p.s.len() {
            return Err(p.error("more after the layout"));
        }
        let layout = DockLayout { root, floating };
        let names = layout.panels();
        if names.iter().enumerate().any(|(i, n)| names[..i].contains(n)) {
            return Err(DockParseError {
                at: 0,
                what: "a panel is docked twice",
            });
        }
        Ok(layout)
    }
}

struct Parser<'a> {
    s: &'a str,
    at: usize,
}

/// How deep splits may nest in a saved layout.
const MAX_DEPTH: usize = 64;

impl Parser<'_> {
    fn error(&self, what: &'static str) -> DockParseError {
        DockParseError { at: self.at, what }
    }

    fn peek(&self) -> Option<char> {
        self.s[self.at..].chars().next()
    }

    fn eat(&mut self, c: char) -> Result<(), DockParseError> {
        if self.peek() == Some(c) {
            self.at += c.len_utf8();
            Ok(())
        } else {
            Err(self.error(match c {
                '(' => "expected `(`",
                ')' => "expected `)`",
                ',' => "expected `,`",
                _ => "expected `]`",
            }))
        }
    }

    /// A floating window's place or size: a finite number, maybe negative.
    fn number(&mut self) -> Result<f32, DockParseError> {
        let len = self.s[self.at..]
            .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
            .unwrap_or(self.s.len() - self.at);
        let n: f32 = self.s[self.at..self.at + len]
            .parse()
            .map_err(|_| self.error("expected a number"))?;
        if !n.is_finite() {
            return Err(self.error("expected a number"));
        }
        self.at += len;
        Ok(n)
    }

    fn dock(&mut self, depth: usize) -> Result<Dock, DockParseError> {
        if depth > MAX_DEPTH {
            return Err(self.error("splits nested too deep"));
        }
        match self.peek() {
            Some('[') => self.stack(),
            Some(c @ ('h' | 'v')) => {
                self.at += 1;
                let len = self.s[self.at..]
                    .find(|c: char| !(c.is_ascii_digit() || c == '.'))
                    .unwrap_or(self.s.len() - self.at);
                let fraction: f32 = self.s[self.at..self.at + len]
                    .parse()
                    .map_err(|_| self.error("expected a split's fraction"))?;
                if !(0.0..=1.0).contains(&fraction) {
                    return Err(self.error("a split's fraction is from 0 to 1"));
                }
                self.at += len;
                self.eat('(')?;
                let first = self.dock(depth + 1)?;
                self.eat(',')?;
                let second = self.dock(depth + 1)?;
                self.eat(')')?;
                Ok(Dock::split(c == 'v', fraction, first, second))
            }
            _ => Err(self.error("expected `[` (a stack), `h` or `v` (a split)")),
        }
    }

    fn stack(&mut self) -> Result<Dock, DockParseError> {
        self.eat('[')?;
        let (mut panels, mut current) = (Vec::new(), 0);
        if self.peek() == Some(']') {
            self.at += 1;
            return Ok(Dock::Stack { panels, current });
        }
        loop {
            if self.peek() == Some('*') {
                self.at += 1;
                current = panels.len();
            }
            let mut name = String::new();
            loop {
                match self.peek() {
                    None => return Err(self.error("expected `]`")),
                    Some('\\') => {
                        self.at += 1;
                        let c = self
                            .peek()
                            .ok_or_else(|| self.error("expected a character after `\\`"))?;
                        name.push(c);
                        self.at += c.len_utf8();
                    }
                    Some('|' | ']') => break,
                    Some(c) => {
                        name.push(c);
                        self.at += c.len_utf8();
                    }
                }
            }
            if name.is_empty() {
                return Err(self.error("a panel needs a name"));
            }
            panels.push(name);
            if self.peek() == Some('|') {
                self.at += 1;
            } else {
                self.eat(']')?;
                return Ok(Dock::Stack { panels, current });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn editor() -> DockLayout {
        DockLayout::new(Dock::h(
            0.25,
            Dock::stack(["Hierarchy"]),
            Dock::v(0.7, Dock::stack(["Scene", "Game"]), Dock::stack(["Log", "Stats"])),
        ))
    }

    #[test]
    fn a_tab_joins_a_stack_or_splits_it_on_the_side_it_is_dropped() {
        let mut l = editor();
        assert!(l.dock("Stats", "Hierarchy", DropZone::Center));
        assert_eq!(l.to_string(), "h0.25([Hierarchy|*Stats],v0.7([Scene|Game],[Log]))");
        assert!(l.dock("Game", "Hierarchy", DropZone::Bottom));
        assert_eq!(
            l.to_string(),
            "h0.25(v0.5([Hierarchy|*Stats],[Game]),v0.7([Scene],[Log]))"
        );
        assert!(l.dock("Hierarchy", "Scene", DropZone::Left));
        assert_eq!(
            l.to_string(),
            "h0.25(v0.5([Stats],[Game]),v0.7(h0.5([Hierarchy],[Scene]),[Log]))"
        );
        // A stack's last panel moved away takes its split with it.
        assert!(l.dock("Log", "Hierarchy", DropZone::Top));
        assert_eq!(
            l.to_string(),
            "h0.25(v0.5([Stats],[Game]),h0.5(v0.5([Log],[Hierarchy]),[Scene]))"
        );
    }

    #[test]
    fn a_tab_splits_its_own_stack() {
        let mut l = editor();
        assert!(l.dock("Game", "Scene", DropZone::Right));
        assert_eq!(
            l.to_string(),
            "h0.25([Hierarchy],v0.7(h0.5([Scene],[Game]),[Log|Stats]))"
        );
        // Dropped on its own stack's middle, it stays where it is, shown.
        let mut l = editor();
        assert!(l.dock("Game", "Scene", DropZone::Center));
        assert_eq!(l.to_string(), "h0.25([Hierarchy],v0.7([Scene|*Game],[Log|Stats]))");
    }

    #[test]
    fn a_tab_moves_along_its_strip_or_into_another_at_a_place() {
        let mut l: DockLayout = "h0.5([a|b|c],[d|e])".parse().unwrap();
        assert!(l.dock_at("a", "b", 2));
        assert_eq!(l.to_string(), "h0.5([b|c|*a],[d|e])");
        assert!(l.dock_at("a", "a", 0));
        assert_eq!(l.to_string(), "h0.5([a|b|c],[d|e])");
        // Where it is already, nothing moves.
        assert!(!l.dock_at("b", "a", 1));
        assert!(l.dock_at("b", "c", 7));
        assert_eq!(l.to_string(), "h0.5([a|c|*b],[d|e])");
        let mut l: DockLayout = "h0.5([a|b],[d|e])".parse().unwrap();
        assert!(l.dock_at("a", "e", 1));
        assert_eq!(l.to_string(), "h0.5([b],[d|*a|e])");
        // The last of a stack moved into another takes its split with it.
        assert!(l.dock_at("b", "d", 0));
        assert_eq!(l.to_string(), "[b|d|a|e]");
        assert!(!l.dock_at("b", "x", 0));
        let mut alone: DockLayout = "[a]".parse().unwrap();
        assert!(!alone.dock_at("a", "a", 0));
    }

    #[test]
    fn what_cannot_dock_changes_nothing() {
        let mut l = editor();
        assert!(!l.dock("Scene", "Scene", DropZone::Left));
        assert!(!l.dock("Scene", "Inspector", DropZone::Left));
        assert_eq!(l, editor());
        // A panel that isn't docked is added.
        assert!(l.dock("Inspector", "Hierarchy", DropZone::Bottom));
        assert!(l.contains("Inspector"));
    }

    #[test]
    fn closing_and_choosing_panels() {
        let mut l = editor();
        assert!(l.select("Stats"));
        assert!(l.remove("Scene"));
        assert!(l.remove("Game"));
        assert_eq!(l.to_string(), "h0.25([Hierarchy],[Log|*Stats])");
        assert!(l.remove("Stats"));
        assert!(l.remove("Log"));
        assert!(l.remove("Hierarchy"));
        assert!(!l.remove("Hierarchy"));
        assert_eq!(l.to_string(), "[]");
        l.add("Scene");
        l.add("Scene");
        assert_eq!(l.panels(), ["Scene"]);
    }

    #[test]
    fn a_saved_layout_reads_back_and_bad_ones_are_errors() {
        let mut l = editor();
        l.select("Game");
        l.dock("we[i]rd|*\\", "Log", DropZone::Right);
        let saved = l.to_string();
        assert_eq!(saved.parse(), Ok(l));
        for (bad, at) in [
            ("", "expected `[` (a stack), `h` or `v` (a split)"),
            ("[a|]", "a panel needs a name"),
            ("[a", "expected `]`"),
            ("h2([a],[b])", "a split's fraction is from 0 to 1"),
            ("h0.5([a][b])", "expected `,`"),
            ("h0.5([a],[a])", "a panel is docked twice"),
            ("[a]x", "more after the layout"),
        ] {
            assert_eq!(bad.parse::<DockLayout>().unwrap_err().what, at, "{bad}");
        }
        let deep = "h0.5(".repeat(100);
        assert_eq!(deep.parse::<DockLayout>().unwrap_err().what, "splits nested too deep");
    }

    #[test]
    fn a_drop_near_an_edge_goes_beside_and_the_middle_joins() {
        assert_eq!(DropZone::at(0.5, 0.5), DropZone::Center);
        assert_eq!(DropZone::at(0.1, 0.5), DropZone::Left);
        assert_eq!(DropZone::at(0.9, 0.2), DropZone::Right);
        assert_eq!(DropZone::at(0.5, 0.05), DropZone::Top);
        assert_eq!(DropZone::at(0.4, 0.8), DropZone::Bottom);
    }

    #[test]
    fn panels_float_in_windows_of_their_own_and_dock_back() {
        let mut l = editor();
        l.float("Log", 40.0, 30.0, 320.0, 240.0);
        assert_eq!(
            l.to_string(),
            "h0.25([Hierarchy],v0.7([Scene|Game],[Stats]));f40,30,320,240[Log]"
        );
        // Floated panels are counted after the docked ones.
        assert_eq!(l.panels(), ["Hierarchy", "Scene", "Game", "Stats", "Log"]);
        assert_eq!(l.panel(4), Some("Log"));
        // A panel docks into a floating window as into a stack in the dock.
        assert!(l.dock("Stats", "Log", DropZone::Center));
        assert_eq!(
            l.to_string(),
            "h0.25([Hierarchy],[Scene|Game]);f40,30,320,240[Log|*Stats]"
        );
        l.float("Hierarchy", -20.0, 5.5, 10.0, 10.0);
        assert_eq!(l.floating()[1].w, FLOAT_MIN.0);
        assert!(l.raise(0));
        assert!(!l.raise(1));
        assert_eq!(
            l.floating()[1].dock,
            Dock::Stack {
                panels: vec!["Log".into(), "Stats".into()],
                current: 1
            }
        );
        let saved = l.to_string();
        assert_eq!(saved.parse(), Ok(l.clone()));
        // Docked back, a floating window left empty goes.
        assert!(l.dock("Hierarchy", "Scene", DropZone::Left));
        assert!(l.dock_at("Log", "Scene", 0));
        assert!(l.dock_at("Stats", "Scene", 9));
        assert_eq!(l.to_string(), "h0.5([Hierarchy],[Log|Scene|Game|*Stats])");
        assert!(l.floating().is_empty());
    }

    #[test]
    fn with_every_panel_floating_one_docks_alone() {
        let mut l: DockLayout = "[a|b]".parse().unwrap();
        assert!(!l.dock_alone("b"));
        l.float("a", 0.0, 0.0, 200.0, 200.0);
        l.float("b", 10.0, 0.0, 200.0, 200.0);
        assert_eq!(l.to_string(), "[];f0,0,200,200[a];f10,0,200,200[b]");
        assert!(l.dock_alone("b"));
        assert_eq!(l.to_string(), "[b];f0,0,200,200[a]");
        assert!(l.remove("a"));
        assert_eq!(l.to_string(), "[b]");
        for (bad, at) in [
            ("[a];g1,2,3,4[b]", "expected `f` (a floating window)"),
            ("[a];f1,2,3[b]", "expected `,`"),
            ("[a];fx,2,3,4[b]", "expected a number"),
            ("[a];f1,2,300,400[]", "a floating window needs a panel"),
            ("[a];f1,2,300,400[a]", "a panel is docked twice"),
        ] {
            assert_eq!(bad.parse::<DockLayout>().unwrap_err().what, at, "{bad}");
        }
    }

    #[test]
    fn a_panel_named_twice_is_kept_where_it_is_first() {
        let l = DockLayout::new(Dock::h(0.5, Dock::stack(["a", "b"]), Dock::stack(["a"])));
        assert_eq!(l.to_string(), "[a|b]");
    }
}
