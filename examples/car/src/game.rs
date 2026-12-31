//! The game, which knows the page and nothing of the car: what's dealt, what's turned over, and the page showing it.
//! Nothing in it runs on a clock, so there's nothing to stop when the car covers it.

use ruin::{Document, EventCursor, EventKind, NodeId};

/// The page. Its one link is `ruin:native`, which Ruin has, and with it the page follows the car from day to night.
pub fn page() -> Document {
    let mut doc = Document::from_html("rest-stop.html", include_str!("../../rest-stop.html"));
    doc.load_links_with(|href| Err(format!("{href} isn't in the app")));
    doc
}

/// The tiles on the board: each picture is on two.
const TILES: usize = 12;

#[derive(Clone, Debug, PartialEq)]
struct State {
    /// The picture each tile has: which of the page's twelve.
    deal: [usize; TILES],
    /// The tiles turned over for good.
    found: [bool; TILES],
    /// The tiles turned over in this turn. Two that don't match stay up until the next tile is touched.
    up: Vec<usize>,
    turns: u32,
    /// The fewest turns a board took.
    best: Option<u32>,
}

impl State {
    fn dealt(seed: u64, best: Option<u32>) -> State {
        let mut deal = std::array::from_fn(|i| i);
        // Fisher and Yates's shuffle, with splitmix64's numbers.
        let mut state = seed;
        for i in (1..TILES).rev() {
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            deal.swap(i, ((z ^ (z >> 31)) % (i as u64 + 1)) as usize);
        }
        State {
            deal,
            found: [false; TILES],
            up: Vec::new(),
            turns: 0,
            best,
        }
    }

    fn done(&self) -> bool {
        self.found.iter().all(|f| *f)
    }

    /// What `text`, from [`State::kept`], says, if it's a board that can be.
    fn read(text: &str) -> Option<State> {
        let mut lines = text.lines();
        let mut numbers =
            || -> Option<Vec<usize>> { lines.next()?.split_whitespace().map(|n| n.parse().ok()).collect() };
        let deal: [usize; TILES] = numbers()?.try_into().ok()?;
        let found_tiles = numbers()?;
        let up = numbers()?;
        let scores = numbers()?;
        let mut sorted = deal;
        sorted.sort_unstable();
        let on_board = |tiles: &[usize]| tiles.iter().all(|t| *t < TILES);
        if sorted != std::array::from_fn(|i| i) || !on_board(&found_tiles) || !on_board(&up) || up.len() > 2 {
            return None;
        }
        Some(State {
            deal,
            found: std::array::from_fn(|i| found_tiles.contains(&i)),
            up,
            turns: u32::try_from(*scores.first()?).ok()?,
            best: scores.get(1).and_then(|b| u32::try_from(*b).ok()),
        })
    }

    fn kept(&self) -> String {
        let line = |numbers: &mut dyn Iterator<Item = usize>| {
            let words: Vec<String> = numbers.map(|n| n.to_string()).collect();
            words.join(" ") + "\n"
        };
        let mut text = line(&mut self.deal.iter().copied());
        text += &line(&mut (0..TILES).filter(|i| self.found[*i]));
        text += &line(&mut self.up.iter().copied());
        text += &line(&mut std::iter::once(self.turns).chain(self.best).map(|n| n as usize));
        text
    }
}

pub struct Game {
    state: State,
    seed: u64,
    tiles: Vec<NodeId>,
    /// The page's twelve pictures, in the order they were written, and what each shows.
    pictures: Vec<(NodeId, String)>,
    say: Option<NodeId>,
    turns: Option<NodeId>,
    best: Option<NodeId>,
    again: Option<NodeId>,
    events: EventCursor,
}

impl Game {
    /// The game on `doc`, [`page`], as `kept` left it, or dealt with `seed`.
    pub fn new(doc: &mut Document, kept: Option<&str>, seed: u64) -> Game {
        doc.set_event_log(true);
        let ids = |doc: &Document, kind: &str| -> Vec<NodeId> {
            let each = (0..TILES).filter_map(|i| doc.element_by_id(&format!("{kind}-{i}")));
            each.collect()
        };
        let tiles = ids(doc, "t");
        let pictures = ids(doc, "p")
            .into_iter()
            .map(|p| (p, doc.attr(p, "data-picture").unwrap_or_default().to_owned()))
            .collect();
        let game = Game {
            state: kept.and_then(State::read).unwrap_or_else(|| State::dealt(seed, None)),
            seed,
            tiles,
            pictures,
            say: doc.element_by_id("say"),
            turns: doc.element_by_id("turns"),
            best: doc.element_by_id("best"),
            again: doc.element_by_id("again"),
            events: EventCursor::default(),
        };
        game.deal(doc);
        let say = match game.state.up.len() {
            _ if game.state.done() => "All six pairs. Another?",
            1 => "Now find its match.",
            _ => "Turn over two tiles that match.",
        };
        game.show(doc, say);
        game
    }

    /// The game as text, to open again with.
    pub fn kept(&self) -> String {
        self.state.kept()
    }

    /// Takes what was pressed since the last frame. Returns whether the game changed.
    pub fn update(&mut self, doc: &mut Document) -> bool {
        let pressed: Vec<NodeId> = self
            .events
            .read(doc)
            .iter()
            .filter(|e| matches!(e.kind, EventKind::Activated))
            .map(|e| e.node)
            .collect();
        let mut changed = false;
        for node in pressed {
            if Some(node) == self.again {
                self.seed = self.seed.wrapping_add(1);
                self.state = State::dealt(self.seed, self.state.best);
                self.deal(doc);
                self.show(doc, "Turn over two tiles that match.");
                changed = true;
            } else if let Some(tile) = self.tiles.iter().position(|t| *t == node) {
                changed |= self.turn_over(doc, tile);
            }
        }
        changed
    }

    fn picture(&self, tile: usize) -> &str {
        self.pictures.get(self.state.deal[tile]).map_or("", |p| &p.1)
    }

    fn turn_over(&mut self, doc: &mut Document, tile: usize) -> bool {
        if self.state.found[tile] || self.state.up == [tile] {
            return false;
        }
        if self.state.up.len() == 2 {
            self.state.up.clear();
        }
        self.state.up.push(tile);
        let say = if let [a, b] = self.state.up[..] {
            self.state.turns += 1;
            if self.picture(a) == self.picture(b) {
                self.state.up.clear();
                self.state.found[a] = true;
                self.state.found[b] = true;
                if self.state.done() {
                    let turns = self.state.turns;
                    let best = self.state.best.is_none_or(|b| turns < b);
                    if best {
                        self.state.best = Some(turns);
                    }
                    let record = if best { " Your best yet!" } else { "" };
                    format!("All six pairs in {turns} turns.{record}")
                } else {
                    "A pair!".to_owned()
                }
            } else {
                "Not a pair. Try again.".to_owned()
            }
        } else {
            "Now find its match.".to_owned()
        };
        self.show(doc, &say);
        true
    }

    /// Puts each tile's picture in it.
    fn deal(&self, doc: &mut Document) {
        for (tile, picture) in self.tiles.iter().zip(self.state.deal) {
            if let Some((picture, _)) = self.pictures.get(picture) {
                // Every one is moved, so each tile ends with its own.
                _ = doc.move_node(*picture, *tile, None);
            }
        }
    }

    fn show(&self, doc: &mut Document, say: &str) {
        for (i, tile) in self.tiles.iter().enumerate() {
            let found = self.state.found[i];
            let up = found || self.state.up.contains(&i);
            doc.set_class(*tile, "found", found);
            doc.set_class(*tile, "up", up);
            let name = if up {
                self.picture(i).to_owned()
            } else {
                format!("Tile {}", i + 1)
            };
            doc.set_attr(*tile, "aria-label", Some(&name));
        }
        let best = self.state.best.map_or_else(|| "\u{2013}".to_owned(), |b| b.to_string());
        for (node, text) in [
            (self.say, say),
            (self.turns, &self.state.turns.to_string()),
            (self.best, &best),
        ] {
            if let Some(node) = node {
                doc.set_text(node, text);
            }
        }
    }
}

#[cfg(test)]
mod tests;
