//! Voyages to pick from, on the PS Vita's screen. This part knows nothing of the console, so it's tested on a computer;
//! `game/` connects it to the screen, the touch panel and the buttons.

mod places;
mod screen;

pub use places::{PLACES, Place};
pub use ruin::document::PadButton;
pub use screen::{Area, Screen};

use ruin::document::{Button, EventCursor, EventKind, FocusFrom, Input, Pointer};
use ruin::{Document, NodeId, Rect, User};

/// The console's screen, in pixels.
pub const SIZE: (u32, u32) = (960, 544);
/// A postcard's picture, in pixels, with room for its shadow: `ROOM` on each side.
pub const CARD: (u32, u32) = (428, 356);
const ROOM: f32 = 24.0;
/// How far one postcard is from the next in the row.
const STEP: f32 = 408.0;

/// What a finger on the screen does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Touch {
    Down,
    Move,
    Up,
}

/// Where pixels changed: on the page, and on each postcard.
#[derive(Debug, Default)]
pub struct Changed {
    pub page: Vec<Area>,
    pub cards: [Vec<Area>; PLACES.len()],
}

/// The page, the postcards over it, and where the player has been.
pub struct Voyages {
    pub doc: Document,
    pub screen: Screen,
    /// The postcards' own pages, each drawn once and when its stamp moves. Where they are is the page's to say.
    pub postcards: Vec<(Document, Screen)>,
    events: EventCursor,
    sailed: [bool; PLACES.len()],
    picked: usize,
    row: NodeId,
    cards: Vec<NodeId>,
    /// How many fingers are down, and whether one moved the row since the focus last did.
    fingers: u32,
    swiped: bool,
}

impl Default for Voyages {
    fn default() -> Voyages {
        Voyages::new()
    }
}

impl Voyages {
    pub fn new() -> Voyages {
        let mut cards = String::new();
        for (i, place) in PLACES.iter().enumerate() {
            cards += &format!(
                "<button class='card' id='card{i}' aria-label='{}'></button>",
                place.name
            );
        }
        let html = include_str!("../page.html").replace("{{cards}}", &cards);
        let mut doc = Document::from_html("page.html", &html);
        doc.claim_look("postcard");
        doc.set_event_log(true);
        let node = |id: &str| doc.element_by_id(id).unwrap_or_else(|| panic!("no element {id}"));
        let row = node("row");
        let cards: Vec<NodeId> = (0..PLACES.len()).map(|i| node(&format!("card{i}"))).collect();
        let postcards = PLACES.iter().map(|place| {
            let html = include_str!("../card.html")
                .replace("{{art}}", place.art)
                .replace("{{name}}", place.name)
                .replace("{{far}}", place.far);
            (Document::from_html("card.html", &html), Screen::new(CARD))
        });
        let mut voyages = Voyages {
            doc,
            screen: Screen::new(SIZE),
            postcards: postcards.collect(),
            events: EventCursor::default(),
            sailed: [false; PLACES.len()],
            picked: 0,
            row,
            cards,
            fingers: 0,
            swiped: false,
        };
        voyages
            .doc
            .focus(User::FIRST, Some(voyages.cards[0]), FocusFrom::Keyboard);
        voyages.pick(0);
        voyages
    }

    /// A button went down or up. Cross, below, is what accepts here.
    pub fn button(&mut self, button: PadButton, down: bool) {
        match (button, down) {
            (PadButton::South, true) => self.sail(),
            (PadButton::Left | PadButton::Right, _) => {
                self.swiped = false;
                self.doc.input(User::FIRST, Input::Pad { button, down });
            }
            _ => {}
        }
        self.read();
    }

    /// A finger on the screen, in pixels, each with a number of its own while it's down.
    pub fn touch(&mut self, finger: u64, what: Touch, x: f32, y: f32) {
        match what {
            Touch::Down => self.fingers += 1,
            Touch::Move => self.swiped = true,
            Touch::Up => self.fingers = self.fingers.saturating_sub(1),
        }
        let pointer = Pointer::touch(finger, x, y);
        let button = Button::Primary;
        self.doc.input(
            User::FIRST,
            match what {
                Touch::Down => Input::PointerDown { pointer, button },
                Touch::Move => Input::PointerMove(pointer),
                Touch::Up => Input::PointerUp { pointer, button },
            },
        );
        self.read();
    }

    /// Lays out and draws what changed, `time` seconds after the start, and says where.
    pub fn update(&mut self, time: f64) -> Changed {
        let mut changed = Changed {
            page: self.screen.draw(&mut self.doc, time),
            ..Changed::default()
        };
        for ((doc, screen), changed) in self.postcards.iter_mut().zip(&mut changed.cards) {
            *changed = screen.draw(doc, time);
        }
        // The postcard in the middle is the picked one, however the row got there. It shows from the next frame on.
        let middle = (self.doc.scroll_offset(self.row).0 / STEP).round() as usize;
        if middle != self.picked && middle < PLACES.len() {
            self.pick(middle);
        }
        if self.swiped && self.fingers == 0 && !self.doc.is_animating() {
            self.swiped = false;
            self.go_to(self.picked);
        }
        changed
    }

    /// The postcards in view, each with its number and where its picture goes on the screen, whatever its size.
    pub fn in_view(&self) -> impl Iterator<Item = (usize, Rect)> + '_ {
        self.doc.host_controls().into_iter().filter_map(|control| {
            control.shown?;
            let card = self.cards.iter().position(|card| *card == control.node)?;
            let Rect { x, y, w, h } = control.rect;
            let room = ROOM * w / (CARD.0 as f32 - 2.0 * ROOM);
            let around = Rect {
                x: x - room,
                y: y - room,
                w: w + 2.0 * room,
                h: h + 2.0 * room,
            };
            Some((card, around))
        })
    }

    /// Does what was tapped.
    fn read(&mut self) {
        let doc = &self.doc;
        let tapped: Vec<NodeId> = self
            .events
            .read(doc)
            .iter()
            .filter(|e| e.kind == EventKind::Activated)
            .map(|e| e.node)
            .collect();
        for node in tapped {
            match self.cards.iter().position(|card| *card == node) {
                Some(i) => self.go_to(i),
                None => self.sail(),
            }
        }
    }

    /// Gives a postcard the focus and brings it to the middle: the focus alone doesn't, when a tap gave it that already.
    fn go_to(&mut self, i: usize) {
        self.swiped = false;
        self.doc.focus(User::FIRST, Some(self.cards[i]), FocusFrom::Keyboard);
        self.doc.scroll_to(self.row, (i as f32 * STEP, 0.0));
    }

    fn pick(&mut self, i: usize) {
        self.doc.set_class(self.cards[self.picked], "picked", false);
        self.doc.set_class(self.cards[i], "picked", true);
        self.picked = i;
        self.say("about", PLACES[i].about);
        self.show();
    }

    /// Sets sail for the picked place, or thinks better of it.
    fn sail(&mut self) {
        let i = self.picked;
        self.sailed[i] = !self.sailed[i];
        let postcard = &mut self.postcards[i].0;
        if let Some(card) = postcard.element_by_id("card") {
            postcard.set_class(card, "sailed", self.sailed[i]);
        }
        let count = self.sailed.iter().filter(|s| **s).count();
        self.say("says", &format!("{count} of {} sailed to", PLACES.len()));
        self.show();
    }

    /// What the button does with the picked place.
    fn show(&mut self) {
        let sailed = self.sailed[self.picked];
        self.say("go-says", if sailed { "Turn back" } else { "Set sail" });
        if let Some(go) = self.doc.element_by_id("go") {
            self.doc.set_class(go, "back", sailed);
        }
    }

    fn say(&mut self, id: &str, text: &str) {
        let node = self.doc.element_by_id(id).unwrap_or_else(|| panic!("no element {id}"));
        self.doc.set_text(node, text);
    }

    pub fn picked(&self) -> &'static Place {
        &PLACES[self.picked]
    }

    /// Whether the picked place has been sailed to.
    pub fn sailed(&self) -> bool {
        self.sailed[self.picked]
    }
}
