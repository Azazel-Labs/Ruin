//! The samples a player drives with a gamepad, on a Steam Deck's screen: 1280 by 800, seven inches across. Valve's review of
//! a game for the Deck asks that every character be at least 9 pixels high there, and that everything works with its
//! controls.

use std::collections::BTreeSet;

use ruin::{
    DECK_SCREEN, DECK_TEXT_HEIGHT, Document, FocusFrom, Input, NodeId, PadButton, PadKind, Rect, User, Viewport,
};

use crate::samples::{self, App, SAMPLES};

const P1: User = User::FIRST;

/// The samples that are a game's screens, played from the couch.
const PLAYED: [&str; 19] = [
    "title-screen.html",
    "menu.html",
    "settings.html",
    "character.html",
    "library.html",
    "store.html",
    "loadout.html",
    "heroes.html",
    "squad.html",
    "players.html",
    "map.html",
    "loot.html",
    "visual-novel.html",
    "journal.html",
    "achievements.html",
    "leaderboard.html",
    "carousels.html",
    "triggers.html",
    "gamepad.html",
];

struct Deck {
    doc: Document,
    app: Option<Box<dyn App>>,
    time: f64,
}

impl Deck {
    fn open(name: &str) -> Deck {
        let html = SAMPLES.iter().find(|(n, _)| *n == name).expect("a sample").1;
        let mut doc = samples::document(name, html);
        doc.set_pad(P1, Some(PadKind::SteamDeck));
        let app = samples::app(name, &mut doc);
        let mut deck = Deck { doc, app, time: 1.0 };
        deck.frames(4);
        deck
    }

    fn frames(&mut self, n: usize) {
        self.steps(n, 1.0 / 60.0);
    }

    /// Waits for what scrolls to get there, in few frames.
    fn settle(&mut self) {
        self.steps(4, 0.12);
    }

    fn steps(&mut self, n: usize, seconds: f64) {
        for _ in 0..n {
            self.time += seconds;
            self.doc.set_time(self.time);
            if let Some(app) = &mut self.app {
                app.frame(&mut self.doc, self.time);
            }
            let damage = self.doc.update(Viewport {
                width: DECK_SCREEN.0,
                height: DECK_SCREEN.1,
                auto_height: false,
            });
            self.doc.give_back_damage(damage);
        }
    }

    /// Presses `button`, and waits for what scrolls to get there. What has the focus then.
    fn press(&mut self, button: PadButton) -> Option<NodeId> {
        for down in [true, false] {
            self.doc.input(P1, Input::Pad { button, down });
            self.frames(1);
        }
        self.settle();
        self.doc.focused(P1)
    }

    /// The element's id, or its class, to find it by.
    fn name(&self, node: NodeId) -> String {
        let attr = |name| {
            let name = self.doc.atoms().get(name)?;
            let value = &self.doc.tree().element(node)?.attr(name)?.value;
            Some(value.to_string())
        };
        format!(
            "{node:?} id=`{}` class=`{}`",
            attr("id").unwrap_or_default(),
            attr("class").unwrap_or_default()
        )
    }
}

/// How much of `r` is on the screen, from 0 to 1.
fn on_screen(r: Rect) -> f32 {
    let across = (r.x + r.w).min(DECK_SCREEN.0) - r.x.max(0.0);
    let down = (r.y + r.h).min(DECK_SCREEN.1) - r.y.max(0.0);
    if across <= 0.0 || down <= 0.0 {
        return 0.0;
    }
    across * down / (r.w * r.h).max(1.0)
}

#[test]
fn text_is_big_enough_to_read_on_a_steam_deck() {
    let mut small = Vec::new();
    for name in PLAYED {
        let mut deck = Deck::open(name);
        // What fades and slides in has.
        deck.frames(120);
        for d in deck.doc.small_text_lints(DECK_TEXT_HEIGHT) {
            // The covers beside the one in front are turned away, and come to the front to be read.
            if name == "library.html" && d.message.contains("`font-size` is 12px") {
                continue;
            }
            let html = SAMPLES.iter().find(|(n, _)| *n == name).unwrap().1;
            let line = html[..(d.span.start as usize).min(html.len())].lines().count();
            small.push(format!("{name}:{line}: {} ({})", d.message, d.help.unwrap_or_default()));
        }
    }
    assert!(small.is_empty(), "{}", small.join("\n"));
}

/// Everything the bumpers stop at, the d-pad gets to as well, and it's on the screen when it has the focus. Two things are
/// the bumpers' alone: the way out of a text area, whose caret the d-pad moves, and some of the names lying thick on the
/// ground of the loot sample.
#[test]
fn everything_is_in_reach_of_a_steam_decks_controls() {
    let mut wrong = Vec::new();
    for name in PLAYED {
        let mut deck = Deck::open(name);
        deck.frames(60);
        // In the Tab order, round to where it began.
        let mut stops: Vec<NodeId> = Vec::new();
        while let Some(at) = deck.press(PadButton::RightBumper) {
            if stops.contains(&at) || stops.len() > 200 {
                break;
            }
            stops.push(at);
            match deck.doc.element_rect(at) {
                Some(r) if on_screen(r) >= 0.5 => {}
                r => wrong.push(format!(
                    "{name}: {} has the focus off the screen, at {r:?}",
                    deck.name(at)
                )),
            }
        }
        // Then along the d-pad, from each it gets to in turn.
        let Some(&first) = stops.first() else { continue };
        let mut reached = BTreeSet::from([first]);
        let mut from = vec![first];
        while let Some(at) = from.pop() {
            let area = deck
                .doc
                .tree()
                .element(at)
                .is_some_and(|e| Some(e.tag) == deck.doc.atoms().get("textarea"));
            let ways = match area {
                true => vec![PadButton::RightBumper],
                false => vec![PadButton::Up, PadButton::Down, PadButton::Left, PadButton::Right],
            };
            for button in ways {
                deck.doc.focus(P1, Some(at), FocusFrom::Keyboard);
                deck.settle();
                if let Some(to) = deck.press(button)
                    && reached.insert(to)
                {
                    from.push(to);
                }
            }
        }
        for &stop in stops.iter().filter(|s| !reached.contains(s)) {
            let stop = deck.name(stop);
            if !stop.contains("class=`loot") {
                wrong.push(format!("{name}: the d-pad doesn't get to {stop}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
