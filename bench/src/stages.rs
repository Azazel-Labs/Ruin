//! `--stages`: where each library's frame goes, stage by stage, and which thread each stage runs on in a threaded
//! host. A run of its own, apart from the timed rounds, as reading the clock between stages costs a little.
//!
//! A frame's laps charge the time since the last one to a stage; [`crate::measure_with`] starts each frame, and
//! charges the host's submission after it. Each scene's row is every stage's mean time per frame, over the frames
//! whose whole time is within the 99th percentile (a frame the machine stalled says nothing of the stages).

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

static ON: AtomicBool = AtomicBool::new(false);

/// Most stages a library's frame has.
const MAX: usize = 12;

#[derive(Default)]
struct Recorder {
    last: Option<Instant>,
    names: Vec<&'static str>,
    frame: [f64; MAX],
    frames: Vec<[f64; MAX]>,
    /// The thread's account when the frame started, and what each frame added to it.
    account: Option<Account>,
    spent: Vec<Option<Account>>,
}

/// What Linux has counted for a thread: a slow frame that kept a processor was slow by its own work, and one that waited
/// for a processor was slow by the machine's.
#[derive(Clone, Copy)]
struct Account {
    /// Nanoseconds on a processor.
    ran: u64,
    /// Nanoseconds ready to run, with another thread on the processor.
    waited: u64,
    /// Pages of memory it touched that weren't there yet.
    faults: u64,
}

impl Account {
    /// This thread's so far, or none where the system doesn't say.
    fn now() -> Option<Account> {
        if !cfg!(target_os = "linux") {
            return None;
        }
        let times = std::fs::read_to_string("/proc/thread-self/schedstat").ok()?;
        let mut times = times.split_whitespace().map(|n| n.parse().ok());
        let (ran, waited) = (times.next()??, times.next()??);
        // The thread's name, in parentheses, may have spaces in it: the fields are counted from after it.
        let stat = std::fs::read_to_string("/proc/thread-self/stat").ok()?;
        let faults = stat.rsplit_once(')')?.1.split_whitespace().nth(7)?.parse().ok()?;
        Some(Account { ran, waited, faults })
    }

    fn since(self, start: Account) -> Account {
        Account {
            ran: self.ran - start.ran,
            waited: self.waited - start.waited,
            faults: self.faults - start.faults,
        }
    }
}

thread_local! {
    static RECORDER: RefCell<Recorder> = RefCell::default();
}

/// Turns stage timing on for the run.
pub fn enable() {
    ON.store(true, Ordering::Relaxed);
}

pub fn on() -> bool {
    ON.load(Ordering::Relaxed)
}

/// Starts a frame.
pub fn begin() {
    if !on() {
        return;
    }
    RECORDER.with_borrow_mut(|r| {
        r.frame = [0.0; MAX];
        r.account = Account::now();
        r.last = Some(Instant::now());
    });
}

fn slot(r: &mut Recorder, name: &'static str) -> usize {
    match r.names.iter().position(|&n| n == name) {
        Some(i) => i,
        None => {
            assert!(r.names.len() < MAX, "at most {MAX} stages");
            r.names.push(name);
            r.names.len() - 1
        }
    }
}

/// Charges the time since the last lap (or the frame's start) to `stage`.
pub fn lap(stage: &'static str) {
    if !on() {
        return;
    }
    RECORDER.with_borrow_mut(|r| {
        let Some(last) = r.last else { return };
        let now = Instant::now();
        let i = slot(r, stage);
        r.frame[i] += (now - last).as_secs_f64() * 1e6;
        r.last = Some(now);
    });
}

/// Charges the time since the last lap to the stages measured inside it (`parts`), and the rest of it to `rest`,
/// which ran before them.
#[cfg_attr(not(ruin_stages), allow(dead_code))]
pub fn split(parts: &[(&'static str, Duration)], rest: &'static str) {
    if !on() {
        return;
    }
    RECORDER.with_borrow_mut(|r| {
        let Some(last) = r.last else { return };
        let now = Instant::now();
        // The rest ran first: it's listed first.
        let rest = slot(r, rest);
        let mut left = (now - last).as_secs_f64() * 1e6;
        for &(name, time) in parts {
            let us = time.as_secs_f64() * 1e6;
            let i = slot(r, name);
            r.frame[i] += us;
            left -= us;
        }
        r.frame[rest] += left.max(0.0);
        r.last = Some(now);
    });
}

/// Ends a frame: what's left since the last lap is charged to `rest`.
pub fn end(rest: &'static str) {
    if !on() {
        return;
    }
    lap(rest);
    RECORDER.with_borrow_mut(|r| {
        let frame = r.frame;
        r.frames.push(frame);
        let spent = Account::now()
            .zip(r.account.take())
            .map(|(now, start)| now.since(start));
        r.spent.push(spent);
        r.last = None;
    });
}

/// Drops a frame that didn't draw (an idle frame a library skipped): it says nothing of the stages.
pub fn skip() {
    if !on() {
        return;
    }
    RECORDER.with_borrow_mut(|r| r.last = None);
}

/// The slowest few frames since the last [`take`], each with its place in the run and its stages in µs, slowest
/// first: a stage's mean leaves them out, and which stage they spent it in and how far apart they are say why. On Linux
/// each also has how long its thread was on a processor and waited for one; the rest it slept, as it does for other
/// threads' work.
pub fn slowest() -> String {
    const SHOWN: usize = 6;
    RECORDER.with_borrow(|r| {
        let mut frames: Vec<(usize, f64)> = (r.frames.iter().map(|f| f.iter().sum()).enumerate()).collect();
        frames.sort_by(|a, b| b.1.total_cmp(&a.1));
        frames.truncate(SHOWN);
        let line = |(i, total): (usize, f64)| {
            let stages = (r.names.iter().zip(&r.frames[i])).map(|(name, us)| format!("{name} {us:.0}"));
            let stages: Vec<String> = stages.collect();
            let spent = r.spent.get(i).copied().flatten().map(|a| {
                format!(
                    "; ran {} µs, waited for a processor {} µs, {} new pages",
                    a.ran / 1000,
                    a.waited / 1000,
                    a.faults
                )
            });
            format!(
                "  frame {i}: {total:.0} µs ({}{})\n",
                stages.join(", "),
                spent.unwrap_or_default()
            )
        };
        frames.into_iter().map(line).collect()
    })
}

/// The stages of the frames since the last call, in the order they first ran, each with its mean time per frame
/// in µs; empty when stage timing is off.
pub fn take() -> Vec<(&'static str, f64)> {
    RECORDER.with_borrow_mut(|r| {
        let frames = std::mem::take(&mut r.frames);
        let names = std::mem::take(&mut r.names);
        r.spent.clear();
        if frames.is_empty() {
            return Vec::new();
        }
        let mut totals: Vec<f64> = frames.iter().map(|f| f.iter().sum()).collect();
        totals.sort_by(f64::total_cmp);
        let p99 = totals[(totals.len() * 99 / 100).min(totals.len() - 1)];
        let kept: Vec<&[f64; MAX]> = frames.iter().filter(|f| f.iter().sum::<f64>() <= p99).collect();
        names
            .iter()
            .enumerate()
            .map(|(i, &name)| (name, kept.iter().map(|f| f[i]).sum::<f64>() / kept.len().max(1) as f64))
            .collect()
    })
}

/// Has `doc` time its updates' stages from the next, where this Ruin can.
pub fn time_updates(doc: &mut ruin::Document) {
    #[cfg(ruin_stages)]
    if on() {
        doc.set_update_timing(true);
    }
    #[cfg(not(ruin_stages))]
    let _ = doc;
}

/// Charges the frame so far, which ended with `doc`'s update: the app's change to the document (`change`), then
/// the update's stages, or the update whole (`update`, with the change in it) from a Ruin that doesn't time
/// them.
pub fn document(doc: &mut ruin::Document) {
    if !on() {
        return;
    }
    #[cfg(ruin_stages)]
    {
        let t = doc.update_timings();
        if !t.total.is_zero() {
            split(
                &[
                    ("style", t.style),
                    ("animate", t.animate),
                    ("layout", t.layout),
                    ("paint", t.paint),
                    ("update", t.other()),
                ],
                "change",
            );
            return;
        }
    }
    time_updates(doc);
    lap("update");
}

/// The thread a stage runs on in a threaded host: for Ruin, its window's page thread (the app's changes, the
/// update, recording the delta) or render thread (the rest). Dear ImGui and egui build, tessellate and upload on
/// the app's thread.
pub fn thread(library: crate::scenes::Library, stage: &str) -> &'static str {
    use crate::scenes::Library;
    match library {
        Library::Ruin | Library::RuinIm => ruin_thread(stage),
        Library::DearImGui | Library::Egui => "app",
    }
}

/// The thread a Ruin stage runs on in Ruin's window: the page thread changes the document, updates it and records
/// the delta; the render thread applies it, prepares, encodes, rasterizes (with the CPU renderer) and submits.
pub fn ruin_thread(stage: &str) -> &'static str {
    match stage {
        "apply" | "upload" | "prepare" | "encode" | "raster" | "submit" | "submit + wait" => "render",
        _ => "page",
    }
}
