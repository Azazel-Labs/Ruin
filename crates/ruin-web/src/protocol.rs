//! What a page sends the Ruin it runs, one [`Message`] at a time: the page to load, the pane's size, the
//! browser's input, settings, and [`Edit`]s to the document from gameplay running beside it. The playground sends
//! them to a worker that owns the canvas, or to Ruin in the page itself; both take them the same way
//! ([`crate::Session::message`]).
//!
//! A message travels as a string: a tag, then its fields, each after a U+001F (unit separator). Numbers are
//! written as JavaScript's `String(n)` and Rust's `Display` write them, flags as `1` or `0`. Text fields escape
//! U+001B as U+001B `0` and U+001F as U+001B `1`, so any text fits. [`Message::encode`] writes one and
//! [`Message::decode`] reads it back; the playground's script writes them by hand.

use std::fmt::Write as _;

use ruin::document::ContrastTheme;
use ruin::style::values::Color;
use ruin::{Button, ColorScheme, Contrast, PointerKind};

/// What separates a message's fields.
const SEP: char = '\u{1f}';
/// What starts an escape in a text field.
const ESC: char = '\u{1b}';

/// One thing a page tells the Ruin it runs.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// A new page, named `name` in diagnostics, from its markup (empty for a sample built all from Rust).
    Load { name: String, html: String },
    /// The pane the page is laid out in, in CSS pixels, drawn at `scale` device pixels per CSS pixel.
    Size { width: f32, height: f32, scale: f32 },
    /// A pointer event, on the page in CSS pixels.
    Pointer { user: u8, event: PointerEvent },
    /// The wheel, in CSS pixels, positive down and right.
    Wheel { user: u8, dx: f32, dy: f32 },
    /// A trackpad's pinch or pan about a point on the page.
    Gesture {
        user: u8,
        x: f32,
        y: f32,
        dx: f32,
        dy: f32,
        scale: f32,
    },
    /// A key as the browser's `KeyboardEvent` names it, with its modifiers as bits (see [`crate::modifiers`]).
    /// `types`: when the page takes the key, it also types `key` (on the canvas there's no text box to do it).
    Key {
        user: u8,
        key: String,
        code: String,
        down: bool,
        mods: u32,
        repeat: bool,
        types: bool,
    },
    /// Text typed or committed by an input method.
    Text { user: u8, text: String },
    /// An input method's composition so far, and the bytes of it its cursor selects.
    Compose {
        user: u8,
        text: String,
        cursor: Option<(usize, usize)>,
    },
    /// What the clipboard held, pasted.
    Paste { user: u8, text: String },
    /// A gamepad's button by its index in the browser's standard mapping, going down or up.
    PadButton { user: u8, index: u32, down: bool },
    /// A gamepad's stick axis by its index in the browser's standard mapping, from -1 to 1.
    PadAxis { user: u8, index: u32, value: f32 },
    /// `user` has the gamepad the browser calls `id` (`Gamepad.id`), or, with an empty one, has none any more.
    PadId { user: u8, id: String },
    /// A drag of the browser's over the canvas, with what it carries as [`crate::drag_data`] reads it.
    Drag {
        user: u8,
        phase: DragPhase,
        x: f32,
        y: f32,
        items: String,
    },
    /// The canvas lost the keyboard.
    Blur { user: u8 },
    /// The canvas has the keyboard again (or its window does). The answer says where the field being typed into
    /// is, for the page's text box to go back over it.
    Focus { user: u8 },
    /// User `user`'s mouse, touch and keyboard act as player `player` from now on (see
    /// [`ruin::Document::set_acting_as`]); replies to input name whom they acted as (`player`).
    ActAs { user: u8, player: u8 },
    /// Types into fields on Ruin's on-screen keyboard (`true`) or the browser's.
    OnScreenKeyboard(bool),
    /// How many CSS pixels make an inch, and how sure that is (see [`crate::screen_density`]).
    Density { css_px_per_inch: f32, source: String },
    /// What the user set in their system, as the browser's media queries have it: whether things should move less
    /// (`prefers-reduced-motion`), the contrast they want (`prefers-contrast`), light or dark
    /// (`prefers-color-scheme`), which only a page with the native style follows, and the colors they read every page in,
    /// if they do (`forced-colors`).
    Prefers {
        reduced_motion: bool,
        contrast: Contrast,
        color_scheme: ColorScheme,
        forced_colors: Option<ContrastTheme>,
    },
    /// A change to the document. The answer names `seq` (0: answer only if it fails), and for an insert, the
    /// handle of what it made.
    Edit { seq: u32, edit: Edit },
    /// Opens the inspector over the page (`true`) or closes it, as its shortcut does (see [`crate::inspector`]).
    Inspector(bool),
    /// Opens the inspector at Record to fix and records the page's frames there (`true`), or stops and has it say
    /// what was slow and what to change (see [`ruin::reflector::InspectorPanel::record_to_fix`]).
    Record(bool),
    /// Shows the perf overlay over the page (`true`) or hides it (see [`ruin::render::PerfOverlay`]).
    PerfOverlay(bool),
    /// Whether the page is mirrored into the browser's for screen readers (see [`crate::Session::access_changes`]).
    /// Turned on again, it's mirrored whole.
    Access(bool),
    /// What a screen reader asked of a node of that mirror, by its handle: `focus`, `click`, `increment`, `decrement`
    /// or `set`, which gives it `value`.
    AccessAction {
        user: u8,
        node: u64,
        action: String,
        value: String,
    },
    /// How far the pane showing the page is scrolled, in CSS pixels: where the inspector's overlay is on the page. And
    /// how much of that the pane scrolled because a drawing's `shift` said to (see [`crate::drawn_json`]).
    Scroll { x: f32, y: f32, shifted: f32 },
    /// What the pane couldn't scroll by of what a drawing gave it, in CSS pixels: the page is at its end that way
    /// (see [`ruin::Document::page_stopped`]).
    Stopped { x: f32, y: f32 },
}

/// A theme's colors, in the order they travel.
fn theme_colors(t: &ContrastTheme) -> [Color; 8] {
    [
        t.canvas,
        t.canvas_text,
        t.link_text,
        t.gray_text,
        t.highlight,
        t.highlight_text,
        t.button_face,
        t.button_text,
    ]
}

fn hex(c: Color) -> String {
    let [r, g, b] = [c.r, c.g, c.b].map(|v| (v * 255.0).round() as u8);
    format!("{r:02x}{g:02x}{b:02x}")
}

fn theme(colors: &str) -> Option<ContrastTheme> {
    let mut all = colors.split(' ').map(|c| {
        let six = c.len() == 6 && c.bytes().all(|b| b.is_ascii_hexdigit());
        let rgb = six.then(|| u32::from_str_radix(c, 16).ok()).flatten()?;
        Some(Color::from_hex(rgb))
    });
    let mut next = || all.next().flatten();
    let theme = ContrastTheme {
        canvas: next()?,
        canvas_text: next()?,
        link_text: next()?,
        gray_text: next()?,
        highlight: next()?,
        highlight_text: next()?,
        button_face: next()?,
        button_text: next()?,
    };
    all.next().is_none().then_some(theme)
}

/// A pointer event, as a browser's `PointerEvent` has it.
#[derive(Clone, Debug, PartialEq)]
pub struct PointerEvent {
    pub phase: PointerPhase,
    pub kind: PointerKind,
    /// The browser's number for it, a `long`: an iPhone's touches count up from anywhere, often from below zero.
    pub id: i64,
    pub x: f32,
    pub y: f32,
    pub button: Button,
    pub pressure: f32,
    pub tilt: (f32, f32),
    pub twist: f32,
    pub size: (f32, f32),
    /// When, in seconds on the sender's clock.
    pub seconds: f64,
}

/// What a pointer did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerPhase {
    Move,
    Down,
    Up,
    Leave,
    Cancel,
}

/// Where a browser's drag is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragPhase {
    Enter,
    Over,
    Leave,
    Drop,
}

/// A change gameplay makes to the document.
#[derive(Clone, Debug, PartialEq)]
pub enum Edit {
    /// Replaces an element's text (its first text child's), or adds it to one with none.
    SetText { target: Target, text: String },
    /// Adds a class (`Some(true)`), removes it (`Some(false)`) or toggles it (`None`).
    SetClass {
        target: Target,
        class: String,
        on: Option<bool>,
    },
    /// Sets one property in the element's `style` attribute; an empty value removes it.
    SetStyle {
        target: Target,
        property: String,
        value: String,
    },
    /// Puts what `html` makes after `parent`'s last child. Markup that makes one element is parsed once and
    /// copied after that, as a template.
    Insert { parent: Target, html: String },
    /// Takes the node and its subtree out of the page.
    Remove { target: Target },
}

/// A node an edit is for: the element with an id, or a handle an insert answered with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// Written `#id`.
    Id(String),
    /// Written `@` and the number ([`ruin::NodeId::to_bits`]).
    Handle(u64),
}

impl Target {
    /// Reads `#id` or `@handle`.
    pub fn parse(s: &str) -> Result<Target, String> {
        if let Some(id) = s.strip_prefix('#') {
            return Ok(Target::Id(id.to_string()));
        }
        if let Some(bits) = s.strip_prefix('@') {
            return bits
                .parse()
                .map(Target::Handle)
                .map_err(|_| format!("`{s}` isn't a handle: one is `@` and a number"));
        }
        Err(format!("`{s}` names no node: write `#id` or `@handle`"))
    }
}

impl std::fmt::Display for Target {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Target::Id(id) => write!(f, "#{id}"),
            Target::Handle(bits) => write!(f, "@{bits}"),
        }
    }
}

impl Message {
    /// The message as a string (see the module's docs).
    pub fn encode(&self) -> String {
        let w = Writer(String::new());
        let w = match self {
            Message::Load { name, html } => w.tag("load").text(name).text(html),
            Message::Size { width, height, scale } => w.tag("size").num(width).num(height).num(scale),
            Message::Pointer { user, event: e } => w
                .tag("pointer")
                .num(user)
                .word(e.phase.name())
                .word(kind_name(e.kind))
                .num(e.id)
                .num(e.x)
                .num(e.y)
                .num(button_number(e.button))
                .num(e.pressure)
                .num(e.tilt.0)
                .num(e.tilt.1)
                .num(e.twist)
                .num(e.size.0)
                .num(e.size.1)
                .num(e.seconds),
            Message::Wheel { user, dx, dy } => w.tag("wheel").num(user).num(dx).num(dy),
            Message::Gesture {
                user,
                x,
                y,
                dx,
                dy,
                scale,
            } => w.tag("gesture").num(user).num(x).num(y).num(dx).num(dy).num(scale),
            Message::Key {
                user,
                key,
                code,
                down,
                mods,
                repeat,
                types,
            } => w
                .tag("key")
                .num(user)
                .text(key)
                .text(code)
                .flag(*down)
                .num(mods)
                .flag(*repeat)
                .flag(*types),
            Message::Text { user, text } => w.tag("text").num(user).text(text),
            Message::Compose { user, text, cursor } => {
                let w = w.tag("compose").num(user).text(text);
                match cursor {
                    Some((start, end)) => w.num(start).num(end),
                    None => w.word("").word(""),
                }
            }
            Message::Paste { user, text } => w.tag("paste").num(user).text(text),
            Message::PadButton { user, index, down } => w.tag("pad").num(user).num(index).flag(*down),
            Message::PadAxis { user, index, value } => w.tag("axis").num(user).num(index).num(value),
            Message::PadId { user, id } => w.tag("padid").num(user).text(id),
            Message::Drag {
                user,
                phase,
                x,
                y,
                items,
            } => w.tag("drag").num(user).word(phase.name()).num(x).num(y).text(items),
            Message::Blur { user } => w.tag("blur").num(user),
            Message::Focus { user } => w.tag("focus").num(user),
            Message::ActAs { user, player } => w.tag("act").num(user).num(player),
            Message::OnScreenKeyboard(on) => w.tag("osk").flag(*on),
            Message::Inspector(on) => w.tag("inspector").flag(*on),
            Message::Record(on) => w.tag("record").flag(*on),
            Message::PerfOverlay(on) => w.tag("perf").flag(*on),
            Message::Access(on) => w.tag("access").flag(*on),
            Message::AccessAction {
                user,
                node,
                action,
                value,
            } => w.tag("accessdo").num(user).num(node).text(action).text(value),
            Message::Scroll { x, y, shifted } => w.tag("scroll").num(x).num(y).num(shifted),
            Message::Stopped { x, y } => w.tag("stopped").num(x).num(y),
            Message::Density {
                css_px_per_inch,
                source,
            } => w.tag("density").num(css_px_per_inch).text(source),
            Message::Prefers {
                reduced_motion,
                contrast,
                color_scheme,
                forced_colors,
            } => w
                .tag("prefers")
                .flag(*reduced_motion)
                .word(match contrast {
                    Contrast::NoPreference => "no-preference",
                    Contrast::More => "more",
                    Contrast::Less => "less",
                    Contrast::Custom => "custom",
                })
                .word(match color_scheme {
                    ColorScheme::Light => "light",
                    ColorScheme::Dark => "dark",
                })
                .word(&forced_colors.map_or(String::new(), |t| theme_colors(&t).map(hex).join(" "))),
            Message::Edit { seq, edit } => {
                let w = w.tag("edit").num(seq);
                match edit {
                    Edit::SetText { target, text } => w.word("text").target(target).text(text),
                    Edit::SetClass { target, class, on } => w.word("class").target(target).text(class).word(match on {
                        Some(true) => "1",
                        Some(false) => "0",
                        None => "t",
                    }),
                    Edit::SetStyle {
                        target,
                        property,
                        value,
                    } => w.word("style").target(target).text(property).text(value),
                    Edit::Insert { parent, html } => w.word("insert").target(parent).text(html),
                    Edit::Remove { target } => w.word("remove").target(target),
                }
            }
        };
        w.0
    }

    /// Reads a message [`Message::encode`] (or the playground's script) wrote.
    pub fn decode(s: &str) -> Result<Message, String> {
        let mut r = Reader {
            fields: s.split(SEP),
            tag: "",
        };
        r.tag = r.fields.next().unwrap_or("");
        let message = match r.tag {
            "load" => Message::Load {
                name: r.text()?,
                html: r.text()?,
            },
            "size" => Message::Size {
                width: r.num()?,
                height: r.num()?,
                scale: r.num()?,
            },
            "pointer" => {
                let user = r.num()?;
                let phase = PointerPhase::parse(r.word()?).ok_or_else(|| r.bad("phase"))?;
                let kind = r.word()?;
                let event = PointerEvent {
                    phase,
                    kind: parse_kind(kind).ok_or_else(|| r.bad("pointer kind"))?,
                    id: r.num()?,
                    x: r.num()?,
                    y: r.num()?,
                    button: parse_button(r.num()?),
                    pressure: r.num()?,
                    tilt: (r.num()?, r.num()?),
                    twist: r.num()?,
                    size: (r.num()?, r.num()?),
                    seconds: r.num()?,
                };
                Message::Pointer { user, event }
            }
            "wheel" => Message::Wheel {
                user: r.num()?,
                dx: r.num()?,
                dy: r.num()?,
            },
            "gesture" => Message::Gesture {
                user: r.num()?,
                x: r.num()?,
                y: r.num()?,
                dx: r.num()?,
                dy: r.num()?,
                scale: r.num()?,
            },
            "key" => Message::Key {
                user: r.num()?,
                key: r.text()?,
                code: r.text()?,
                down: r.flag()?,
                mods: r.num()?,
                repeat: r.flag()?,
                types: r.flag()?,
            },
            "text" => Message::Text {
                user: r.num()?,
                text: r.text()?,
            },
            "compose" => {
                let user = r.num()?;
                let text = r.text()?;
                let (start, end) = (r.word()?, r.word()?);
                let cursor = if start.is_empty() {
                    None
                } else {
                    let n = |s: &str| s.parse().map_err(|_| r.bad("cursor"));
                    Some((n(start)?, n(end)?))
                };
                Message::Compose { user, text, cursor }
            }
            "paste" => Message::Paste {
                user: r.num()?,
                text: r.text()?,
            },
            "pad" => Message::PadButton {
                user: r.num()?,
                index: r.num()?,
                down: r.flag()?,
            },
            "axis" => Message::PadAxis {
                user: r.num()?,
                index: r.num()?,
                value: r.num()?,
            },
            "padid" => Message::PadId {
                user: r.num()?,
                id: r.text()?,
            },
            "drag" => Message::Drag {
                user: r.num()?,
                phase: DragPhase::parse(r.word()?).ok_or_else(|| r.bad("phase"))?,
                x: r.num()?,
                y: r.num()?,
                items: r.text()?,
            },
            "blur" => Message::Blur { user: r.num()? },
            "focus" => Message::Focus { user: r.num()? },
            "act" => Message::ActAs {
                user: r.num()?,
                player: r.num()?,
            },
            "osk" => Message::OnScreenKeyboard(r.flag()?),
            "inspector" => Message::Inspector(r.flag()?),
            "record" => Message::Record(r.flag()?),
            "perf" => Message::PerfOverlay(r.flag()?),
            "access" => Message::Access(r.flag()?),
            "accessdo" => Message::AccessAction {
                user: r.num()?,
                node: r.num()?,
                action: r.text()?,
                value: r.text()?,
            },
            "scroll" => Message::Scroll {
                x: r.num()?,
                y: r.num()?,
                shifted: r.num()?,
            },
            "stopped" => Message::Stopped {
                x: r.num()?,
                y: r.num()?,
            },
            "density" => Message::Density {
                css_px_per_inch: r.num()?,
                source: r.text()?,
            },
            "prefers" => Message::Prefers {
                reduced_motion: r.flag()?,
                contrast: match r.word()? {
                    "no-preference" => Contrast::NoPreference,
                    "more" => Contrast::More,
                    "less" => Contrast::Less,
                    "custom" => Contrast::Custom,
                    _ => return Err(r.bad("contrast (no-preference, more, less or custom)")),
                },
                color_scheme: match r.word()? {
                    "light" => ColorScheme::Light,
                    "dark" => ColorScheme::Dark,
                    _ => return Err(r.bad("color scheme (light or dark)")),
                },
                forced_colors: match r.word()? {
                    "" => None,
                    colors => Some(theme(colors).ok_or_else(|| r.bad("contrast theme (eight colors, as rrggbb)"))?),
                },
            },
            "edit" => {
                let seq = r.num()?;
                let edit = match r.word()? {
                    "text" => Edit::SetText {
                        target: r.target()?,
                        text: r.text()?,
                    },
                    "class" => Edit::SetClass {
                        target: r.target()?,
                        class: r.text()?,
                        on: match r.word()? {
                            "1" => Some(true),
                            "0" => Some(false),
                            "t" => None,
                            _ => return Err(r.bad("class change (1, 0 or t)")),
                        },
                    },
                    "style" => Edit::SetStyle {
                        target: r.target()?,
                        property: r.text()?,
                        value: r.text()?,
                    },
                    "insert" => Edit::Insert {
                        parent: r.target()?,
                        html: r.text()?,
                    },
                    "remove" => Edit::Remove { target: r.target()? },
                    other => return Err(format!("`{other}` isn't an edit")),
                };
                Message::Edit { seq, edit }
            }
            other => return Err(format!("`{}` isn't a message", other.escape_debug())),
        };
        if r.fields.next().is_some() {
            return Err(format!("a `{}` message has more fields than it takes", r.tag));
        }
        Ok(message)
    }
}

impl PointerPhase {
    fn name(self) -> &'static str {
        match self {
            PointerPhase::Move => "move",
            PointerPhase::Down => "down",
            PointerPhase::Up => "up",
            PointerPhase::Leave => "leave",
            PointerPhase::Cancel => "cancel",
        }
    }

    fn parse(s: &str) -> Option<PointerPhase> {
        Some(match s {
            "move" => PointerPhase::Move,
            "down" => PointerPhase::Down,
            "up" => PointerPhase::Up,
            "leave" => PointerPhase::Leave,
            "cancel" => PointerPhase::Cancel,
            _ => return None,
        })
    }
}

impl DragPhase {
    fn name(self) -> &'static str {
        match self {
            DragPhase::Enter => "enter",
            DragPhase::Over => "over",
            DragPhase::Leave => "leave",
            DragPhase::Drop => "drop",
        }
    }

    fn parse(s: &str) -> Option<DragPhase> {
        Some(match s {
            "enter" => DragPhase::Enter,
            "over" => DragPhase::Over,
            "leave" => DragPhase::Leave,
            "drop" => DragPhase::Drop,
            _ => return None,
        })
    }
}

/// A pointer's kind as the message writes it: a browser's `pointerType`, with a pen's eraser end apart.
fn kind_name(kind: PointerKind) -> &'static str {
    match kind {
        PointerKind::Mouse => "mouse",
        PointerKind::Touch => "touch",
        PointerKind::Pen => "pen",
        PointerKind::Eraser => "eraser",
        _ => "other",
    }
}

fn parse_kind(s: &str) -> Option<PointerKind> {
    Some(match s {
        "mouse" => PointerKind::Mouse,
        "touch" => PointerKind::Touch,
        "pen" => PointerKind::Pen,
        "eraser" => PointerKind::Eraser,
        "other" | "" => PointerKind::Other,
        _ => return None,
    })
}

/// A button as a browser's `PointerEvent.button` numbers it.
fn button_number(button: Button) -> u8 {
    match button {
        Button::Middle => 1,
        Button::Secondary => 2,
        Button::Back => 3,
        Button::Forward => 4,
        _ => 0,
    }
}

/// A browser's button number as a button: one with no button (-1, a move) is the primary.
fn parse_button(n: i32) -> Button {
    match n {
        1 => Button::Middle,
        2 => Button::Secondary,
        3 => Button::Back,
        4 => Button::Forward,
        _ => Button::Primary,
    }
}

/// Writes a message's fields.
struct Writer(String);

impl Writer {
    fn tag(mut self, tag: &str) -> Writer {
        self.0.push_str(tag);
        self
    }

    /// A field written as it is: a name or a number, never holding a separator.
    fn word(mut self, word: &str) -> Writer {
        self.0.push(SEP);
        self.0.push_str(word);
        self
    }

    fn num(mut self, n: impl std::fmt::Display) -> Writer {
        self.0.push(SEP);
        let _ = write!(self.0, "{n}");
        self
    }

    fn flag(self, on: bool) -> Writer {
        self.word(if on { "1" } else { "0" })
    }

    fn text(mut self, text: &str) -> Writer {
        self.0.push(SEP);
        for c in text.chars() {
            match c {
                ESC => self.0.push_str("\u{1b}0"),
                SEP => self.0.push_str("\u{1b}1"),
                c => self.0.push(c),
            }
        }
        self
    }

    fn target(self, target: &Target) -> Writer {
        self.text(&target.to_string())
    }
}

/// Reads a message's fields.
struct Reader<'a> {
    fields: std::str::Split<'a, char>,
    tag: &'a str,
}

impl<'a> Reader<'a> {
    fn bad(&self, what: &str) -> String {
        format!("a `{}` message has a bad {what}", self.tag)
    }

    fn word(&mut self) -> Result<&'a str, String> {
        self.fields
            .next()
            .ok_or_else(|| format!("a `{}` message is missing fields", self.tag))
    }

    fn num<T: std::str::FromStr>(&mut self) -> Result<T, String> {
        let word = self.word()?;
        word.parse().map_err(|_| self.bad(&format!("number `{word}`")))
    }

    fn flag(&mut self) -> Result<bool, String> {
        match self.word()? {
            "1" => Ok(true),
            "0" => Ok(false),
            other => Err(self.bad(&format!("flag `{other}` (1 or 0)"))),
        }
    }

    fn text(&mut self) -> Result<String, String> {
        let word = self.word()?;
        if !word.contains(ESC) {
            return Ok(word.to_string());
        }
        let mut out = String::with_capacity(word.len());
        let mut chars = word.chars();
        while let Some(c) = chars.next() {
            if c != ESC {
                out.push(c);
                continue;
            }
            match chars.next() {
                Some('0') => out.push(ESC),
                Some('1') => out.push(SEP),
                _ => return Err(self.bad("escape")),
            }
        }
        Ok(out)
    }

    fn target(&mut self) -> Result<Target, String> {
        Target::parse(&self.text()?)
    }
}

#[cfg(test)]
mod tests;
