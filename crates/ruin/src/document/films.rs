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

use std::ops::Range;
use std::sync::Arc;

use crate::document::{Damage, Document, Viewport, field};
use crate::paint::image::{Animation, Image, Reel};
use crate::paint::{Cmd, DisplayList, filter_reach, vector};

/// The most frames drawn at once to catch up with the clock, and the most pixels they may have together. Past that, a
/// picture goes on from where it was: one whose frames take longer to draw than to show would fall further behind with
/// each.
const MOST: u32 = 32;
const MOST_PIXELS: u32 = 1 << 25;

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
}

struct Film {
    animation: Arc<Animation>,
    clock: Clock,
    reel: Option<Reel>,
    /// The frame `shown` is, and the time of the animation that ends it.
    frame: u32,
    until: f64,
    shown: Arc<Image>,
    seen: bool,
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

    /// Plays on to `now`, seen or not.
    fn play(&mut self, now: f64, looked: bool) {
        let at = self.at(now, looked);
        if !self.seen {
            if matches!(self.clock, Clock::Playing(_)) {
                self.clock = Clock::Still(at);
            }
            return;
        }
        let going = matches!(self.clock, Clock::Playing(_));
        self.clock = Clock::Playing(now - at);
        let (width, height) = self.shown.size();
        let most = (MOST_PIXELS / (width * height).max(1)).clamp(1, MOST);
        let behind = |reel: &Reel| reel.work(self.animation.at(at).0) > most;
        if going && self.until.is_finite() && at > self.until && self.reel.as_ref().is_some_and(behind) {
            self.clock = Clock::Playing(now - self.until);
            return self.turn(self.until);
        }
        self.turn(at);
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
    /// Takes in a picture the page may show, loaded at `time`.
    pub(crate) fn add(&mut self, image: &Arc<Image>, time: f64) {
        let Some(animation) = image.animation() else { return };
        self.stale = true;
        if self.find(animation).is_none() {
            self.films.push(Film {
                animation: Arc::clone(animation),
                clock: Clock::Waiting(time),
                reel: None,
                frame: 0,
                until: 0.0,
                shown: Arc::clone(image),
                seen: false,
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

    /// When a picture in view next changes, or infinity.
    pub(crate) fn next(&self) -> f64 {
        if self.films.is_empty() {
            f64::INFINITY
        } else {
            self.next
        }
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
        if films.films.is_empty() {
            return damage;
        }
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
        films.next = f64::INFINITY;
        for f in &mut films.films {
            f.play(now, films.looked);
            if let (true, Clock::Playing(since)) = (f.seen, f.clock) {
                films.next = films.next.min(since + f.until);
            }
        }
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
            let (f, now) = (&mut films.films[k], self.media.time);
            let (frame, until) = (f.frame, f.until);
            f.turn(f.at(now, films.looked));
            f.until = until;
            films.stale |= f.frame != frame;
        }
        films.show(list);
    }
}
