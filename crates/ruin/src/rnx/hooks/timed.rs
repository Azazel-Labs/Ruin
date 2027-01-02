//! The hooks that go by the page's clock for as long as their component is there: `use_timeout`, `use_interval` and
//! `use_frame`.

use rune::Value;
use rune::runtime::VmError;

use super::super::tasks::{next_of, seconds};
use super::{Hook, Hooks, is_function, scoped};
use crate::rnx::value::value;

#[derive(Clone)]
pub(super) struct Timed {
    kind: Kind,
    /// None while it's paused.
    seconds: Option<f64>,
    /// As the last build of the page has it.
    run: Value,
    when: When,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Once,
    Again,
    EachFrame,
}

#[derive(Clone, Copy, PartialEq)]
enum When {
    /// Counts from when the page with it is the one that's shown.
    Waits,
    /// The next time, or for each frame the last one.
    At(f64),
    Done,
}

/// A function whose time has come.
pub(in crate::rnx) struct DueNow {
    pub at: f64,
    pub run: Value,
    /// How long it is since the last frame, for what's told.
    pub since: Option<f64>,
}

impl Timed {
    /// Whether it still has something to do.
    fn goes_on(&self) -> bool {
        self.when != When::Done && (self.kind == Kind::EachFrame || self.seconds.is_some())
    }

    fn start(&mut self, now: f64) {
        if self.when == When::Waits && self.goes_on() {
            self.when = When::At(now + self.seconds.unwrap_or_default());
        }
    }

    fn take(&mut self, now: f64) -> Option<DueNow> {
        let When::At(at) = self.when else { return None };
        let (next, since) = match self.kind {
            Kind::EachFrame if now > at => (When::At(now), Some(now - at)),
            Kind::Once if now >= at => (When::Done, None),
            Kind::Again if now >= at => {
                let every = self.seconds.unwrap_or_default();
                (When::At(next_of(at, every, now)), None)
            }
            _ => return None,
        };
        self.when = next;
        let run = self.run.clone();
        Some(DueNow { at, run, since })
    }
}

impl Hooks {
    fn timed(&self) -> impl Iterator<Item = &Timed> {
        self.kept.values().filter_map(|hook| match hook {
            Hook::Timed(timed) => Some(timed),
            _ => None,
        })
    }

    /// The page with these is shown at `now`. Says whether any of them goes by the clock.
    pub fn start_timed(&mut self, now: f64) -> bool {
        for hook in self.kept.values_mut() {
            if let Hook::Timed(timed) = hook {
                timed.start(now);
            }
        }
        self.timed().any(Timed::goes_on)
    }

    /// The functions to run at `now`, each of which is done with it then or has its next time.
    pub fn take_timed(&mut self, now: f64) -> Vec<DueNow> {
        let mut due: Vec<_> = self
            .kept
            .iter_mut()
            .filter_map(|(id, hook)| match hook {
                Hook::Timed(timed) => timed.take(now).map(|due| (id, due)),
                _ => None,
            })
            .collect();
        due.sort_by_key(|(id, _)| *id);
        due.into_iter().map(|(_, due)| due).collect()
    }

    /// When the next one runs: at once, when it's each frame.
    pub fn next_timed(&self, now: f64) -> f64 {
        let times = self.timed().map(|timed| match timed.when {
            When::At(at) => at.max(now),
            _ => f64::INFINITY,
        });
        times.fold(f64::INFINITY, f64::min)
    }
}

fn use_timed(hook: &'static str, kind: Kind, name: &str, run: &Value, every: Option<f64>) -> Result<Value, VmError> {
    scoped(hook, |s| {
        let id = s.id(name);
        let when = match s.hooks.kept.get(&id) {
            Some(Hook::Timed(had)) if had.kind == kind && had.seconds == every => had.when,
            _ => When::Waits,
        };
        let run = run.clone();
        let timed = Timed {
            kind,
            seconds: every,
            run,
            when,
        };
        s.hooks.kept.insert(id, Hook::Timed(timed));
        Ok(value(()))
    })
}

/// The function and the seconds that `hook` is given. Without the seconds, as `()` or `None`, it's paused.
fn given<'a>(hook: &str, args: &'a [Value]) -> Result<(&'a Value, Option<f64>), VmError> {
    let [run, every] = args else {
        return Err(takes(hook));
    };
    if !is_function(run) {
        return Err(takes(hook));
    }
    if every.into_unit().is_ok() {
        return Ok((run, None));
    }
    let every = match every.borrow_ref::<Option<Value>>() {
        Ok(option) => option.clone().map(|s| seconds(&s, hook)).transpose()?,
        Err(_) => Some(seconds(every, hook)?),
    };
    Ok((run, every))
}

fn takes(hook: &str) -> VmError {
    VmError::panic(format!(
        "`{hook}` takes a function and a number of seconds: `{hook}(|| …, 1.5)`"
    ))
}

pub(super) fn use_timeout(name: &str, args: &[Value]) -> Result<Value, VmError> {
    let (run, after) = given("use_timeout", args)?;
    use_timed("use_timeout", Kind::Once, name, run, after)
}

pub(super) fn use_interval(name: &str, args: &[Value]) -> Result<Value, VmError> {
    let (run, every) = given("use_interval", args)?;
    use_timed("use_interval", Kind::Again, name, run, every)
}

pub(super) fn use_frame(name: &str, args: &[Value]) -> Result<Value, VmError> {
    match args {
        [run] if is_function(run) => use_timed("use_frame", Kind::EachFrame, name, run, None),
        _ => Err(VmError::panic(
            "`use_frame` takes a function, which is given the seconds since the last frame: `use_frame(|dt| …)`",
        )),
    }
}
