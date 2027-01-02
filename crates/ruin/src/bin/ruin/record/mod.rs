//! `ruin record`: a page over time, driven by a script of what a user does (glide the pointer, click, drag, type,
//! scroll), drawn frame by frame (on the CPU, or the GPU with `--gpu`) with a pointer on top, and written as an
//! animated WebP (through ffmpeg's libwebp when it's installed, else Ruin's own encoder) or as PNGs.
//!
//! A script is one step a line (or steps separated by `;` with `--do`):
//!
//! ```text
//! # Lines starting with "# " are comments.
//! wait 0.5                 # nothing for half a second
//! move #play 0.4           # glide to the middle of the element with id `play`, over 0.4 s
//! move 320 200             # glide to a point of the page (CSS pixels), over 0.3 s
//! move "Complete":2        # glide to the second element drawn whose text is `Complete`
//! click                    # press and let go where the pointer is
//! click #save 0.5          # glide there, then click
//! drag 500 200 0.6         # press, glide, let go
//! type "Hello there" 0.06  # type it, 0.06 s a character
//! key Enter                # a key, with modifiers like Ctrl+A
//! scroll 400 0.8           # the wheel, 400 px down, eased over 0.8 s
//! resize 520 600 1.5       # the page narrows to 520 by 600 over 1.5 s, at the clip's top left
//! leave                    # the pointer leaves the page
//! key Ctrl+Shift+W         # open the widget inspector, as `ruin view` does; steps aim into it first
//! pad south                # a gamepad's button pressed and let go: up, down, left, right, south (a), east (b)...
//! pad south hold           # the button held down, until `pad south let`
//! stick right 0.9 -0.2     # a stick (left or right) pushed to x, y, each from -1 to 1; `stick right 0 0` lets go
//! spell "iron" 0.12        # type on the player's open on-screen keyboard with the d-pad, 0.12 s a press
//! player 2                 # the steps below are player 2's, from the clip's start, beside the others'
//! ```
//!
//! Each player's steps run at once with the others': a script for split screen gives each its own `player`
//! section. Only player 1 has a pointer drawn.

mod cursor;
mod ffmpeg;
mod inspect;
mod pads;
pub mod webp;

use crate::samples::PageFrom;
use std::path::{Path, PathBuf};

use ruin::{Button, Damage, Document, Input, KeyEvent, Modifiers, PadAxis, PadButton, Pointer, User, Viewport};

use crate::samples;

/// What `ruin record` was asked for.
pub struct Options {
    pub page: PathBuf,
    pub out: Option<PathBuf>,
    pub viewport: Viewport,
    pub scale: f32,
    pub fps: u32,
    pub seconds: Option<f64>,
    pub script: String,
    pub quality: webp::Quality,
    pub cursor: bool,
    pub system_fonts: bool,
    /// Type into text fields on Ruin's own on-screen keyboard, opened by Enter or a click.
    pub on_screen_keyboard: bool,
    /// The layout of every player's on-screen keyboard, when given.
    pub keyboard_layout: Option<ruin::KeyboardLayout>,
    /// Draw with the GPU renderer instead of the CPU's.
    pub gpu: bool,
    pub encoder: Encoder,
    /// The system and color scheme the page is drawn for.
    pub look: crate::Look,
    /// What a page in `.rnx` files is given.
    pub rnx: crate::rnx::Given,
}

/// What writes an animated WebP.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Encoder {
    /// ffmpeg if it's installed with libwebp, else the built-in one.
    Auto,
    Ffmpeg,
    Builtin,
}

/// Where the frames go.
enum Sink {
    Pngs(PathBuf),
    Builtin(webp::AnimatedWebp),
    Ffmpeg(ffmpeg::Ffmpeg),
}

/// One step of a script.
#[derive(Clone, Debug, PartialEq)]
enum Step {
    Wait(f64),
    Move(Target, f64),
    Click(Option<Target>, f64),
    Down,
    Up,
    Drag(Target, f64),
    Type(String, f64),
    Key(String),
    Scroll(f32, f64),
    Resize(f32, f32, f64),
    Leave,
    Pad(PadButton),
    /// A button held (`true`) or let go.
    PadHold(PadButton, bool),
    Stick(PadAxis, PadAxis, f32, f32),
    Spell(String, f64),
}

/// Where the pointer goes: a point of the page, or the middle of an element.
#[derive(Clone, Debug, PartialEq)]
enum Target {
    Point(f32, f32),
    Element(String),
    /// The `n`th element drawn (from 1, in page order) whose text, its spaces collapsed, is this.
    Text(String, usize),
}

/// A word of a step. A quoted one is a string, for typing or for text to find on the page; `"Save":2` is its
/// second place.
#[derive(Clone, Debug)]
struct Word {
    text: String,
    quoted: Option<usize>,
}

/// How long a step takes, when the script doesn't say.
const GLIDE: f64 = 0.35;
const HOLD: f64 = 0.12;
const PER_CHARACTER: f64 = 0.07;
const KEY: f64 = 0.15;
const SCROLL: f64 = 0.6;
const RESIZE: f64 = 1.0;
/// A press of a spelling on the d-pad.
const PRESS: f64 = 0.14;
/// How long the clip runs past its script's last step, for what that started to finish.
const TAIL: f64 = 0.8;
/// The longest a clip runs on past its estimate, waiting for its players to finish.
const LONGEST: f64 = 300.0;

/// Splits a line into words, a quoted string being one.
fn words(line: &str) -> Result<Vec<Word>, String> {
    let mut out = Vec::new();
    let mut chars = line.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else if c == '"' {
            chars.next();
            let mut s = String::new();
            loop {
                match chars.next() {
                    Some('"') => break,
                    Some('\\') => s.extend(chars.next()),
                    Some(c) => s.push(c),
                    None => return Err(format!("`{line}`: a quote that isn't closed")),
                }
            }
            // `"text":n`, the nth place the text is.
            let mut nth = 1;
            if chars.peek() == Some(&':') {
                chars.next();
                let mut digits = String::new();
                while let Some(&d) = chars.peek().filter(|d| d.is_ascii_digit()) {
                    digits.push(d);
                    chars.next();
                }
                nth = digits
                    .parse()
                    .ok()
                    .filter(|&n| n > 0)
                    .ok_or_else(|| format!("`{line}`: expected a count from 1 after `\"{s}\":`"))?;
            }
            out.push(Word {
                text: s,
                quoted: Some(nth),
            });
        } else {
            let mut s = String::new();
            while let Some(&c) = chars.peek() {
                if c.is_whitespace() {
                    break;
                }
                s.push(c);
                chars.next();
            }
            out.push(Word { text: s, quoted: None });
        }
    }
    Ok(out)
}

/// Reads a script.
/// A line's steps: split at each `;` that isn't inside quotes.
fn split_steps(line: &str) -> Vec<&str> {
    let (mut parts, mut start, mut quoted) = (Vec::new(), 0, false);
    for (i, c) in line.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ';' if !quoted => {
                parts.push(&line[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&line[start..]);
    parts
}

fn parse(script: &str) -> Result<Vec<(User, Vec<Step>)>, String> {
    let mut players: Vec<(User, Vec<Step>)> = vec![(User::FIRST, Vec::new())];
    let mut at = 0;
    // A comment is a whole line; steps on a line are split at semicolons outside quotes.
    let lines = script
        .lines()
        .map(str::trim)
        .filter(|l| *l != "#" && !l.starts_with("# "));
    for (n, line) in lines.flat_map(split_steps).enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let w = words(line)?;
        let bad = |why: &str| format!("step {} `{line}`: {why}", n + 1);
        let num = |s: &Word| {
            s.text
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .ok_or_else(|| bad("expected a number"))
        };
        // A page's width or height: at least a pixel.
        let size = |s: &Word| {
            num(s)
                .ok()
                .filter(|v| *v >= 1.0)
                .map(|v| v as f32)
                .ok_or_else(|| bad("expected a size of at least 1"))
        };
        // A target and the seconds after it: `#id [s]`, `"text"[:n] [s]` or `x y [s]`.
        let target = |rest: &[Word], default: f64| -> Result<(Target, f64), String> {
            match rest {
                [w, more @ ..] if w.quoted.is_some() || w.text.starts_with('#') => {
                    let s = more.first().map(num).transpose()?.unwrap_or(default);
                    let t = match w.quoted {
                        Some(n) => Target::Text(w.text.clone(), n),
                        None => Target::Element(w.text[1..].to_string()),
                    };
                    Ok((t, s))
                }
                [x, y, more @ ..] => {
                    let s = more.first().map(num).transpose()?.unwrap_or(default);
                    Ok((Target::Point(num(x)? as f32, num(y)? as f32), s))
                }
                _ => Err(bad("expected #id, \"text\" or x y")),
            }
        };
        let step = match (w[0].text.as_str(), &w[1..]) {
            ("player", [n]) => {
                let user = n
                    .text
                    .parse::<u8>()
                    .ok()
                    .and_then(User::new)
                    .ok_or_else(|| bad("expected a player from 1 to 8"))?;
                at = match players.iter().position(|(u, _)| *u == user) {
                    Some(i) => i,
                    None => {
                        players.push((user, Vec::new()));
                        players.len() - 1
                    }
                };
                continue;
            }
            ("pad", [b]) => Step::Pad(pads::button(&b.text).ok_or_else(|| {
                bad("expected a pad button: up, down, left, right, south, east, west, north, lb, rb, lt, rt, select, start")
            })?),
            ("pad", [b, how]) => {
                let button = pads::button(&b.text).ok_or_else(|| bad("expected a pad button"))?;
                match &*how.text {
                    "hold" => Step::PadHold(button, true),
                    "let" => Step::PadHold(button, false),
                    _ => return Err(bad("expected hold or let")),
                }
            }
            ("stick", [which, x, y]) => {
                let (ax, ay) = match &*which.text {
                    "left" => (PadAxis::LeftX, PadAxis::LeftY),
                    "right" => (PadAxis::RightX, PadAxis::RightY),
                    _ => return Err(bad("expected left or right")),
                };
                Step::Stick(ax, ay, num(x)? as f32, num(y)? as f32)
            }
            ("spell", [text]) => Step::Spell(text.text.clone(), PRESS),
            ("spell", [text, s]) => Step::Spell(text.text.clone(), num(s)?),
            ("wait", [s]) => Step::Wait(num(s)?),
            ("move", rest) => {
                let (t, s) = target(rest, GLIDE)?;
                Step::Move(t, s)
            }
            ("click", []) => Step::Click(None, 0.0),
            ("click", rest) => {
                let (t, s) = target(rest, GLIDE)?;
                Step::Click(Some(t), s)
            }
            ("down", []) => Step::Down,
            ("up", []) => Step::Up,
            ("drag", rest) => {
                let (t, s) = target(rest, GLIDE * 2.0)?;
                Step::Drag(t, s)
            }
            ("type", [text]) => Step::Type(text.text.clone(), PER_CHARACTER),
            ("type", [text, s]) => Step::Type(text.text.clone(), num(s)?),
            ("key", [k]) => Step::Key(k.text.clone()),
            ("scroll", [dy]) => Step::Scroll(num(dy)? as f32, SCROLL),
            ("scroll", [dy, s]) => Step::Scroll(num(dy)? as f32, num(s)?),
            ("resize", [w, h]) => Step::Resize(size(w)?, size(h)?, RESIZE),
            ("resize", [w, h, s]) => Step::Resize(size(w)?, size(h)?, num(s)?),
            ("leave", []) => Step::Leave,
            _ => {
                return Err(bad(
                    "expected wait, move, click, down, up, drag, type, key, scroll, resize, leave, pad, spell or player",
                ));
            }
        };
        if let Step::Wait(s)
        | Step::Move(_, s)
        | Step::Drag(_, s)
        | Step::Scroll(_, s)
        | Step::Type(_, s)
        | Step::Spell(_, s) = &step
            && *s < 0.0
        {
            return Err(bad("seconds can't be negative"));
        }
        players[at].1.push(step);
    }
    Ok(players)
}

/// A key as `Ctrl+Shift+A`: its DOM key value and code, and modifiers.
fn key(name: &str) -> (String, String, Modifiers) {
    let mut mods = Modifiers::NONE;
    let mut parts: Vec<&str> = name.split('+').collect();
    let last = parts.pop().unwrap_or_default();
    for m in parts {
        match m.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => mods.ctrl = true,
            "shift" => mods.shift = true,
            "alt" => mods.alt = true,
            "meta" | "cmd" | "super" => mods.meta = true,
            _ => {}
        }
    }
    let (key, code) = match last.chars().count() {
        1 => {
            let c = last.chars().next().unwrap();
            let key = if mods.shift {
                c.to_uppercase().to_string()
            } else {
                c.to_lowercase().to_string()
            };
            let code = if c.is_ascii_alphabetic() {
                format!("Key{}", c.to_ascii_uppercase())
            } else if c.is_ascii_digit() {
                format!("Digit{c}")
            } else if c == ' ' {
                "Space".into()
            } else {
                String::new()
            };
            (key, code)
        }
        _ => (last.to_string(), last.to_string()),
    };
    (key, code, mods)
}

fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

/// The pointer going from one point to another: it starts with its step, and ends before a click's hold.
#[derive(Clone, Copy)]
struct Glide {
    from: (f32, f32),
    to: (f32, f32),
    ends: f64,
}

/// The pointer, and what's under way.
struct Player {
    /// Whose steps they are.
    user: User,
    steps: Vec<Step>,
    next: usize,
    /// When the step under way started, and when it ends.
    started: f64,
    ends: f64,
    /// The pointer: where it is, whether it's on the page and pressed.
    x: f32,
    y: f32,
    shown: bool,
    pressed: bool,
    /// A glide under way.
    glide: Option<Glide>,
    /// A press planned at the end of a glide (`click #id`), and a release after its hold.
    click_at: Option<f64>,
    release_at: Option<f64>,
    /// Text being typed: its characters, how many are typed, and the seconds a character.
    typing: Option<(Vec<char>, usize, f64)>,
    /// A scroll under way: pixels in all, and how many have gone.
    scroll: Option<(f32, f32)>,
    /// Where and when clicks happened, for the ripples.
    clicks: Vec<(f32, f32, f64)>,
    /// The page's size, and a resize under way: from what size to what.
    size: (f32, f32),
    resize: Option<((f32, f32), (f32, f32))>,
    /// The widget inspector, when a step opens it.
    inspect: inspect::Inspect,
    /// Typing under way on the player's on-screen keyboard.
    spell: Option<pads::Spell>,
}

impl Player {
    fn new(user: User, steps: Vec<Step>, viewport: Viewport) -> Player {
        Player {
            user,
            steps,
            next: 0,
            started: 0.0,
            ends: 0.0,
            x: viewport.width * 0.62,
            y: viewport.height * 0.86,
            shown: false,
            pressed: false,
            glide: None,
            click_at: None,
            release_at: None,
            typing: None,
            scroll: None,
            clicks: Vec::new(),
            size: (viewport.width, viewport.height),
            resize: None,
            inspect: inspect::Inspect::default(),
            spell: None,
        }
    }

    /// Sends the page what the player did: through the inspector for player 1, who has it.
    fn send(&mut self, doc: &mut Document, input: Input<'_>) {
        if self.user == User::FIRST {
            self.inspect.send(doc, input);
        } else {
            doc.input(self.user, input);
        }
    }

    /// Presses and lets go a pad button.
    fn pad(&mut self, doc: &mut Document, button: PadButton) {
        self.send(doc, Input::Pad { button, down: true });
        self.send(doc, Input::Pad { button, down: false });
    }

    /// Whether the player's steps are all done at `t`.
    fn done(&self, t: f64) -> bool {
        self.next >= self.steps.len() && !self.busy() && t >= self.ends
    }

    fn busy(&self) -> bool {
        self.glide.is_some()
            || self.scroll.is_some()
            || self.resize.is_some()
            || self.typing.is_some()
            || self.click_at.is_some()
            || self.release_at.is_some()
            || self.spell.is_some()
    }

    fn pointer(&self) -> Pointer {
        Pointer::mouse(self.x, self.y)
    }

    /// Where `target` is: in the open inspector's panel if it's there, else on the page.
    fn resolve(&self, doc: &Document, target: &Target) -> Result<(f32, f32), String> {
        match self.inspect.document().map(|panel| find(panel, target)) {
            Some(Ok(at)) => Ok(at),
            _ => find(doc, target),
        }
    }

    fn press(&mut self, doc: &mut Document, t: f64) {
        self.pressed = true;
        self.clicks.push((self.x, self.y, t));
        self.send(
            doc,
            Input::PointerDown {
                pointer: self.pointer(),
                button: Button::Primary,
            },
        );
    }

    fn release(&mut self, doc: &mut Document) {
        self.pressed = false;
        self.send(
            doc,
            Input::PointerUp {
                pointer: self.pointer(),
                button: Button::Primary,
            },
        );
    }

    /// Moves everything under way to time `t`, sending the page what happens, and starts the steps due.
    fn advance(&mut self, doc: &mut Document, t: f64) -> Result<(), String> {
        loop {
            // What's under way.
            if let Some(Glide { from, to, ends }) = self.glide {
                let k = if ends > self.started {
                    ease((t - self.started) / (ends - self.started))
                } else {
                    1.0
                };
                self.x = from.0 + (to.0 - from.0) * k as f32;
                self.y = from.1 + (to.1 - from.1) * k as f32;
                self.send(doc, Input::PointerMove(self.pointer()));
                if t >= ends {
                    self.glide = None;
                }
            }
            if let Some((total, gone)) = &mut self.scroll {
                let k = if self.ends > self.started {
                    ease((t - self.started) / (self.ends - self.started))
                } else {
                    1.0
                };
                let now = *total * k as f32;
                let dy = now - *gone;
                *gone = now;
                if dy != 0.0 {
                    self.send(doc, Input::Wheel { dx: 0.0, dy });
                }
                if t >= self.ends {
                    self.scroll = None;
                }
            }
            if let Some((from, to)) = self.resize {
                let k = if self.ends > self.started {
                    ease((t - self.started) / (self.ends - self.started)) as f32
                } else {
                    1.0
                };
                self.size = (
                    (from.0 + (to.0 - from.0) * k).round(),
                    (from.1 + (to.1 - from.1) * k).round(),
                );
                if t >= self.ends {
                    self.resize = None;
                }
            }
            if let Some((chars, mut done, per)) = self.typing.take() {
                // The first character as the step starts, then one every `per` seconds.
                let due = (((t - self.started) / per.max(1e-6)).floor() as usize + 1).min(chars.len());
                while done < due {
                    let c = chars[done];
                    done += 1;
                    let typed = c.to_string();
                    let (_, code, _) = key(&typed);
                    let mut mods = Modifiers::NONE;
                    mods.shift = c.is_uppercase();
                    self.send(doc, Input::Key(KeyEvent::down(&typed, &code).with_mods(mods)));
                    self.send(doc, Input::Text(&typed));
                    self.send(doc, Input::Key(KeyEvent::up(&typed, &code).with_mods(mods)));
                }
                if done < chars.len() {
                    self.typing = Some((chars, done, per));
                }
            }
            if let Some(mut spell) = self.spell.take() {
                let mut done = false;
                while t >= spell.next_at {
                    match spell.next(doc, self.user)? {
                        Some(button) => {
                            self.pad(doc, button);
                            spell.next_at += spell.per;
                        }
                        None => {
                            done = true;
                            break;
                        }
                    }
                }
                if !done {
                    self.spell = Some(spell);
                }
            }
            if let Some(at) = self.click_at
                && t >= at
            {
                self.click_at = None;
                self.press(doc, at);
                self.release_at = Some(at + HOLD);
            }
            if let Some(at) = self.release_at
                && t >= at
            {
                self.release_at = None;
                self.release(doc);
            }
            // The next step, once this one's done.
            if self.busy() || t < self.ends || self.next >= self.steps.len() {
                return Ok(());
            }
            let start = self.ends;
            let step = self.steps[self.next].clone();
            self.next += 1;
            self.started = start;
            self.ends = start;
            let click = matches!(step, Step::Click(..));
            match step {
                Step::Wait(s) => self.ends = start + s,
                Step::Move(target, s) | Step::Click(Some(target), s) => {
                    let to = self.resolve(doc, &target)?;
                    self.shown = true;
                    self.glide = Some(Glide {
                        from: (self.x, self.y),
                        to,
                        ends: start + s,
                    });
                    self.ends = start + s;
                    if click {
                        self.click_at = Some(self.ends);
                        self.ends += HOLD;
                    }
                }
                Step::Click(None, _) => {
                    self.shown = true;
                    self.click_at = Some(start);
                    self.ends = start + HOLD;
                }
                Step::Down => {
                    self.shown = true;
                    self.press(doc, start);
                }
                Step::Up => self.release(doc),
                Step::Drag(target, s) => {
                    let to = self.resolve(doc, &target)?;
                    self.shown = true;
                    self.press(doc, start);
                    self.glide = Some(Glide {
                        from: (self.x, self.y),
                        to,
                        ends: start + s,
                    });
                    self.ends = start + s;
                    self.release_at = Some(self.ends);
                }
                Step::Type(text, per) => {
                    self.typing = Some((text.chars().collect(), 0, per));
                    self.ends = start + per * text.chars().count() as f64;
                }
                Step::Key(name) => {
                    let (k, code, mods) = key(&name);
                    self.send(doc, Input::Key(KeyEvent::down(&k, &code).with_mods(mods)));
                    if k.chars().count() == 1 && !mods.ctrl && !mods.alt && !mods.meta {
                        self.send(doc, Input::Text(&k));
                    }
                    self.send(doc, Input::Key(KeyEvent::up(&k, &code).with_mods(mods)));
                    self.ends = start + KEY;
                }
                Step::Scroll(dy, s) => {
                    self.scroll = Some((dy, 0.0));
                    self.ends = start + s;
                }
                Step::Resize(w, h, s) => {
                    self.resize = Some((self.size, (w, h)));
                    self.ends = start + s;
                }
                Step::Pad(button) => {
                    self.pad(doc, button);
                    self.ends = start + KEY;
                }
                Step::PadHold(button, down) => {
                    self.send(doc, Input::Pad { button, down });
                    self.ends = start + KEY;
                }
                Step::Stick(ax, ay, x, y) => {
                    self.send(doc, Input::Axis { axis: ax, value: x });
                    self.send(doc, Input::Axis { axis: ay, value: y });
                    self.ends = start + KEY;
                }
                Step::Spell(text, per) => {
                    self.spell = Some(pads::Spell::new(doc, self.user, &text, per, start)?);
                }
                Step::Leave => {
                    self.shown = false;
                    self.send(doc, Input::PointerLeave(self.pointer()));
                }
            }
        }
    }

    /// How long the script runs.
    fn length(&self) -> f64 {
        self.steps
            .iter()
            .map(|s| match s {
                Step::Wait(s) | Step::Move(_, s) | Step::Drag(_, s) | Step::Scroll(_, s) | Step::Resize(_, _, s) => *s,
                Step::Click(_, s) => s + HOLD,
                Step::Type(text, per) => per * text.chars().count() as f64,
                Step::Key(_) | Step::Pad(_) | Step::PadHold(..) | Step::Stick(..) => KEY,
                Step::Spell(text, per) => pads::Spell::estimate(text, *per),
                Step::Down | Step::Up | Step::Leave => 0.0,
            })
            .sum()
    }
}

/// Where `target` is on `doc`: a point, or the middle of an element.
fn find(doc: &Document, target: &Target) -> Result<(f32, f32), String> {
    match target {
        Target::Point(x, y) => Ok((*x, *y)),
        Target::Element(id) => {
            let node = doc
                .element_by_id(id)
                .ok_or_else(|| format!("no element with id `{id}` to move to"))?;
            let r = doc
                .drawn_rect(node)
                .ok_or_else(|| format!("`#{id}` isn't drawn, so there's nowhere to move to"))?;
            Ok((r.x + r.w / 2.0, r.y + r.h / 2.0))
        }
        Target::Text(text, n) => {
            let want: Vec<&str> = text.split_whitespace().collect();
            let tree = doc.tree();
            let found = tree
                .descendants(tree.root())
                .filter(|&t| {
                    tree.get(t)
                        .and_then(|t| t.text())
                        .is_some_and(|s| s.split_whitespace().eq(want.iter().copied()))
                })
                .filter_map(|t| tree.get(t)?.parent())
                .filter_map(|e| doc.drawn_rect(e))
                .filter(|r| r.w > 0.0 && r.h > 0.0)
                .nth(n - 1);
            let r = found.ok_or_else(|| match n {
                1 => format!("no element drawn with the text `{text}` to move to"),
                _ => format!("fewer than {n} elements drawn with the text `{text}`"),
            })?;
            Ok((r.x + r.w / 2.0, r.y + r.h / 2.0))
        }
    }
}

/// Runs `ruin record`.
pub fn run(o: &Options) -> Result<(), String> {
    let scripts = parse(&o.script)?;
    if o.viewport.auto_height {
        return Err("record draws a fixed size: give --size WxH".into());
    }
    let name = o.page.to_string_lossy().into_owned();
    let built = samples::SAMPLES.iter().any(|(n, html)| *n == name && html.is_empty()) && !o.page.exists();
    let mut app: Option<Box<dyn samples::App>> = None;
    let mut doc = if built {
        samples::document(&name, "")
    } else if crate::rnx::is_one(&o.page) {
        let (doc, page) = o.rnx.open(&o.page)?;
        app = Some(Box::new(page));
        doc
    } else {
        Document::open(&o.page).map_err(|e| format!("can't read {}: {e}", o.page.display()))?
    };
    doc.set_system_fonts(o.system_fonts);
    o.look.apply(&mut doc, o.scale);
    samples::add_fallback_fonts(&mut doc);
    doc.set_effects(samples::effects());
    doc.set_layouts(samples::layouts());
    for (user, _) in &scripts {
        if o.on_screen_keyboard {
            doc.set_keyboard_mode(*user, ruin::KeyboardMode::OnScreen);
        }
        if let Some(layout) = o.keyboard_layout {
            doc.set_keyboard_layout(*user, layout);
        }
    }
    if app.is_none() {
        app = samples::app_name(&o.page, PageFrom::when(built)).and_then(|n| samples::app(&n, &mut doc));
    }
    let canvases = app.as_mut().and_then(|app| app.canvases(&mut doc));
    let full = (o.viewport.width, o.viewport.height);
    for step in scripts.iter().flat_map(|(_, steps)| steps) {
        if let Step::Resize(w, h, _) = step
            && (*w > full.0 || *h > full.1)
        {
            return Err(format!(
                "`resize {w} {h}` is bigger than the clip, {} by {}: give --size",
                full.0, full.1
            ));
        }
    }
    let mut players: Vec<Player> = scripts
        .into_iter()
        .map(|(user, steps)| Player::new(user, steps, o.viewport))
        .collect();
    let longest = players.iter().map(Player::length).fold(0.0, f64::max);
    let fps = f64::from(o.fps);
    let mut frames = (o.seconds.unwrap_or(longest + TAIL) * fps).round().max(1.0) as usize;
    // Player 1, whose pointer is drawn and who has the inspector and resizes the page.
    let first = 0;

    let out = o.out.clone().unwrap_or_else(|| o.page.with_extension("webp"));
    let (width, height) = (
        (o.viewport.width * o.scale).round() as u32,
        (o.viewport.height * o.scale).round() as u32,
    );
    // A folder: named with no extension, with a trailing slash, or one that's already there.
    let named_folder = o.out.as_ref().is_some_and(|p| {
        let text = p.as_os_str().to_string_lossy();
        text.ends_with('/') || text.ends_with('\\') || p.is_dir()
    });
    let mut sink = if out.extension().is_none() || named_folder {
        std::fs::create_dir_all(&out).map_err(|e| format!("can't make {}: {e}", out.display()))?;
        Sink::Pngs(out.clone())
    } else {
        let ffmpeg = match o.encoder {
            Encoder::Builtin => false,
            Encoder::Ffmpeg if !ffmpeg::available() => {
                return Err("--encoder ffmpeg needs ffmpeg on the path, built with libwebp".into());
            }
            Encoder::Ffmpeg => true,
            Encoder::Auto => ffmpeg::available(),
        };
        if ffmpeg {
            Sink::Ffmpeg(ffmpeg::Ffmpeg::start(&out, width, height, o.fps, o.quality)?)
        } else {
            Sink::Builtin(webp::AnimatedWebp::new(width, height, o.quality))
        }
    };
    let mut gpu = if o.gpu {
        let (device, queue) = ruin::gpu::headless_device().ok_or("no GPU adapter for --gpu")?;
        Some((device, queue))
    } else {
        None
    };
    // The page's renderer, and the inspector panel's: each document has its own glyphs.
    let (mut page_renderer, mut panel_renderer) = (None, None);
    let mut reported = false;
    let mut i = 0;
    while i < frames {
        let t = i as f64 / fps;
        doc.set_time(t);
        // Input goes to the page as it was laid out last.
        if i > 0 {
            for player in &mut players {
                player.advance(&mut doc, t)?;
            }
        }
        let viewport = Viewport {
            width: players[first].size.0,
            height: players[first].size.1,
            auto_height: false,
        };
        if let Some(app) = &mut app {
            doc.set_viewport(viewport);
            app.frame(&mut doc, t);
        }
        let mut changed = doc.update(viewport) != Damage::None;
        if i == 0 {
            // The first frame lays out what the first steps aim at.
            for player in &mut players {
                player.advance(&mut doc, t)?;
            }
            changed |= doc.update(viewport) != Damage::None;
        }
        if !reported {
            let diagnostics = doc.diagnostics();
            if !diagnostics.is_empty() {
                eprint!("{}", doc.render_diagnostics(&diagnostics));
            }
            reported = true;
        }
        let mut image = paint(&mut doc, &mut gpu, &mut page_renderer, canvases.as_deref(), o.scale)?;
        image.over(ruin::style::values::Color::WHITE);
        let player = &mut players[first];
        if let Some(panel) = player.inspect.update(&mut doc, changed, viewport, o.scale) {
            let panel = paint(panel, &mut gpu, &mut panel_renderer, None, o.scale)?;
            layer(&mut image, &panel);
        }
        if (image.width, image.height) != (width, height) && player.size != full {
            image = framed(&image, width, height, o.scale);
        }
        if o.cursor {
            cursor::draw(&mut image, player, t, o.scale);
        }
        if (image.width, image.height) != (width, height) {
            return Err(format!(
                "frame {i} is {}x{}, not {width}x{height}",
                image.width, image.height
            ));
        }
        match &mut sink {
            Sink::Pngs(dir) => {
                let path = dir.join(format!("{i:05}.png"));
                crate::write_png(&path, image.width, image.height, &image.pixels)?;
            }
            Sink::Builtin(clip) => clip.frame(&image.pixels, ms(t))?,
            Sink::Ffmpeg(ffmpeg) => ffmpeg.frame(&image.pixels)?,
        }
        // How long a spelling takes is only known as it goes: with no --seconds, the clip runs on until every
        // player is done, and a little past.
        if o.seconds.is_none() && !players.iter().all(|p| p.done(t)) {
            frames = frames
                .max(((t + TAIL) * fps).round() as usize + 1)
                .min((LONGEST * fps) as usize);
        }
        i += 1;
    }
    let seconds = frames as f64 / fps;
    let size = |path: &Path| std::fs::metadata(path).map_or(0, |m| m.len()).div_ceil(1024);
    match sink {
        Sink::Pngs(dir) => eprintln!(
            "wrote {frames} frames to {} ({width}x{height}, {} fps)",
            dir.display(),
            o.fps
        ),
        Sink::Builtin(clip) => {
            let (file, stored) = clip.finish(ms(seconds));
            write(&out, &file)?;
            eprintln!(
                "wrote {} ({width}x{height}, {seconds:.1} s, {frames} frames at {} fps, {stored} stored, {} KB)",
                out.display(),
                o.fps,
                size(&out)
            );
        }
        Sink::Ffmpeg(ffmpeg) => {
            ffmpeg.finish()?;
            eprintln!(
                "wrote {} with ffmpeg ({width}x{height}, {seconds:.1} s, {frames} frames at {} fps, {} KB)",
                out.display(),
                o.fps,
                size(&out)
            );
        }
    }
    Ok(())
}

type Gpu = (wgpu::Device, wgpu::Queue);

/// `doc`'s current frame drawn at `scale`, `canvases` drawing its canvases: on the GPU with `renderer` (made at
/// the first frame) when there's one, else on the CPU.
fn paint(
    doc: &mut Document,
    gpu: &mut Option<Gpu>,
    renderer: &mut Option<ruin::gpu::Renderer>,
    canvases: Option<&dyn samples::Canvases>,
    scale: f32,
) -> Result<ruin::paint::cpu::Image, String> {
    if let Some((device, queue)) = gpu {
        let list = doc
            .current()
            .ok_or("the page drew no frame")?
            .display_list
            .scaled(scale);
        let renderer =
            renderer.get_or_insert_with(|| ruin::gpu::Renderer::new(device, wgpu::TextureFormat::Rgba8Unorm));
        let image = crate::canvases::gpu_image(renderer, (device, queue), &list, doc.engine_mut(), canvases, scale);
        return Ok(image);
    }
    let (frame, engine) = doc.current_with_engine().ok_or("the page drew no frame")?;
    Ok(if scale == 1.0 {
        crate::canvases::cpu_image(&frame.display_list, engine, canvases, scale)
    } else {
        crate::canvases::cpu_image(&frame.display_list.scaled(scale), engine, canvases, scale)
    })
}

/// `top`, straight alpha, drawn over the opaque `under` (the inspector's panel over the page).
fn layer(under: &mut ruin::paint::cpu::Image, top: &ruin::paint::cpu::Image) {
    let (under, top) = (under.pixels.as_chunks_mut::<4>().0, top.pixels.as_chunks::<4>().0);
    for (u, t) in under.iter_mut().zip(top) {
        let a = u32::from(t[3]);
        for k in 0..3 {
            u[k] = ((u32::from(t[k]) * a + u32::from(u[k]) * (255 - a) + 127) / 255) as u8;
        }
    }
}

/// The backdrop around a page made smaller than the clip by `resize`.
const BACKDROP: [u8; 4] = [30, 33, 40, 255];
const EDGE: [u8; 4] = [124, 92, 255, 255];

/// `page` at the top left of a `width` by `height` frame, over [`BACKDROP`], its right and bottom edges marked.
fn framed(page: &ruin::paint::cpu::Image, width: u32, height: u32, scale: f32) -> ruin::paint::cpu::Image {
    let mut pixels = BACKDROP.repeat((width * height) as usize);
    let (pw, ph) = (page.width.min(width) as usize, page.height.min(height) as usize);
    let (w, edge) = (width as usize, (2.0 * scale).round().max(1.0) as usize);
    for y in 0..ph {
        let from = y * page.width as usize * 4;
        pixels[y * w * 4..(y * w + pw) * 4].copy_from_slice(&page.pixels[from..from + pw * 4]);
    }
    for y in 0..(ph + edge).min(height as usize) {
        for x in 0..(pw + edge).min(w) {
            if x >= pw || y >= ph {
                pixels[(y * w + x) * 4..(y * w + x + 1) * 4].copy_from_slice(&EDGE);
            }
        }
    }
    ruin::paint::cpu::Image { width, height, pixels }
}

fn ms(seconds: f64) -> u64 {
    (seconds * 1000.0).round() as u64
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    std::fs::write(path, bytes).map_err(|e| format!("can't write {}: {e}", path.display()))
}

#[cfg(test)]
mod tests;
