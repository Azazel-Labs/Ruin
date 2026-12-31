//! The film: which scene plays when, and each scene as a page kept while it plays.

use std::sync::LazyLock;

use ruin::style::values::Color;
use ruin::{AnimationEventKind, Damage, Document, Viewport};

use crate::Picture;
use crate::store::Source;
use crate::words::{self, page, translated};

include!(concat!(env!("OUT_DIR"), "/film.rs"));

/// The size every scene is laid out at, in CSS pixels.
pub const SIZE: (f32, f32) = (1280.0, 720.0);

/// How far from the bottom the scenes have their subtitles.
pub const LOW: u32 = 30;

/// Time passing by more than this in a frame is a jump, in seconds: what happened in between makes no sound.
const JUMP: f64 = 0.4;

/// How long into the last scene its card covers it, in seconds.
const CARD: f64 = 19.1;

/// How long into a scene the next one is opened, in seconds, so that it's there when its turn comes.
const AHEAD: f64 = 1.0;

/// A scene opened as a page.
struct Open {
    scene: usize,
    doc: Document,
}

/// Something that began since the last frame, which may have a sound.
#[derive(Clone, Debug, PartialEq)]
pub enum Cue {
    /// An animation started, or went round again: its scene, how far into that in seconds, and its name.
    Animation(usize, f64, String),
    /// This scene passed this moment of its own, in seconds.
    Moment(usize, f64, f64),
}

pub struct Film {
    now: Option<Open>,
    next: Option<Open>,
    picture: Picture,
    captions: Option<u32>,
    corner: (u32, u32),
    /// The language the scenes are in: where it is in [`crate::words::LANGS`].
    lang: usize,
    /// How much shows on each side of the stage, in the scenes' pixels.
    room: f32,
    time: f64,
    /// A frame was drawn since the scene was opened or jumped into, so what starts next is new.
    playing: bool,
    /// The scene was opened since the last [`Film::take_opened`].
    opened: bool,
}

/// The film's length, in seconds.
pub fn length() -> f64 {
    SCENES.iter().map(|s| s.1).sum()
}

/// When scene `scene` starts, in seconds.
pub fn start(scene: usize) -> f64 {
    SCENES[..scene].iter().map(|s| s.1).sum()
}

/// The scene playing at `time`, and how far into it that is.
pub fn at(time: f64) -> (usize, f64) {
    let mut left = time.max(0.0);
    for (i, s) in SCENES.iter().enumerate() {
        if left < s.1 {
            return (i, left);
        }
        left -= s.1;
    }
    let last = SCENES.len() - 1;
    (last, SCENES[last].1)
}

/// What a scene is called in English: its page's title, after the film's own. A step's scenes start with its number.
fn title(scene: usize) -> &'static str {
    let html = SCENES[scene].2;
    let title = html.split("<title>").nth(1).and_then(|t| t.split("</title>").next());
    let title = title.unwrap_or(SCENES[scene].0);
    title.split_once(", ").map_or(title, |(_, scene)| scene)
}

/// What a scene is called in language `lang`, as in `4: the queue`, or `4: Paint` where step 4 starts.
pub fn name(scene: usize, lang: usize) -> String {
    let title = title(scene);
    match title.split_once(": ") {
        Some((number, name)) => match number.strip_prefix("step ") {
            Some(number) => format!(
                "{number}: {}",
                part_name(number.parse::<usize>().expect("its number") - 1, lang)
            ),
            None => format!("{number}: {}", translated("player", lang, name)),
        },
        None => translated("player", lang, title).into(),
    }
}

/// How many steps the film has, from a document to the screen.
pub const STEPS: usize = 7;

/// The scenes that open one of the film's parts, in order: its [`STEPS`], what comes after them, and other universes.
pub fn parts() -> impl Iterator<Item = usize> {
    (0..SCENES.len()).filter(|&i| {
        let name = SCENES[i].0;
        name.starts_with("step-") || ["18-loop", "9-cut"].contains(&name)
    })
}

/// What each of [`parts`] is called on its button, in language `lang`.
pub fn part_name(part: usize, lang: usize) -> &'static str {
    const NAMES: [&str; STEPS + 2] = [
        "Document",
        "Style",
        "Layout",
        "Paint",
        "Mirror",
        "Draw",
        "Show",
        "After that",
        "Elsewhere",
    ];
    translated("player", lang, NAMES[part])
}

/// The subtitle last shown at `time` in language `lang`, or nothing before the first.
pub fn words(time: f64, lang: usize) -> &'static str {
    static WORDS: LazyLock<Vec<(f64, &str, &str)>> = LazyLock::new(|| {
        let mut words = Vec::new();
        for (scene, (name, _, html)) in SCENES.iter().enumerate() {
            for say in html.split("<div class=\"say\" style=\"--at: ").skip(1) {
                let said = || {
                    Some((
                        say.split_once("s;")?.0,
                        say.split_once("<span>")?.1.split_once("</span>")?.0,
                    ))
                };
                let (at, text) = said().unwrap_or_else(|| panic!("a subtitle in {name} says when it shows"));
                words.push((start(scene) + at.parse::<f64>().expect("seconds"), *name, text));
            }
        }
        words
    });
    let next = WORDS.partition_point(|w| w.0 <= time);
    next.checked_sub(1)
        .map_or("", |i| translated(WORDS[i].1, lang, WORDS[i].2))
}

/// The color behind the film at `time`, as CSS has it, for what's left of a screen around it.
pub fn backdrop(time: f64) -> &'static str {
    let (scene, into) = at(time);
    let after = |text: &'static str, what: &str| {
        let rest = text.split_once(what)?.1;
        Some(&rest[..rest.find([';', ' ', ')'])?])
    };
    // The last card covers its scene.
    let card = scene + 1 == SCENES.len() && into > CARD;
    let color = after(SCENES[scene].2, "  body { background: ").filter(|_| !card);
    let color = color.unwrap_or("var(--cream");
    match color.strip_prefix("var(") {
        None => color,
        Some(name) => {
            let shared = std::str::from_utf8(file("film.css").expect("it's packed")).expect("it's text");
            after(shared, &format!("{name}: ")).expect("a color of film.css")
        }
    }
}

pub(crate) fn file(name: &str) -> Result<&'static [u8], String> {
    let found = FILES.iter().find(|f| f.0 == name);
    let found = found.ok_or_else(|| format!("{name} isn't packed with the film"))?;
    found.1.get().ok_or_else(|| format!("{name} isn't here yet"))
}

/// The files that scene `scene`, or the player where that's none, needs in language `lang` and that aren't here, by the
/// names to fetch them by.
pub fn missing(scene: Option<usize>, lang: usize) -> impl Iterator<Item = &'static str> {
    let (part, html) = scene.map_or(("player", ""), |s| (SCENES[s].0, SCENES[s].2));
    let mut css = None;
    FILES.iter().filter_map(move |(name, source)| {
        let missing = source.missing()?;
        let css = css.get_or_insert_with(|| words::css(part, lang));
        (html.contains(name) || css.contains(name)).then_some(missing)
    })
}

/// Opens scene `scene` in language `lang` ([`crate::words`]) at its first frame.
pub fn open(scene: usize, lang: usize) -> Document {
    let mut doc = Document::from_html(&format!("{}.html", SCENES[scene].0), &page(scene, lang));
    doc.load_links_with(|href| {
        let css = String::from_utf8(file(href)?.to_vec()).map_err(|e| e.to_string())?;
        Ok((href.to_string(), css))
    });
    doc.load_images_with(|src| file(src).map(<[u8]>::to_vec));
    doc.load_fonts_with(|src| file(src).map(<[u8]>::to_vec));
    doc.set_event_log(true);
    doc.set_time(0.0);
    doc.update(view(0.0));
    doc
}

/// The widest a scene shows, in its pixels on each side of the stage.
pub const MOST_ROOM: f32 = 300.0;

/// How large a scene is with `room` pixels on each side of its stage.
fn view(room: f32) -> Viewport {
    Viewport {
        width: SIZE.0 + 2.0 * room,
        height: SIZE.1,
        auto_height: false,
    }
}

impl Default for Film {
    fn default() -> Film {
        Film::new()
    }
}

impl Film {
    pub fn new() -> Film {
        Film {
            now: None,
            next: None,
            picture: Picture::new(Some(Color::WHITE)),
            captions: Some(LOW),
            corner: (0, 0),
            lang: 0,
            room: 0.0,
            time: 0.0,
            playing: false,
            opened: false,
        }
    }

    /// Shows the narration's subtitles this far from the bottom, in the scenes' pixels, or not at all.
    pub fn set_captions(&mut self, at: Option<u32>) {
        if self.captions == at {
            return;
        }
        self.captions = at;
        for open in [&mut self.now, &mut self.next].into_iter().flatten() {
            caption(&mut open.doc, at);
        }
    }

    /// Moves the logo this far in from the right corner and up, in the scenes' pixels.
    pub fn set_corner(&mut self, by: (u32, u32)) {
        if self.corner == by {
            return;
        }
        self.corner = by;
        for open in [&mut self.now, &mut self.next].into_iter().flatten() {
            logo(&mut open.doc, self.room, by);
        }
    }

    /// Shows this much on each side of the scenes' stage, in their pixels, for a screen wider than 16 by 9.
    pub fn set_room(&mut self, room: f32) {
        let room = room.clamp(0.0, MOST_ROOM).round();
        if self.room == room {
            return;
        }
        self.room = room;
        for open in [&mut self.now, &mut self.next].into_iter().flatten() {
            make_room(open, room);
            logo(&mut open.doc, room, self.corner);
        }
    }

    /// Puts the film in language `lang` ([`crate::words::LANGS`]), from the moment it's at.
    pub fn set_lang(&mut self, lang: usize) {
        if self.lang == lang {
            return;
        }
        self.lang = lang;
        // The scene is opened again where it is, which is no reason for its sounds to start over.
        (self.now, self.next, self.playing) = (None, None, false);
    }

    /// How large the picture is, in the scenes' pixels.
    pub fn size(&self) -> (f32, f32) {
        let view = view(self.room);
        (view.width, view.height)
    }

    /// Whether the scene at `time` can't be drawn, as files of its own aren't here.
    pub fn lacks(&self, time: f64) -> bool {
        let (scene, _) = at(time);
        let open = [&self.now, &self.next].into_iter().flatten().any(|o| o.scene == scene);
        !open && missing(Some(scene), self.lang).next().is_some()
    }

    /// Opens the scene after the one playing, once this one has got going and its files are here. Returns whether it did.
    pub fn look_ahead(&mut self) -> bool {
        let (scene, into) = at(self.time);
        let next = scene + 1;
        let there = self.next.as_ref().is_some_and(|o| o.scene == next);
        if next >= SCENES.len() || into < AHEAD || there || missing(Some(next), self.lang).next().is_some() {
            return false;
        }
        self.next = Some(self.open(next));
        true
    }

    fn open(&self, scene: usize) -> Open {
        let mut doc = self::open(scene, self.lang);
        caption(&mut doc, self.captions);
        let mut open = Open { scene, doc };
        make_room(&mut open, self.room);
        logo(&mut open.doc, self.room, self.corner);
        open
    }

    /// Draws the film as it is at `time`, `scale` pixels to each of the 1280 it's wide. Returns the parts of
    /// [`Film::image`] drawn again, and puts what began since the last frame in `cues`.
    pub fn draw(&mut self, time: f64, scale: f32, cues: &mut Vec<Cue>) -> Vec<(u32, u32, u32, u32)> {
        let damage = self.update(time, cues);
        let size = self.size();
        let doc = &mut self.now.as_mut().expect("a scene is open").doc;
        self.picture.paint(doc, damage, size, scale)
    }

    /// Brings the film to `time`, for another renderer to draw its page ([`Film::page`]) with the damage it returns.
    pub fn update(&mut self, time: f64, cues: &mut Vec<Cue>) -> Damage {
        let passed = time - self.time;
        let (scene, into) = at(time);
        let mut from = into - passed;
        if self.now.as_ref().is_none_or(|o| o.scene != scene) {
            let next = self.next.take().filter(|o| o.scene == scene);
            self.now = Some(next.unwrap_or_else(|| self.open(scene)));
            self.picture.forget();
            self.opened = true;
            // The scene's own first moment is new too.
            from = -1.0;
        }
        let playing = self.playing && (0.0..JUMP).contains(&passed);
        self.time = time;
        self.playing = true;
        let doc = &mut self.now.as_mut().expect("a scene is open").doc;
        doc.set_time(into);
        let damage = doc.update(view(self.room));
        if playing && passed > 0.0 {
            cues.push(Cue::Moment(scene, from, into));
            for e in doc.animation_events() {
                if matches!(e.kind, AnimationEventKind::Start | AnimationEventKind::Iteration) {
                    cues.push(Cue::Animation(scene, into, e.name.to_string()));
                }
            }
        }
        damage
    }

    /// The scene playing, as a page.
    pub fn page(&mut self) -> &mut Document {
        &mut self.now.as_mut().expect("a scene is open").doc
    }

    /// Whether another scene is open than at the last call.
    pub fn take_opened(&mut self) -> bool {
        std::mem::take(&mut self.opened)
    }

    /// The CPU draws again, after another renderer did.
    pub fn redraw(&mut self) {
        self.picture.forget();
    }

    /// The film's picture, as it was drawn last.
    pub fn image(&self) -> &ruin::Image {
        self.picture.image()
    }
}

/// The subtitles are `.say` in every scene.
fn caption(doc: &mut Document, at: Option<u32>) {
    let css = match at {
        None => ".say { display: none; }".into(),
        Some(LOW) => String::new(),
        Some(bottom) => format!(".say {{ bottom: {bottom}px; }}"),
    };
    if !css.is_empty() || doc.has_stylesheet("captions") {
        doc.set_stylesheet("captions", &css);
    }
}

/// The logo is the stage's `::after` in every scene, and goes to the screen's own corner.
fn logo(doc: &mut Document, room: f32, (left, up): (u32, u32)) {
    let css = match (room - left as f32, up) {
        (0.0, 0) => String::new(),
        (right, up) => format!(".stage::after {{ translate: {right}px -{up}px; }}"),
    };
    if !css.is_empty() || doc.has_stylesheet("logo") {
        doc.set_stylesheet("logo", &css);
    }
}

/// Puts the stage in the middle of a wider screen, with what `room.css` has for its scene.
fn make_room(open: &mut Open, room: f32) {
    if room == 0.0 {
        if open.doc.has_stylesheet("room") {
            open.doc.set_stylesheet("room", "");
        }
        return;
    }
    let mut css = format!("body {{ margin-left: {room}px; }}\n");
    for part in include_str!("room.css").split("/* == ").skip(1) {
        let (name, rest) = part.split_once(" == ").expect("each part names its scene");
        if name == "all" || name == SCENES[open.scene].0 {
            css += rest.split_once("*/").expect("a comment ends").1;
        }
    }
    open.doc.set_stylesheet("room", &css);
}
