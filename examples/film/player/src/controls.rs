//! The player's controls: a page of Ruin's laid over the film, and what a viewer's input does to the film.

use ruin::document::{Button, KeyOutcome};
use ruin::dom::NodeId;
use ruin::{Document, Input, Pointer, PointerKind, User, Viewport};

use crate::Picture;
use crate::film::{self, SCENES};
use crate::layout::{Layout, Safe};

/// How long the bar stays after the pointer last moved, in seconds.
const LINGERS: f64 = 2.5;

/// How much of the player's bottom the bar takes, in CSS pixels.
const BAR: f32 = 66.0;

/// What a viewer asked for that's the host's to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    FullScreen,
}

/// Where the film is, and what the viewer set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State {
    pub time: f64,
    pub playing: bool,
    pub sound: bool,
    pub captions: bool,
}

pub struct Controls {
    doc: Document,
    picture: Picture,
    pub state: State,
    /// The film was started: the cover is away until its end.
    started: bool,
    /// The pointer that's dragging the knob, and whether the film played before it did.
    seeking: Option<(u64, bool)>,
    /// When the viewer last did something, on the page's clock, and its time now.
    touched: f64,
    clock: f64,
    /// The bar was away when the finger came down: its tap only brings it back.
    waking: bool,
    size: (f32, f32),
    safe: Safe,
    /// Where the film is, as the page was last laid out for.
    layout: Option<Layout>,
    shown: Option<Shown>,
}

/// What the page was last made to show.
#[derive(Clone, PartialEq)]
struct Shown {
    state: State,
    cover: bool,
    bar: bool,
    time: String,
    words: &'static str,
    /// The step the film is in, of its six and the way back.
    step: Option<usize>,
}

/// `seconds` as a clock has it: `2:05`.
fn clock(seconds: f64) -> String {
    let s = seconds.max(0.0) as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

impl Controls {
    /// The controls of a film nobody has started. `full_screen` says whether the browser can fill the screen.
    pub fn new(full_screen: bool) -> Controls {
        let length = film::length();
        let ticks: String = (1..SCENES.len())
            .map(|i| {
                format!(
                    "<div class=\"tick\" style=\"left: {:.3}%\"></div>",
                    film::start(i) / length * 100.0
                )
            })
            .collect();
        let steps: String = film::steps()
            .enumerate()
            .map(|(i, scene)| {
                // The six have a number, and the way back has none.
                let title = film::title(scene);
                let (number, name) = match title.split_once(": ") {
                    Some((_, name)) => (format!("<b>{}</b>", i + 1), name),
                    None => (String::new(), title),
                };
                let name = format!("{}{}", name[..1].to_uppercase(), &name[1..]);
                format!("<button class=\"step\" id=\"step-{i}\">{number}{name}</button>")
            })
            .collect();
        let html = include_str!("controls.html")
            .replace("<div id=\"fill\"></div>", &format!("<div id=\"fill\"></div>{ticks}"))
            .replace("<div id=\"steps\">", &format!("<div id=\"steps\">{steps}"));
        let mut controls = Controls {
            doc: Document::from_html("controls.html", &html),
            picture: Picture::new(None),
            state: State {
                time: 0.0,
                playing: false,
                sound: true,
                captions: true,
            },
            started: false,
            seeking: None,
            touched: 0.0,
            clock: 0.0,
            waking: false,
            size: film::SIZE,
            safe: Safe::default(),
            layout: None,
            shown: None,
        };
        let about = format!("{} minutes, drawn as you watch", clock(length));
        controls.text("about", &about);
        controls.class("full", "gone", !full_screen);
        controls.update();
        controls
    }

    fn node(&self, id: &str) -> NodeId {
        self.doc.element_by_id(id).expect("it's in controls.html")
    }

    fn text(&mut self, id: &str, text: &str) {
        let node = self.node(id);
        self.doc.set_text(node, text);
    }

    fn class(&mut self, id: &str, class: &str, on: bool) {
        let node = self.node(id);
        self.doc.set_class(node, class, on);
    }

    fn style(&mut self, id: &str, style: &str) {
        let node = self.node(id);
        self.doc.set_attr(node, "style", Some(style));
    }

    /// Starts, resumes or pauses the film; from its end, plays it again.
    pub fn play_pause(&mut self) {
        if !self.started || self.state.time >= film::length() {
            self.state.time = 0.0;
            self.state.playing = true;
        } else {
            self.state.playing = !self.state.playing;
        }
        self.started = true;
        self.touched = self.clock;
    }

    /// Goes to `time`, in seconds.
    pub fn seek(&mut self, time: f64) {
        self.state.time = time.clamp(0.0, film::length());
        self.started = true;
        self.touched = self.clock;
    }

    /// Moves the film on by `passed` seconds, if it's playing.
    pub fn advance(&mut self, passed: f64) {
        self.clock += passed;
        if self.state.playing && self.seeking.is_none() {
            self.state.time += passed;
            if self.state.time >= film::length() {
                self.state.time = film::length();
                self.state.playing = false;
            }
        }
    }

    /// Whether the film shows, rather than its cover.
    pub fn film_shows(&self) -> bool {
        self.started && (self.state.time < film::length() || self.seeking.is_some())
    }

    /// A key went down, by the browser's name for it. Returns whether it did something, and what's the host's to do.
    pub fn key(&mut self, key: &str) -> (bool, Option<Ask>) {
        match key {
            " " | "k" | "Enter" => self.play_pause(),
            "ArrowLeft" => self.seek(self.state.time - 5.0),
            "ArrowRight" => self.seek(self.state.time + 5.0),
            "Home" => self.seek(0.0),
            "m" => self.state.sound = !self.state.sound,
            "c" => self.state.captions = !self.state.captions,
            "f" => return (true, Some(Ask::FullScreen)),
            _ => return (false, None),
        }
        self.touched = self.clock;
        (true, None)
    }

    /// A pointer moved to (`x`, `y`), in CSS pixels, or left the player.
    pub fn pointer_moved(&mut self, touch: bool, id: u64, x: f32, y: f32) {
        if !touch || self.seeking.is_some() {
            self.touched = self.clock;
        }
        self.doc
            .input(User::FIRST, Input::PointerMove(pointer(touch, id, x, y)));
        match self.seeking {
            Some((dragged_by, _)) if dragged_by == id => {
                let at = self.seek_time(x, y);
                self.state.time = at;
                self.tip(Some(at));
            }
            Some(_) => {}
            None => {
                let over = !touch && self.over_seek(x, y);
                let at = over.then(|| self.seek_time(x, y));
                self.tip(at);
            }
        }
    }

    pub fn pointer_left(&mut self, touch: bool, id: u64) {
        self.doc
            .input(User::FIRST, Input::PointerLeave(pointer(touch, id, -1.0, -1.0)));
        if self.seeking.is_none() {
            self.tip(None);
            // The bar needn't wait for a mouse that's gone. A finger leaves as it lifts.
            if !touch {
                self.touched = self.touched.min(self.clock - LINGERS + 0.4);
            }
        }
    }

    pub fn pointer_down(&mut self, touch: bool, id: u64, x: f32, y: f32) {
        self.waking = touch && self.film_shows() && !self.bar_shows();
        self.touched = self.clock;
        if self.waking {
            return;
        }
        if self.film_shows() && self.over_seek(x, y) {
            self.seeking = Some((id, self.state.playing));
            self.state.time = self.seek_time(x, y);
            let at = self.state.time;
            self.tip(Some(at));
            return;
        }
        let button = Button::Primary;
        let pointer = pointer(touch, id, x, y);
        self.doc.input(User::FIRST, Input::PointerDown { pointer, button });
    }

    /// A pointer came up, which clicks what it went down on.
    pub fn pointer_up(&mut self, touch: bool, id: u64, x: f32, y: f32) -> Option<Ask> {
        self.touched = self.clock;
        if std::mem::take(&mut self.waking) {
            return None;
        }
        if let Some((dragged_by, _)) = self.seeking {
            if dragged_by == id {
                self.seeking = None;
                self.tip(None);
            }
            return None;
        }
        let button = Button::Primary;
        let pointer = pointer(touch, id, x, y);
        let done = self.doc.input(User::FIRST, Input::PointerUp { pointer, button });
        if let KeyOutcome::Activated(node) = done.outcome {
            let is = |id: &str| self.doc.element_by_id(id) == Some(node);
            if is("play") || is("start") {
                self.play_pause();
            } else if is("sound") {
                self.state.sound = !self.state.sound;
            } else if is("captions") {
                self.state.captions = !self.state.captions;
            } else if is("full") {
                return Some(Ask::FullScreen);
            } else if let Some((_, scene)) = film::steps().enumerate().find(|(i, _)| is(&format!("step-{i}"))) {
                self.seek(film::start(scene));
            }
        } else if !self.film_shows() || self.on_film(y) {
            // The film itself: a click or a tap pauses it. Its cover starts it, beside the button too.
            self.play_pause();
        }
        None
    }

    pub fn pointer_cancelled(&mut self, touch: bool, id: u64) {
        self.doc
            .input(User::FIRST, Input::PointerCancel(pointer(touch, id, 0.0, 0.0)));
        self.seeking = None;
        self.waking = false;
        self.tip(None);
    }

    /// The CSS cursor to show.
    pub fn cursor(&self) -> &str {
        if self.film_shows() && !self.bar_shows() {
            "none"
        } else {
            self.doc.cursor(User::FIRST)
        }
    }

    fn on_film(&self, y: f32) -> bool {
        let film = self.film();
        if film.panel {
            return y < film.bottom();
        }
        self.doc.drawn_rect(self.node("bar")).is_none_or(|bar| y < bar.y)
    }

    fn over_seek(&self, x: f32, y: f32) -> bool {
        let seek = self.doc.drawn_rect(self.node("seek"));
        self.bar_shows() && seek.is_some_and(|r| (r.x..r.x + r.w).contains(&x) && (r.y..r.y + r.h).contains(&y))
    }

    fn seek_time(&self, x: f32, y: f32) -> f64 {
        let along = self.doc.fraction_in(self.node("seek"), x, y).map_or(0.0, |f| f.0);
        // Short of the very end, where the cover comes back.
        (f64::from(along.clamp(0.0, 1.0)) * film::length()).min(film::length() - 0.4)
    }

    /// Names the scene at `time` over the bar, or nothing.
    fn tip(&mut self, time: Option<f64>) {
        self.class("tip", "gone", time.is_none());
        let Some(time) = time else { return };
        self.text("tip", &format!("{}  {}", clock(time), film::title(film::at(time).0)));
        let (Some(seek), Some(bar)) = (
            self.doc.drawn_rect(self.node("seek")),
            self.doc.drawn_rect(self.node("bar")),
        ) else {
            return;
        };
        let x = seek.x - bar.x + seek.w * (time / film::length()) as f32;
        self.style(
            "tip",
            &format!("left: {:.1}px", x.clamp(110.0, (self.size.0 - 110.0).max(110.0))),
        );
    }

    /// How far from the film's bottom its subtitles go, in the scenes' pixels: over the bar while it shows. None when
    /// they're off, or in the panel.
    pub fn captions(&self) -> Option<u32> {
        let film = self.film();
        if !self.state.captions || film.panel {
            return None;
        }
        Some(self.over_the_bar())
    }

    /// How far from the film's bottom is clear of the bar, in the scenes' pixels.
    fn over_the_bar(&self) -> u32 {
        let film = self.film();
        if film.panel || !self.bar_shows() {
            return film::LOW;
        }
        let covered = (film.bottom() - (self.size.1 - self.safe.bottom - BAR)) / film.fit();
        film::LOW.max((covered + 12.0).round() as u32)
    }

    /// How far the logo in the film's corner goes in from the right, clear of a phone's round corner, and up, over the
    /// bar, in the scenes' pixels.
    pub fn corner(&self) -> (u32, u32) {
        let film = self.film();
        let round = if film.panel {
            0.0
        } else {
            self.safe.right / 2.0 / film.fit()
        };
        (round.round() as u32, self.over_the_bar() - film::LOW)
    }

    fn bar_shows(&self) -> bool {
        self.film_shows()
            && (self.film().panel
                || !self.state.playing
                || self.seeking.is_some()
                || self.clock - self.touched < LINGERS)
    }

    /// Where the film goes.
    pub fn film(&self) -> Layout {
        Layout::of(self.size, self.safe)
    }

    /// Fits the page to the player.
    fn arrange(&mut self) {
        let film = self.film();
        if self.layout.replace(film) == Some(film) {
            return;
        }
        self.class("panel", "gone", !film.panel);
        let (safe, small) = (self.safe, self.size.0 <= 560.0);
        let (side, under) = if small { (6.0, 6.0) } else { (14.0, 10.0) };
        // The bar is over the panel's foot.
        let foot = if small { 56.0 } else { BAR } + safe.bottom;
        self.style(
            "panel",
            &format!("top: {:.2}px; padding-bottom: {foot}px", film.bottom()),
        );
        let (left, right) = (side + safe.left, side + safe.right);
        self.style(
            "bar",
            &format!("padding: 0 {right}px {}px {left}px", under + safe.bottom),
        );
    }

    fn update(&mut self) {
        self.arrange();
        let panel = self.film().panel;
        let (scene, _) = film::at(self.state.time);
        let length = film::length();
        let now = Shown {
            state: self.state,
            cover: !self.film_shows(),
            bar: self.bar_shows(),
            time: match self.size.0 > 420.0 {
                true => format!("{} / {}", clock(self.state.time), clock(length)),
                false => clock(self.state.time),
            },
            words: if panel && self.state.captions {
                film::words(self.state.time)
            } else {
                ""
            },
            step: film::steps().take_while(|&s| s <= scene).count().checked_sub(1),
        };
        let was = self.shown.replace(now.clone());
        let changed = |f: &dyn Fn(&Shown) -> bool| was.as_ref().is_none_or(|w| f(w) != f(&now));
        let (cover, bar) = (changed(&|s| s.cover), changed(&|s| s.bar));
        let (playing, sound) = (changed(&|s| s.state.playing), changed(&|s| s.state.sound));
        let captions = changed(&|s| s.state.captions);
        if cover {
            self.class("cover", "gone", !now.cover);
            self.class("bar", "gone", now.cover);
            if self.started && now.cover {
                self.text("start-text", "Again");
            }
        }
        if bar {
            self.class("bar", "away", !now.bar);
        }
        if playing {
            self.class("play-icon", "gone", now.state.playing);
            self.class("pause-icon", "gone", !now.state.playing);
        }
        if sound {
            self.class("sound-icon", "off", !now.state.sound);
        }
        if changed(&|s| s.words.is_empty()) || was.as_ref().is_some_and(|w| w.words != now.words) {
            self.text("words", now.words);
        }
        let step = was.as_ref().and_then(|w| w.step);
        if step != now.step {
            for (i, on) in [(step, false), (now.step, true)] {
                if let Some(i) = i {
                    self.class(&format!("step-{i}"), "on", on);
                }
            }
        }
        if captions {
            self.class("captions-icon", "off", !now.state.captions);
        }
        // A bar that's away needn't keep up.
        if now.bar && was.as_ref().is_none_or(|w| w.state.time != now.state.time || !w.bar) {
            let along = now.state.time / length * 100.0;
            self.style("fill", &format!("width: {along:.2}%"));
            self.style("knob", &format!("left: {along:.2}%"));
            self.text("time", &now.time);
        }
    }

    /// Draws the controls over a player `size` CSS pixels large, `scale` device pixels to each. Returns the parts of
    /// [`Controls::image`] drawn again.
    pub fn draw(&mut self, size: (f32, f32), scale: f32) -> Vec<(u32, u32, u32, u32)> {
        self.size = size;
        self.update();
        self.doc.set_time(self.clock);
        self.picture.draw(&mut self.doc, size, scale)
    }

    pub fn image(&self) -> &ruin::Image {
        self.picture.image()
    }

    /// The middle of an element, for the tests to press.
    #[cfg(test)]
    pub(crate) fn middle(&self, id: &str) -> (f32, f32) {
        let r = self.doc.drawn_rect(self.node(id)).expect("it shows");
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    }

    /// Lays the controls out for a player this large, before the first drawing.
    pub fn lay_out(&mut self, size: (f32, f32)) {
        self.lay_out_within(size, Safe::default());
    }

    /// [`Controls::lay_out`] where something covers the player's sides.
    pub fn lay_out_within(&mut self, (width, height): (f32, f32), safe: Safe) {
        self.safe = safe;
        self.size = (width, height);
        self.update();
        let damage = self.doc.update(Viewport {
            width,
            height,
            auto_height: false,
        });
        self.doc.give_back_damage(damage);
        self.picture.forget();
    }
}

fn pointer(touch: bool, id: u64, x: f32, y: f32) -> Pointer {
    let kind = if touch { PointerKind::Touch } else { PointerKind::Mouse };
    Pointer::new(kind, id, x, y)
}
