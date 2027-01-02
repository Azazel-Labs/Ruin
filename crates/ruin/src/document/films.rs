//! Animated pictures: the GIF, WebP and PNG files of several frames a page shows, played by its clock.
//!
//! Paint draws a picture's first frame wherever the page shows it (an `img`, a background, a border, a list
//! marker), and this puts the frame of the time in its place, in the commands themselves. A frame is as big as the
//! first, so nothing is styled or laid out for it, and only the commands that draw it are damage.
//!
//! Everything that shows a file shows the same frame of it, as in browsers. It starts when it's first seen, stands
//! still while no part of it is in view, and goes on from there when it's seen again: a page wakes for a picture's next
//! frame ([`Document::next_frame_at`]) only while someone could see it. One picture of each file is kept, never all
//! its frames.
//!
//! All of a page's pictures share how many pixels they may draw ([`Purse`]) and keep ([`MOST_KEPT`]): a file of a few
//! kilobytes can say that it's as big as a screen, and a page can show many. Past that they play slower, each in turn,
//! or stay as they are.

use std::ops::Range;
use std::sync::Arc;

use crate::document::{Damage, Document, Viewport, field};
use crate::paint::image::{Animation, Image, Reel};
use crate::paint::{Cmd, DisplayList, filter_reach, vector};

/// The most frames of a picture drawn at once to catch up with the clock. Past that it goes on from where it was: one
/// whose frames take longer to draw than to show would fall further behind with each.
const MOST: u32 = 32;
/// The pixels a page's pictures may draw in a second of its clock, all together: 1920 by 1080, 24 times.
const A_SECOND: f64 = 1920.0 * 1080.0 * 24.0;
/// The most pixels saved up for one look, or a frame of the biggest picture that plays.
const AT_ONCE: f64 = (1u64 << 23) as f64;
/// The most drawn for a page that hasn't been shown yet, whose pictures may be far into their animations.
const AT_FIRST: f64 = (1u64 << 27) as f64;
/// The most pixels in the frames of the pictures that are playing, all together. Others stay as they are.
const MOST_KEPT: u64 = 1 << 25;

/// How soon before a frame's time a look is taken, in seconds: a little more than what [`Animation::at`] counts as there.
const EARLY: f64 = 2e-6;

/// The animated pictures a document has loaded.
#[derive(Default)]
pub(crate) struct Films {
    films: Vec<Film>,
    /// Whether the list may show other frames than these say.
    stale: bool,
    /// Whether there has been an update since the first of them.
    looked: bool,
    /// The view and the time at the last look, and when a picture in view next changes.
    view: [f32; 4],
    time: f64,
    next: f64,
    /// The commands that draw them, each with its film, kept for the next look.
    draws: Vec<(usize, usize)>,
    purse: Purse,
    /// The film whose turn it is to draw first: one that had to wait at the last look.
    first: usize,
}

/// What a page's pictures may draw now, in pixels.
struct Purse {
    left: f64,
    /// Whether one is waiting for it to hold enough, so that no other takes it first.
    waited: bool,
    /// All that was drawn, for the tests.
    #[cfg(test)]
    drawn: f64,
}

impl Default for Purse {
    fn default() -> Purse {
        Purse {
            left: AT_FIRST,
            waited: false,
            #[cfg(test)]
            drawn: 0.0,
        }
    }
}

impl Purse {
    /// Puts in what `seconds` more allow.
    fn fill(&mut self, seconds: f64) {
        self.left = (self.left + seconds.max(0.0) * A_SECOND).min(AT_ONCE);
        self.waited = false;
    }

    /// Takes `pixels` out, when there are as many.
    fn take(&mut self, pixels: f64) -> bool {
        self.left >= pixels && self.owe(pixels)
    }

    /// Takes `pixels` out, when there are as many, or as many as there can be: what's owed then is made up for before
    /// the next.
    fn owe(&mut self, pixels: f64) -> bool {
        if self.waited || self.left < pixels.min(AT_ONCE) {
            return false;
        }
        self.left -= pixels;
        #[cfg(test)]
        {
            self.drawn += pixels;
        }
        true
    }

    /// How long until it holds `pixels`, or as many as it can.
    fn wait(&self, pixels: f64) -> f64 {
        ((pixels.min(AT_ONCE) - self.left) / A_SECOND).max(1e-3)
    }
}

struct Film {
    animation: Arc<Animation>,
    /// The picture as the page has it: its first frame.
    start: Arc<Image>,
    clock: Clock,
    reel: Option<Reel>,
    /// The frame `shown` is, and the time of the animation that ends it.
    frame: u32,
    until: f64,
    shown: Arc<Image>,
    seen: bool,
    /// How long until it may draw what it's waiting to, in seconds: infinity for one that's behind another.
    waits: Option<f64>,
    /// Whether its file went wrong, so it stays as it is.
    broken: bool,
}

/// Where a picture is in its animation.
#[derive(Clone, Copy)]
enum Clock {
    /// Not seen yet, and loaded at this time.
    Waiting(f64),
    /// It started at this time.
    Playing(f64),
    /// Out of view, this far into it.
    Still(f64),
}

impl Film {
    /// How far into its animation it is at `now`: on a page that hasn't been shown yet, since it was loaded.
    fn at(&self, now: f64, looked: bool) -> f64 {
        match self.clock {
            Clock::Waiting(_) if looked => 0.0,
            Clock::Waiting(since) | Clock::Playing(since) => (now - since).max(0.0),
            Clock::Still(at) => at,
        }
    }

    /// Shows the frame `at` into the animation.
    fn turn(&mut self, at: f64) {
        let (frame, until) = self.animation.at(at);
        self.until = until;
        if frame != self.frame && !self.broken {
            match self.draw(frame) {
                Ok(image) => (self.frame, self.shown) = (frame, Arc::new(image)),
                Err(_) => self.broken = true,
            }
        }
        if self.broken {
            self.until = f64::INFINITY;
        }
        if self.until == f64::INFINITY {
            // It's over: only the picture stays.
            self.reel = None;
        }
    }

    fn draw(&mut self, frame: u32) -> Result<Image, crate::paint::image::Error> {
        let reel = match &mut self.reel {
            Some(reel) => reel,
            None => self.reel.insert(Reel::new(&self.animation)?),
        };
        reel.frame(frame)
    }

    /// How many pixels are in one of its frames.
    fn pixels(&self) -> u64 {
        let (width, height) = self.shown.size();
        u64::from(width) * u64::from(height)
    }

    /// How many frames it draws to show `frame`.
    fn work(&self, frame: u32) -> u32 {
        match &self.reel {
            _ if frame == self.frame => 0,
            Some(reel) => reel.work(frame),
            None => frame + 1,
        }
    }

    /// Goes back to its start, holding nothing.
    fn rewind(&mut self) {
        (self.reel, self.frame, self.until) = (None, 0, 0.0);
        self.shown = Arc::clone(&self.start);
        self.clock = Clock::Still(0.0);
    }

    /// Plays on to `now`, seen or not, as far as `purse` lets it.
    fn play(&mut self, now: f64, looked: bool, purse: &mut Purse) {
        self.waits = None;
        let at = self.at(now, looked);
        if !self.seen {
            if matches!(self.clock, Clock::Playing(_)) {
                self.clock = Clock::Still(at);
            }
            return;
        }
        let going = matches!(self.clock, Clock::Playing(_));
        self.clock = Clock::Playing(now - at);
        let pixels = self.pixels() as f64;
        let work = self.work(self.animation.at(at).0);
        if work == 0 || self.broken || ((!looked || work <= MOST) && purse.take(f64::from(work) * pixels)) {
            return self.turn(at);
        }
        // Too far for now: the next frame, and on from there.
        let next = match going && self.until.is_finite() {
            true => self.until,
            false => self.until.min(at),
        };
        let need = f64::from(self.work(self.animation.at(next).0)) * pixels;
        self.clock = Clock::Playing(now - next);
        if purse.owe(need) {
            return self.turn(next);
        }
        self.waits = Some(if purse.waited { f64::INFINITY } else { purse.wait(need) });
        purse.waited = true;
    }

    /// Its frame as `was` shows it: upright, or as the file stored it.
    fn like(&self, was: &Image) -> Arc<Image> {
        match was.orientation() == self.shown.orientation() {
            true => Arc::clone(&self.shown),
            false => self.shown.as_encoded(),
        }
    }
}

impl Films {
    pub(super) fn any(&self) -> bool {
        !self.films.is_empty()
    }

    /// Takes in a picture the page may show, loaded at `time`.
    pub(crate) fn add(&mut self, image: &Arc<Image>, time: f64) {
        let Some(animation) = image.animation() else { return };
        self.stale = true;
        if self.find(animation).is_none() {
            self.films.push(Film {
                animation: Arc::clone(animation),
                start: Arc::clone(image),
                clock: Clock::Waiting(time),
                reel: None,
                frame: 0,
                until: 0.0,
                shown: Arc::clone(image),
                seen: false,
                waits: None,
                broken: false,
            });
        }
    }

    /// Lets go of the pictures that are no longer among `images`.
    pub(crate) fn keep<'a>(&mut self, images: impl Iterator<Item = &'a Arc<Image>>) {
        if self.films.is_empty() {
            return;
        }
        let kept: Vec<*const Animation> = images.filter_map(|i| i.animation()).map(Arc::as_ptr).collect();
        self.films.retain(|f| kept.contains(&Arc::as_ptr(&f.animation)));
        self.stale = true;
    }

    #[cfg(test)]
    pub(crate) fn drawn(&self) -> f64 {
        self.purse.drawn
    }

    #[cfg(test)]
    pub(crate) fn playing(&self) -> usize {
        self.films.iter().filter(|f| f.reel.is_some()).count()
    }

    /// When a picture in view next changes, or infinity.
    pub(crate) fn next(&self) -> f64 {
        if self.films.is_empty() {
            f64::INFINITY
        } else {
            self.next
        }
    }

    /// Plays those in view on to `now`, and says when the first of them next changes.
    fn play(&mut self, now: f64) -> f64 {
        let (n, first) = (self.films.len(), self.first);
        let mut next = f64::INFINITY;
        for k in (0..n).map(|k| (first + k) % n) {
            let idle = |f: &Film| f.reel.is_none() && f.until.is_finite();
            if self.films[k].seen && idle(&self.films[k]) && !self.room(k) {
                continue;
            }
            let f = &mut self.films[k];
            let waited = self.purse.waited;
            f.play(now, self.looked, &mut self.purse);
            if self.purse.waited && !waited {
                self.first = k;
            }
            if let (true, Clock::Playing(since)) = (f.seen, f.clock) {
                next = next.min(f.waits.map_or(since + f.until, |wait| now + wait));
            }
        }
        next
    }

    /// Whether film `k`, which holds no frames, may: those out of view let go of theirs when there's no room.
    fn room(&mut self, k: usize) -> bool {
        let need = self.films[k].pixels();
        let held = |films: &[Film]| -> u64 {
            let playing = films.iter().filter(|f| f.reel.is_some());
            playing.map(Film::pixels).sum()
        };
        if held(&self.films) + need > MOST_KEPT {
            self.films
                .iter_mut()
                .filter(|f| !f.seen && f.reel.is_some())
                .for_each(Film::rewind);
        }
        held(&self.films) + need <= MOST_KEPT
    }

    fn find(&self, animation: &Arc<Animation>) -> Option<usize> {
        self.films.iter().position(|f| Arc::ptr_eq(&f.animation, animation))
    }

    /// Notes the commands of `list` that draw them, and which are in `view` (left, top, right and bottom).
    fn look(&mut self, list: &DisplayList, view: [f32; 4]) {
        let mut draws = std::mem::take(&mut self.draws);
        draws.clear();
        for f in &mut self.films {
            f.seen = false;
        }
        let mut sight = Sight::new(list, view);
        for (i, cmd) in list.cmds.iter().enumerate() {
            let Cmd::Image { image, shape, .. } = cmd else {
                sight.pass(i, cmd);
                continue;
            };
            if let Some(k) = image.animation().and_then(|a| self.find(a)) {
                draws.push((i, k));
                let r = shape.rect;
                self.films[k].seen |= sight.sees([r.x, r.y, r.right(), r.bottom()]);
            }
        }
        self.draws = draws;
    }

    /// Puts each picture's frame in the commands that draw it, and returns those that changed.
    fn show(&self, list: &mut DisplayList) -> Vec<Range<usize>> {
        let mut changed: Vec<Range<usize>> = Vec::new();
        for &(i, k) in &self.draws {
            let Some(Cmd::Image { image, .. }) = list.cmds.get_mut(i) else {
                continue;
            };
            let now = self.films[k].like(image);
            if now.id() == image.id() {
                continue;
            }
            *image = now;
            match changed.last_mut() {
                Some(last) if last.end == i => last.end += 1,
                _ => changed.push(i..i + 1),
            }
        }
        changed
    }
}

/// What's in view as a list is walked: the clips and transforms open where it is.
struct Sight<'a> {
    list: &'a DisplayList,
    now: Open,
    open: Vec<Open>,
}

/// The page's part that shows, and how what's drawn there is moved to the page, or `None` where that isn't known.
#[derive(Clone, Copy)]
struct Open {
    clip: [f32; 4],
    moved: Option<vector::Transform>,
}

impl<'a> Sight<'a> {
    fn new(list: &'a DisplayList, view: [f32; 4]) -> Sight<'a> {
        Sight {
            list,
            now: Open {
                clip: view,
                moved: Some(vector::IDENTITY),
            },
            open: Vec::new(),
        }
    }

    /// Whether any of the rectangle may show.
    fn sees(&self, r: [f32; 4]) -> bool {
        let c = self.now.clip;
        if c[0] >= c[2] || c[1] >= c[3] {
            return false;
        }
        let Some(moved) = &self.now.moved else { return true };
        let r = vector::bounds(moved, r);
        r[0] < c[2] && r[2] > c[0] && r[1] < c[3] && r[3] > c[1]
    }

    /// Goes past command `i`.
    fn pass(&mut self, i: usize, cmd: &Cmd) {
        let was = self.now;
        // One that a transition moves or fades may be anywhere, and show at any time.
        let tied = |list: &DisplayList| {
            let at = list.animated.partition_point(|&(k, _)| (k as usize) < i);
            list.animated.get(at).is_some_and(|&(k, _)| k as usize == i)
        };
        let now = &mut self.now;
        match cmd {
            Cmd::PushClip(shape) => {
                if let Some(moved) = &now.moved {
                    let r = shape.rect;
                    let r = vector::bounds(moved, [r.x, r.y, r.right(), r.bottom()]);
                    let c = now.clip;
                    now.clip = [c[0].max(r[0]), c[1].max(r[1]), c[2].min(r[2]), c[3].min(r[3])];
                }
            }
            Cmd::PushTransform(t) => {
                let moved = now.moved.filter(|_| !tied(self.list));
                now.moved = moved.map(|outer| vector::concat(&outer, t));
            }
            Cmd::PushProjection(_) => now.moved = None,
            Cmd::PushOpacity { opacity } | Cmd::PushLayer { opacity, .. } => {
                if *opacity <= 0.0 && !tied(self.list) {
                    now.clip = [0.0; 4];
                }
            }
            Cmd::PushFilter(steps) => {
                // What's out of view may be blurred into it, or its shadow fall there.
                let reach = match tied(self.list) {
                    true => f32::INFINITY,
                    false => filter_reach(steps) * now.moved.map_or(1.0, |m| vector::max_scale(&m).max(1.0)),
                };
                let c = now.clip;
                if c[0] < c[2] && c[1] < c[3] {
                    now.clip = [c[0] - reach, c[1] - reach, c[2] + reach, c[3] + reach];
                }
            }
            Cmd::PushClipPath(_) | Cmd::PushMask { .. } => {}
            Cmd::PopClip
            | Cmd::PopTransform
            | Cmd::PopProjection
            | Cmd::PopOpacity
            | Cmd::PopLayer
            | Cmd::PopFilter
            | Cmd::PopMask => {
                if let Some(outer) = self.open.pop() {
                    self.now = outer;
                }
                return;
            }
            _ => return,
        }
        self.open.push(was);
    }
}

impl Document {
    /// Shows each animated picture's frame of the time in the live frame, once `damage` was done to it, and returns all
    /// that changed.
    pub(crate) fn play_films(&mut self, damage: Damage, viewport: Viewport) -> Damage {
        let films = &mut self.films;
        let Some((frame, _)) = &mut self.current else {
            return damage;
        };
        let (x, y) = self.page_scroll;
        let view = [x, y, x + viewport.width, y + viewport.height];
        let now = self.media.time;
        let due = now + EARLY >= films.next || now < films.time;
        if damage == Damage::None && !due && !films.stale && films.view == view {
            return damage;
        }
        profiling::scope!("ruin animated pictures");
        films.look(&frame.display_list, view);
        if films.looked {
            films.purse.fill(now - films.time);
        }
        films.next = films.play(now);
        let changed = films.show(&mut frame.display_list);
        (films.stale, films.looked, films.view, films.time) = (false, true, view, now);
        if changed.is_empty() {
            return damage;
        }
        field::join(damage, Damage::Paint(changed), frame.display_list.cmds.len())
    }

    /// Shows each animated picture's frame of the time in a list drawn apart from the live one.
    pub(crate) fn show_films(&mut self, list: &mut DisplayList) {
        let films = &mut self.films;
        if films.films.is_empty() {
            return;
        }
        films.look(list, [0.0; 4]);
        let mut used: Vec<usize> = films.draws.iter().map(|&(_, k)| k).collect();
        used.sort_unstable();
        used.dedup();
        for k in used {
            // (One that waits its turn, or has no room to play, stays as it is.)
            let (f, now) = (&films.films[k], self.media.time);
            let at = f.at(now, films.looked);
            let draws = f64::from(f.work(f.animation.at(at).0)) * f.pixels() as f64;
            if draws > 0.0 && ((f.reel.is_none() && !films.room(k)) || !films.purse.take(draws)) {
                continue;
            }
            let f = &mut films.films[k];
            let (frame, until) = (f.frame, f.until);
            f.turn(at);
            f.until = until;
            films.stale |= f.frame != frame;
        }
        films.show(list);
    }
}
