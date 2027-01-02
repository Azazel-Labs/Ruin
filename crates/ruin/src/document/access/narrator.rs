//! What a screen reader would say of a page, in words: for a voice of the game's own where the platform's reader can't
//! read the page, or on a console, or for players who'd like it read out though they have no reader.
//!
//! A [`Narrator`] follows the page and gives lines of text to say. What speaks them is the host's: an engine's speech, the
//! system's, a console's, or recorded lines.

use std::sync::Arc;

use super::live::text_of;
use super::name::push_words;
use super::{
    AccessNode, AccessRevision, AccessStates, AccessText, AccessTree, Announcer, Live, Role, TablePlace, Toggled,
};
use crate::Change;
use crate::document::{Document, User};
use crate::dom::NodeId;
use crate::hash::FastSet;

#[cfg(test)]
mod tests;
mod words;

/// A line for a voice to say, from [`Narrator::update`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spoken {
    /// What to say, in words alone: "Music, slider, 70".
    pub text: String,
    /// Whether it cuts off what's being said, as the player has moved on. Otherwise it waits for that to end.
    pub interrupts: bool,
    /// The language the page says it's in, a tag such as `pt-BR`, to pick a voice by. `None` when it doesn't say.
    pub language: Option<Arc<str>>,
    /// What it's about: the element or the text.
    pub node: NodeId,
}

/// Follows one user through a page, and says what a screen reader would: what the focus comes to, what the user
/// changes, the letters they type, and what the page announces (`aria-live`, `role="status"` and `alert`).
///
/// Call [`Narrator::update`] after each [`Document::update`], and hand each line to whatever speaks. There's one to a
/// user, so players at a split screen can each have a voice.
///
/// ```
/// use ruin::{Document, FocusFrom, Narrator, Toward, User, Viewport};
///
/// let size = Viewport { width: 400.0, height: 300.0, auto_height: false };
/// let mut doc = Document::from_html("page.html", r#"
///     <title>Settings</title>
///     <fieldset><legend>Sound</legend><input type="range" aria-label="Music" value="70"></fieldset>"#);
/// doc.update(size);
/// let mut narrator = Narrator::default();
/// assert_eq!(narrator.update(&doc, User::FIRST)[0].text, "Settings");
///
/// doc.focus_next(User::FIRST, Toward::Next);
/// doc.update(size);
/// assert_eq!(narrator.update(&doc, User::FIRST)[0].text, "Sound, group, Music, slider, 70");
/// ```
///
/// Its own words ("slider", "checked") are English until [`Narrator::set_word`] gives others.
#[derive(Debug, Default)]
pub struct Narrator {
    seen: Option<(AccessTree, AccessRevision)>,
    announcer: Announcer,
    /// What the user was last told they're on.
    at: Option<NodeId>,
    /// What the pointer was last on.
    pointed: Option<NodeId>,
    pointer: bool,
    words: words::Words,
    said: Vec<Spoken>,
}

impl Narrator {
    /// Takes in the page as `doc`'s last update left it, and gives what there is to say since the last call, in order. The
    /// first time that's the page's title and what has the focus, and so it is when `doc` is another page.
    ///
    /// When nothing changed it costs next to nothing, so it can be called each frame.
    pub fn update(&mut self, doc: &Document, user: User) -> &[Spoken] {
        self.said.clear();
        let revision = doc.access_revision();
        let new_page = !(self.seen.as_ref()).is_some_and(|(_, was)| was.same_document(revision));
        if new_page || self.seen.as_ref().is_some_and(|(_, was)| *was != revision) {
            profiling::scope!("ruin narrator");
            let tree = doc.access_tree(user);
            let before = self.seen.take().map(|(t, _)| t);
            match before {
                Some(before) if !new_page => self.moved(&before, &tree),
                _ => self.opened(&tree),
            }
            self.seen = Some((tree, revision));
        }
        self.point(doc, user);
        &self.said
    }

    /// Says what the user is on once more, with all it's in: for a button that asks "where am I?".
    pub fn read_focus(&mut self, doc: &Document, user: User) -> &[Spoken] {
        self.said.clear();
        let tree = doc.access_tree(user);
        match target(&tree) {
            Some(n) => {
                let text = self.arrival(&tree, n, &FastSet::default());
                self.say(n, text, true);
            }
            None => self.say(tree.root(), tree.root().name.clone(), true),
        }
        &self.said
    }

    /// Says the whole page from its top, a line for each thing on it: for a button that reads it out.
    pub fn read_page(&mut self, doc: &Document, user: User) -> &[Spoken] {
        self.said.clear();
        let tree = doc.access_tree(user);
        self.say(tree.root(), tree.root().name.clone(), true);
        self.read_in(&tree, tree.root());
        for (i, s) in self.said.iter_mut().enumerate() {
            s.interrupts = i == 0;
        }
        &self.said
    }

    /// Forgets the page it follows, so that the next [`Narrator::update`] starts from the title: for a player who turns the
    /// voice on again. Its words stay.
    pub fn restart(&mut self) {
        self.seen = None;
    }

    /// Whether what the pointer is on is said too, for those who see a little and look with the mouse or a finger. It isn't
    /// unless this says so.
    pub fn set_follows_pointer(&mut self, on: bool) -> Change {
        self.pointed = None;
        Change::set(&mut self.pointer, on)
    }

    /// Says `to` in place of `word`, one of [`Narrator::words`], for a page in another language. `{1}` and `{2}` in a word
    /// are where numbers go. A word that isn't one of them is
    /// [`SetError::Invalid`](crate::SetError::Invalid).
    ///
    /// ```
    /// use ruin::Narrator;
    ///
    /// let mut narrator = Narrator::default();
    /// narrator.set_word("button", "Schaltfläche");
    /// narrator.set_word("{1} of {2}", "{1} von {2}");
    /// assert!(Narrator::words().any(|w| w == "checked"));
    /// ```
    pub fn set_word(&mut self, word: &str, to: &str) -> Change {
        self.words.set(word, to)
    }

    /// Every word of its own, in English, which is also what it's called by.
    pub fn words() -> impl Iterator<Item = &'static str> {
        words::WORDS.iter().copied()
    }

    /// The page is new to the user.
    fn opened(&mut self, tree: &AccessTree) {
        self.announcer = Announcer::default();
        self.announcer.update(tree);
        self.pointed = None;
        self.say(tree.root(), tree.root().name.clone(), true);
        let on = target(tree);
        self.at = on.map(|n| n.node);
        if let Some(n) = on {
            let text = self.arrival(tree, n, &FastSet::default());
            let first = self.said.is_empty();
            self.say(n, text, first);
        }
    }

    /// The page changed, or the user moved on it.
    fn moved(&mut self, before: &AccessTree, tree: &AccessTree) {
        let on = target(tree);
        match (on, self.at) {
            (Some(n), Some(at)) if n.node == at => {
                if let Some(was) = before.get(at) {
                    self.changed(was, n);
                }
            }
            (Some(n), _) => {
                // What they were in already isn't said again.
                let was: FastSet<NodeId> = self.at.and_then(|a| before.get(a)).map_or_else(FastSet::default, |a| {
                    holders(before, a).map(|h| h.node).chain([a.node]).collect()
                });
                let text = self.arrival(tree, n, &was);
                self.say(n, text, true);
            }
            (None, _) => {}
        }
        self.at = on.map(|n| n.node);
        for a in self.announcer.update(tree) {
            // The focus may be in what announces itself.
            if self.said.iter().any(|s| s.text.contains(&a.text)) {
                continue;
            }
            self.said.push(Spoken {
                text: a.text,
                interrupts: a.live == Live::Assertive,
                language: tree.get(a.node).and_then(|n| n.language.clone()),
                node: a.node,
            });
        }
    }

    /// Says what the pointer has come to.
    fn point(&mut self, doc: &Document, user: User) {
        let Some((tree, _)) = self.seen.take_if(|_| self.pointer) else {
            return;
        };
        let revision = doc.access_revision();
        let under = doc.hovered(user);
        let on = under
            .into_iter()
            .chain(under.into_iter().flat_map(|n| doc.tree().ancestors(n)))
            .find_map(|n| tree.get(n))
            .filter(|n| n.parent.is_some());
        if on.map(|n| n.node) != self.pointed {
            self.pointed = on.map(|n| n.node);
            // A click that focused it said it already.
            if let Some(n) = on.filter(|n| !self.said.iter().any(|s| s.node == n.node)) {
                let text = self.describe(&tree, n);
                self.say(n, text, true);
            }
        }
        self.seen = Some((tree, revision));
    }

    /// What the user's focus came to, `n`, after what it's in that they weren't in before.
    fn arrival(&self, tree: &AccessTree, n: &AccessNode, before: &FastSet<NodeId>) -> String {
        let mut entered: Vec<_> = holders(tree, n).filter(|h| !before.contains(&h.node)).collect();
        entered.reverse();
        let mut out = Phrase::default();
        for h in entered {
            if let Some(TablePlace::Cell { row, column, .. }) = h.table {
                out.add(&self.words.with("row {1}, column {2}", [row, column]));
            } else if is_place(h) {
                out.add(&h.name);
                out.add(self.kind(h));
                out.add(&h.description);
            }
        }
        out.add(&self.describe(tree, n));
        out.0
    }

    /// `n` alone: what it's called, what it is, how it stands, and where in its set.
    fn describe(&self, tree: &AccessTree, n: &AccessNode) -> String {
        let mut out = Phrase::default();
        if n.name.is_empty() && !is_place(n) && !n.role.hides_content() {
            out.add(&text_of(tree, n));
        } else {
            out.add(&n.name);
        }
        if let Some(level) = n.level.filter(|_| n.role == Role::Heading) {
            out.add(&self.words.with("heading level {1}", [level]));
        } else {
            out.add(self.kind(n));
        }
        if let Some(t) = n.checked {
            out.add(self.words.get(checked(n.role, t)));
        }
        if let Some(t) = n.pressed {
            out.add(self.words.get(pressed(t)));
        }
        out.add(&self.value(n));
        if let Some(open) = n.expanded {
            out.add(self.words.get(expanded(open)));
        }
        if n.selected == Some(true) {
            out.add(self.words.get("selected"));
        }
        if n.current.as_ref().is_some_and(|c| !c.is_empty()) {
            out.add(self.words.get("current"));
        }
        for (state, word) in STATES {
            if n.states.contains(state) {
                out.add(self.words.get(word));
            }
        }
        if n.has_popup.is_some() && n.expanded.is_none() {
            out.add(self.words.get("opens a menu"));
        }
        out.add(&n.description);
        if let Some((at, of)) = n.position.or_else(|| place_in_set(tree, n)) {
            out.add(&self.words.with("{1} of {2}", [at, of]));
        }
        out.0
    }

    /// What `n` is, in a word, or nothing for what only holds text.
    fn kind<'a>(&'a self, n: &'a AccessNode) -> &'a str {
        match &n.role_description {
            Some(d) => d,
            None => words::of_role(n.role).map_or("", |w| self.words.get(w)),
        }
    }

    fn value(&self, n: &AccessNode) -> String {
        // All of a file is too much to hear on the way past: the line the caret is on says where one is.
        if let Some(line) = n
            .text
            .as_ref()
            .filter(|t| t.lines.len() > MOST_SAID)
            .and_then(caret_line)
        {
            return self.spell(&line, false);
        }
        let value = n.value.as_deref().unwrap_or_default();
        if n.states.contains(AccessStates::PROTECTED) && !value.is_empty() {
            return self.hidden(value.chars().count());
        }
        if !value.is_empty() || n.text.is_none() {
            return value.to_owned();
        }
        match n.placeholder.as_deref() {
            Some(p) if !p.is_empty() => p.to_owned(),
            _ => self.words.get("blank").to_owned(),
        }
    }

    /// What's new of `now`, which the user is on and was on.
    fn changed(&mut self, was: &AccessNode, now: &AccessNode) {
        let mut out = Phrase::default();
        if now.name != was.name {
            out.add(&now.name);
        }
        match (&was.text, &now.text) {
            // Other lines of a long file are read now: none of them changed.
            (Some(_), Some(b)) if now.first_line != was.first_line => {
                out.add(&caret_line(b).map_or_else(String::new, |line| self.spell(&line, false)));
            }
            (Some(a), Some(b)) => out.add(&self.edited(a, b, now.states.contains(AccessStates::PROTECTED))),
            _ if now.value != was.value => out.add(&self.value(now)),
            _ => {}
        }
        if let Some(t) = now.checked.filter(|_| now.checked != was.checked) {
            out.add(self.words.get(checked(now.role, t)));
        }
        if let Some(t) = now.pressed.filter(|_| now.pressed != was.pressed) {
            out.add(self.words.get(pressed(t)));
        }
        if let Some(open) = now.expanded.filter(|_| now.expanded != was.expanded) {
            out.add(self.words.get(expanded(open)));
        }
        if let Some(on) = now.selected.filter(|_| now.selected != was.selected) {
            out.add(self.words.get(if on { "selected" } else { "not selected" }));
        }
        for (state, word) in STATES {
            if now.states.contains(state) && !was.states.contains(state) {
                out.add(self.words.get(word));
            }
        }
        self.say(now, out.0, true);
    }

    /// What typing did, or where the caret went.
    fn edited(&self, was: &AccessText, now: &AccessText, hidden: bool) -> String {
        let (a, b) = (flat(was), flat(now));
        if a != b {
            let same = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
            let rest = a[same..].iter().rev().zip(b[same..].iter().rev());
            let after = rest.take_while(|(x, y)| x == y).count();
            let added = &b[same..b.len() - after];
            let gone = &a[same..a.len() - after];
            return self.spell(if added.is_empty() { gone } else { added }, hidden);
        }
        let Some([from, caret]) = now.selection.filter(|_| now.selection != was.selection) else {
            return String::new();
        };
        if from != caret {
            let (x, y) = (offset(now, from), offset(now, caret));
            let part = self.spell(b.get(x.min(y)..x.max(y)).unwrap_or_default(), hidden);
            let mut out = Phrase::default();
            out.add(&part);
            out.add(self.words.get("selected"));
            return out.0;
        }
        let line: Vec<char> = now
            .lines
            .get(caret.0)
            .map_or_else(Vec::new, |l| l.text.chars().collect());
        let was_at = was.selection.map(|s| s[1]);
        let part = match was_at {
            // Another line: all of it.
            Some(w) if w.0 != caret.0 => &line[..],
            // By more than a letter: the word it's at.
            Some(w) if w.1.abs_diff(caret.1) > 1 => {
                let here = line.get(caret.1..).unwrap_or_default();
                let end = here.iter().skip(1).position(|c| c.is_whitespace());
                &here[..end.map_or(here.len(), |e| e + 1)]
            }
            _ => line.get(caret.1..caret.1 + 1).unwrap_or_default(),
        };
        self.spell(part, hidden)
    }

    /// So many letters of a password.
    fn hidden(&self, letters: usize) -> String {
        match letters {
            1 => self.words.get("hidden character").to_owned(),
            n => self.words.with("{1} hidden characters", [n as u32]),
        }
    }

    /// Text that was typed or passed over: one character by its name if it has no sound, more as they are.
    fn spell(&self, part: &[char], hidden: bool) -> String {
        if hidden && !part.is_empty() {
            return self.hidden(part.len());
        }
        match part {
            [] => self.words.get("blank").to_owned(),
            [c] => words::of_char(*c).map_or_else(|| c.to_string(), |w| self.words.get(w).to_owned()),
            _ => {
                let mut out = String::new();
                push_words(&mut out, &part.iter().collect::<String>());
                if out.is_empty() {
                    out.push_str(self.words.get("blank"));
                }
                out
            }
        }
    }

    /// Says everything in `of`, a line for each thing that isn't inside another that says it.
    fn read_in(&mut self, tree: &AccessTree, of: &AccessNode) {
        for n in of.children.iter().filter_map(|&c| tree.get(c)) {
            if is_place(n) || n.role == Role::Generic && !n.children.is_empty() {
                if !n.name.is_empty() {
                    let text = self.describe(tree, n);
                    self.say(n, text, false);
                }
                self.read_in(tree, n);
                continue;
            }
            let text = self.describe(tree, n);
            self.say(n, text, false);
            // What a line of text holds that the user can work is said by itself after it.
            self.read_controls(tree, n);
        }
    }

    fn read_controls(&mut self, tree: &AccessTree, of: &AccessNode) {
        if words::of_role(of.role).is_some() {
            return;
        }
        for n in of.children.iter().filter_map(|&c| tree.get(c)) {
            if n.states.contains(AccessStates::FOCUSABLE) {
                let text = self.describe(tree, n);
                self.say(n, text, false);
            } else {
                self.read_controls(tree, n);
            }
        }
    }

    fn say(&mut self, n: &AccessNode, text: String, interrupts: bool) {
        if !text.is_empty() {
            self.said.push(Spoken {
                text,
                interrupts,
                language: n.language.clone(),
                node: n.node,
            });
        }
    }
}

/// The states that are said, and their words.
const STATES: [(AccessStates, &str); 5] = [
    (AccessStates::DISABLED, "unavailable"),
    (AccessStates::REQUIRED, "required"),
    (AccessStates::INVALID, "invalid"),
    (AccessStates::READ_ONLY, "read only"),
    (AccessStates::BUSY, "busy"),
];

fn checked(role: Role, t: Toggled) -> &'static str {
    match (role, t) {
        (Role::Switch, Toggled::True) => "on",
        (Role::Switch, _) => "off",
        (_, Toggled::True) => "checked",
        (_, Toggled::False) => "not checked",
        (_, Toggled::Mixed) => "partly checked",
    }
}

fn pressed(t: Toggled) -> &'static str {
    match t {
        Toggled::True => "pressed",
        Toggled::False => "not pressed",
        Toggled::Mixed => "partly pressed",
    }
}

fn expanded(open: bool) -> &'static str {
    if open { "expanded" } else { "collapsed" }
}

/// What the user is on: the focus, or the item in it that the arrow keys are on.
fn target(tree: &AccessTree) -> Option<&AccessNode> {
    let n = tree.get(tree.focus()?)?;
    // The page itself has it when nothing on it does.
    n.parent?;
    Some(n.active_descendant.and_then(|a| tree.get(a)).unwrap_or(n))
}

/// What `n` is in, the nearest first.
fn holders<'a>(tree: &'a AccessTree, n: &AccessNode) -> impl Iterator<Item = &'a AccessNode> + use<'a> {
    let up = |n: &AccessNode| n.parent.and_then(|p| tree.get(p));
    std::iter::successors(up(n), move |n| up(n)).filter(|n| n.parent.is_some())
}

/// Whether `n` is a part of the page to be in, which is said on the way in: a dialog, or a group with a name.
fn is_place(n: &AccessNode) -> bool {
    matches!(
        n.role,
        Role::Dialog
            | Role::AlertDialog
            | Role::Group
            | Role::RadioGroup
            | Role::List
            | Role::ListBox
            | Role::Table
            | Role::Grid
            | Role::Tree
            | Role::TreeGrid
            | Role::Menu
            | Role::MenuBar
            | Role::Toolbar
            | Role::TabList
            | Role::TabPanel
            | Role::Navigation
            | Role::Main
            | Role::Banner
            | Role::ContentInfo
            | Role::Complementary
            | Role::Region
            | Role::Form
            | Role::Search
            | Role::Article
            | Role::Figure
            | Role::Feed
            | Role::Application
    )
}

/// Where `n` is among those like it, for what comes in sets.
fn place_in_set(tree: &AccessTree, n: &AccessNode) -> Option<(u32, u32)> {
    if !matches!(
        n.role,
        Role::ListBoxOption
            | Role::Tab
            | Role::MenuItem
            | Role::MenuItemCheckBox
            | Role::MenuItemRadio
            | Role::RadioButton
            | Role::TreeItem
    ) {
        return None;
    }
    let is_item = |r: Role| match n.role {
        Role::MenuItem | Role::MenuItemCheckBox | Role::MenuItemRadio => {
            matches!(r, Role::MenuItem | Role::MenuItemCheckBox | Role::MenuItemRadio)
        }
        role => r == role,
    };
    let (mut at, mut of) = (0, 0);
    for c in &tree.get(n.parent?)?.children {
        if tree.get(*c).is_some_and(|c| is_item(c.role)) {
            of += 1;
            if *c == n.node {
                at = of;
            }
        }
    }
    (at > 0 && of > 1).then_some((at, of))
}

/// The most lines of a text that are said when the user comes to it. Of more, it's the one the caret is on.
const MOST_SAID: usize = 10;

/// The line the caret is on.
fn caret_line(t: &AccessText) -> Option<Vec<char>> {
    let [_, caret] = t.selection?;
    Some(t.lines.get(caret.0)?.text.chars().collect())
}

/// A field's text whole.
fn flat(t: &AccessText) -> Vec<char> {
    t.lines.iter().flat_map(|l| l.text.chars()).collect()
}

/// How many characters come before `at`, a line and a character of it.
fn offset(t: &AccessText, at: (usize, usize)) -> usize {
    t.lines.iter().take(at.0).map(|l| l.text.chars().count()).sum::<usize>() + at.1
}

/// Parts of a line with a pause between them.
#[derive(Default)]
struct Phrase(String);

impl Phrase {
    fn add(&mut self, part: &str) {
        let part = part.trim();
        if part.is_empty() {
            return;
        }
        if let Some(last) = self.0.chars().next_back() {
            // What ends in a full stop has its pause.
            let paused = matches!(
                last,
                '.' | ',' | '!' | '?' | ':' | ';' | '…' | '。' | '、' | '！' | '？' | '：'
            );
            self.0.push_str(if paused { " " } else { ", " });
        }
        self.0.push_str(part);
    }
}
