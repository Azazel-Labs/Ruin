//! How long input waits, for each player: how long a press is held before it means something else, how soon a held
//! direction repeats, and the ways to play for someone who can't press quickly, steadily or at all.

use super::{Button, Input, PadButton, PointerKind, Response, keys};
use crate::Change;
use crate::document::Document;
use crate::document::focus::{Key, User};

/// How long input waits before it means something, in seconds: a player's own settings. For someone whose hands shake,
/// are slow, or press with one switch, the usual times are too short, or a press without a button is what they need.
///
/// 0 turns a time's part off: with a `hold` of 0, holding a finger still never selects a word. A negative time, or one
/// that's no number, is the usual one.
///
/// ```
/// use ruin::document::{Document, InputTimes, User};
/// let mut doc = Document::from_html("menu.html", "<button>Play</button><button>Quit</button>");
/// let mut times = InputTimes::default();
/// // A press has to be held for longer, and a second one right after the first is a shaking hand's.
/// times.hold = 1.0;
/// times.again = 0.3;
/// assert!(doc.set_input_times(User::FIRST, times).changed());
/// assert_eq!(doc.input_times(User::FIRST), times);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct InputTimes {
    /// How long a gamepad's direction is held before it repeats: 0.4. (A keyboard repeats as the system has it.)
    pub first_repeat: f64,
    /// Then, how long between repeats: 0.1.
    pub repeat: f64,
    /// How long a touch is held still before it selects the word under it, or is a long press on a game's own touch
    /// control: 0.5.
    pub hold: f64,
    /// How soon a second click has to come to make a double click: 0.5. A double tap on a game's own touch control has
    /// seven tenths of it.
    pub multi_click: f64,
    /// How soon after a button, key or finger let go a second press of it is taken for a shaking hand's, and ignored:
    /// 0, which ignores none. Ignoring quick presses, there are no quick double clicks either. Typing in a field isn't
    /// touched, nor are a game's own touch controls.
    pub again: f64,
    /// How long a mouse, a pen, or eyes or a head that move the pointer rest on a control before that presses it: 0,
    /// which never does. It presses once, and again only after the pointer left and came back.
    pub rest: f64,
    /// How long the focus stays on each control before it goes on to the next by itself, for someone who plays with one
    /// switch: 0, which leaves it where it is. Space, Enter or a gamepad's South button then presses the control it's
    /// on. See the "One switch" part of docs/input.md.
    pub scan: f64,
}

impl Default for InputTimes {
    fn default() -> InputTimes {
        InputTimes {
            first_repeat: 0.4,
            repeat: 0.1,
            hold: 0.5,
            multi_click: 0.5,
            again: 0.0,
            rest: 0.0,
            scan: 0.0,
        }
    }
}

/// One of [`InputTimes`], for a host that keeps its settings by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum InputTime {
    FirstRepeat,
    Repeat,
    Hold,
    MultiClick,
    Again,
    Rest,
    Scan,
}

impl InputTime {
    pub const ALL: [InputTime; 7] = [
        InputTime::FirstRepeat,
        InputTime::Repeat,
        InputTime::Hold,
        InputTime::MultiClick,
        InputTime::Again,
        InputTime::Rest,
        InputTime::Scan,
    ];

    /// Its name in a settings file: `first-repeat`, say.
    pub fn name(self) -> &'static str {
        match self {
            InputTime::FirstRepeat => "first-repeat",
            InputTime::Repeat => "repeat",
            InputTime::Hold => "hold",
            InputTime::MultiClick => "multi-click",
            InputTime::Again => "again",
            InputTime::Rest => "rest",
            InputTime::Scan => "scan",
        }
    }

    pub fn from_name(name: &str) -> Option<InputTime> {
        InputTime::ALL.into_iter().find(|t| t.name() == name)
    }
}

impl InputTimes {
    pub fn get(&self, time: InputTime) -> f64 {
        match time {
            InputTime::FirstRepeat => self.first_repeat,
            InputTime::Repeat => self.repeat,
            InputTime::Hold => self.hold,
            InputTime::MultiClick => self.multi_click,
            InputTime::Again => self.again,
            InputTime::Rest => self.rest,
            InputTime::Scan => self.scan,
        }
    }

    /// These, with `time` at `seconds`: at the usual ones when that's negative or no number.
    pub fn with(mut self, time: InputTime, seconds: f64) -> InputTimes {
        *self.of(time) = seconds;
        self.checked()
    }

    fn of(&mut self, time: InputTime) -> &mut f64 {
        match time {
            InputTime::FirstRepeat => &mut self.first_repeat,
            InputTime::Repeat => &mut self.repeat,
            InputTime::Hold => &mut self.hold,
            InputTime::MultiClick => &mut self.multi_click,
            InputTime::Again => &mut self.again,
            InputTime::Rest => &mut self.rest,
            InputTime::Scan => &mut self.scan,
        }
    }

    /// These, with the usual time for each that's no time.
    fn checked(mut self) -> InputTimes {
        let usual = InputTimes::default();
        for time in InputTime::ALL {
            let v = self.of(time);
            if !v.is_finite() || *v < 0.0 {
                *v = usual.get(time);
            }
        }
        self
    }

    /// How long until a held direction first repeats, and then between repeats; `None` when it doesn't.
    pub(super) fn repeats(&self) -> Option<(f64, f64)> {
        (self.first_repeat > 0.0 && self.repeat > 0.0).then_some((self.first_repeat, self.repeat))
    }

    /// Whether a press held for `seconds` is held long enough to mean something else.
    pub(super) fn held(&self, seconds: f64) -> bool {
        self.hold > 0.0 && seconds >= self.hold
    }

    /// Whether a click `seconds` after another makes a double click.
    pub(super) fn clicks_again(&self, seconds: f64) -> bool {
        self.multi_click > 0.0 && seconds <= self.multi_click
    }

    /// Whether a tap `seconds` after another makes a double tap on a game's touch control.
    pub(super) fn taps_again(&self, seconds: f64) -> bool {
        self.clicks_again(seconds / 0.7)
    }
}

/// What a press is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pressed {
    Pointer(Button),
    Key(Key),
    Pad(PadButton),
}

/// One player's last press, to tell a shaking hand's second from it.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Steady {
    /// What was let go last, when, and whether the page took it.
    last: Option<(Pressed, f64, bool)>,
    /// Whether the page took the press that's down.
    taken: bool,
    /// The press that's ignored until it's let go: a pointer's with its id.
    ignoring: Option<(Pressed, u64)>,
}

impl Document {
    /// Sets how long `user`'s input waits before it means something: see [`InputTimes`].
    pub fn set_input_times(&mut self, user: User, times: InputTimes) -> Change {
        let times = times.checked();
        let was = std::mem::replace(&mut self.input.times[user.index()], times);
        if was == times {
            return Change::Unchanged;
        }
        if times.repeats().is_none() {
            self.stop_repeating(user);
        }
        if was.again != times.again {
            self.input.steady[user.index()] = Steady::default();
        }
        if was.scan != times.scan {
            self.start_scan(user);
        }
        if was.rest != times.rest {
            self.start_rest(user);
        }
        Change::Changed
    }

    /// How long `user`'s input waits.
    pub fn input_times(&self, user: User) -> InputTimes {
        self.input.times[user.index()]
    }

    /// Every user's times and buttons, as `old` has them.
    pub(crate) fn keep_input_times_from(&mut self, old: &Document) {
        self.input.buttons = old.input.buttons;
        for user in User::ALL {
            self.set_input_times(user, old.input_times(user));
        }
    }

    /// What `input` presses or lets go, its pointer's id (0 for anything else), when, and whether it goes down.
    fn press_of(&self, user: User, input: &Input<'_>) -> Option<(Pressed, u64, f64, bool)> {
        let now = self.media.time;
        let key = |key: Key, down| {
            let typing = self.editing(user).is_some();
            (!typing).then_some((Pressed::Key(key), 0, now, down))
        };
        match *input {
            Input::PointerDown { pointer: p, button } => {
                Some((Pressed::Pointer(button), p.id, self.event_time(&p), true))
            }
            Input::PointerUp { pointer: p, button } => {
                Some((Pressed::Pointer(button), p.id, self.event_time(&p), false))
            }
            Input::Key(k) if !(k.down && k.repeat) => key(keys::action(k.key, k.code, k.mods)?.0, k.down),
            Input::Nav { key: k, down, .. } => key(k, down),
            Input::Pad { button, down } => Some((Pressed::Pad(button), 0, now, down)),
            _ => None,
        }
    }

    /// The answer to `input` when it's a shaking hand's second press, or the end of one: nothing else hears of it. It's
    /// taken when the press before it was, so that it doesn't reach the game behind the page either.
    pub(super) fn ignored_again(&mut self, user: User, input: &Input<'_>) -> Option<Response> {
        let u = user.index();
        let within = self.input.times[u].again;
        if within <= 0.0 {
            return None;
        }
        if matches!(input, Input::Blur | Input::PointerCancel(_)) {
            self.input.steady[u].ignoring = None;
            return None;
        }
        // The rest of an ignored touch: where it moves is no scroll.
        if let Input::PointerMove(p) | Input::PointerLeave(p) = input
            && p.kind == PointerKind::Touch
            && matches!(self.input.steady[u].ignoring, Some((Pressed::Pointer(_), id)) if id == p.id)
        {
            return Some(self.ignore(user));
        }
        let (what, id, time, down) = self.press_of(user, input)?;
        let steady = &mut self.input.steady[u];
        if down {
            let again = |&(last, at, _): &(Pressed, f64, bool)| last == what && (0.0..within).contains(&(time - at));
            steady.ignoring = steady.last.filter(again).map(|_| (what, id));
            return steady.ignoring.map(|_| self.ignore(user));
        }
        if steady.ignoring != Some((what, id)) {
            return None;
        }
        steady.ignoring = None;
        Some(self.ignore(user))
    }

    /// The answer to an input that's ignored: `user`'s last press's.
    fn ignore(&mut self, user: User) -> Response {
        self.input.aiming = None;
        Response::over(self.input.steady[user.index()].last.is_some_and(|l| l.2))
    }

    /// Keeps what `input` pressed or let go, and whether the page took it, for [`Document::ignored_again`].
    pub(super) fn note_press(&mut self, user: User, input: &Input<'_>, taken: bool) {
        let u = user.index();
        if self.input.times[u].again <= 0.0 {
            return;
        }
        let Some((what, _, time, down)) = self.press_of(user, input) else {
            return;
        };
        let steady = &mut self.input.steady[u];
        if down {
            steady.taken = taken;
        } else {
            steady.last = Some((what, time, taken || steady.taken));
        }
    }
}

#[cfg(test)]
mod tests;
