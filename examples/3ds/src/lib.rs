//! A satchel of things, on the 3DS's two screens. This part knows nothing of the console, so it's tested on a computer;
//! `game/` connects it to the screens and buttons.

mod items;
mod texture;

pub use items::{ITEMS, Item};
pub use ruin::document::PadButton;
pub use texture::{HEIGHT, Texture, WIDTH};

use ruin::document::{Button, EventCursor, EventKind, FocusFrom, Input, Pointer};
use ruin::{Document, NodeId, User, Viewport};

/// The console's screens, in pixels.
pub const TOP: (u32, u32) = (400, 240);
pub const BOTTOM: (u32, u32) = (320, 240);
/// How much wider than the top screen the harbor is, for each eye to see it from its own side.
pub const SPARE: u32 = 16;

/// A page and its texture.
pub struct Page {
    pub doc: Document,
    pub texture: Texture,
}

impl Page {
    fn new(name: &str, html: &str, size: (u32, u32)) -> Page {
        Page {
            doc: Document::from_html(name, html),
            texture: Texture::new(size),
        }
    }

    fn update(&mut self, time: f64) -> bool {
        let (width, height) = self.texture.size();
        self.doc.set_time(time);
        let damage = self.doc.update(Viewport {
            width: width as f32,
            height: height as f32,
            auto_height: false,
        });
        self.texture.draw(&mut self.doc, damage)
    }

    fn node(&self, id: &str) -> NodeId {
        self.doc.element_by_id(id).unwrap_or_else(|| panic!("no element {id}"))
    }

    fn say(&mut self, id: &str, text: &str) {
        let node = self.node(id);
        self.doc.set_text(node, text);
    }

    fn class(&mut self, id: &str, class: &str, on: bool) {
        let node = self.node(id);
        self.doc.set_class(node, class, on);
    }
}

/// Which pages' pixels changed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Changed {
    pub back: bool,
    pub front: bool,
    pub touch: bool,
}

/// Everything the player sees, and what they have.
pub struct Satchel {
    /// The top screen's layers, and the bottom screen.
    pub back: Page,
    pub front: Page,
    pub touch: Page,
    events: EventCursor,
    counts: [u32; ITEMS.len()],
    worn: [bool; ITEMS.len()],
    coins: u32,
    picked: usize,
    /// Where the stylus is, while it's down.
    stylus: Option<Pointer>,
}

impl Default for Satchel {
    fn default() -> Satchel {
        Satchel::new()
    }
}

impl Satchel {
    pub fn new() -> Satchel {
        let mut art = String::new();
        let mut slots = String::new();
        for (i, item) in ITEMS.iter().enumerate() {
            let picture = item.art;
            art += &format!("<svg class='art' id='art{i}' viewBox='0 0 48 48'>{picture}</svg>");
            slots += &format!(
                "<button class='slot' id='slot{i}'><svg viewBox='0 0 48 48'>{picture}</svg><div class='many' id='many{i}'>{}</div></button>",
                item.count
            );
        }
        let front = include_str!("../pages/front.html").replace("{{art}}", &art);
        let touch = include_str!("../pages/touch.html").replace("{{slots}}", &slots);
        let mut satchel = Satchel {
            back: Page::new("back.html", include_str!("../pages/back.html"), (TOP.0 + SPARE, TOP.1)),
            front: Page::new("front.html", &front, TOP),
            touch: Page::new("touch.html", &touch, BOTTOM),
            events: EventCursor::default(),
            counts: ITEMS.each_ref().map(|i| i.count),
            worn: [false; ITEMS.len()],
            coins: 340,
            picked: 0,
            stylus: None,
        };
        satchel.touch.doc.set_event_log(true);
        for i in 0..ITEMS.len() {
            satchel.show_slot(i);
        }
        let first = satchel.touch.node("slot0");
        satchel.touch.doc.focus(User::FIRST, Some(first), FocusFrom::Keyboard);
        satchel.pick(0);
        satchel
    }

    /// A button went down or up. The 3DS has A on the right and B below, so A is what accepts here.
    pub fn button(&mut self, button: PadButton, down: bool) {
        match (button, down) {
            (PadButton::East, true) => self.use_it(),
            (PadButton::North | PadButton::West, true) => self.sell(),
            (PadButton::Up | PadButton::Down | PadButton::Left | PadButton::Right, _) => {
                self.touch.doc.input(User::FIRST, Input::Pad { button, down });
            }
            _ => {}
        }
        self.read();
    }

    /// Where the stylus or a finger is on the bottom screen, each frame: `None` when it isn't.
    pub fn stylus(&mut self, at: Option<(f32, f32)>) {
        let button = Button::Primary;
        let next = at.map(|(x, y)| Pointer::touch(1, x, y));
        let input = match (self.stylus, next) {
            (None, Some(pointer)) => Input::PointerDown { pointer, button },
            (Some(before), Some(pointer)) if before != pointer => Input::PointerMove(pointer),
            // The console says nothing of where it was let go.
            (Some(pointer), None) => Input::PointerUp { pointer, button },
            _ => return,
        };
        self.touch.doc.input(User::FIRST, input);
        self.stylus = next;
        self.read();
    }

    /// Lays out and draws what changed, `time` seconds after the start.
    pub fn update(&mut self, time: f64) -> Changed {
        let changed = Changed {
            touch: self.touch.update(time),
            front: self.front.update(time),
            back: self.back.update(time),
        };
        self.read();
        changed
    }

    /// Follows the focus, and does what was tapped.
    fn read(&mut self) {
        let doc = &self.touch.doc;
        let tapped: Vec<String> = self
            .events
            .read(doc)
            .iter()
            .filter(|e| e.kind == EventKind::Activated)
            .filter_map(|e| doc.attr(e.node, "id").map(str::to_owned))
            .collect();
        for id in tapped {
            match id.as_str() {
                "use" => self.use_it(),
                "sell" => self.sell(),
                slot => {
                    if let Some(i) = slot.strip_prefix("slot").and_then(|n| n.parse().ok()) {
                        self.pick(i);
                    }
                }
            }
            // The D-pad goes on from what's picked, not from the button that was touched.
            let picked = self.touch.node(&format!("slot{}", self.picked));
            self.touch.doc.focus(User::FIRST, Some(picked), FocusFrom::Keyboard);
        }
        let on = self.touch.doc.focused(User::FIRST);
        if let Some(i) = (0..ITEMS.len()).find(|i| on == self.touch.doc.element_by_id(&format!("slot{i}")))
            && i != self.picked
        {
            self.pick(i);
        }
    }

    fn pick(&mut self, i: usize) {
        self.front.class(&format!("art{}", self.picked), "on", false);
        self.front.class(&format!("art{i}"), "on", true);
        self.touch.class(&format!("slot{}", self.picked), "picked", false);
        self.touch.class(&format!("slot{i}"), "picked", true);
        self.picked = i;
        self.front.say("kind", ITEMS[i].kind);
        self.front.say("name", ITEMS[i].name);
        self.front.say("about", ITEMS[i].about);
        self.show();
    }

    fn use_it(&mut self) {
        let i = self.picked;
        let item = &ITEMS[i];
        if self.counts[i] == 0 {
            return self.touch.say("says", "There are none left");
        }
        if item.worn {
            self.worn[i] = !self.worn[i];
            let what = if self.worn[i] { "In hand" } else { "Put away" };
            self.touch.say("says", &format!("{}: {what}", item.name));
        } else {
            self.counts[i] -= 1;
            self.touch.say("says", &format!("Used: {}", item.name));
        }
        self.show();
    }

    fn sell(&mut self) {
        let i = self.picked;
        if self.counts[i] == 0 {
            return self.touch.say("says", "There are none left");
        }
        self.counts[i] -= 1;
        self.worn[i] &= self.counts[i] > 0;
        self.coins += ITEMS[i].price;
        self.touch
            .say("says", &format!("Sold for {} coins: {}", ITEMS[i].price, ITEMS[i].name));
        self.front.say("coins", &self.coins.to_string());
        self.show();
    }

    /// Shows how many there are of what's picked, and what the buttons do with it.
    fn show(&mut self) {
        let i = self.picked;
        let (item, count, worn) = (&ITEMS[i], self.counts[i], self.worn[i]);
        self.show_slot(i);
        self.front.say("count", &format!("{count} in the satchel"));
        let state = match (item.worn, worn) {
            (true, true) => "In hand",
            (true, false) => "Put away",
            _ => &format!("Worth {}", item.price),
        };
        self.front.say("state", state);
        self.front.class("state", "set", worn);
        let action = match (item.worn, worn) {
            (true, true) => "Put away",
            (true, false) => "Take in hand",
            _ => "Use",
        };
        self.touch.say("use-says", action);
        self.touch.say("sell-says", &format!("Sell for {}", item.price));
    }

    fn show_slot(&mut self, i: usize) {
        self.touch.say(&format!("many{i}"), &self.counts[i].to_string());
        self.touch.class(&format!("slot{i}"), "set", self.worn[i]);
        self.touch.class(&format!("slot{i}"), "none", self.counts[i] == 0);
    }

    pub fn coins(&self) -> u32 {
        self.coins
    }

    pub fn picked(&self) -> &'static Item {
        &ITEMS[self.picked]
    }

    pub fn count(&self, name: &str) -> u32 {
        ITEMS.iter().position(|i| i.name == name).map_or(0, |i| self.counts[i])
    }
}
