//! A storm of damage numbers. Each is an element of the page, styled and thrown by its CSS (`combat-text.html`); this
//! app only says what they read and where they start. A number is reused when its throw is over: a new text
//! (`Document::set_text`), a new place (`Document::set_translate`, which restyles and lays out nothing) and its
//! animations again from the start (`Document::restart_animations`). Between those, the GPU moves it by the clock,
//! so a frame's work is the numbers that land in it and not the numbers in the air.

use ruin::{Document, EventCursor, EventKind, NodeId, User};

/// The fewest and the most numbers in the air, at the slider's ends.
const FEWEST: f64 = 12.0;
const MOST: f64 = 5000.0;
/// The most elements made in one frame, so a slider thrown to its end fills up over a few.
const MADE: usize = 250;
/// Numbers a press on the fight throws.
const BURST: usize = 14;
/// Seconds between readings of what a frame costs.
const READ: f64 = 0.4;

/// The kinds of hit, as the classes the page styles, each with how many in a hundred are one. An element keeps its
/// kind, so reusing it changes no class.
const KINDS: [(&str, u32); 7] = [
    ("hit", 40),
    ("fire", 17),
    ("frost", 13),
    ("poison", 11),
    ("crit", 7),
    ("heal", 7),
    ("miss", 5),
];

struct Number {
    node: NodeId,
    text: NodeId,
    kind: &'static str,
    /// How long its throw takes, and when it's over, in seconds.
    life: f64,
    until: f64,
}

pub struct CombatDemo {
    fight: Option<NodeId>,
    numbers: Option<NodeId>,
    amount: Option<NodeId>,
    /// The readouts: how many, then the update's, the drawing's and the GPU's time.
    shown: [Option<NodeId>; 4],
    pool: Vec<Number>,
    events: EventCursor,
    /// Where the next numbers start, thrown by a press: the place and how many are left.
    burst: Option<([f32; 2], usize)>,
    rng: u32,
    /// The time since the last reading, and the sums and counts of what the host measured since.
    read_at: f64,
    costs: [(f64, u32); 3],
    /// Whether the host measures the frame ([`crate::samples::App::timing`]). Where it doesn't, the document's own
    /// time for its update is shown.
    hosted: bool,
}

impl CombatDemo {
    pub fn new(doc: &mut Document) -> CombatDemo {
        doc.set_event_log(true);
        doc.set_update_timing(true);
        CombatDemo {
            fight: doc.element_by_id("fight"),
            numbers: doc.element_by_id("numbers"),
            amount: doc.element_by_id("amount"),
            shown: ["count", "update", "draw", "gpu"].map(|id| doc.element_by_id(id)),
            pool: Vec::new(),
            events: EventCursor::default(),
            burst: None,
            rng: 0x1f3d_5b79,
            read_at: 0.0,
            costs: [(0.0, 0); 3],
            hosted: false,
        }
    }

    /// A number in [0, 1), the same ones in the same order every run.
    fn rand(&mut self) -> f32 {
        // Xorshift: small, and random enough for a fight.
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng >> 8) as f32 / (1u32 << 24) as f32
    }

    fn between(&mut self, from: f32, to: f32) -> f32 {
        from + (to - from) * self.rand()
    }

    /// How many numbers the slider asks for: each step multiplies them, so its low end is as fine as its high one.
    fn wanted(&self, doc: &Document) -> usize {
        let at = self
            .amount
            .and_then(|n| doc.value(n)?.parse::<f64>().ok())
            .unwrap_or(60.0)
            / 100.0;
        (FEWEST * (MOST / FEWEST).powf(at.clamp(0.0, 1.0))).round() as usize
    }

    /// Makes one more element, thrown for the first time by the next [`CombatDemo::throw`].
    fn make(&mut self, doc: &mut Document, parent: NodeId, time: f64) {
        let mut roll = (self.rand() * 100.0) as u32;
        let mut kind = KINDS[0].0;
        for (name, share) in KINDS {
            if roll < share {
                kind = name;
                break;
            }
            roll -= share;
        }
        let life = self.between(0.9, 1.5);
        let (dx, up) = (self.between(-90.0, 90.0), self.between(-150.0, -60.0));
        let class = format!("n {kind}");
        let style = format!("--life: {life:.2}s; --dx: {dx:.0}px; --up: {up:.0}px");
        let Ok(node) = doc.create_element(parent, None, "div", &[("class", &class), ("style", &style)]) else {
            return;
        };
        // Nothing to read until it's thrown.
        let Ok(text) = doc.create_text(node, None, "") else {
            return;
        };
        // The first throws are spread over a life, or they'd all land in the same frame forever.
        let until = time + f64::from(self.rand()) * f64::from(life);
        self.pool.push(Number {
            node,
            text,
            kind,
            life: f64::from(life),
            until,
        });
    }

    /// Throws number `i` again from `from`, or from somewhere on the boss.
    fn throw(&mut self, doc: &mut Document, i: usize, size: [f32; 2], from: Option<[f32; 2]>, time: f64) {
        let kind = self.pool[i].kind;
        let text = match kind {
            "miss" => ["miss", "dodge", "block"][(self.rand() * 3.0) as usize].to_string(),
            "heal" => format!("+{}", self.between(40.0, 900.0) as u32),
            "crit" => grouped(self.between(4000.0, 26000.0) as u32),
            "poison" => format!("{}", self.between(12.0, 99.0) as u32),
            _ => format!("{}", self.between(120.0, 1900.0) as u32),
        };
        let (x, y) = match from {
            Some([x, y]) => (x + self.between(-46.0, 46.0), y + self.between(-34.0, 34.0)),
            None => {
                // Two rolls added gather the hits toward the middle.
                let across = self.rand() + self.rand() - 1.0;
                let down = self.rand() + self.rand() - 1.0;
                (size[0] * (0.5 + 0.44 * across), size[1] * (0.52 + 0.32 * down))
            }
        };
        let n = &mut self.pool[i];
        n.until = time + n.life;
        doc.set_text(n.text, &text);
        doc.set_translate(n.node, Some((x.round(), y.round())));
        doc.restart_animations(n.node);
    }

    fn input(&mut self, doc: &mut Document, origin: [f32; 2]) {
        let events = self.events.read(doc).to_vec();
        for e in events {
            if e.user != User::FIRST || Some(e.node) != self.fight {
                continue;
            }
            if let EventKind::Press { x, y } | EventKind::Drag { x, y } = e.kind {
                self.burst = Some(([x - origin[0], y - origin[1]], BURST));
            }
        }
    }

    /// Writes how many numbers fly and what a frame of them costs, a few times a second.
    fn read(&mut self, doc: &mut Document, time: f64) {
        if time - self.read_at < READ {
            return;
        }
        // The first frame alone, with everything in it made, says little of what one costs.
        let first = self.read_at == 0.0;
        self.read_at = time;
        if let Some(n) = self.shown[0] {
            doc.set_text(n, &grouped(self.pool.len() as u32));
        }
        for (shown, (sum, count)) in self.shown[1..].iter().zip(&mut self.costs) {
            if let Some(n) = *shown
                && *count > 0
                && !first
            {
                doc.set_text(n, &format!("{:.2}", *sum / f64::from(*count)));
            }
            (*sum, *count) = (0.0, 0);
        }
    }
}

/// `n` with a comma between its thousands.
fn grouped(n: u32) -> String {
    if n < 1000 {
        n.to_string()
    } else {
        format!("{},{:03}", n / 1000, n % 1000)
    }
}

impl crate::samples::App for CombatDemo {
    fn frame(&mut self, doc: &mut Document, time: f64) {
        let (Some(fight), Some(numbers)) = (self.fight, self.numbers) else {
            return;
        };
        // Not laid out yet.
        let Some(rect) = doc.element_rect(fight) else { return };
        self.input(doc, [rect.x, rect.y]);

        let wanted = self.wanted(doc);
        while self.pool.len() > wanted {
            let n = self.pool.pop().expect("more than wanted");
            // It was made here and nothing else takes it away.
            let _ = doc.remove(n.node);
        }
        for _ in self.pool.len()..wanted.min(self.pool.len() + MADE) {
            self.make(doc, numbers, time);
        }

        let mut burst = self.burst.take();
        for i in 0..self.pool.len() {
            let over = time >= self.pool[i].until;
            // A press takes numbers from the air when none has just landed.
            let from = match &mut burst {
                Some((at, left)) if *left > 0 => {
                    *left -= 1;
                    Some(*at)
                }
                _ => None,
            };
            if over || from.is_some() {
                self.throw(doc, i, [rect.w, rect.h], from, time);
            }
        }
        // The next press takes others.
        if burst.is_some() && self.pool.len() > BURST {
            self.pool.rotate_left(BURST);
        }
        if !self.hosted {
            self.costs[0].0 += doc.update_timings().total.as_secs_f64() * 1000.0;
            self.costs[0].1 += 1;
        }
        self.read(doc, time);
    }

    fn timing(&mut self, update_ms: f64, draw_ms: f64, gpu_ms: Option<f64>) {
        self.hosted = true;
        for (cost, ms) in self.costs.iter_mut().zip([Some(update_ms), Some(draw_ms), gpu_ms]) {
            if let Some(ms) = ms {
                cost.0 += ms;
                cost.1 += 1;
            }
        }
    }
}
