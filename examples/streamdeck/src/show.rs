//! What the page does: the scenes, the switches, and the count before a stream goes on the air.

use std::collections::VecDeque;
use std::fmt;

use ruin::{Document, EventKind, NodeId};

pub const PAGE: &str = include_str!("../page.html");

const SCENES: [&str; 5] = ["soon", "wheel", "kiln", "chat", "break"];
const BARS: usize = 46;
/// How often the voice is measured, and moves along by a bar, in seconds.
const MEASURE: f64 = 1.0 / 20.0;
/// How long the flood takes to fill the deck, and each number of the count and the goodbye stay, in seconds.
const FLOOD: f64 = 0.55;
const NUMBER: f64 = 0.85;
const BYE: f64 = 1.9;
/// How long to hold the red key to go off the air, as long as its bar takes to fill in the page.
const HOLD: f64 = 1.0;

/// What the page asks of the program that streams.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Asked {
    Scene(&'static str),
    Microphone(bool),
    Camera(bool),
    Music(bool),
    SaveClip,
    Start,
    Stop,
}

impl fmt::Display for Asked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let on = |on: &bool| if *on { "on" } else { "off" };
        match self {
            Asked::Scene(name) => write!(f, "scene {name}"),
            Asked::Microphone(is) => write!(f, "microphone {}", on(is)),
            Asked::Camera(is) => write!(f, "camera {}", on(is)),
            Asked::Music(is) => write!(f, "music {}", on(is)),
            Asked::SaveClip => write!(f, "save the last 30 seconds"),
            Asked::Start => write!(f, "start the stream"),
            Asked::Stop => write!(f, "stop the stream"),
        }
    }
}

/// Where the stream is, and since when.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Air {
    Off,
    Counting(f64),
    Live(f64),
    Ending(f64),
}

pub struct Show {
    air: Air,
    microphone: bool,
    camera: bool,
    music: bool,
    clips: u32,
    /// When the red key went down.
    held: Option<f64>,
    bars: Vec<NodeId>,
    levels: VecDeque<f32>,
    measured: u64,
}

fn find(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).expect("it's in the page")
}

/// Whether `node` is the element with this id or is in it: a press lands on a key's drawing, say.
fn is_in(doc: &Document, node: NodeId, id: &str) -> bool {
    let of = find(doc, id);
    let mut at = Some(node);
    while at.is_some_and(|n| n != of) {
        at = at.and_then(|n| doc.tree().node(n).parent());
    }
    at.is_some()
}

fn body(doc: &Document) -> NodeId {
    let page = doc.tree().node(find(doc, "voice")).parent();
    page.expect("the voice is in the body")
}

fn say(doc: &mut Document, id: &str, text: &str) {
    let node = find(doc, id);
    doc.set_text(node, text);
}

impl Show {
    pub fn new(doc: &mut Document) -> Show {
        let voice = find(doc, "voice");
        let bars = doc.insert_html(voice, None, &"<i></i>".repeat(BARS));
        Show {
            air: Air::Off,
            microphone: true,
            camera: true,
            music: false,
            clips: 0,
            held: None,
            bars: bars.expect("the voice takes bars"),
            levels: VecDeque::from(vec![0.0; BARS]),
            measured: 0,
        }
    }

    /// Runs before each frame, `time` seconds in: takes in what was pressed, and moves on what goes by the clock.
    pub fn step(&mut self, doc: &mut Document, time: f64) -> Vec<Asked> {
        let mut asked = Vec::new();
        for event in doc.events().to_vec() {
            match event.kind {
                EventKind::Press { .. } if is_in(doc, event.node, "go") => self.held = Some(time),
                EventKind::Release if is_in(doc, event.node, "go") => self.held = None,
                EventKind::Activated => {
                    let id = doc.attr(event.node, "id").unwrap_or_default().to_owned();
                    self.pressed(doc, &id, time, &mut asked);
                }
                _ => {}
            }
        }
        self.go_on(doc, time, &mut asked);
        self.listen(doc, time);
        asked
    }

    fn pressed(&mut self, doc: &mut Document, id: &str, time: f64, asked: &mut Vec<Asked>) {
        match id {
            "mic" => {
                self.microphone = !self.microphone;
                self.switch(doc, id, self.microphone);
                let body = body(doc);
                doc.set_class(body, "muted", !self.microphone);
                asked.push(Asked::Microphone(self.microphone));
            }
            "camera" => {
                self.camera = !self.camera;
                self.switch(doc, id, self.camera);
                asked.push(Asked::Camera(self.camera));
            }
            "music" => {
                self.music = !self.music;
                self.switch(doc, id, self.music);
                asked.push(Asked::Music(self.music));
            }
            "clip" => {
                self.clips += 1;
                say(doc, "clips", &format!("Clip {}", self.clips));
                let flash = find(doc, "flash");
                doc.set_class(flash, "shown", true);
                asked.push(Asked::SaveClip);
            }
            "go" => match self.air {
                Air::Off => self.go_to(doc, Air::Counting(time)),
                Air::Counting(_) => self.go_to(doc, Air::Off),
                Air::Live(_) | Air::Ending(_) => {}
            },
            _ => {
                let picked = id.strip_prefix("scene-");
                let Some(picked) = SCENES.iter().position(|s| Some(*s) == picked) else {
                    return;
                };
                for (i, scene) in SCENES.iter().enumerate() {
                    let node = find(doc, &format!("scene-{scene}"));
                    doc.set_class(node, "on", i == picked);
                }
                let spot = find(doc, "spot");
                doc.set_attr(spot, "style", Some(&format!("--scene: {picked}")));
                asked.push(Asked::Scene(SCENES[picked]));
            }
        }
    }

    fn switch(&self, doc: &mut Document, id: &str, on: bool) {
        let node = find(doc, id);
        doc.set_class(node, "on", on);
        doc.set_class(node, "off", !on);
    }

    fn go_to(&mut self, doc: &mut Document, air: Air) {
        self.air = air;
        let body = body(doc);
        doc.set_class(body, "counting", matches!(air, Air::Counting(_)));
        doc.set_class(body, "live", matches!(air, Air::Live(_)));
        doc.set_class(body, "ending", matches!(air, Air::Ending(_)));
        let live = matches!(air, Air::Live(_));
        say(doc, "air", if live { "LIVE" } else { "OFF AIR" });
        if !live {
            say(doc, "clock", "ready");
            say(doc, "watching", "0");
            say(doc, "clips", "Clip");
            self.clips = 0;
        }
    }

    /// What happens as time goes by.
    fn go_on(&mut self, doc: &mut Document, time: f64, asked: &mut Vec<Asked>) {
        let mut shown = None;
        match self.air {
            Air::Off => {}
            Air::Counting(since) => match time - since - FLOOD {
                t if t < 0.0 => {}
                t if t < 3.0 * NUMBER => shown = Some(["count-3", "count-2", "count-1"][(t / NUMBER) as usize]),
                _ => {
                    self.go_to(doc, Air::Live(time));
                    self.held = None;
                    asked.push(Asked::Start);
                }
            },
            Air::Live(_) if self.held.is_some_and(|h| time - h >= HOLD) => {
                self.go_to(doc, Air::Ending(time));
                asked.push(Asked::Stop);
            }
            Air::Live(since) => {
                let on = (time - since) as u32;
                say(doc, "clock", &format!("{}:{:02}", on / 60, on % 60));
                say(doc, "watching", &(on * 7 / 2 + on % 3).to_string());
            }
            Air::Ending(since) => match time - since - FLOOD {
                t if t < 0.0 => {}
                t if t < BYE => shown = Some("bye"),
                _ => self.go_to(doc, Air::Off),
            },
        }
        for id in ["count-3", "count-2", "count-1", "bye"] {
            let node = find(doc, id);
            doc.set_class(node, "shown", shown == Some(id));
        }
        let flash = find(doc, "flash");
        if doc
            .animation_events()
            .iter()
            .any(|e| e.node == flash && e.kind == ruin::AnimationEventKind::End)
        {
            doc.set_class(flash, "shown", false);
        }
    }

    /// Moves the voice along. No microphone is read: it's made up, like someone who talks and stops for breath.
    fn listen(&mut self, doc: &mut Document, time: f64) {
        let now = (time / MEASURE) as u64;
        if now == self.measured {
            return;
        }
        while self.measured < now {
            self.measured += 1;
            let t = self.measured as f32 * MEASURE as f32;
            let breath = ((t * 1.7).sin() + (t * 0.61).sin() + 0.9).clamp(0.0, 1.0);
            let word = ((t * 11.0).sin() * (t * 7.3).cos()).abs() * 0.8 + (t * 23.0).sin().abs() * 0.2;
            self.levels.pop_front();
            self.levels.push_back(if self.microphone { breath * word } else { 0.0 });
        }
        for (bar, level) in self.bars.iter().zip(&self.levels) {
            doc.set_attr(*bar, "style", Some(&format!("--v: {level:.2}")));
        }
    }
}
