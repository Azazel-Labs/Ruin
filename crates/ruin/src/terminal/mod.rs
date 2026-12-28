//! A page in a terminal: Windows Terminal, iTerm2, Kitty, tmux, a console, at the other end of an SSH connection too.
//!
//! It's the same document as anywhere, laid out by the same CSS, on a screen that's a grid of characters. The media
//! query for that is CSS's own, `@media (grid)`, and on it every length is a whole number of cells: a cell is `1ch`
//! wide and `1lh` high, 8 by 16 CSS pixels. Text is the terminal's own text, to select and search as any other. Borders
//! are box-drawing characters that join, checkboxes and sliders are drawn in characters, and images, gradients and big
//! text are drawn in block characters. Animations, transitions, scrolling, menus and forms work as they do in a window.
//!
//! ```no_run
//! # fn main() -> Result<(), String> {
//! use ruin::terminal::{Options, run_app};
//! use ruin::{Document, EventKind};
//!
//! let page = Document::from_html("hello", "<h1>Hello</h1> <button id=done>Done</button>");
//! run_app(page, &Options::default(), |doc, frame| {
//!     let done = doc.element_by_id("done");
//!     if doc.events().iter().any(|e| Some(e.node) == done && e.kind == EventKind::Activated) {
//!         frame.close();
//!     }
//! })
//! # }
//! ```
//!
//! The terminal is given back as it was when the page closes, when the program panics (the message is printed after,
//! where it can be read) and when it's told to end. Only what changed is written, and no more than the terminal keeps up
//! with, so a page over a slow line stays quick to answer.

mod page;
mod parse;
mod pixels;
mod screen;
#[cfg(test)]
mod tests;
mod tty;

use crate::Change;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

pub use screen::Colors;
pub use tty::Waker;

use crate::document::{Document, Modifiers, Severity};
use crate::paint::cells::Painter;
use crate::style::cells::CELL;
use page::{Page, Place};
use parse::{Heard, How};
use pixels::{Grid, Kind, Pixels};
use screen::Screen;
use tty::{Tty, Woke};

/// How long the terminal has to say what it is.
const ANSWERS: Duration = Duration::from_millis(1000);

/// How often a size nothing tells of is looked at, and the page's files.
const POLL: Duration = Duration::from_millis(100);

/// Frames on their way to the terminal: the next waits when there are more bytes than this, or this many.
const ON_THE_WAY: (usize, usize) = (32 * 1024, 8);

/// How long a frame may be on its way before it's taken to have got there.
const LOST: Duration = Duration::from_secs(2);

/// What the page is drawn with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Drawing {
    /// Characters, which every terminal has.
    #[default]
    Cells,
    /// Real pixels, as in a window, where the terminal shows pictures ([`Frame::can_draw_pixels`]), and characters where
    /// it doesn't. The page is no grid then: its text is in its own fonts and sizes, and can't be selected in the
    /// terminal.
    Pixels,
}

/// How to show a page in a terminal.
#[derive(Clone, Debug)]
pub struct Options {
    /// The most frames a second.
    pub fps: f32,
    /// What the terminal's tab or window is called: as it was, if it isn't given.
    pub title: Option<String>,
    /// Escape closes the page, when nothing on it takes it.
    pub escape_closes: bool,
    /// Ctrl+C closes the page, when it doesn't copy. Without it the app hears it ([`Frame::keys`]).
    pub ctrl_c_closes: bool,
    /// The colors to draw with: what the terminal has, if they aren't given.
    pub colors: Option<Colors>,
    /// What it's drawn with at first; the app may change its mind ([`Frame::set_drawing`]).
    pub drawing: Drawing,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            fps: 60.0,
            title: None,
            escape_closes: false,
            ctrl_c_closes: true,
            colors: None,
            drawing: Drawing::Cells,
        }
    }
}

/// A key the page didn't take.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct KeyPress {
    /// What it means, as [`KeyEvent::key`](crate::KeyEvent::key) names it: `"q"`, `"F5"`, `"ArrowLeft"`.
    pub key: String,
    /// Which key it is, where that's known: `"KeyQ"`.
    pub code: String,
    pub mods: Modifiers,
    /// It repeats while it's held, where the terminal can tell.
    pub repeat: bool,
}

/// What an app's function is given each frame, beside the page.
pub struct Frame {
    time: f64,
    size: (usize, usize),
    keys: Vec<KeyPress>,
    waker: Waker,
    again: Option<Duration>,
    title: Option<String>,
    close: bool,
    drawing: Drawing,
    can_draw_pixels: bool,
}

impl Frame {
    /// Seconds since the page opened.
    pub fn time(&self) -> f64 {
        self.time
    }

    /// The terminal's size, in columns and rows.
    pub fn size(&self) -> (usize, usize) {
        self.size
    }

    /// The keys pressed since the last frame that the page had no use for.
    pub fn keys(&self) -> &[KeyPress] {
        &self.keys
    }

    /// Whether a key by this name was among [`Frame::keys`], with neither Ctrl nor Alt.
    pub fn pressed(&self, key: &str) -> bool {
        let plain = |m: Modifiers| !(m.ctrl || m.alt || m.meta);
        self.keys.iter().any(|k| k.key == key && plain(k.mods))
    }

    /// Calls the app again in `time`, though nothing happens until then: for a clock, or numbers it reads itself. It's
    /// called for input, and for each frame while something on the page moves, without this.
    pub fn again_in(&mut self, time: Duration) {
        self.again = Some(self.again.map_or(time, |t| t.min(time)));
    }

    /// Calls the app again from another thread, when there's something new to show.
    pub fn waker(&self) -> Waker {
        self.waker.clone()
    }

    /// Names the terminal's tab or window.
    pub fn set_title(&mut self, title: &str) -> Change {
        Change::set(&mut self.title, Some(title.to_owned()))
    }

    /// Whether the terminal shows pictures, so the page can be drawn in pixels.
    pub fn can_draw_pixels(&self) -> bool {
        self.can_draw_pixels
    }

    /// What the page is drawn with.
    pub fn drawing(&self) -> Drawing {
        match self.can_draw_pixels {
            true => self.drawing,
            false => Drawing::Cells,
        }
    }

    /// Draws the page with something else, from this frame on.
    pub fn set_drawing(&mut self, drawing: Drawing) -> Change {
        Change::set(&mut self.drawing, drawing)
    }

    /// Closes the page after this frame, and gives the terminal back.
    pub fn close(&mut self) {
        self.close = true;
    }
}

/// Shows the page in a file until it's closed, and shows it again whenever the file or a style sheet of it changes. A
/// version with errors isn't shown; what's wrong with the page is told when it closes.
pub fn run(path: impl AsRef<Path>, options: &Options) -> Result<(), String> {
    let path = path.as_ref();
    let doc = Document::open(path).map_err(|e| format!("can't read {}: {e}", path.display()))?;
    let mut watch = Watch::new(path, &doc);
    let result = host(doc, options, Some(&mut watch), &mut |_, _| {});
    eprint!("{}", watch.wrong);
    result
}

/// Shows `doc` until it's closed, calling `app` before each frame: when there was input, while something on the page
/// moves, and when it asked to be ([`Frame::again_in`], [`Waker`]). [`Document::events`] has what the user did.
pub fn run_app(doc: Document, options: &Options, mut app: impl FnMut(&mut Document, &mut Frame)) -> Result<(), String> {
    host(doc, options, None, &mut app)
}

/// The files of a page, looked at now and then.
struct Watch {
    path: PathBuf,
    files: Vec<(PathBuf, Option<SystemTime>)>,
    /// What's wrong with the last version, shown or not.
    wrong: String,
}

impl Watch {
    fn new(path: &Path, doc: &Document) -> Watch {
        Watch {
            path: path.to_path_buf(),
            files: Watch::list(path, doc),
            wrong: doc.render_diagnostics(&doc.diagnostics()),
        }
    }

    fn list(path: &Path, doc: &Document) -> Vec<(PathBuf, Option<SystemTime>)> {
        std::iter::once(path.to_path_buf())
            .chain(doc.linked_files().iter().cloned())
            .map(|p| {
                let at = modified(&p);
                (p, at)
            })
            .collect()
    }

    /// The page again, if it's another now and has no errors.
    fn changed(&mut self) -> Option<Document> {
        if self.files.iter().all(|(p, at)| modified(p) == *at) {
            return None;
        }
        let Ok(doc) = Document::open(&self.path) else {
            // Editors replace a file by deleting it and naming another so: it's there the next time.
            self.files.iter_mut().for_each(|(p, at)| *at = modified(p));
            return None;
        };
        self.files = Watch::list(&self.path, &doc);
        let diagnostics = doc.diagnostics();
        self.wrong = doc.render_diagnostics(&diagnostics);
        let errors = diagnostics.iter().any(|d| d.severity == Severity::Error);
        (!errors).then_some(doc)
    }
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// What a terminal said it can do, and what was guessed until it did.
struct Can {
    colors: Colors,
    /// Its background, which shows where the page is see-through.
    under: [u8; 3],
    /// It answers when it's shown what it was sent.
    answers: bool,
    /// It shows pictures.
    pictures: Option<Kind>,
    /// It tells where the mouse is by the pixel.
    exact_mouse: bool,
    /// It says when each key is let go.
    key_ups: bool,
    /// A cell's size in pixels.
    cell: (u32, u32),
}

/// Asks the terminal what it is: its background, whether it kept a color that isn't one of 256, a cell's size, whether
/// it tells the mouse's place in pixels, how it tells keys, whether it takes a picture as Kitty does, and what else it does. Every one
/// answers the last question, so what isn't answered by then is a no.
const QUESTIONS: &str = "\x1b]11;?\x1b\\\x1b[0;48;2;1;2;3m\x1bP$qm\x1b\\\x1b[0m\x1b[16t\x1b[?1016$p\x1b[?u\
                         \x1b_Gi=5403904,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\\x1b[5n\x1b[c";

/// The number, in what a terminal says it does, for Sixel.
const SIXEL: u32 = 4;

/// The colors a terminal is known to have by what its environment says.
fn known_colors() -> Colors {
    let var = |name: &str| std::env::var(name).unwrap_or_default();
    let (term, colorterm) = (var("TERM"), var("COLORTERM"));
    let full = [
        "kitty",
        "ghostty",
        "alacritty",
        "foot",
        "wezterm",
        "direct",
        "contour",
        "rio",
    ];
    if cfg!(windows)
        || matches!(colorterm.as_str(), "truecolor" | "24bit")
        || full.iter().any(|t| term.contains(t))
        // Linux's console takes them all, and draws the nearest it has.
        || term == "linux"
    {
        Colors::Full
    } else if term.contains("256") {
        Colors::Indexed
    } else {
        Colors::Sixteen
    }
}

fn is_dark([r, g, b]: [u8; 3]) -> bool {
    2 * u32::from(r) + 5 * u32::from(g) + u32::from(b) < 8 * 128
}

/// Has the mouse told in pixels.
const EXACT: &[u8] = b"\x1b[?1016h";

type App<'a> = &'a mut dyn FnMut(&mut Document, &mut Frame);

/// Shows a page until it closes.
fn host(doc: Document, options: &Options, watch: Option<&mut Watch>, app: App<'_>) -> Result<(), String> {
    let mut tty = Tty::open()?;
    let lost = |e: std::io::Error| format!("the terminal: {e}");
    let (size, pixels) = tty.size().map_err(lost)?;
    let mut host = Host::new(doc, options, size);
    host.resize(size, pixels);
    tty.send(QUESTIONS.as_bytes()).map_err(lost)?;
    let until = Instant::now() + ANSWERS;
    let mut said = Vec::new();
    while Instant::now() < until && !said.iter().any(|h| matches!(h, Heard::Attributes(_))) {
        if tty.hear(Some(until), &mut said) == Woke::Gone {
            return Ok(());
        }
    }
    if let Some(title) = &options.title {
        tty.send(titled(title).as_bytes()).map_err(lost)?;
    }
    // What's pressed goes to a page that's there.
    let (input, answers): (Vec<_>, Vec<_>) = said.into_iter().partition(|h| {
        matches!(
            h,
            Heard::Key(_) | Heard::Mouse { .. } | Heard::Paste(_) | Heard::Focus(_)
        )
    });
    answers.into_iter().for_each(|h| host.hear(h));
    host.draw_with(options.drawing);
    let result = host.run(&mut tty, options, watch, input, app).map_err(lost);
    if let Some(pixels) = &mut host.pixels {
        pixels.clear(&mut host.out);
        _ = tty.send(&host.out);
    }
    result
}

/// A page's place on a terminal of `columns` by `rows`.
fn place((columns, rows): (usize, usize)) -> Place {
    Place {
        size: (columns as f32 * CELL.0, rows as f32 * CELL.1),
        unit: CELL,
        scale: 1.0,
        grid: true,
    }
}

fn titled(title: &str) -> String {
    let title: String = title.chars().filter(|c| !c.is_control()).collect();
    format!("\x1b]2;{title}\x1b\\")
}

/// The page and the terminal's side of it: everything but the terminal.
struct Host {
    page: Page,
    size: (usize, usize),
    can: Can,
    /// The colors the app picked.
    colors: Option<Colors>,
    painter: Painter,
    screen: Screen,
    drawing: Drawing,
    /// What draws the pixels, when it isn't characters.
    pixels: Option<Pixels>,
    /// What's to be written.
    out: Vec<u8>,
    /// The frames sent that the terminal hasn't answered for: when, and how many bytes.
    on_the_way: VecDeque<(Instant, usize)>,
}

impl Host {
    fn new(doc: Document, options: &Options, size: (usize, usize)) -> Host {
        let mut host = Host {
            page: Page::new(doc, options, place(size)),
            size,
            can: Can {
                colors: options.colors.unwrap_or_else(known_colors),
                under: [12, 12, 12],
                answers: false,
                pictures: None,
                exact_mouse: false,
                key_ups: false,
                // Windows Terminal's, whatever its font's size.
                cell: (10, 20),
            },
            colors: options.colors,
            painter: Painter::new(),
            screen: Screen::new(Colors::Full),
            drawing: Drawing::Cells,
            pixels: None,
            out: Vec::new(),
            on_the_way: VecDeque::new(),
        };
        host.page.set_dark(true);
        host.painter.set_backdrop(host.can.under);
        host
    }

    fn run(
        &mut self,
        tty: &mut Tty,
        options: &Options,
        mut watch: Option<&mut Watch>,
        mut said: Vec<Heard>,
        app: App<'_>,
    ) -> std::io::Result<()> {
        let between = Duration::from_secs_f32(1.0 / options.fps.clamp(1.0, 1000.0));
        let (mut last, mut look, mut again) = (None::<Instant>, Instant::now(), None::<Instant>);
        loop {
            said.drain(..).for_each(|h| self.hear(h));
            let now = Instant::now();
            if now >= look {
                look = now + POLL;
                if let Some(doc) = watch.as_deref_mut().and_then(Watch::changed) {
                    self.replace(doc);
                }
            }
            let (size, pixels) = tty.size()?;
            self.resize(size, pixels);
            if tty.reenter()? {
                self.forget_screen();
                if self.pixels.is_some() && self.can.exact_mouse {
                    self.out.extend_from_slice(EXACT);
                }
            }
            if again.is_some_and(|at| now >= at) {
                again = None;
                self.page.redraw = true;
            }

            let due = last.map_or(now, |at| at + between);
            let held = self.held(now);
            if self.moves() && now >= due && held.is_none() {
                last = Some(now);
                let mut frame = Frame {
                    time: self.page.now(),
                    size: self.size,
                    keys: std::mem::take(&mut self.page.keys),
                    waker: tty.waker(),
                    again: None,
                    title: None,
                    close: false,
                    drawing: self.drawing,
                    can_draw_pixels: self.can.pictures.is_some(),
                };
                self.page.doc.set_time(frame.time);
                app(&mut self.page.doc, &mut frame);
                if let Some(title) = &frame.title {
                    self.out.extend_from_slice(titled(title).as_bytes());
                }
                again = frame.again.map(|t| now + t);
                self.page.exit |= frame.close;
                self.draw_with(frame.drawing);
                self.draw();
                if !self.out.is_empty() && self.can.answers {
                    self.out.extend_from_slice(b"\x1b[5n");
                    self.on_the_way.push_back((now, self.out.len()));
                }
            }
            if !self.out.is_empty() {
                tty.send(&self.out)?;
                self.out.clear();
            }
            if self.page.exit {
                return Ok(());
            }

            // A size nothing tells of is looked for.
            let look = (watch.is_some() || cfg!(windows)).then_some(look);
            let frame = match self.moves() {
                true => Some(held.unwrap_or(last.map_or(now, |at| at + between))),
                // An animated picture's next frame.
                false => (self.page.doc.next_frame_at())
                    .map(|t| now + Duration::try_from_secs_f64(t - self.page.now()).unwrap_or_default()),
            };
            let until = [look, again, frame].into_iter().flatten().min();
            match tty.hear(until, &mut said) {
                Woke::Time => {}
                Woke::App => self.page.redraw = true,
                Woke::Gone => return Ok(()),
            }
        }
    }

    /// Whether there's another frame to show.
    fn moves(&self) -> bool {
        self.page.redraw || self.page.doc.next_frame_at().is_some_and(|t| t <= self.page.now())
    }

    fn replace(&mut self, doc: Document) {
        self.page.replace(doc);
        // Its fonts are numbered afresh.
        self.painter = Painter::new();
        self.painter.set_backdrop(self.can.under);
        if let Some(pixels) = &mut self.pixels {
            pixels.forget_page();
        }
    }

    /// The terminal is this big, in cells, and in pixels where it says so.
    fn resize(&mut self, size: (usize, usize), pixels: Option<(u32, u32)>) {
        let cell = pixels.map_or(self.can.cell, |(w, h)| (w / size.0 as u32, h / size.1 as u32));
        if size != self.size || (cell != self.can.cell && cell.0 > 0 && cell.1 > 0) {
            self.size = size;
            self.can.cell = cell;
            self.forget_screen();
            self.set_place();
        }
    }

    /// What's on the terminal isn't what was sent to it any more.
    fn forget_screen(&mut self) {
        self.screen.forget();
        if let Some(pixels) = &mut self.pixels {
            pixels.forget();
        }
        self.page.redraw = true;
    }

    /// Draws with `drawing` from here on.
    fn draw_with(&mut self, drawing: Drawing) {
        self.drawing = drawing;
        let wanted = self.can.pictures.filter(|_| drawing == Drawing::Pixels);
        if wanted != self.pixels.as_ref().map(|p| p.kind) {
            self.set_place();
        }
    }

    /// Lays the page out on what the terminal is now.
    fn set_place(&mut self) {
        let was = self.pixels.take();
        let exact = was.is_some() && self.can.exact_mouse;
        if let Some(mut was) = was {
            was.clear(&mut self.out);
        }
        self.screen.forget();
        let kind = self.can.pictures.filter(|_| self.drawing == Drawing::Pixels);
        let Some(kind) = kind else {
            if exact {
                self.out.extend_from_slice(b"\x1b[?1016l\x1b[?1006h");
            }
            self.page.set_place(place(self.size));
            return;
        };
        let grid = Grid::new(kind, self.size, self.can.cell);
        let (columns, rows) = (grid.columns as f32, grid.rows as f32);
        let cell = (grid.cell.0 as f32 / grid.scale, grid.cell.1 as f32 / grid.scale);
        self.page.set_place(Place {
            size: (columns * cell.0, rows * cell.1),
            unit: match self.can.exact_mouse {
                true => (1.0 / grid.scale, 1.0 / grid.scale),
                false => cell,
            },
            scale: grid.scale,
            grid: false,
        });
        self.out.extend_from_slice(b"\x1b[0m\x1b[2J\x1b[?25l");
        if !exact && self.can.exact_mouse {
            self.out.extend_from_slice(EXACT);
        }
        self.pixels = Some(Pixels::new(kind, grid));
    }

    /// Until when the next frame waits for the terminal to have shown those before it, if it does.
    fn held(&mut self, now: Instant) -> Option<Instant> {
        while self.on_the_way.front().is_some_and(|(at, _)| now >= *at + LOST) {
            self.on_the_way.pop_front();
        }
        let bytes: usize = self.on_the_way.iter().map(|(_, n)| n).sum();
        let (most, frames) = ON_THE_WAY;
        let first = self.on_the_way.front().map(|(at, _)| *at + LOST);
        first.filter(|_| bytes > most || self.on_the_way.len() >= frames)
    }

    fn hear(&mut self, heard: Heard) {
        match heard {
            Heard::Key(mut press) => {
                // An arrow pressed looks as one does from a terminal that never says it's let go.
                if self.can.key_ups && press.how == How::Tapped && press.text.is_none() {
                    press.how = How::Down;
                }
                self.page.key(&press);
            }
            // Every key as a sequence of its own (8), with when it's let go (2).
            Heard::KittyKeys(parts) => self.can.key_ups = parts & 10 == 10,
            Heard::Mouse { at, mods, did } => self.page.mouse(at, mods, did),
            Heard::Paste(text) => self.page.paste(&text),
            Heard::Focus(false) => self.page.blur(),
            Heard::Color(11, color) => {
                self.can.under = color;
                self.painter.set_backdrop(color);
                self.page.set_dark(is_dark(color));
            }
            // Its background is another now.
            Heard::Dark(_) => self.out.extend_from_slice(b"\x1b]11;?\x1b\\"),
            // The color it was asked about, which is one of all of them.
            Heard::Setting(s) if ["2:1:2:3", "2::1:2:3", "2;1;2;3"].iter().any(|c| s.contains(c)) => {
                self.can.colors = self.colors.unwrap_or(Colors::Full);
            }
            Heard::CellSize(w, h) => self.can.cell = (w, h),
            Heard::Mode(1016, has) => self.can.exact_mouse = has,
            Heard::Graphics(true) => self.can.pictures = Some(Kind::Kitty),
            Heard::Attributes(what) if what.contains(&SIXEL) => {
                self.can.pictures = self.can.pictures.or(Some(Kind::Sixel));
            }
            Heard::Done => {
                self.can.answers = true;
                self.on_the_way.pop_front();
            }
            _ => {}
        }
    }

    /// Writes what the page looks like now to `out`.
    fn draw(&mut self) {
        let damage = self.page.update();
        if let Some(copied) = self.page.copied.take() {
            self.out.extend_from_slice(b"\x1b]52;c;");
            base64(copied.as_bytes(), &mut self.out);
            self.out.extend_from_slice(b"\x1b\\");
        }
        let scroll = self.page.shown_scroll();
        let caret = self.page.caret();
        let caret = caret.map(|(x, y)| ((x / CELL.0).round() as usize, (y / CELL.1) as usize));
        self.screen.set_colors(self.can.colors);
        if let Some((frame, engine)) = self.page.doc.current_with_engine() {
            let list = &frame.display_list;
            match &mut self.pixels {
                Some(pixels) => pixels.show((list, &damage), engine, scroll, self.can.under, &mut self.out),
                None => {
                    let rows = (scroll / CELL.1).round() as usize;
                    let cells = self.painter.paint(list, engine, self.size, rows);
                    self.screen.show(cells, caret, &mut self.out);
                }
            }
        }
        self.page.doc.give_back_damage(damage);
    }
}

/// `bytes` as base64, which is how a terminal takes them.
fn base64(bytes: &[u8], out: &mut Vec<u8>) {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    for three in bytes.chunks(3) {
        let n = three.iter().fold(0, |n, b| (n << 8) | u32::from(*b)) << (8 * (3 - three.len()));
        for i in 0..4 {
            out.push(match i <= three.len() {
                true => LETTERS[((n >> (18 - 6 * i)) & 63) as usize],
                false => b'=',
            });
        }
    }
}
