//! The page of games: which system's are on it, which has the focus, and which was picked.

use std::collections::HashSet;

use ruin::{Document, EventKind, FocusFrom, NodeId, PadButton, User};

use crate::library::{Game, Library};
use crate::show::App;

/// How many games' pictures are read to each side of the one with the focus: more than the screen shows.
const NEAR: usize = 3;

pub fn page() -> Document {
    Document::from_html("page.html", include_str!("../page.html"))
}

pub struct Menu {
    library: Library,
    system: usize,
    /// The game to begin at.
    last: String,
    tabs: Vec<NodeId>,
    games: Vec<NodeId>,
    at: Option<usize>,
    /// The games of this system whose pictures are on the page.
    pictured: HashSet<usize>,
    tone: &'static str,
    /// Seconds until the battery is looked at again.
    look: f64,
    /// The games were just put on the page, which has yet to lay them out and go to the one with the focus.
    new: bool,
    done: bool,
    /// The [`Game::id`] of what was picked.
    pub picked: Option<String>,
}

impl Menu {
    pub fn new(library: Library, last: &str) -> Menu {
        let holds = |id: &str| {
            library
                .systems
                .iter()
                .position(|s| s.games.iter().any(|g| g.id() == id))
        };
        Menu {
            system: holds(last).unwrap_or(0),
            library,
            last: last.to_owned(),
            tabs: Vec::new(),
            games: Vec::new(),
            at: None,
            pictured: HashSet::new(),
            tone: "",
            look: 0.0,
            new: false,
            done: false,
            picked: None,
        }
    }

    fn all(&self) -> &[Game] {
        self.library.systems.get(self.system).map_or(&[], |s| &s.games)
    }

    /// Puts the system's games on the page, with the focus on the one called `last`, or the first.
    fn fill(&mut self, doc: &mut Document) {
        for (i, tab) in self.tabs.iter().enumerate() {
            doc.set_class(*tab, "on", i == self.system);
        }
        if let Some(tab) = self.tabs.get(self.system) {
            doc.scroll_into_view(*tab);
        }
        for game in self.games.drain(..) {
            _ = doc.remove(game);
        }
        self.pictured.clear();
        self.at = None;
        let Some(shelf) = doc.element_by_id("shelf") else {
            return;
        };
        let games: Vec<NodeId> = self
            .all()
            .iter()
            .filter_map(|game| {
                let html = format!("<button class=\"game\"><b>{}</b></button>", escape(&game.name));
                add(doc, shelf, &html)
            })
            .collect();
        self.games = games;
        let at = self.all().iter().position(|g| g.id() == self.last).unwrap_or(0);
        doc.focus(User::FIRST, self.games.get(at).copied(), FocusFrom::Script);
        doc.set_class(shelf, "still", true);
        self.new = true;
    }

    /// Scrolls the shelf so that game `at` is in its middle, as the first is when it isn't scrolled.
    fn center(&self, doc: &mut Document, at: usize) {
        let left = |i: usize| self.games.get(i).and_then(|g| doc.element_rect(*g)).map(|r| r.x);
        if let (Some(first), Some(this)) = (left(0), left(at))
            && let Some(shelf) = doc.element_by_id("shelf")
        {
            doc.scroll_to(shelf, (this - first, 0.0));
        }
    }

    /// The focus is on game `at` now.
    fn show(&mut self, doc: &mut Document, at: usize) {
        self.at = Some(at);
        for i in at.saturating_sub(NEAR)..(at + NEAR + 1).min(self.games.len()) {
            if self.pictured.insert(i)
                && let Some((name, bytes)) = self.all()[i].picture()
            {
                let src = format!("{}-{i}-{name}", self.system);
                let html = format!("<img src=\"{}\" alt=\"\">", escape(&src));
                let words = doc.tree().children(self.games[i]).next();
                if add(doc, self.games[i], &html).is_some()
                    && let Some(words) = words
                {
                    _ = doc.remove(words);
                }
                doc.load_images_with(|asked| match asked == src {
                    true => Ok(bytes.clone()),
                    false => Err("not this one".to_owned()),
                });
            }
        }
        let game = self.all()[at].clone();
        say(doc, "name", &game.name);
        say(doc, "more", &game.about);
        if let Some(body) = doc.body().filter(|_| self.tone != game.tone) {
            if !self.tone.is_empty() {
                doc.set_class(body, self.tone, false);
            }
            doc.set_class(body, game.tone, true);
            self.tone = game.tone;
        }
    }
}

impl App for Menu {
    fn start(&mut self, doc: &mut Document) {
        if let Some(tabs) = doc.element_by_id("tabs") {
            self.tabs = self
                .library
                .systems
                .iter()
                .filter_map(|s| add(doc, tabs, &format!("<span class=\"tab\">{}</span>", escape(&s.name))))
                .collect();
        }
        self.fill(doc);
    }

    fn press(&mut self, doc: &mut Document, button: PadButton) -> bool {
        let systems = self.library.systems.len();
        let to = match button {
            PadButton::LeftBumper => (self.system + systems - 1) % systems,
            PadButton::RightBumper => (self.system + 1) % systems,
            PadButton::Start => {
                self.done = true;
                return true;
            }
            _ => return false,
        };
        if to != self.system {
            self.system = to;
            self.fill(doc);
        }
        true
    }

    fn frame(&mut self, doc: &mut Document, seconds: f64) -> bool {
        self.look -= seconds;
        if self.look <= 0.0 {
            self.look = 30.0;
            say(doc, "battery", &battery().map_or(String::new(), |b| format!("{b}%")));
        }
        let activated = doc
            .events()
            .iter()
            .find(|e| matches!(e.kind, EventKind::Activated))
            .map(|e| e.node);
        if let Some(at) = activated.and_then(|node| self.games.iter().position(|g| *g == node)) {
            self.picked = Some(self.all()[at].id());
            return false;
        }
        let focused = doc.focused(User::FIRST);
        let at = self.games.iter().position(|g| Some(*g) == focused);
        if let Some(at) = at.filter(|at| Some(*at) != self.at) {
            self.show(doc, at);
            self.center(doc, at);
        } else if let Some(at) = at.filter(|_| std::mem::take(&mut self.new)) {
            self.center(doc, at);
            if let Some(shelf) = doc.element_by_id("shelf") {
                doc.set_class(shelf, "still", false);
            }
        }
        !self.done
    }
}

/// How full the battery is, in percent, if there's one.
fn battery() -> Option<u8> {
    let supplies = std::fs::read_dir("/sys/class/power_supply").ok()?;
    supplies.flatten().find_map(|supply| {
        std::fs::read_to_string(supply.path().join("capacity"))
            .ok()?
            .trim()
            .parse()
            .ok()
    })
}

/// Puts markup at the end of `parent`, and returns its element.
pub fn add(doc: &mut Document, parent: NodeId, html: &str) -> Option<NodeId> {
    let made = doc.insert_html(parent, None, html).inspect_err(|e| eprintln!("{e}"));
    made.ok()?.first().copied()
}

/// Puts text in an element, which may have none yet.
pub fn say(doc: &mut Document, id: &str, text: &str) {
    let Some(node) = doc.element_by_id(id) else { return };
    if doc.tree().children(node).next().is_some() {
        doc.set_text(node, text);
    } else if let Err(e) = doc.create_text(node, None, text) {
        eprintln!("{e}");
    }
}

/// `text` as it's written in HTML: a file's name isn't markup.
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;")
}
