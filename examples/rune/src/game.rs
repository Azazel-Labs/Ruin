//! Low Tide's rules: boats go out to wrecks, come back with what they found, and it's sold when the price is right.
//!
//! It's plain Rust, and knows nothing of how it's shown. [`types`] is what the UI's Rune sees of it: fields to read, and
//! the few things a player can do, each of which says why when it can't be done.

use std::path::PathBuf;

use ruin::rnx::background;
use ruin::rune::{self, Any, ContextError, Module};

/// Minutes on the harbour's clock in a second of the player's.
const PACE: f64 = 6.0;
/// The harbour's place on the chart, in hundredths of its width and height.
const HOME: (f64, f64) = (15.0, 74.0);
/// What the log remembers.
const PAGES: usize = 60;

#[derive(Any, Debug)]
pub struct Game {
    /// Empty until a game is started.
    #[rune(get)]
    pub player: String,
    #[rune(get)]
    pub crowns: i64,
    /// How fast time goes, 0 for a pause.
    #[rune(get, set)]
    pub speed: f64,
    /// On the harbour's clock, from the first midnight.
    minutes: f64,
    boats: Vec<Boat>,
    wrecks: Vec<Wreck>,
    finds: Vec<Find>,
    log: Vec<Entry>,
    /// Where a copy of the log goes.
    pub folder: PathBuf,
    next_id: i64,
    seed: u32,
}

#[derive(Any, Clone, Debug)]
pub struct Boat {
    #[rune(get)]
    pub id: i64,
    #[rune(get)]
    pub name: String,
    #[rune(get)]
    pub kind: String,
    /// In knots.
    #[rune(get)]
    pub speed: i64,
    /// How many finds it can carry.
    #[rune(get)]
    pub room: i64,
    /// How deep its divers go, in meters.
    #[rune(get)]
    pub depth: i64,
    /// Where it's going, or was, by [`Wreck::id`]. `None` in the harbour.
    #[rune(get)]
    pub wreck: Option<i64>,
    /// How much of the trip is behind it, 0 to 1.
    #[rune(get)]
    pub done: f64,
    /// Minutes the whole trip takes.
    trip: f64,
    /// Where it is on the chart, as [`Wreck`] has it.
    #[rune(get)]
    pub x: f64,
    #[rune(get)]
    pub y: f64,
}

#[derive(Any, Clone, Debug)]
pub struct Wreck {
    #[rune(get)]
    pub id: i64,
    #[rune(get)]
    pub name: String,
    #[rune(get)]
    pub story: String,
    #[rune(get)]
    pub depth: i64,
    /// How many finds are still down there.
    #[rune(get)]
    pub left: i64,
    /// Its place on the chart, in hundredths of the width and height.
    #[rune(get)]
    pub x: f64,
    #[rune(get)]
    pub y: f64,
    /// The kinds of thing it carried, as numbers of [`KINDS`].
    cargo: &'static [usize],
}

#[derive(Any, Clone, Debug)]
pub struct Find {
    #[rune(get)]
    pub id: i64,
    #[rune(get)]
    pub name: String,
    #[rune(get)]
    pub kind: String,
    #[rune(get)]
    pub from: String,
    /// What the market gives for it now.
    #[rune(get)]
    pub price: i64,
    /// That against what it's usually worth: 1.2 is a fifth more.
    #[rune(get)]
    pub demand: f64,
    worth: f64,
}

/// A boat the yard builds.
#[derive(Any, Clone, Debug)]
pub struct Model {
    #[rune(get)]
    pub kind: String,
    #[rune(get)]
    pub about: String,
    #[rune(get)]
    pub price: i64,
    #[rune(get)]
    pub speed: i64,
    #[rune(get)]
    pub room: i64,
    #[rune(get)]
    pub depth: i64,
}

#[derive(Any, Clone, Debug)]
pub struct Entry {
    #[rune(get)]
    pub id: i64,
    #[rune(get)]
    pub when: String,
    #[rune(get)]
    pub text: String,
    /// `sailed`, `landed`, `empty`, `sold` or `bought`.
    #[rune(get)]
    pub kind: String,
}

/// The kinds of thing there are to find, and some of each with what they're usually worth.
const KINDS: [(&str, &[(&str, f64)]); 4] = [
    (
        "Fittings",
        &[
            ("Brass porthole", 40.0),
            ("Ship's bell", 95.0),
            ("Copper lantern", 55.0),
            ("Bronze cleat", 25.0),
        ],
    ),
    (
        "Cargo",
        &[
            ("Crate of tea", 30.0),
            ("Bolt of silk", 70.0),
            ("Cask of rum", 60.0),
            ("Sack of tin", 35.0),
        ],
    ),
    (
        "Instruments",
        &[
            ("Sextant", 130.0),
            ("Chronometer", 180.0),
            ("Spyglass", 90.0),
            ("Tide table", 45.0),
        ],
    ),
    (
        "Curios",
        &[
            ("Scrimshaw whale", 110.0),
            ("Bottle with a letter", 65.0),
            ("Music box", 150.0),
            ("Glass float", 20.0),
        ],
    ),
];

/// A wreck's name and story, how many metres down it is, how much is left in it, where it is on the chart, and which of
/// [`KINDS`] it carried.
type Lost = (&'static str, &'static str, i64, i64, (f64, f64), &'static [usize]);

const WRECKS: [Lost; 6] = [
    (
        "Marguerite",
        "A tea clipper that cut the corner at Gull Point.",
        8,
        14,
        (38.0, 60.0),
        &[1, 0],
    ),
    (
        "Old Tolliver",
        "A tug. It pulled bigger ships out of trouble for forty years.",
        12,
        10,
        (34.0, 28.0),
        &[0],
    ),
    (
        "Halcyon",
        "A survey ship, with her instruments still in their cases.",
        22,
        12,
        (58.0, 44.0),
        &[2, 0],
    ),
    (
        "St. Brannoc",
        "The mail boat of 1887. The letters are mostly soup.",
        30,
        12,
        (66.0, 76.0),
        &[3, 1],
    ),
    (
        "Queen of Ombra",
        "A liner that had a ballroom, an orchestra and one lifeboat drill.",
        44,
        16,
        (82.0, 30.0),
        &[3, 2, 1],
    ),
    (
        "The Lark",
        "Nobody has found out what she carried, or why it's still ticking.",
        60,
        8,
        (88.0, 62.0),
        &[2, 3],
    ),
];

const MODELS: [(&str, &str, i64, i64, i64, i64); 3] = [
    ("Skiff", "Small and cheap, and home by supper.", 180, 9, 2, 15),
    ("Cutter", "Fast, with a proper air pump.", 420, 14, 3, 32),
    (
        "Salvage tug",
        "Slow. Brings back everything that isn't bolted down, and some that was.",
        900,
        8,
        6,
        70,
    ),
];

impl Default for Game {
    fn default() -> Game {
        Game::new(0x7ade)
    }
}

impl Game {
    /// A harbour nobody runs yet. The same `seed` gives the same finds.
    pub fn new(seed: u32) -> Game {
        let wrecks = WRECKS
            .iter()
            .zip(1..)
            .map(|(&(name, story, depth, left, (x, y), cargo), id)| Wreck {
                id,
                name: name.into(),
                story: story.into(),
                depth,
                left,
                x,
                y,
                cargo,
            });
        Game {
            player: String::new(),
            crowns: 240,
            speed: 1.0,
            minutes: 7.0 * 60.0,
            boats: vec![],
            wrecks: wrecks.collect(),
            finds: vec![],
            log: vec![],
            folder: PathBuf::from("."),
            next_id: 1,
            seed: seed.max(1),
        }
    }

    /// Lets `seconds` pass. Returns whether anything that's shown is different.
    pub fn tick(&mut self, seconds: f64) -> bool {
        if self.player.is_empty() || self.speed <= 0.0 {
            return false;
        }
        let was = self.minutes as i64;
        let passed = seconds * PACE * self.speed;
        self.minutes += passed;
        for i in 0..self.boats.len() {
            let boat = &mut self.boats[i];
            let Some(wreck) = boat.wreck else { continue };
            boat.done += passed / boat.trip;
            let to = self.wrecks.iter().find(|w| w.id == wreck).map_or(HOME, |w| (w.x, w.y));
            // Two fifths of the trip out, a fifth there, and two fifths back.
            let out = (boat.done.min(1.0 - boat.done) / 0.4).clamp(0.0, 1.0);
            (boat.x, boat.y) = (HOME.0 + (to.0 - HOME.0) * out, HOME.1 + (to.1 - HOME.1) * out);
            if boat.done >= 1.0 {
                self.land(i, wreck);
            }
        }
        self.minutes as i64 != was
    }

    fn land(&mut self, boat: usize, wreck: i64) {
        let b = &mut self.boats[boat];
        (b.wreck, b.done) = (None, 0.0);
        let (name, room) = (b.name.clone(), b.room);
        let Some(w) = self.wrecks.iter().position(|w| w.id == wreck) else {
            return;
        };
        let count = (1 + self.random(room as u32) as i64).min(self.wrecks[w].left);
        self.wrecks[w].left -= count;
        let (from, cargo) = (self.wrecks[w].name.clone(), self.wrecks[w].cargo);
        let mut names = vec![];
        for _ in 0..count {
            let (kind, things) = KINDS[cargo[self.random(cargo.len() as u32) as usize]];
            let (thing, worth) = things[self.random(things.len() as u32) as usize];
            names.push(thing);
            let id = self.id();
            let worth = worth * (0.8 + f64::from(self.random(50)) / 100.0);
            self.finds.push(Find {
                id,
                name: thing.into(),
                kind: kind.into(),
                from: from.clone(),
                price: 0,
                demand: 1.0,
                worth,
            });
        }
        match names.is_empty() {
            true => self.write(
                "empty",
                format!("{name} came back from {from} with nothing. It's picked clean."),
            ),
            false => self.write("landed", format!("{name} is back from {from}: {}.", names.join(", "))),
        }
    }

    fn id(&mut self) -> i64 {
        self.next_id += 1;
        self.next_id - 1
    }

    /// Below `end`.
    fn random(&mut self, end: u32) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed % end.max(1)
    }

    fn write(&mut self, kind: &str, text: String) {
        let id = self.id();
        let entry = Entry {
            id,
            when: self.clock(),
            text,
            kind: kind.into(),
        };
        self.log.insert(0, entry);
        self.log.truncate(PAGES);
    }

    /// What `kind` goes for now, against what's usual: each has its own slow ups and downs.
    fn demand(&self, kind: &str) -> f64 {
        let i = KINDS.iter().position(|k| k.0 == kind).unwrap_or(0) as f64;
        let hours = self.minutes / 60.0;
        1.0 + 0.3 * (hours / (3.0 + i) + i * 1.7).sin()
    }

    // ------------------------------------------------------------------------------------- what the UI can ask and do

    /// `Day 2, 14:05`
    #[rune::function(keep)]
    pub fn clock(&self) -> String {
        let m = self.minutes as i64;
        format!("Day {}, {:02}:{:02}", m / 1440 + 1, m / 60 % 24, m % 60)
    }

    #[rune::function(keep)]
    pub fn boats(&self) -> Vec<Boat> {
        self.boats.clone()
    }

    #[rune::function(keep)]
    pub fn wrecks(&self) -> Vec<Wreck> {
        self.wrecks.clone()
    }

    #[rune::function(keep)]
    pub fn log(&self) -> Vec<Entry> {
        self.log.clone()
    }

    /// Writes the log to a file, oldest first, and gives the file's name once it's there.
    fn write_log(&self) -> impl Future<Output = Result<String, String>> + use<> {
        let lines: String = self
            .log
            .iter()
            .rev()
            .map(|e| format!("{}  {}\n", e.when, e.text))
            .collect();
        let file = "logbook.txt";
        let path = self.folder.join(file);
        background(move || match std::fs::write(path, lines) {
            Ok(()) => Ok(file.to_owned()),
            Err(e) => Err(format!("The log couldn't be kept: {e}")),
        })
    }

    /// The names of the kinds of thing there are.
    #[rune::function(keep)]
    pub fn kinds(&self) -> Vec<String> {
        KINDS.iter().map(|k| k.0.to_owned()).collect()
    }

    /// What's in the store, at today's prices.
    #[rune::function(keep)]
    pub fn finds(&self) -> Vec<Find> {
        let priced = self.finds.iter().map(|f| {
            let demand = self.demand(&f.kind);
            Find {
                price: (f.worth * demand).round() as i64,
                demand,
                ..f.clone()
            }
        });
        priced.collect()
    }

    #[rune::function(keep)]
    pub fn models(&self) -> Vec<Model> {
        let models = MODELS.iter().map(|&(kind, about, price, speed, room, depth)| Model {
            kind: kind.into(),
            about: about.into(),
            price,
            speed,
            room,
            depth,
        });
        models.collect()
    }

    /// How many minutes a boat takes to a wreck and back.
    #[rune::function(keep)]
    pub fn trip(&self, boat: &Boat, wreck: &Wreck) -> i64 {
        let far = (wreck.x - HOME.0).hypot(wreck.y - HOME.1);
        (far * 24.0 / boat.speed as f64 + wreck.depth as f64).round() as i64
    }

    #[rune::function(keep)]
    pub fn begin(&mut self, name: &str) -> Result<(), String> {
        let name = checked(name)?;
        *self = Game {
            folder: std::mem::take(&mut self.folder),
            ..Game::new(self.seed)
        };
        self.player = name;
        self.boats.push(Game::boat(1, "Tern", MODELS[0]));
        self.next_id = 2;
        let text = format!(
            "{} took over the harbour, with one boat and a borrowed chart.",
            self.player
        );
        self.write("bought", text);
        Ok(())
    }

    fn boat(id: i64, name: &str, model: (&str, &str, i64, i64, i64, i64)) -> Boat {
        let (kind, _, _, speed, room, depth) = model;
        Boat {
            id,
            name: name.into(),
            kind: kind.into(),
            speed,
            room,
            depth,
            wreck: None,
            done: 0.0,
            trip: 1.0,
            x: HOME.0,
            y: HOME.1,
        }
    }

    #[rune::function(keep)]
    pub fn send(&mut self, boat: i64, wreck: i64) -> Result<(), String> {
        let w = self
            .wrecks
            .iter()
            .find(|w| w.id == wreck)
            .ok_or("There's no such wreck")?
            .clone();
        let b = self
            .boats
            .iter()
            .find(|b| b.id == boat)
            .ok_or("There's no such boat")?
            .clone();
        if b.wreck.is_some() {
            return Err(format!("{} is out already", b.name));
        }
        if w.depth > b.depth {
            return Err(format!(
                "{} is {} m down, and the divers of {} go to {} m",
                w.name, w.depth, b.name, b.depth
            ));
        }
        let trip = self.trip(&b, &w) as f64;
        for b in self.boats.iter_mut().filter(|b| b.id == boat) {
            (b.wreck, b.done, b.trip) = (Some(wreck), 0.0, trip);
        }
        self.write("sailed", format!("{} left for {}.", b.name, w.name));
        Ok(())
    }

    /// Sells a find, and returns what it made.
    #[rune::function(keep)]
    pub fn sell(&mut self, find: i64) -> Result<i64, String> {
        let i = self
            .finds
            .iter()
            .position(|f| f.id == find)
            .ok_or("It isn't in the store any more")?;
        let f = self.finds.remove(i);
        let price = (f.worth * self.demand(&f.kind)).round() as i64;
        self.crowns += price;
        self.write("sold", format!("Sold a {} for {price} crowns.", f.name.to_lowercase()));
        Ok(price)
    }

    #[rune::function(keep)]
    pub fn buy(&mut self, kind: &str, name: &str) -> Result<(), String> {
        let model = *MODELS
            .iter()
            .find(|m| m.0 == kind)
            .ok_or("The yard doesn't build those")?;
        let name = checked(name)?;
        if self.boats.iter().any(|b| b.name == name) {
            return Err(format!("There's a {name} in the harbour already"));
        }
        if model.2 > self.crowns {
            return Err(format!("That's {} crowns more than you have", model.2 - self.crowns));
        }
        self.crowns -= model.2;
        let id = self.id();
        self.boats.push(Game::boat(id, &name, model));
        self.write(
            "bought",
            format!("{name}, a new {}, is in the harbour.", kind.to_lowercase()),
        );
        Ok(())
    }

    #[rune::function(keep)]
    pub fn rename(&mut self, boat: i64, name: &str) -> Result<(), String> {
        let name = checked(name)?;
        if self.boats.iter().any(|b| b.name == name && b.id != boat) {
            return Err(format!("There's a {name} in the harbour already"));
        }
        self.boats
            .iter_mut()
            .find(|b| b.id == boat)
            .ok_or("There's no such boat")?
            .name = name;
        Ok(())
    }
}

/// A name someone typed, if it can be one.
fn checked(name: &str) -> Result<String, String> {
    let name = name.trim();
    match name.chars().count() {
        0 => Err("It needs a name".into()),
        1..=24 => Ok(name.into()),
        _ => Err("That name doesn't fit on the stern: 24 letters at most".into()),
    }
}

/// What Rune sees of the game.
pub fn types() -> Result<Module, ContextError> {
    let mut m = Module::new();
    m.ty::<Game>()?;
    m.ty::<Boat>()?;
    m.ty::<Wreck>()?;
    m.ty::<Find>()?;
    m.ty::<Model>()?;
    m.ty::<Entry>()?;
    m.function_meta(Game::clock__meta)?;
    m.function_meta(Game::boats__meta)?;
    m.function_meta(Game::wrecks__meta)?;
    m.function_meta(Game::log__meta)?;
    m.associated_function("write_log", Game::write_log)?;
    m.function_meta(Game::kinds__meta)?;
    m.function_meta(Game::finds__meta)?;
    m.function_meta(Game::models__meta)?;
    m.function_meta(Game::trip__meta)?;
    m.function_meta(Game::begin__meta)?;
    m.function_meta(Game::send__meta)?;
    m.function_meta(Game::sell__meta)?;
    m.function_meta(Game::buy__meta)?;
    m.function_meta(Game::rename__meta)?;
    Ok(m)
}
