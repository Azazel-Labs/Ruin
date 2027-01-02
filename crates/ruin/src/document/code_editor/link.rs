//! Going to where something is defined: what's under the mouse is a link while Ctrl is held, or Command on a Mac, and where it led
//! is marked for a moment. Ported from VS Code's `goToDefinitionAtPosition.ts` and `clickLinkGesture.ts` (see
//! `code/editor/LICENSE`).

use super::*;
use crate::document::field::lines::Rows;
use crate::document::{KeyEvent, Platform, User};

/// How long the place that someone went to is marked.
const MARKED: f64 = 0.35;

/// The link of one editor, and where one led.
#[derive(Default)]
pub(super) struct Shown {
    /// Who is on the word that the app was asked about, and that.
    on: Option<(User, Range<Place>)>,
    /// The text, and how far it was scrolled: with another, it isn't under the mouse any more.
    of: Option<(u64, u64, (f32, f32))>,
    /// What looks like a link.
    pub(super) text: Option<Range<Place>>,
    /// How many places were gone to, as the editor counts them, and until when the last is marked.
    arrivals: u64,
    until: Option<f64>,
    marks: Vec<NodeId>,
}

impl View {
    fn stop_link(&mut self) {
        self.link.on = None;
        self.link.of = None;
        self.editor.stop_asking_link();
    }
}

impl Document {
    /// Whether `user` holds the key that has the mouse go to what's defined.
    fn holds_link_key(&self, user: User) -> bool {
        let held = self.modifiers(user);
        match self.code_platform() {
            Platform::MacOs | Platform::Ios => held.meta,
            _ => held.ctrl,
        }
    }

    /// Asks where what's under `user`'s mouse is defined while they hold the key for it, unless that was asked.
    pub(super) fn point_link(&mut self, user: User, i: usize) {
        let held = self.holds_link_key(user);
        let view = &mut self.code.list[i];
        let word = (view.hover.letter(user))
            .filter(|_| held && view.editor.answers().definitions)
            .and_then(|letter| Some((letter.start, view.editor.word_at(letter.start)?)))
            .filter(|(place, word)| *place < word.end);
        match word {
            None => self.leave_link(user, i),
            Some((_, word)) if view.link.on == Some((user, word.clone())) => {}
            Some((place, word)) => {
                view.stop_link();
                view.link.on = Some((user, word));
                view.editor.ask_link(place);
            }
        }
    }

    /// What's under `user`'s mouse is no link any more.
    pub(super) fn leave_link(&mut self, user: User, i: usize) {
        let view = &mut self.code.list[i];
        if view.link.on.as_ref().is_some_and(|on| on.0 == user) {
            view.stop_link();
        }
    }

    /// The key that makes links goes down or up in editor `i`. Any other ends them.
    pub(super) fn link_key(&mut self, user: User, i: usize, k: &KeyEvent<'_>) {
        let own = match self.code_platform() {
            Platform::MacOs | Platform::Ios => matches!(k.key, "Meta" | "OS" | "Super"),
            _ => k.key == "Control",
        };
        if own && k.down {
            self.point_link(user, i);
        } else if own || k.down {
            self.leave_link(user, i);
        }
    }

    /// Whether a press of `user`'s on `target` goes to what's defined there when it's let go.
    pub(super) fn presses_link(&self, user: User, i: usize, target: NodeId, at: (f32, f32)) -> bool {
        let view = &self.code.list[i];
        self.holds_link_key(user) && view.editor.answers().definitions && self.letter_under(view, target, at).is_some()
    }

    /// Goes to what's defined at the cursor, which a click with the key held has put there.
    pub(super) fn follow_link(&mut self, i: usize) {
        let view = &mut self.code.list[i];
        view.editor.follow_link();
        view.stop_link();
    }

    /// Finds what looks like a link in the text as it is now, and has the place that someone went to come into view.
    pub(super) fn sync_link(&mut self, view: &mut View) {
        let of = (
            view.editor.version(),
            view.opened,
            self.media.scroll_offset(view.boxes.scroll),
        );
        if view.link.on.is_some() && *view.link.of.get_or_insert(of) != of {
            view.stop_link();
        }
        view.link.text = view.editor.link();
        let now = self.media.time;
        let (place, count) = view.editor.arrived();
        if place.is_none() {
            view.link.until = None;
        } else if view.link.arrivals != count {
            view.link.until = Some(now + MARKED);
            view.reveal = Some(Reveal::Top);
        }
        view.link.arrivals = count;
        match view.link.until {
            Some(until) if until > now => self.wake_at(until),
            _ => view.link.until = None,
        }
    }

    /// Marks the place that someone went to, where the live frame has it. Says whether that changed anything.
    pub(super) fn place_arrival(&mut self, view: &mut View) -> bool {
        let frame = self.current.as_ref().map(|c| &c.0);
        let range = view.editor.arrived().0.filter(|_| view.link.until.is_some());
        let marks = match (frame, range) {
            (Some(frame), Some(range)) => view.marks_of(frame, range),
            _ => Vec::new(),
        };
        let mut boxes = std::mem::take(&mut view.link.marks);
        let changed = self.place_code_marks(&mut boxes, view.boxes.under, "ruin-code-arrived", &marks);
        view.link.marks = boxes;
        changed
    }
}

impl View {
    /// Where some text is in the lines in view.
    pub(super) fn marks_of(&self, frame: &Frame, range: &Range<Place>) -> Vec<marks::Mark> {
        let on = |row: &&rows::Row| range.start.line <= row.line && row.line <= range.end.line;
        let rows = self.rows.iter().filter(on);
        rows.filter_map(|row| {
            let text = Rows::of(frame, row.node)?;
            let (x, style) = marks::mark_on(&text, row.line, range, 0.0)?;
            Some(marks::Mark {
                x,
                y: row.down(self.height),
                style: Some(style),
            })
        })
        .collect()
    }
}
