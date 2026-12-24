//! The menu itself: a page, what's in it and its picture. Nothing here knows about firmware.

use ruin::paint::cpu;
use ruin::{Document, EventCursor, EventKind, FocusFrom, FrameDelta, Input, Key, Mirror, Pointer, User, Viewport};

/// A system to start, as the menu shows it.
pub struct Entry {
    pub name: String,
    pub place: String,
}

/// What the user picked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Start(usize),
    Setup,
    Restart,
    Off,
}

/// Seconds until the first system starts by itself.
const PATIENCE: f64 = 10.0;

pub struct Menu {
    doc: Document,
    cursor: EventCursor,
    delta: FrameDelta,
    mirror: Mirror,
    renderer: cpu::Renderer,
    size: (u32, u32),
    scale: f32,
    /// When the first system starts, until the user does something.
    starts: Option<f64>,
    entries: usize,
    /// Whether something moved at the last drawing: how it came to rest is still to be drawn.
    moving: bool,
    drawn: bool,
}

impl Menu {
    /// A menu for a screen of `size` pixels.
    pub fn new(entries: &[&Entry], machine: &str, size: (u32, u32)) -> Menu {
        let mut doc = Document::from_html("menu.html", include_str!("menu.html"));
        doc.set_event_log(true);
        // It reads the clock, and Rust has none on most PCs' firmware: asking for one there is a panic.
        doc.set_frame_history(false);
        let list = doc.element_by_id("systems").expect("in the page");
        for (i, entry) in entries.iter().enumerate() {
            let hue = (300 + i * 137) % 360;
            let first: String = entry.name.chars().take(1).collect();
            let html = format!(
                r#"<button class="system" id="s{i}" style="--hue: {hue}"><span class="mark">{}</span><span class="name">{}</span><span class="where">{}</span></button>"#,
                escape(&first),
                escape(&entry.name),
                escape(&entry.place)
            );
            doc.insert_html(list, None, &html).expect("a list");
        }
        let at = doc.element_by_id("machine").expect("in the page");
        doc.set_text(at, machine);
        let first = doc.element_by_id(if entries.is_empty() { "setup" } else { "s0" });
        doc.focus(User::FIRST, first, FocusFrom::Script);
        Menu {
            doc,
            cursor: EventCursor::default(),
            delta: FrameDelta::new(),
            mirror: Mirror::new(),
            renderer: cpu::Renderer::new(),
            size,
            // The page is made for a screen 720 high: a 4K screen gets it three times as big.
            scale: (size.1 as f32 / 720.0).max(1.0),
            starts: (!entries.is_empty()).then_some(PATIENCE),
            entries: entries.len(),
            moving: false,
            drawn: false,
        }
    }

    /// Nothing starts by itself.
    pub fn stay(&mut self) {
        self.starts = None;
    }

    pub fn key(&mut self, key: Key) {
        self.starts = None;
        for down in [true, false] {
            self.doc.input(
                User::FIRST,
                Input::Nav {
                    key,
                    down,
                    shift: false,
                },
            );
        }
    }

    /// The mouse is at `(x, y)`, in screen pixels.
    pub fn pointer(&mut self, x: f32, y: f32, pressed: Option<bool>) {
        self.starts = None;
        let pointer = Pointer::mouse(x / self.scale, y / self.scale);
        self.doc.input(User::FIRST, Input::PointerMove(pointer));
        let button = ruin::Button::Primary;
        match pressed {
            Some(true) => drop(self.doc.input(User::FIRST, Input::PointerDown { pointer, button })),
            Some(false) => drop(self.doc.input(User::FIRST, Input::PointerUp { pointer, button })),
            None => {}
        }
    }

    /// What was picked since the last call, at `time` seconds.
    pub fn picked(&mut self, time: f64) -> Option<Choice> {
        if self.starts.is_some_and(|at| time >= at) {
            self.starts = None;
            return Some(Choice::Start(0));
        }
        let events = self.cursor.read(&self.doc);
        let node = events.iter().find(|e| e.kind == EventKind::Activated)?.node;
        let id = self.doc.attr(node, "id")?;
        match id {
            "setup" => Some(Choice::Setup),
            "restart" => Some(Choice::Restart),
            "off" => Some(Choice::Off),
            _ => id
                .strip_prefix('s')?
                .parse()
                .ok()
                .filter(|i| *i < self.entries)
                .map(Choice::Start),
        }
    }

    /// Brings the picture up to `time` seconds. Returns the parts that changed, each `(x, y, width, height)`.
    pub fn draw(&mut self, time: f64) -> Vec<(u32, u32, u32, u32)> {
        let count = self.doc.element_by_id("count").expect("in the page");
        let text = match self.starts {
            Some(at) => format!("Starting the first one in {} s", (at - time).max(0.0).ceil()),
            None => String::new(),
        };
        self.doc.set_text(count, &text);
        self.doc.set_time(time);
        let damage = self.doc.update(Viewport {
            width: self.size.0 as f32 / self.scale,
            height: self.size.1 as f32 / self.scale,
            auto_height: false,
        });
        let moves = self.doc.is_animating();
        if self.drawn && damage == ruin::Damage::None && !moves && !self.moving {
            return Vec::new();
        }
        self.moving = moves;
        self.drawn = true;
        self.doc.record_delta(&damage, self.scale, &mut self.delta);
        self.doc.give_back_damage(damage);
        self.mirror.apply(&self.delta);
        let whole = self.delta.is_full() || self.delta.splice().is_some();
        self.renderer.set_view(self.size, (0.0, 0.0));
        let changed = (!whole).then_some(self.delta.ranges());
        self.renderer
            .render(&self.mirror.list, &mut self.mirror.glyphs, changed);
        self.renderer.redrawn().collect()
    }

    /// The picture: RGBA, the top row first.
    pub fn pixels(&self) -> &[u8] {
        &self.renderer.image().pixels
    }

    /// What's wrong with the page.
    pub fn problems(&self) -> String {
        self.doc.render_diagnostics(&self.doc.diagnostics())
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;")
}
