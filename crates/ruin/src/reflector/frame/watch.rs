//! Watch it draw: a captured frame played step by step, each step's picture, what it cost of the whole and why, along
//! a track where a step is as wide as its cost.

use std::sync::Arc;

use super::legend;
use super::words::{self, Part};
use crate::document::image::Image;
use crate::document::{Document, EventKind, Key, NodeId};
use crate::render::capture::{FrameCapture, FrameStep, NONE, StepPlayer};
use crate::widgets::{Reply, Ui, Var, percent, ui};

/// How long a frame takes to play, in seconds. It plays at a steady speed along the track, so a costly step takes
/// longer.
const PLAY_S: f64 = 9.0;
/// The most pieces the track is in: steps too narrow to see are joined to their neighbors.
const PIECES: usize = 150;
/// The most steps listed under a point of the picture.
const PILE: usize = 40;
/// How much of a picture is left where a step changed nothing, when only the step is shown.
const DIM: f32 = 0.14;
/// How much of the page shows through the map of how often each pixel is painted.
const THROUGH: f32 = 0.2;

/// A capture open in the section: its steps, and what draws them.
pub(super) struct Opened {
    pub capture: FrameCapture,
    pub steps: Vec<FrameStep>,
    pub parts: Vec<Part>,
    pub cost: f64,
    player: StepPlayer,
}

impl Opened {
    pub fn new(capture: FrameCapture) -> Opened {
        let steps = capture.steps();
        Opened {
            parts: words::parts(&capture, &steps),
            cost: steps.iter().map(|s| s.cost).sum(),
            player: StepPlayer::new(&capture),
            steps,
            capture,
        }
    }

    /// The step that draw `d` of the table is part of.
    pub fn step_of_draw(&self, d: usize) -> Option<usize> {
        self.steps.iter().position(|s| s.draws.contains(&(d as u32)))
    }

    /// The frame after step `i`, straight-alpha RGBA8 row by row.
    pub fn pixels_after(&mut self, i: usize) -> &[u8] {
        &self.player.after(&self.capture, self.steps.get(i)).pixels
    }

    /// The picture after step `i`, as straight-alpha RGBA, and how many pixels the step changed. With `only`, all but
    /// those pixels is dimmed.
    pub(super) fn picture(&mut self, i: usize, only: bool) -> (Image, u64) {
        let before = i.checked_sub(1).and_then(|b| self.steps.get(b));
        let before = self.player.after(&self.capture, before).pixels.clone();
        let after = self.player.after(&self.capture, self.steps.get(i));
        let (w, h) = (after.width, after.height);
        let mut pixels = after.pixels.clone();
        let mut changed = 0;
        if only {
            for (p, b) in pixels.as_chunks_mut::<4>().0.iter_mut().zip(before.as_chunks::<4>().0) {
                if p != b {
                    changed += 1;
                    continue;
                }
                let kept = DIM * f32::from(p[3]) / 255.0;
                for (c, dark) in p.iter_mut().zip([10.0, 12.0, 18.0]) {
                    *c = (f32::from(*c) * kept + dark * (1.0 - kept)) as u8;
                }
                p[3] = 255;
            }
        } else {
            for (x, y, rw, rh) in self.player.redrawn() {
                for row in y..y + rh {
                    let at = ((row * w + x) * 4) as usize..((row * w + x + rw) * 4) as usize;
                    let rows = pixels[at.clone()]
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .zip(before[at].as_chunks::<4>().0);
                    changed += rows.filter(|(a, b)| a != b).count() as u64;
                }
            }
        }
        (Image::from_rgba8(w, h, pixels).expect("a frame's own size"), changed)
    }
}

/// What the picture shows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Look {
    #[default]
    Picture,
    /// What the step changed, and the rest dimmed.
    Only,
    /// How many times each pixel of the whole frame is painted.
    Coats,
}

/// A piece of the track: a step, or several too narrow to see alone.
#[derive(Clone, Debug, PartialEq)]
struct Piece {
    from: usize,
    to: usize,
    /// Its place, in percent of the track.
    left: f64,
    width: f64,
    /// Of its share of the painting: the costliest step's, of several.
    color: String,
    tip: String,
}

/// A part of the page over the track.
#[derive(Clone, Debug, PartialEq)]
struct Label {
    from: usize,
    left: f64,
    width: f64,
    name: String,
}

/// What's said of the step shown.
#[derive(Clone, Debug, Default, PartialEq)]
struct Card {
    place: String,
    name: String,
    share: String,
    /// The share, from 0 to 1.
    meter: f32,
    what: String,
    pixels: String,
    css: String,
}

/// A step that paints the picked point.
#[derive(Clone, Debug, PartialEq)]
struct Layer {
    order: usize,
    step: Option<usize>,
    color: String,
    name: String,
    note: &'static str,
}

/// What a control asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ask {
    Play,
    By(isize),
    First,
    Last,
    /// The step at this share of the track.
    Along(f32),
    /// What paints the picture at this share of its width and height.
    Point(f32, f32),
    /// Back from the point to the step.
    Unpoint,
}

pub(super) struct Watch {
    ask: Var<Option<Ask>>,
    playing: Var<bool>,
    /// The step shown: the picture is the frame just after it.
    pub at: Var<usize>,
    count: Var<usize>,
    even: Var<bool>,
    pub look: Var<Look>,
    pub image: Var<String>,
    /// The playhead's place, in percent of the track, and the mark's on the picture: left, top, width and height.
    head: Var<f64>,
    mark: Var<Option<[f32; 4]>>,
    pieces: Var<Vec<Piece>>,
    labels: Var<Vec<Label>>,
    card: Var<Card>,
    pile: Var<Vec<Layer>>,
    pile_title: Var<String>,
    /// Where that's listed, and whether to scroll there once it's laid out: it's under the picture, which can fill the
    /// panel.
    listed: NodeId,
    to_list: bool,
    /// Where each step starts on the track, from 0 to 1, and the end; for the scale they were worked out for.
    starts: Vec<f64>,
    scale: Option<bool>,
    /// The panel's clock when the playhead last moved.
    clock: Option<f64>,
    shown: Option<(usize, Look)>,
    /// Whether a step was gone to: the whole frame has none to mark.
    chosen: bool,
    generation: u64,
}

impl Watch {
    pub fn mount(ui: &mut Ui, panel: &mut Document, root: NodeId) -> Watch {
        let ask = ui.var(None::<Ask>);
        let playing = ui.var(false);
        let at = ui.var(0usize);
        let count = ui.var(0usize);
        let even = ui.var(false);
        let look = ui.var(Look::Picture);
        let image = ui.var(String::new());
        let head = ui.var(100.0f64);
        let mark = ui.var(None::<[f32; 4]>);
        let pieces = ui.var(Vec::<Piece>::new());
        let labels = ui.var(Vec::<Label>::new());
        let card = ui.var(Card::default());
        let pile = ui.var(Vec::<Layer>::new());
        let pile_title = ui.var(String::new());
        ui! { ui, panel, root; [count]
            watch @ div.rf-watch(class:none = count.get() == 0) {}
        }
        let root = watch;
        ui! { ui, panel, root; [ask, playing, even]
            div.rf-bar {
                button.ru-button.rf-mode(class:on = playing.get(), title = "Watch the frame being painted, step by step") {
                    text("{}", if playing.get() { "Pause" } else { "Play" })
                } => ask.set(Some(Ask::Play))
                button("Previous") => ask.set(Some(Ask::By(-1)))
                button("Next") => ask.set(Some(Ask::By(1)))
                button("Whole frame") => ask.set(Some(Ask::Last))
                button.ru-button.rf-mode(class:on = even.get(), title = "Make each step as wide as the next, not as wide as its cost") {
                    "Even steps"
                } => even.update(|e| *e = !*e)
            }
        }
        ui! { ui, panel, root; [playing, at, count, head, pieces, labels]
            track @ div.rf-track(
                tabindex = "0", role = "slider", aria-label = "Step", aria-valuemin = "1",
                aria-valuemax = format!("{}", count.get()), aria-valuenow = format!("{}", at.get() + 1),
            ) {
                for l in labels by l.from {
                    div.rf-part(style = format!("left: {:.3}%; width: {:.3}%", l.get().left, l.get().width), title = l.get().name) {
                        text("{}", l.get().name)
                    }
                }
                for p in pieces by p.from {
                    div.rf-piece(
                        style = format!("left: {:.3}%; width: {:.3}%; background: {}", p.get().left, p.get().width, p.get().color),
                        class:done = at.get() >= p.get().to,
                        class:now = (p.get().from..p.get().to).contains(&at.get()),
                        title = p.get().tip,
                    ) {}
                }
                div.rf-playhead(style = format!("left: {:.3}%", head.get()), class:playing = playing.get()) {}
            }
        }
        legend::shares(ui, panel, root);
        ui! { ui, panel, root; [look]
            div.rf-bar {
                button.ru-button.rf-mode(class:on = look.get() == Look::Picture, title = "The page as it stood after the step") { "Picture" } => look.set(Look::Picture)
                button.ru-button.rf-mode(class:on = look.get() == Look::Only, title = "What the step changed, and the rest dimmed") { "This step only" } => look.set(Look::Only)
                button.ru-button.rf-mode(class:on = look.get() == Look::Coats, title = "How many times the frame paints each pixel") { "Coats of paint" } => look.set(Look::Coats)
            }
        }
        ui! { ui, panel, root; [look, image, mark]
            picture @ div.rf-picture(class:none = image.with(String::is_empty)) {
                img.rf-replay(src = image.get())
                div.rf-mark(
                    class:none = mark.get().is_none() || look.get() == Look::Coats,
                    style = mark.get().map_or(String::new(), |m| format!(
                        "left: {:.3}%; top: {:.3}%; width: {:.3}%; height: {:.3}%", m[0], m[1], m[2], m[3]
                    )),
                ) {}
            }
        }
        ui! { ui, panel, root; [look]
            scale @ div.rf-coats(class:none = look.get() != Look::Coats) {}
        }
        legend::counts(ui, panel, scale);
        ui! { ui, panel, root; [ask, at, card, pile, pile_title]
            div.rf-card(class:none = !pile_title.with(String::is_empty)) {
                div.rf-src { text("{}", card.get().place) }
                div.rf-selector { text("{}", card.get().name) }
                div.rf-share { text("{}", card.get().share) }
                div.rf-meter { div.rf-meter-fill(style:width = percent(card.get().meter * 100.0)) {} }
                div.rf-text { text("{}", card.get().what) }
                div.rf-src { text("{}", card.get().pixels) }
                pre.rf-props(class:none = card.with(|c| c.css.is_empty())) { text("{}", card.get().css) }
            }
            listed @ div.rf-card(class:none = pile_title.with(String::is_empty)) {
                div.rf-bar {
                    span.rf-name { text("{}", pile_title.get()) }
                    button("Back to the step") => ask.set(Some(Ask::Unpoint))
                }
                for l in pile by l.order {
                    button.rf-event.ru-button.rf-layer {
                        span.rf-chip(style = format!("background: {}", l.get().color)) {}
                        span.rf-name { text("{}", l.get().name) }
                        span.rf-src { text("{}", l.get().note) }
                    } => if let Some(s) = l.peek().step { at.set(s) }
                }
            }
        }
        // A press on the track goes to the step there, and a drag scrubs.
        let to = ask.clone();
        ui.on(track, move |doc, e| {
            let asked = match e.kind {
                EventKind::Press { x, y } | EventKind::Drag { x, y } => {
                    doc.fraction_in(track, x, y).map(|(t, _)| Ask::Along(t))
                }
                EventKind::Key { key: Key::Left, .. } => Some(Ask::By(-1)),
                EventKind::Key { key: Key::Right, .. } => Some(Ask::By(1)),
                EventKind::Key { key: Key::Home, .. } => Some(Ask::First),
                EventKind::Key { key: Key::End, .. } => Some(Ask::Last),
                _ => None,
            };
            if asked.is_none() {
                return Reply::Unhandled;
            }
            to.set(asked);
            Reply::Handled
        });
        let to = ask.clone();
        ui.on(picture, move |doc, e| {
            let EventKind::Press { x, y } = e.kind else {
                return Reply::Unhandled;
            };
            to.set(doc.fraction_in(picture, x, y).map(|(x, y)| Ask::Point(x, y)));
            Reply::Handled
        });
        Watch {
            ask,
            playing,
            at,
            count,
            even,
            look,
            image,
            head,
            mark,
            pieces,
            labels,
            card,
            pile,
            pile_title,
            listed,
            to_list: false,
            starts: Vec::new(),
            scale: None,
            clock: None,
            shown: None,
            chosen: false,
            generation: 0,
        }
    }

    /// Shows `o`, another capture than the last, whole.
    pub fn open(&mut self, o: &Opened) {
        self.playing.set(false);
        self.ask.set(None);
        self.count.set(o.steps.len());
        self.at.set(o.steps.len().saturating_sub(1));
        self.pile_title.set(String::new());
        self.pile.set(Vec::new());
        self.head.set(100.0);
        self.scale = None;
        self.shown = None;
        self.chosen = false;
    }

    /// Goes to step `i`, and stops there.
    pub fn go(&mut self, i: usize) {
        self.playing.set(false);
        self.chosen = true;
        self.at.set(i);
        self.pile_title.set(String::new());
        self.head.set(100.0 * self.starts.get(i + 1).copied().unwrap_or(1.0));
    }

    pub fn plays(&self) -> bool {
        self.playing.peek()
    }

    /// Plays the frame from its first step, as Play does.
    pub fn play(&self) {
        self.ask.set(Some(Ask::Play));
    }

    #[cfg(test)]
    pub(super) fn set_even(&self, on: bool) {
        self.even.set(on);
    }

    #[cfg(test)]
    pub fn is_playing(&self) -> bool {
        self.playing.peek()
    }

    /// Whether a step was gone to, and it isn't playing.
    pub fn settled(&self) -> bool {
        self.chosen && !self.playing.peek()
    }

    /// Brings what's shown in step with the controls and the clock. Returns whether it changed.
    pub fn step(&mut self, panel: &mut Document, o: &mut Opened) -> bool {
        let n = o.steps.len();
        if n == 0 {
            return false;
        }
        let mut changed = false;
        if std::mem::take(&mut self.to_list) {
            panel.scroll_into_view(self.listed);
        }
        let even = self.even.peek();
        if self.scale != Some(even) {
            self.scale = Some(even);
            self.lay_out(o, even);
            let end = self.starts[self.at.peek().min(n - 1) + 1];
            self.head.set(100.0 * end);
            changed = true;
        }
        let shown = self.shown.map(|(at, _)| at);
        // A step picked in the pile.
        if shown.is_some_and(|s| s != self.at.peek()) {
            self.go(self.at.peek().min(n - 1));
        }
        if let Some(ask) = self.ask.peek() {
            self.ask.set(None);
            let at = self.at.peek();
            match ask {
                Ask::Play => {
                    let on = !self.playing.peek();
                    if on && self.head.peek() >= 100.0 {
                        self.head.set(0.0);
                    }
                    self.chosen = true;
                    self.pile_title.set(String::new());
                    self.playing.set(on);
                    self.clock = None;
                }
                Ask::By(by) => self.go(at.saturating_add_signed(by).min(n - 1)),
                Ask::First => self.go(0),
                Ask::Last => {
                    self.go(n - 1);
                    self.chosen = false;
                }
                Ask::Along(t) => {
                    self.go(self.step_at(f64::from(t)));
                    self.head.set(100.0 * f64::from(t.clamp(0.0, 1.0)));
                }
                Ask::Point(x, y) => {
                    self.playing.set(false);
                    self.point(o, x, y);
                    self.to_list = true;
                }
                Ask::Unpoint => self.pile_title.set(String::new()),
            }
            changed = true;
        }
        if self.playing.peek() {
            let now = panel.time();
            let gone = self.clock.replace(now).map_or(0.0, |t| (now - t).clamp(0.0, 0.25));
            let head = (self.head.peek() / 100.0 + gone / PLAY_S).min(1.0);
            self.head.set(100.0 * head);
            self.at.set(self.step_at(head));
            if head >= 1.0 {
                self.playing.set(false);
            }
            changed = true;
        }
        let show = (self.at.peek(), self.look.peek());
        if self.shown != Some(show) {
            self.show(panel, o, show);
            changed = true;
        }
        changed
    }

    /// The step at share `t` of the track.
    fn step_at(&self, t: f64) -> usize {
        let after = self.starts.partition_point(|&s| s <= t);
        after.saturating_sub(1).min(self.starts.len().saturating_sub(2))
    }

    /// Places the steps along the track.
    fn lay_out(&mut self, o: &Opened, even: bool) {
        let n = o.steps.len();
        let even = even || o.cost <= 0.0;
        let mut at = 0.0;
        self.starts = Vec::with_capacity(n + 1);
        for s in &o.steps {
            self.starts.push(at);
            at += if even { 1.0 / n as f64 } else { s.cost / o.cost };
        }
        self.starts.push(1.0);
        let mut pieces: Vec<Piece> = Vec::new();
        let mut from = 0;
        for to in 1..=n {
            let width = self.starts[to] - self.starts[from];
            // One that's wide enough by itself doesn't take in the narrow ones before it.
            let next = self.starts.get(to + 1).map_or(0.0, |e| e - self.starts[to]);
            let least = 1.0 / PIECES as f64;
            if width < least && next < least && to < n {
                continue;
            }
            let tip = if to - from == 1 {
                let (s, c) = (&o.steps[from], &o.capture);
                let share = words::percent(s.cost, o.cost);
                format!("{}: {}, {share}", from + 1, words::name(c, s))
            } else {
                let cost: f64 = o.steps[from..to].iter().map(|s| s.cost).sum();
                format!("{} to {to}: {} together", from + 1, words::percent(cost, o.cost))
            };
            let most = o.steps[from..to].iter().map(|s| s.cost).fold(0.0, f64::max);
            let share = if o.cost > 0.0 { most / o.cost } else { 0.0 };
            pieces.push(Piece {
                color: legend::share_color(share),
                from,
                to,
                left: 100.0 * self.starts[from],
                width: 100.0 * width,
                tip,
            });
            from = to;
        }
        self.pieces.set(pieces);
        let label = |p: &Part| Label {
            from: p.from,
            left: 100.0 * self.starts[p.from],
            width: 100.0 * (self.starts[p.to] - self.starts[p.from]),
            name: p.name.clone(),
        };
        // Those with no room for a name are left out.
        let labels = o.parts.iter().map(label).filter(|l| l.width >= 6.0).collect();
        self.labels.set(labels);
    }

    /// Lists what paints the point at (`x`, `y`) of the picture, shares of its width and height.
    fn point(&mut self, o: &Opened, x: f32, y: f32) {
        let (w, h) = o.capture.size;
        let pixel = |t: f32, n: u32| ((t.max(0.0) * n as f32) as u32).min(n.saturating_sub(1));
        let (x, y) = (pixel(x, w), pixel(y, h));
        let layers = o.capture.pixel_stack(x, y);
        self.pile_title.set(match layers.len() {
            0 => format!("Nothing paints {x}, {y}."),
            1 => format!("One step paints {x}, {y}."),
            n => format!("{n} steps paint {x}, {y}. The top one is first."),
        });
        let rows = layers.iter().enumerate().rev().take(PILE).map(|(order, l)| {
            let step = o.steps.iter().position(|s| s.cmd == l.cmd);
            let [r, g, b, a] = l.after;
            Layer {
                order,
                step,
                color: format!("#{r:02x}{g:02x}{b:02x}{a:02x}"),
                name: step.map_or(l.kind.to_owned(), |s| words::name(&o.capture, &o.steps[s])),
                note: if l.changed() { "" } else { "changed nothing here" },
            }
        });
        self.pile.set(rows.collect());
    }

    /// Draws `at`'s picture as `look` has it, and says what the step is.
    fn show(&mut self, panel: &mut Document, o: &mut Opened, (at, look): (usize, Look)) {
        let coats = |shown: Option<(usize, Look)>| shown.is_some_and(|(_, l)| l == Look::Coats);
        let (mut picture, changed) = o.picture(at, look == Look::Only);
        if look == Look::Coats {
            if coats(self.shown) {
                // The whole frame's, whichever the step.
                self.say(o, at, changed);
                self.shown = Some((at, look));
                return;
            }
            let over = o.capture.overdraw();
            let mut map = over.heat_map();
            // Some of the page shows through, in gray, to tell what's where.
            for (m, p) in map
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .zip(picture.pixels(0).as_chunks::<4>().0)
            {
                let page = 0.3 * f32::from(p[0]) + 0.59 * f32::from(p[1]) + 0.11 * f32::from(p[2]);
                for c in &mut m[..3] {
                    *c = (f32::from(*c) * (1.0 - THROUGH) + page * THROUGH) as u8;
                }
            }
            if let Ok(map) = Image::from_rgba8(over.size.0, over.size.1, map) {
                picture = map;
            }
        }
        self.generation += 1;
        let src = format!("ruin-frame:{}", self.generation);
        panel.set_image(&src, Arc::new(picture));
        let old = self.image.peek();
        if !old.is_empty() {
            panel.remove_image(&old);
        }
        self.image.set(src);
        self.say(o, at, changed);
        self.shown = Some((at, look));
    }

    fn say(&mut self, o: &Opened, at: usize, changed: u64) {
        let (s, c) = (&o.steps[at], &o.capture);
        let (w, h) = (c.size.0.max(1) as f32, c.size.1.max(1) as f32);
        let whole = !self.chosen;
        self.mark.set(s.bounds.filter(|_| !whole && s.cmd != NONE).map(|b| {
            let (x0, y0) = (b[0].clamp(0.0, w), b[1].clamp(0.0, h));
            let (x1, y1) = (b[2].clamp(0.0, w), b[3].clamp(0.0, h));
            [
                100.0 * x0 / w,
                100.0 * y0 / h,
                100.0 * (x1 - x0) / w,
                100.0 * (y1 - y0) / h,
            ]
        }));
        if whole {
            self.card.set(Card {
                place: format!("{} steps", o.steps.len()),
                name: "The whole frame".to_owned(),
                share: "Press Play to watch it being painted, or click the picture to see what paints that point."
                    .to_owned(),
                ..Card::default()
            });
            return;
        }
        let part = o.parts.iter().find(|p| (p.from..p.to).contains(&at));
        let mut what = words::kind(c, s).1.to_owned();
        let each = s.cost / s.fragments.max(1) as f64;
        if s.fragments > 0 && each > 1.2 {
            what += &format!(" Here that's {each:.1} times a flat color for each pixel.");
        }
        self.card.set(Card {
            place: format!(
                "Step {} of {}, in {}",
                at + 1,
                o.steps.len(),
                part.map_or("the page", |p| &p.name)
            ),
            name: words::name(c, s),
            share: if s.draws.is_empty() {
                "What it costs isn't known here".to_owned()
            } else {
                format!("{} of this frame's painting work", words::percent(s.cost, o.cost))
            },
            meter: if o.cost > 0.0 { (s.cost / o.cost) as f32 } else { 0.0 },
            what,
            pixels: words::pixels(c, s, changed),
            css: words::css(c, s),
        });
    }
}
