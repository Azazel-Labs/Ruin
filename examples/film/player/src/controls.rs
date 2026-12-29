//! The player's controls: a page of Ruin's laid over the film, and what a viewer's input does to the film.

use ruin::document::{Button, KeyOutcome};
use ruin::dom::NodeId;
use ruin::{Document, Input, Pointer, PointerKind, User, Viewport};

use crate::Picture;
use crate::film::{self, SCENES};
use crate::layout::{Layout, Safe};
use crate::words::{self, LANGS, translated};

/// How long the bar stays after the pointer last moved, in seconds.
const LINGERS: f64 = 2.5;

/// How much of the player's bottom the bar takes, in CSS pixels.
const BAR: f32 = 66.0;

/// How long the film stands still before it says why, in seconds.
const PATIENCE: f64 = 0.35;

/// What a viewer asked for that's the host's to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    FullScreen,
}

/// What keeps the film from getting the files it needs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Trouble {
    #[default]
    None,
    /// The connection is lost, or too poor. It's tried again and again.
    Connection,
    /// The website has another version of the film now, without them.
    Replaced,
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
    /// The press did its work as it came down: it brought the bar back, or closed the menu.
    spent: bool,
    /// The language the film and its controls are in: where it is in [`LANGS`].
    lang: usize,
    /// The language that was chosen, whose fonts aren't here yet.
    coming: Option<usize>,
    /// The film stands still for something that isn't here, since then on the page's clock.
    waits: Option<f64>,
    /// Fetching it failed: how often it says so.
    trouble: Trouble,
    /// The menu of languages is open, with this one next for the keys.
    menu: Option<usize>,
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
    /// Which of [`film::parts`] the film is in.
    part: Option<usize>,
    /// Why the film stands still.
    wait: Option<&'static str>,
}

/// `seconds` as a clock has it: `2:05`.
fn clock(seconds: f64) -> String {
    let s = seconds.max(0.0) as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

/// Whether language `lang` is written with letters Inter hasn't, so that a font of its own is packed.
fn own_font(lang: usize) -> bool {
    let name = format!("words/{}.ttf", LANGS[lang].0);
    film::FILES.iter().any(|f| f.0 == name)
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
        let steps: String = (0..film::parts().count())
            .map(|i| {
                // The steps have a number, and what comes after them has none.
                let number = if i < film::STEPS {
                    format!("<b id=\"step-number-{i}\">{}</b>", i + 1)
                } else {
                    String::new()
                };
                format!(
                    "<button class=\"step\" id=\"step-{i}\">{number}<span id=\"step-name-{i}\">Step</span></button>"
                )
            })
            .collect();
        let languages: String = LANGS
            .iter()
            .enumerate()
            .map(|(i, (_, name))| {
                let font = if own_font(i) { "own" } else { "latin" };
                format!("<button class=\"language {font}\" id=\"language-{i}\">{name}</button>")
            })
            .collect();
        let html = include_str!("controls.html")
            .replace("<div id=\"fill\"></div>", &format!("<div id=\"fill\"></div>{ticks}"))
            .replace("<div id=\"steps\">", &format!("<div id=\"steps\">{steps}"))
            .replace(
                "<div id=\"languages\" class=\"gone\">",
                &format!("<div id=\"languages\" class=\"gone\">{languages}"),
            );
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
            spent: false,
            lang: 0,
            coming: None,
            waits: None,
            trouble: Trouble::None,
            menu: None,
            size: film::SIZE,
            safe: Safe::default(),
            layout: None,
            shown: None,
        };
        controls.class("full", "gone", !full_screen);
        // A film packed for English alone has nothing to choose.
        for id in ["language", "cover-language"] {
            controls.class(id, "gone", LANGS.len() == 1);
        }
        controls.say();
        controls.update();
        controls
    }

    /// Puts the film and the controls in language `lang` of [`LANGS`], once its fonts are here.
    pub fn set_lang(&mut self, lang: usize) {
        self.coming = None;
        if self.lang == lang || lang >= LANGS.len() {
            return;
        }
        if film::missing(None, lang).next().is_some() {
            self.coming = Some(lang);
            return;
        }
        self.class(&format!("language-{}", self.lang), "on", false);
        self.lang = lang;
        self.say();
    }

    pub fn lang(&self) -> usize {
        self.lang
    }

    /// The language that was chosen last, which the film may not be in yet.
    pub fn wanted(&self) -> usize {
        self.coming.unwrap_or(self.lang)
    }

    /// Whether the page moves less, as the viewer asked their system.
    pub fn set_calm(&mut self, calm: bool) {
        let mut preferences = self.doc.media_preferences();
        preferences.reduced_motion = calm;
        self.doc.set_media_preferences(preferences);
    }

    /// The film stands still, or goes on.
    pub fn wait(&mut self, waits: bool, trouble: Trouble) {
        self.waits = waits.then(|| self.waits.unwrap_or(self.clock));
        self.trouble = trouble;
    }

    /// Whether the film stands still for something that isn't here.
    pub fn waits(&self) -> bool {
        self.waits.is_some()
    }

    /// Why the film stands still, or the language that was chosen isn't there, once that takes a while.
    pub fn why(&self) -> Option<&'static str> {
        let long = self.waits.is_some_and(|since| self.clock - since > PATIENCE);
        let english = match self.trouble {
            Trouble::None => "Loading the film",
            Trouble::Connection => "Waiting for the connection",
            Trouble::Replaced => "There’s a newer film. Load the page again.",
        };
        (long || self.coming.is_some() && self.trouble != Trouble::None).then(|| self.said(english))
    }

    /// What the page says for `english`, in the controls' language.
    pub fn said(&self, english: &'static str) -> &'static str {
        translated("player", self.lang, english)
    }

    /// Writes everything on the page in its language, with that language's font.
    fn say(&mut self) {
        if LANGS.len() > 1 {
            let names = "@font-face { font-family: Names; font-weight: 400 900; src: url(words/names.ttf); }\n";
            let css = names.to_string() + &words::css("player", self.lang);
            self.doc.set_stylesheet("language", &css);
            self.doc.load_fonts_with(|src| film::file(src).map(<[u8]>::to_vec));
        }
        let name = self.said("The secret life of a button");
        // Where it takes two lines, the English goes on with "of a button".
        let name = name.replace(
            "The secret life of a button",
            "The\u{a0}secret\u{a0}life of\u{a0}a\u{a0}button",
        );
        self.text("name", &name);
        let about = self.said("{} minutes, drawn as you watch");
        self.text("about", &about.replace("{}", &clock(film::length())));
        for i in 0..film::parts().count() {
            self.text(&format!("step-name-{i}"), film::part_name(i, self.lang));
        }
        self.class("steps", "longer", self.lang > 0);
        self.text("cover-language-name", LANGS[self.lang].1);
        self.class("cover-language-name", "own", own_font(self.lang));
        self.class(&format!("language-{}", self.lang), "on", true);
        self.tip(None);
        // What else it shows is written at the next update.
        self.shown = None;
    }

    /// Opens the menu of languages, at the one that's on, or closes it.
    fn open_menu(&mut self, open: bool) {
        self.at(open.then_some(self.lang).filter(|_| LANGS.len() > 1));
        self.class("languages", "gone", self.menu.is_none());
        self.touched = self.clock;
    }

    /// Marks the language in the menu that the keys are at.
    fn at(&mut self, lang: Option<usize>) {
        for (i, on) in [(self.menu, false), (lang, true)] {
            if let Some(i) = i {
                self.class(&format!("language-{i}"), "at", on);
            }
        }
        self.menu = lang;
    }

    /// A key while the menu is open, at language `at`. Returns whether it was for the menu.
    fn menu_key(&mut self, key: &str, at: usize) -> bool {
        // As many as stand beside the first are a row.
        let top = |i: usize| self.doc.drawn_rect(self.node(&format!("language-{i}"))).map(|r| r.y);
        let row = (1..LANGS.len()).find(|&i| top(i) != top(0)).unwrap_or(1);
        let to = match key {
            "ArrowLeft" => at.checked_sub(1),
            "ArrowRight" => Some(at + 1),
            "ArrowUp" => at.checked_sub(row),
            "ArrowDown" => Some(at + row),
            "Enter" | " " => {
                self.set_lang(at);
                self.open_menu(false);
                return true;
            }
            "Escape" | "l" => {
                self.open_menu(false);
                return true;
            }
            _ => return false,
        };
        self.at(Some(to.filter(|&i| i < LANGS.len()).unwrap_or(at)));
        true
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
        if let Some(lang) = self.coming {
            self.set_lang(lang);
        }
        if self.state.playing && self.seeking.is_none() && self.waits.is_none() {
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
        if let Some(at) = self.menu
            && self.menu_key(key, at)
        {
            return (true, None);
        }
        match key {
            " " | "k" | "Enter" => self.play_pause(),
            "ArrowLeft" => self.seek(self.state.time - 5.0),
            "ArrowRight" => self.seek(self.state.time + 5.0),
            "Home" => self.seek(0.0),
            "m" => self.state.sound = !self.state.sound,
            "c" => self.state.captions = !self.state.captions,
            "l" => self.open_menu(true),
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
        self.spent = touch && self.film_shows() && !self.bar_shows();
        self.touched = self.clock;
        // A press beside the menu closes it, and does nothing else.
        if self.menu.is_some() && !self.over("languages", x, y) {
            self.open_menu(false);
            self.spent = true;
        }
        if self.spent {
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
        if std::mem::take(&mut self.spent) {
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
            } else if is("language") || is("cover-language") {
                self.open_menu(true);
            } else if let Some(lang) = (0..LANGS.len()).find(|i| is(&format!("language-{i}"))) {
                self.set_lang(lang);
                self.open_menu(false);
            } else if is("full") {
                return Some(Ask::FullScreen);
            } else if let Some((_, scene)) = film::parts().enumerate().find(|(i, _)| is(&format!("step-{i}"))) {
                self.seek(film::start(scene));
            }
        } else if self.menu.is_none() && (!self.film_shows() || self.on_film(y)) {
            // The film itself: a click or a tap pauses it. Its cover starts it, beside the button too.
            self.play_pause();
        }
        None
    }

    pub fn pointer_cancelled(&mut self, touch: bool, id: u64) {
        self.doc
            .input(User::FIRST, Input::PointerCancel(pointer(touch, id, 0.0, 0.0)));
        self.seeking = None;
        self.spent = false;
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
        self.menu.is_none() && self.bar_shows() && self.over("seek", x, y)
    }

    fn over(&self, id: &str, x: f32, y: f32) -> bool {
        let r = self.doc.drawn_rect(self.node(id));
        r.is_some_and(|r| (r.x..r.x + r.w).contains(&x) && (r.y..r.y + r.h).contains(&y))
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
        self.text(
            "tip",
            &format!("{}  {}", clock(time), film::name(film::at(time).0, self.lang)),
        );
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
                || self.menu.is_some()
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
        // In the middle of the film, over the panel.
        self.style("wait", &format!("height: {:.2}px", film.bottom()));
        self.style(
            "panel",
            &format!("top: {:.2}px; padding-bottom: {foot}px", film.bottom()),
        );
        let (left, right) = (side + safe.left, side + safe.right);
        self.style(
            "bar",
            &format!("padding: 0 {right}px {}px {left}px", under + safe.bottom),
        );
        let width = (self.size.0 - left - right).min(600.0);
        self.style(
            "languages",
            &format!("right: {right}px; bottom: {}px; width: {width}px", foot + 4.0),
        );
        self.style(
            "cover-language",
            &format!("right: {}px; bottom: {}px", right + 3.0, under + safe.bottom + 5.0),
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
                film::words(self.state.time, self.lang)
            } else {
                ""
            },
            part: film::parts().take_while(|&s| s <= scene).count().checked_sub(1),
            wait: self.why(),
        };
        let was = self.shown.replace(now.clone());
        let changed = |f: &dyn Fn(&Shown) -> bool| was.as_ref().is_none_or(|w| f(w) != f(&now));
        let (cover, bar) = (changed(&|s| s.cover), changed(&|s| s.bar));
        let (playing, sound) = (changed(&|s| s.state.playing), changed(&|s| s.state.sound));
        let captions = changed(&|s| s.state.captions);
        if cover {
            self.class("cover", "gone", !now.cover);
            self.class("bar", "gone", now.cover);
            if now.cover {
                self.text("start-text", self.said(if self.started { "Again" } else { "Play" }));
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
        let part = was.as_ref().and_then(|w| w.part);
        if part != now.part {
            for (i, on) in [(part, false), (now.part, true)] {
                if let Some(i) = i {
                    self.class(&format!("step-{i}"), "on", on);
                }
            }
        }
        if was.as_ref().map(|w| w.wait) != Some(now.wait) {
            self.class("wait", "gone", now.wait.is_none());
            if let Some(why) = now.wait {
                self.text("why", why);
                self.class("ring", "gone", self.trouble == Trouble::Replaced);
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

    /// Whether an element shows.
    #[cfg(test)]
    pub(crate) fn shows(&self, id: &str) -> bool {
        self.doc.drawn_rect(self.node(id)).is_some()
    }

    /// The middle of an element, for the tests to press.
    #[cfg(test)]
    pub(crate) fn middle(&self, id: &str) -> (f32, f32) {
        let r = self.doc.drawn_rect(self.node(id)).expect("it shows");
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    }

    /// What Ruin says is wrong with the page.
    #[cfg(test)]
    pub(crate) fn complaints(&self) -> String {
        let mut wrong = self.doc.diagnostics();
        wrong.extend(self.doc.current().unwrap().diagnostics.iter().cloned());
        self.doc.render_diagnostics(&wrong)
    }

    /// Panics when `inner` isn't in `outer`, `by` pixels from its sides.
    #[cfg(test)]
    pub(crate) fn fits(&self, inner: &str, outer: &str, by: f32, what: &str) {
        let rect = |id: &str| {
            self.doc
                .drawn_rect(self.node(id))
                .unwrap_or_else(|| panic!("{what}: {id} shows"))
        };
        let (i, o) = (rect(inner), rect(outer));
        let fits = i.x >= o.x + by && i.x + i.w <= o.x + o.w - by && i.y >= o.y && i.y + i.h <= o.y + o.h;
        assert!(fits, "{what}: {inner} ({i:?}) fits in {outer} ({o:?})");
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
