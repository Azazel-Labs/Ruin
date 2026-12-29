//! Record to fix: use the page while its frames are recorded, and be told which moment was slow, what made it slow and
//! which CSS to change, with the change tried on the live page and what it saves.

use cards::Card;
use moments::Moments;
use ruin_css::sort::Sort as _;
use trials::Trials;

use super::watch::Opened;
use super::words::count;
use crate::document::{Document, Fallback, FrameRecord, NodeId, Rect};
use crate::reflector::cost::record::{Ask as Recorder, Reel};
use crate::render::{FrameRecorder, FrameReport};
use crate::widgets::{Ui, Var, ui};

mod cards;
mod moments;
#[cfg(test)]
mod tests;
mod trials;

/// Below this many milliseconds, a frame isn't slow unless it's this many times the usual one.
const SLOW_MS: f64 = 2.0;
const SLOW_TIMES: f64 = 3.0;
/// Below this many milliseconds, no one sees that a frame took longer: under half of what a 60 Hz screen waits.
const SEEN_MS: f64 = 8.0;
/// How much of the strip's width a moment's name takes, and the most names over it.
const FLAG: f64 = 30.0;
const FLAGS: usize = 6;
/// The most marks on the picture.
const MARKS: usize = 24;

const START: &str =
    "Press Record frames, then use the page. You'll be told which moment was slow, why, and what to change.";

/// A recorded frame on the strip.
#[derive(Clone, Debug, PartialEq)]
struct Bar {
    frame: u64,
    /// Its height, in percent of the slowest's.
    height: f64,
    slow: bool,
    tip: String,
}

/// What the person did, over the strip where it was.
#[derive(Clone, Debug, PartialEq)]
struct Flag {
    frame: u64,
    /// Where its frame's bar begins, or for an `end` flag, which stands left of it, how far its end is from the right:
    /// in percent of the strip.
    at: f64,
    end: bool,
    words: String,
}

/// A place on the picture, in percent of it.
#[derive(Clone, Debug, PartialEq)]
struct Mark {
    index: usize,
    place: [f32; 4],
}

/// A card, as it's listed.
#[derive(Clone, Debug, PartialEq)]
struct Row {
    index: usize,
    card: Card,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Ask {
    Record,
    Slow,
    Watch,
    Show(usize),
    Try(usize),
}

pub(super) struct Fix {
    reel: Reel,
    ask: Var<Option<Ask>>,
    any: Var<bool>,
    lead: Var<String>,
    compared: Var<String>,
    did: Var<String>,
    bars: Var<Vec<Bar>>,
    flags: Var<Vec<Flag>>,
    /// The slowest frame.
    slow: Var<Option<u64>>,
    /// Whether a frame's drawing is there to show.
    drawn: Var<bool>,
    marks: Var<Vec<Mark>>,
    showing: Var<Option<usize>>,
    cards: Var<Vec<Row>>,
    tried: Var<Vec<usize>>,
    /// What the changes tried leave of the painting, in words and as a share.
    result: Var<String>,
    left: Var<f64>,
    /// The recorder's changes taken in.
    read: u64,
    was_recording: bool,
    /// Whether the recording was started or stopped here: it ends by showing its slowest frame.
    mine: bool,
    /// The recorded frame last opened.
    opened: Option<u64>,
    moments: Moments,
    trials: Trials,
    to_try: Option<usize>,
    /// The slow moment of the recording before this one: what it was, its milliseconds and its texts.
    before: Option<(String, f64, u32)>,
}

/// What a step of [`Fix`] asks of the section.
#[derive(Debug, Default)]
pub(super) struct Stepped {
    pub changed: bool,
    /// Watch the frame shown being painted.
    pub watch: bool,
    /// An element to select in the outline.
    pub select: Option<NodeId>,
}

impl Fix {
    pub fn mount(ui: &mut Ui, panel: &mut Document, root: NodeId, reel: Reel, image: Var<String>) -> Fix {
        let ask = ui.var(None::<Ask>);
        let any = ui.var(false);
        let lead = ui.var(START.to_owned());
        let compared = ui.var(String::new());
        let did = ui.var(String::new());
        let bars = ui.var(Vec::<Bar>::new());
        let flags = ui.var(Vec::<Flag>::new());
        let slow = ui.var(None::<u64>);
        let drawn = ui.var(false);
        let marks = ui.var(Vec::<Mark>::new());
        let showing = ui.var(None::<usize>);
        let cards = ui.var(Vec::<Row>::new());
        let tried = ui.var(Vec::<usize>::new());
        let result = ui.var(String::new());
        let left = ui.var(1.0f64);
        let (recording, pinned) = (reel.recording.clone(), reel.pinned.clone());
        ui! { ui, panel, root; [ask, any, lead, compared, bars, flags, slow, recording, pinned]
            div.rf-bar {
                button.ru-button.rf-mode(class:on = recording.get(), title = "Keep every frame while you use the page") {
                    text("{}", if recording.get() { "Stop recording" } else { "Record frames" })
                } => ask.set(Some(Ask::Record))
                button.ru-button(
                    class:none = !any.get() || pinned.get() == slow.get(),
                    title = "Show the recording's slowest frame",
                ) { "Slowest frame" } => ask.set(Some(Ask::Slow))
            }
            div.rf-lead { text("{}", lead.get()) }
            div.rf-compared(class:none = compared.with(String::is_empty)) { text("{}", compared.get()) }
            div.rf-reel(class:none = bars.with(Vec::is_empty)) {
                div.rf-flags(class:none = flags.with(Vec::is_empty)) {
                    for f in flags by f.frame {
                        div.rf-flag(class:end = f.get().end, style = flag_style(&f.get()), title = f.get().words) {
                            text("{}", f.get().words)
                        }
                    }
                }
                div.rf-reel-bars {
                    for b in bars by b.frame {
                        button.rf-reel-bar(
                            class:slow = b.get().slow,
                            class:on = pinned.get() == Some(b.get().frame),
                            title = b.get().tip,
                        ) {
                            div.rf-reel-fill(style = format!("height: {:.1}%", b.get().height)) {}
                        } => pinned.set(Some(b.peek().frame))
                    }
                }
            }
        }
        ui! { ui, panel, root; [ask, did, drawn, marks, image]
            div.rf-did(class:none = did.with(String::is_empty)) { text("{}", did.get()) }
            div.rf-bar(class:none = !drawn.get()) {
                button.ru-button(title = "Play the frame step by step") { "Watch this frame draw" } => ask.set(Some(Ask::Watch))
            }
            div.rf-picture.rf-still(class:none = !drawn.get()) {
                img.rf-replay(src = image.get())
                for m in marks by m.index {
                    div.rf-mark(style = place_style(&m.get().place)) {}
                }
            }
        }
        ui! { ui, panel, root; [ask, showing, cards, tried, result, left]
            div.rf-result(class:none = result.with(String::is_empty)) {
                text("{}", result.get())
                div.rf-meter { div.rf-meter-fill(style = format!("width: {:.1}%", 100.0 * left.get().clamp(0.0, 1.0))) {} }
            }
            div.rf-fixes {
                for row in cards by row.index {
                    div.rf-fix(class:on = tried.with(|t| t.contains(&row.get().index))) {
                        div.rf-fix-part { text("{}", part_words(&row.get().card)) }
                        div.rf-fix-title { text("{}", row.get().card.title) }
                        div.rf-src { text("{}", row.get().card.why) }
                        pre.rf-props(class:none = row.get().card.css.is_empty()) { text("{}", row.get().card.css) }
                        div.rf-fix-change(class:none = row.get().card.change.is_none()) { text("{}", change_words(&row.get().card)) }
                        div.rf-bar {
                            button.ru-button.rf-mode(
                                class:none = row.get().card.change.is_none(),
                                class:on = tried.with(|t| t.contains(&row.get().index)),
                                title = "Make the change on the page now, to see how it looks and what it saves",
                            ) {
                                text("{}", if tried.with(|t| t.contains(&row.get().index)) { "Undo" } else { "Try it" })
                            } => ask.set(Some(Ask::Try(row.peek().index)))
                            button.ru-button.rf-mode(
                                class:none = row.get().card.elements.is_empty() && row.get().card.draws.is_empty(),
                                class:on = showing.get() == Some(row.get().index),
                                title = "Mark it on the picture, and select its element",
                            ) { "Show me" } => ask.set(Some(Ask::Show(row.peek().index)))
                        }
                    }
                }
            }
        }
        Fix {
            reel,
            ask,
            any,
            lead,
            compared,
            did,
            bars,
            flags,
            slow,
            drawn,
            marks,
            showing,
            cards,
            tried,
            result,
            left,
            read: 0,
            was_recording: false,
            mine: false,
            opened: None,
            moments: Moments::default(),
            trials: Trials::default(),
            to_try: None,
            before: None,
        }
    }

    /// Starts recording, or stops, as its button does.
    pub(super) fn record(&mut self, on: bool) {
        if self.reel.recording.peek() != on {
            self.ask.set(Some(Ask::Record));
        }
    }

    /// Whether the page is being recorded from here: the inspector's picking would take the clicks meant for it.
    pub fn recording(&self) -> bool {
        self.mine && self.reel.recording.peek()
    }

    /// Whether something was asked of it, or done to the page, that the next frame answers.
    pub fn waits(&self) -> bool {
        self.trials.waits() || self.to_try.is_some() || self.ask.peek().is_some()
    }

    /// The page is another one now, and its elements too.
    pub fn new_page(&mut self) {
        self.trials.clear();
        self.weighed();
        self.tried.set(Vec::new());
    }

    /// The recorder has a file's frames now: what was done to the page isn't what made them.
    pub fn new_file(&mut self) {
        self.moments.clear();
        self.opened = None;
    }

    /// Hears what the person does on `page`, after its update.
    pub fn listen(&mut self, page: &mut Document) {
        self.moments.listen(page, self.reel.recording.peek());
    }

    /// The recorded frame to open now, when another was gone to than the last.
    pub fn take_open(&mut self) -> Option<u64> {
        let pinned = self.reel.pinned.peek();
        let last = std::mem::replace(&mut self.opened, pinned);
        pinned.filter(|_| pinned != last)
    }

    /// Shows the frame opened.
    pub fn show(&mut self, o: &Opened) {
        self.drawn.set(true);
        self.say_did(o.capture.page.record());
        let cards = cards::of(o);
        self.cards.set(
            cards
                .into_iter()
                .enumerate()
                .map(|(index, card)| Row { index, card })
                .collect(),
        );
        self.marks.set(Vec::new());
        self.showing.set(None);
        self.list_tried();
    }

    /// Shows what's known of a recorded frame whose drawing is gone.
    pub fn show_undrawn(&mut self, report: Option<&FrameReport>) {
        self.drawn.set(false);
        self.say_did(report.and_then(|r| r.record.as_ref()));
        self.did
            .update(|d| *d += " What it drew wasn't kept, so there's no more to say of it.");
        self.cards.set(Vec::new());
        self.marks.set(Vec::new());
        self.showing.set(None);
        self.list_tried();
    }

    /// What it marks on the picture, in page pixels for the page itself: the first mark's place.
    pub fn highlight(&self, o: &Opened) -> Option<Rect> {
        let (size, scale) = (o.capture.size, o.capture.page.scale);
        self.marks.with(|m| {
            let [x, y, w, h] = m.first()?.place;
            let (sx, sy) = (size.0 as f32 / scale / 100.0, size.1 as f32 / scale / 100.0);
            Some(Rect {
                x: x * sx,
                y: y * sy,
                w: w * sx,
                h: h * sy,
            })
        })
    }

    /// Takes in its controls and what the recorder has new, which it counts with `reads`: once a frame.
    pub fn step(&mut self, recorder: &FrameRecorder, reads: u64, opened: Option<&Opened>) -> Stepped {
        let mut out = Stepped::default();
        if let Some(ask) = self.ask.peek() {
            self.ask.set(None);
            out.changed = true;
            match ask {
                Ask::Record => {
                    self.mine = true;
                    self.reel.ask.set(Some(Recorder::Record));
                }
                Ask::Slow => {
                    self.opened = None;
                    self.reel.pinned.set(self.slow.peek());
                }
                Ask::Watch => out.watch = true,
                Ask::Try(i) => self.to_try = Some(i),
                Ask::Show(i) => out.select = opened.and_then(|o| self.mark(o, i)),
            }
        }
        if reads != self.read {
            self.read = reads;
            self.read_recorder(recorder);
            out.changed = true;
        }
        out
    }

    /// Makes the change that was asked for on `page`, or undoes it, and weighs the page after the last one. Returns
    /// whether there's something new to show.
    pub fn work(&mut self, page: &mut Document, scale: f32) -> bool {
        let weighed = self.trials.weigh(page, scale);
        if weighed {
            self.weighed();
        }
        let Some(i) = self.to_try.take() else { return weighed };
        let change = self.cards.with(|c| c.get(i).and_then(|r| r.card.change.clone()));
        let Some(change) = change else { return weighed };
        if self.trials.on(&change) {
            self.trials.undo(page, &change);
            self.weighed();
        } else if let Err(why) = self.trials.make(page, scale, &change) {
            self.left.set(1.0);
            self.result.set(why);
        }
        self.list_tried();
        true
    }

    fn weighed(&mut self) {
        let left = self.trials.left;
        self.left.set(left.unwrap_or(1.0));
        self.result.set(match left {
            None => String::new(),
            Some(left) if left > 0.995 => {
                "The change is on the page, but painting it costs as much as before: what it's for may not be showing \
                 now. Record again to see the moment itself."
                    .to_owned()
            }
            Some(left) => format!(
                "Painting the page now costs {:.0}% of what it did before the change.",
                100.0 * left
            ),
        });
    }

    fn list_tried(&mut self) {
        let on = |r: &&Row| r.card.change.as_ref().is_some_and(|c| self.trials.on(c));
        let tried = self.cards.with(|c| c.iter().filter(on).map(|r| r.index).collect());
        self.tried.set(tried);
    }

    /// Marks card `i` on the picture (or takes its marks off again), and returns its element.
    fn mark(&mut self, o: &Opened, i: usize) -> Option<NodeId> {
        if self.showing.peek() == Some(i) {
            self.showing.set(None);
            self.marks.set(Vec::new());
            return None;
        }
        self.showing.set(Some(i));
        let c = &o.capture;
        let (draws, elements) = self
            .cards
            .with(|cards| cards.get(i).map(|r| (r.card.draws.clone(), r.card.elements.clone())))?;
        let mut steps: Vec<usize> = draws.iter().filter_map(|&d| o.step_of_draw(d as usize)).collect();
        steps.sort_unstable();
        steps.dedup();
        let mut quads: Vec<[f32; 4]> = steps.iter().filter_map(|&s| o.steps[s].bounds).collect();
        if draws.is_empty() {
            // What the elements hold: the steps drawn for them and for what's inside them.
            let paths: Vec<&str> = elements
                .iter()
                .filter_map(|&e| Some(c.page.elements.get(e as usize)?.path.as_str()))
                .collect();
            let inside = |path: &str| paths.iter().any(|p| super::words::inside(path, p));
            quads = o
                .steps
                .iter()
                .filter(|s| {
                    s.element
                        .and_then(|e| c.page.elements.get(e as usize))
                        .is_some_and(|e| inside(&e.path))
                })
                .filter_map(|s| s.bounds)
                .collect();
        }
        quads.order_by(|a, b| area(b).total_cmp(&area(a)));
        let (w, h) = (c.size.0.max(1) as f32, c.size.1.max(1) as f32);
        let mut marks: Vec<Mark> = Vec::new();
        for q in quads {
            let (x0, y0) = (q[0].clamp(0.0, w), q[1].clamp(0.0, h));
            let (x1, y1) = (q[2].clamp(0.0, w), q[3].clamp(0.0, h));
            let place = [x0 / w, y0 / h, (x1 - x0) / w, (y1 - y0) / h].map(|v| 100.0 * v);
            if place[2] > 0.0 && place[3] > 0.0 && marks.len() < MARKS && !marks.iter().any(|m| m.place == place) {
                marks.push(Mark {
                    index: marks.len(),
                    place,
                });
            }
        }
        self.marks.set(marks);
        elements
            .first()
            .and_then(|&e| NodeId::from_bits(c.page.elements.get(e as usize)?.node))
    }

    fn say_did(&mut self, record: Option<&FrameRecord>) {
        self.did.set(record.map_or(String::new(), |r| {
            did(r, self.moments.at(r.frame).map(|m| m.words.as_str()))
        }));
    }

    /// Brings the strip and what's said over it up to date with the recorder.
    fn read_recorder(&mut self, recorder: &FrameRecorder) {
        let frames = recorder.frames();
        let on = recorder.is_recording();
        let was = std::mem::replace(&mut self.was_recording, on);
        if on {
            if !was {
                self.moments.clear();
                self.drawn.set(false);
                self.did.set(String::new());
                self.compared.set(String::new());
                self.cards.set(Vec::new());
                self.marks.set(Vec::new());
            }
            self.any.set(false);
            self.bars.set(Vec::new());
            self.flags.set(Vec::new());
            let kept = match frames.len() {
                0 | 1 => String::new(),
                n => format!(" {n} frames kept."),
            };
            self.lead.set(format!(
                "Recording. Use the page as you normally would, then press Stop recording.{kept}"
            ));
            return;
        }
        self.any.set(!frames.is_empty());
        let ms: Vec<f64> = frames.iter().map(millis).collect();
        let Some(slow) = slowest(recorder, &ms) else {
            self.lead.set(match was {
                true => "The page drew no frames while it was recorded. Record again, and use it meanwhile.".to_owned(),
                false => START.to_owned(),
            });
            self.bars.set(Vec::new());
            self.flags.set(Vec::new());
            self.slow.set(None);
            return;
        };
        let usual = median(&ms);
        let stands_out = |ms: f64| ms >= SLOW_MS || ms >= SLOW_TIMES * usual && usual > 0.0;
        let frame = frames[slow].frame;
        let moment = self.moments.at(frame).map(|m| m.words.clone());
        self.slow.set(Some(frame));
        self.lead.set(headline(ms[slow], usual, moment.as_deref(), frame));
        let top = ms.iter().copied().fold(SLOW_MS, f64::max);
        let bar = |(i, r): (usize, &FrameReport)| Bar {
            frame: r.frame,
            height: (100.0 * ms[i] / top).clamp(4.0, 100.0),
            slow: i == slow && stands_out(ms[i]) || ms[i] >= SLOW_MS && ms[i] >= SLOW_TIMES * usual,
            tip: r.record.as_ref().map_or(String::new(), |r| {
                did(r, self.moments.at(r.frame).map(|m| m.words.as_str()))
            }),
        };
        let bars = frames.iter().enumerate().map(bar).collect();
        self.bars.set(bars);
        let flags = self.flags_of(recorder, slow);
        self.flags.set(flags);
        if was {
            self.compare(recorder, &ms);
            let texts = frames[slow].record.as_ref().map_or(0, |r| r.texts);
            self.before = moment.map(|words| (words, ms[slow], texts));
            if std::mem::take(&mut self.mine) {
                self.opened = None;
                self.reel.pinned.set(Some(frame));
            }
        }
    }

    /// Names for the strip: the slow moment's first, then the most telling that have room.
    fn flags_of(&self, recorder: &FrameRecorder, slow: usize) -> Vec<Flag> {
        let frames = recorder.frames();
        let mut starts: Vec<(usize, &moments::Moment)> = Vec::new();
        for (i, r) in frames.iter().enumerate() {
            if let Some(m) = self.moments.at(r.frame)
                && (i == slow || starts.last().is_none_or(|(_, last)| last.words != m.words))
            {
                starts.push((i, m));
            }
        }
        starts.order_by_key(|&(i, m)| (i != slow, std::cmp::Reverse(m.rank()), i));
        let mut flags: Vec<Flag> = Vec::new();
        // Where those there are begin.
        let mut taken: Vec<f64> = Vec::new();
        let place = |i: usize| 100.0 * i as f64 / frames.len() as f64;
        for (i, m) in starts {
            let (left, right) = (place(i), place(i + 1));
            // One near the end stands left of its bar's end, to stay on the strip.
            let end = left > 100.0 - FLAG;
            let from = if end { right - FLAG } else { left };
            if flags.len() < FLAGS && taken.iter().all(|t| (t - from).abs() >= FLAG) {
                let words = m.words.strip_prefix("your ").unwrap_or(&m.words);
                taken.push(from);
                flags.push(Flag {
                    frame: frames[i].frame,
                    at: if end { 100.0 - right } else { left },
                    end,
                    words: capital(words),
                });
            }
        }
        flags
    }

    /// Says how the last recording's slow moment did in this one, when the person did the same again.
    fn compare(&mut self, recorder: &FrameRecorder, ms: &[f64]) {
        let frames = recorder.frames();
        let again = self.before.as_ref().and_then(|(words, before, texts)| {
            let same = |i: &usize| self.moments.at(frames[*i].frame).is_some_and(|m| m.words == *words);
            let i = (0..frames.len())
                .filter(same)
                .max_by(|&a, &b| ms[a].total_cmp(&ms[b]))?;
            let now = frames[i].record.as_ref().map_or(0, |r| r.texts);
            let mut said = format!(
                "{} took {} in the last recording, and {} in this one.",
                capital(words),
                time(*before),
                time(ms[i])
            );
            if *texts > 0 || now > 0 {
                said += &format!(
                    " It measured {} texts then, and {} now.",
                    count(u64::from(*texts)),
                    count(now.into())
                );
            }
            Some(said)
        });
        self.compared.set(again.unwrap_or_default());
    }
}

fn millis(r: &FrameReport) -> f64 {
    r.record.as_ref().map_or(0.0, |r| r.timings.total.as_secs_f64() * 1e3)
}

fn median(ms: &[f64]) -> f64 {
    let mut sorted = ms.to_vec();
    sorted.order_by(f64::total_cmp);
    sorted.get(sorted.len() / 2).copied().unwrap_or(0.0)
}

/// The frame that took longest, or the last where no time is known. The page's first frame, which has everything to do,
/// is it only when there's no other.
fn slowest(recorder: &FrameRecorder, ms: &[f64]) -> Option<usize> {
    let frames = recorder.frames();
    let first = |r: &FrameReport| {
        r.record
            .as_ref()
            .is_some_and(|r| r.fallback == Some(Fallback::FirstFrame))
    };
    (0..frames.len()).max_by(|&a, &b| {
        let key = |i: usize| (!first(&frames[i]), ms[i]);
        let ((a, am), (b, bm)) = (key(a), key(b));
        a.cmp(&b).then(am.total_cmp(&bm))
    })
}

fn headline(ms: f64, usual: f64, moment: Option<&str>, frame: u64) -> String {
    let what = moment.map_or_else(|| format!("frame {frame}"), str::to_owned);
    let times = if usual > 0.0 { ms / usual } else { f64::INFINITY };
    if ms <= 0.0 {
        return format!(
            "No times are known here, so no moment is the slowest. This is {what}: press a bar for another."
        );
    }
    if ms < SEEN_MS {
        return format!(
            "No frame was slow enough to see. The slowest was {what}: {} of the 16.7 ms a 60 Hz screen waits.",
            time(ms)
        );
    }
    if (1.5..=99.0).contains(&times) {
        return format!(
            "The slowest moment was {what}: {times:.0} times the usual frame. It took {}.",
            time(ms)
        );
    }
    match usual > 0.0 {
        true => format!(
            "The slowest moment was {what}: {}, where most frames take {}.",
            time(ms),
            time(usual)
        ),
        false => format!("The slowest moment was {what}: {}.", time(ms)),
    }
}

/// What an update did, in a line: `Your click on Pause: 48 ms. 812 boxes laid out, 900 texts measured.`
fn did(r: &FrameRecord, moment: Option<&str>) -> String {
    let mut out = match moment {
        Some(words) => format!("{} (frame {})", capital(words), r.frame),
        None => format!("Frame {}", r.frame),
    };
    let t = &r.timings;
    if !t.total.is_zero() {
        out += &format!(": {}", time(t.total.as_secs_f64() * 1e3));
        let stages = [("styles", t.style), ("layout", t.layout), ("drawing list", t.paint)];
        let told: Vec<String> = stages
            .iter()
            .filter(|(_, d)| d.as_secs_f64() >= 0.000_05)
            .map(|(name, d)| format!("{name} {}", time(d.as_secs_f64() * 1e3)))
            .collect();
        if !told.is_empty() {
            out += &format!(" ({})", told.join(", "));
        }
    }
    out.push('.');
    let work = [
        (r.restyled, "element's style worked out", "elements' styles worked out"),
        (r.relaid, "box laid out", "boxes laid out"),
        (r.texts, "text measured", "texts measured"),
        (r.repainted, "element painted anew", "elements painted anew"),
    ];
    let told: Vec<String> = work
        .iter()
        .filter(|(n, ..)| *n > 0)
        .map(|&(n, one, many)| format!("{} {}", count(n.into()), if n == 1 { one } else { many }))
        .collect();
    if !told.is_empty() {
        out += &format!(" {}.", told.join(", "));
    }
    out
}

fn time(ms: f64) -> String {
    match ms {
        ms if ms < 0.1 => "under 0.1 ms".to_owned(),
        ms if ms < 10.0 => format!("{ms:.1} ms"),
        ms => format!("{ms:.0} ms"),
    }
}

fn capital(words: &str) -> String {
    let mut chars = words.chars();
    chars
        .next()
        .map_or(String::new(), |c| c.to_uppercase().chain(chars).collect())
}

fn area(q: &[f32; 4]) -> f32 {
    (q[2] - q[0]).max(0.0) * (q[3] - q[1]).max(0.0)
}

fn flag_style(f: &Flag) -> String {
    format!("{}: {:.2}%", if f.end { "right" } else { "left" }, f.at)
}

fn place_style([x, y, w, h]: &[f32; 4]) -> String {
    format!("left: {x:.3}%; top: {y:.3}%; width: {w:.3}%; height: {h:.3}%")
}

fn part_words(card: &Card) -> String {
    match card.share.is_empty() {
        true => capital(card.part),
        false => format!("{}: {}", capital(card.part), card.share),
    }
}

fn change_words(card: &Card) -> String {
    card.change
        .as_ref()
        .map_or(String::new(), |c| format!("Change it to {}: {}", c.property, c.value))
}
