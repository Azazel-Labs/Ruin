//! The app, which knows the page and the remote's keys, and nothing of the TV.

use ruin::document::FocusFrom;
use ruin::{Document, EventKind, Input, Key, NodeId, Swipe, User};

use crate::shows::{ROWS, SHOWS};

/// How long the player's controls stay after a key, in seconds.
const CONTROLS: f64 = 3.0;

pub fn page() -> Document {
    Document::from_html("page.html", include_str!("../page.html"))
}

struct Playing {
    show: usize,
    paused: bool,
    /// Seconds until the controls go away.
    controls: f64,
    /// The seconds shown.
    said: Option<u64>,
    /// Where the bar is, which goes by tens: a show keeps its own seconds.
    bar: f64,
}

pub struct Tv {
    /// Each row's shows on the page: the element, and its place in [`SHOWS`].
    rows: Vec<Vec<(NodeId, usize)>>,
    /// The row and the show with the focus.
    at: Option<(usize, usize)>,
    /// Where each row was left.
    left: Vec<usize>,
    /// How far each show has been watched, in seconds.
    watched: [f64; SHOWS.len()],
    playing: Option<Playing>,
    /// Where the finger was on the remote.
    finger: Option<(f32, f32)>,
    /// How far the show with the focus leans toward where the finger goes.
    lean: (f32, f32),
}

impl Tv {
    /// Fills the page. `kept` is what [`Tv::kept`] said the last time.
    pub fn new(doc: &mut Document, kept: Option<&str>) -> Tv {
        doc.set_event_log(true);
        let mut watched = [0.0; SHOWS.len()];
        (watched[0], watched[4], watched[2]) = (2412.0, 3660.0, 540.0);
        for (i, line) in kept.unwrap_or_default().lines().enumerate().take(SHOWS.len()) {
            if let Ok(seconds) = line.parse::<u32>() {
                watched[i] = f64::from(seconds).min(SHOWS[i].length);
            }
        }
        let mut rows = Vec::new();
        if let Some(all) = doc.element_by_id("rows") {
            for (name, shows) in ROWS {
                let buttons: String = shows
                    .iter()
                    .map(|s| {
                        format!(
                            "<button class=\"show\" aria-label=\"{}\">{}</button>",
                            SHOWS[*s].name, SHOWS[*s].art
                        )
                    })
                    .collect();
                let html = format!("<section><h2>{name}</h2><div class=\"row\">{buttons}</div></section>");
                let row = add(doc, all, &html).and_then(|section| doc.tree().children(section).nth(1));
                let buttons: Vec<NodeId> = row.map_or(Vec::new(), |row| doc.tree().children(row).collect());
                rows.push(buttons.into_iter().zip(shows.iter().copied()).collect());
            }
        }
        let mut tv = Tv {
            left: vec![0; rows.len()],
            rows,
            at: None,
            watched,
            playing: None,
            finger: None,
            lean: (0.0, 0.0),
        };
        for show in 0..SHOWS.len() {
            tv.show_watched(doc, show);
        }
        tv.focus(doc, 0, 0);
        tv
    }

    /// Takes a key of the remote's going down, before the page. The page has the arrows, and Enter while nothing plays:
    /// [`Tv::frame`] hears what they did. Returns `false` when it closes the app.
    pub fn key(&mut self, doc: &mut Document, key: &str) -> bool {
        let Some(playing) = &mut self.playing else {
            let Some((row, at)) = self.at else {
                return key != "BrowserBack";
            };
            match key {
                "BrowserBack" | "Escape" => {
                    // To the start of the row, then to the top, then out, as Google's own apps for TVs do.
                    if (row, at) == (0, 0) {
                        return false;
                    }
                    self.focus(doc, if at == 0 { 0 } else { row }, 0);
                }
                "MediaPlayPause" | "MediaPlay" => self.play(doc, self.rows[row][at].1),
                _ => {}
            }
            return true;
        };
        let show = playing.show;
        playing.controls = CONTROLS;
        match key {
            "BrowserBack" | "Escape" => self.stop(doc),
            "Enter" | "MediaPlayPause" => playing.paused = !playing.paused,
            "MediaPlay" => playing.paused = false,
            "MediaPause" => playing.paused = true,
            "MediaRewind" => self.watched[show] -= 60.0,
            "MediaFastForward" => self.watched[show] += 60.0,
            _ => {}
        }
        self.watched[show] = self.watched[show].clamp(0.0, SHOWS[show].length);
        true
    }

    /// Takes a finger on the remote's touch surface, for a remote with one. It goes along the shows as the arrows do, and
    /// moves the bar while the show is paused. While it plays, a finger that moves shows the controls alone. It can come
    /// each frame, with no finger too.
    pub fn swipe(&mut self, doc: &mut Document, swipe: Swipe) {
        let moved = swipe.at.is_some() && swipe.at != self.finger;
        self.finger = swipe.at;
        let playing = self.playing.as_mut().filter(|p| !p.paused);
        let swipe = playing.map_or(swipe, |playing| {
            if moved {
                playing.controls = CONTROLS;
            }
            Swipe::lifted()
        });
        doc.input(User::FIRST, Input::Swipe(swipe));
    }

    /// An arrow in the rows, from a key or a finger: `navkeys` leaves them to the app, for each row to stay where it was
    /// left.
    fn arrow(&mut self, doc: &mut Document, key: Key) {
        let Some((row, at)) = self.at else { return };
        match key {
            Key::Left if at > 0 => self.focus(doc, row, at - 1),
            Key::Right if at + 1 < self.rows[row].len() => self.focus(doc, row, at + 1),
            Key::Up if row > 0 => self.focus(doc, row - 1, self.left[row - 1]),
            Key::Down if row + 1 < self.rows.len() => self.focus(doc, row + 1, self.left[row + 1]),
            _ => {}
        }
    }

    /// A frame, `seconds` after the last: takes what was done on the page, and goes on playing.
    pub fn frame(&mut self, doc: &mut Document, seconds: f64) {
        if self.playing.is_none() {
            let arrows: Vec<Key> = doc
                .events()
                .iter()
                .filter_map(|e| match e.kind {
                    EventKind::Key { key, .. } => Some(key),
                    _ => None,
                })
                .collect();
            for key in arrows {
                self.arrow(doc, key);
            }
        }
        self.lean(doc);
        let pressed = doc
            .events()
            .iter()
            .find(|e| matches!(e.kind, EventKind::Activated))
            .map(|e| e.node);
        if self.playing.is_none()
            && let Some((_, show)) = self.rows.iter().flatten().find(|(node, _)| Some(*node) == pressed)
        {
            self.play(doc, *show);
        }
        let Some(playing) = &mut self.playing else { return };
        let (show, paused) = (playing.show, playing.paused);
        let bar = doc.element_by_id("bar");
        let moved = doc
            .events()
            .iter()
            .any(|e| Some(e.node) == bar && matches!(e.kind, EventKind::Edited));
        if moved && let Some(to) = bar.and_then(|bar| doc.value(bar)?.parse::<f64>().ok()) {
            self.watched[show] = (self.watched[show] + to - playing.bar).clamp(0.0, SHOWS[show].length);
            playing.bar = to;
            playing.controls = CONTROLS;
        }
        if !paused {
            playing.controls -= seconds;
            self.watched[show] = (self.watched[show] + seconds).min(SHOWS[show].length);
        }
        let quiet = playing.controls <= 0.0;
        if let Some(player) = doc.element_by_id("player") {
            doc.set_class(player, "paused", paused);
            doc.set_class(player, "quiet", quiet);
        }
        let now = self.watched[show] as u64;
        if !quiet && playing.said != Some(now) {
            playing.said = Some(now);
            say(doc, "time", &clock(now));
            if let Some(bar) = bar {
                doc.set_value(bar, &now.to_string());
                playing.bar = doc.value(bar).and_then(|v| v.parse().ok()).unwrap_or_default();
            }
        }
        if self.watched[show] >= SHOWS[show].length {
            self.watched[show] = 0.0;
            self.stop(doc);
        }
    }

    /// How far each show has been watched, to go on from the next time: whole seconds, a show to a line.
    pub fn kept(&self) -> String {
        self.watched
            .iter()
            .map(|seconds| format!("{}\n", *seconds as u32))
            .collect()
    }

    /// Whether a show is playing, which takes a frame after a frame.
    pub fn is_playing(&self) -> bool {
        self.playing.as_ref().is_some_and(|p| !p.paused)
    }

    /// Puts the focus on a show, and what it's about above the rows.
    fn focus(&mut self, doc: &mut Document, row: usize, at: usize) {
        let Some((node, show)) = self.rows.get(row).and_then(|r| r.get(at)).copied() else {
            return;
        };
        let before = self.at.and_then(|(row, at)| self.rows.get(row)?.get(at)).copied();
        if let Some((old, _)) = before
            && old != node
            && self.lean != (0.0, 0.0)
        {
            doc.set_attr(old, "style", None);
            self.lean = (0.0, 0.0);
        }
        self.at = Some((row, at));
        self.left[row] = at;
        doc.focus(User::FIRST, Some(node), FocusFrom::Keyboard);
        // The row with the focus is the first to be seen, and its show is at the left while more come after it.
        if let Some(rows) = doc.element_by_id("rows") {
            doc.scroll_to(rows, (0.0, row as f32 * 172.0));
        }
        if let Some(shelf) = doc.tree().get(node).and_then(|n| n.parent()) {
            doc.scroll_to(shelf, (at as f32 * 210.0, 0.0));
        }
        if before.is_some_and(|(_, old)| old == show) {
            return;
        }
        let show = &SHOWS[show];
        say(doc, "name", show.name);
        say(doc, "facts", show.facts);
        say(doc, "story", show.story);
        put(doc, "behind", show.art);
    }

    /// Leans the show with the focus toward where the finger goes: the remote answers before it does anything.
    fn lean(&mut self, doc: &mut Document) {
        let lean = doc.swipe_lean(User::FIRST);
        if lean == self.lean {
            return;
        }
        self.lean = lean;
        if let Some((row, at)) = self.at {
            let style = format!("translate: {:.1}px {:.1}px", lean.0 * 5.0, lean.1 * 5.0);
            doc.set_attr(self.rows[row][at].0, "style", Some(&style));
        }
    }

    fn play(&mut self, doc: &mut Document, show: usize) {
        self.playing = Some(Playing {
            show,
            paused: false,
            controls: CONTROLS,
            said: None,
            bar: 0.0,
        });
        put(doc, "picture", SHOWS[show].art);
        say(doc, "playing", SHOWS[show].name);
        say(doc, "length", &clock(SHOWS[show].length as u64));
        self.open(doc, true);
        if let Some(bar) = doc.element_by_id("bar") {
            doc.set_attr(bar, "max", Some(&SHOWS[show].length.to_string()));
            doc.focus(User::FIRST, Some(bar), FocusFrom::Keyboard);
        }
    }

    fn stop(&mut self, doc: &mut Document) {
        if let Some(playing) = self.playing.take() {
            self.show_watched(doc, playing.show);
        }
        self.open(doc, false);
        put(doc, "picture", "");
        if let Some((row, at)) = self.at {
            self.focus(doc, row, at);
        }
    }

    fn open(&self, doc: &mut Document, open: bool) {
        if let Some(player) = doc.element_by_id("player") {
            doc.set_class(player, "open", open);
        }
    }

    /// The line on a show's picture that says how much of it was watched, wherever it is.
    fn show_watched(&self, doc: &mut Document, show: usize) {
        let part = 100.0 * self.watched[show] / SHOWS[show].length;
        for (node, _) in self.rows.iter().flatten().filter(|(_, s)| *s == show) {
            if let Some(old) = doc.tree().children(*node).nth(1) {
                _ = doc.remove(old);
            }
            if part > 0.0 {
                add(
                    doc,
                    *node,
                    &format!("<span class=\"seen\"><i style=\"width: {part:.1}%\"></i></span>"),
                );
            }
        }
    }
}

fn clock(seconds: u64) -> String {
    format!("{}:{:02}:{:02}", seconds / 3600, seconds / 60 % 60, seconds % 60)
}

/// Puts markup at the end of `parent`, and returns its first element.
fn add(doc: &mut Document, parent: NodeId, html: &str) -> Option<NodeId> {
    let made = doc.insert_html(parent, None, html).inspect_err(|e| eprintln!("{e}"));
    made.ok()?.first().copied()
}

/// Puts a picture in an element, in place of the one there was.
fn put(doc: &mut Document, id: &str, art: &str) {
    let Some(node) = doc.element_by_id(id) else { return };
    let old: Vec<NodeId> = doc.tree().children(node).collect();
    for old in old {
        _ = doc.remove(old);
    }
    if !art.is_empty() {
        add(doc, node, art);
    }
}

/// Puts text in an element, which may have none yet.
fn say(doc: &mut Document, id: &str, text: &str) {
    let Some(node) = doc.element_by_id(id) else { return };
    if doc.tree().children(node).next().is_some() {
        doc.set_text(node, text);
    } else if let Err(e) = doc.create_text(node, None, text) {
        eprintln!("{e}");
    }
}

#[cfg(test)]
mod tests;
