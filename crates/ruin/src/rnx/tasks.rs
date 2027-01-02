//! What goes on between one thing the user does and the next: timers, and code that waits, as an `async` handler does for a
//! `sleep` or for what the app loads. All of it is on the page's own clock, and goes on in an update of the page.
//!
//! What a component has for as long as it's there, `use_interval` and its kin, is with its other hooks. Here's what a
//! handler or an effect began.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll, Wake, Waker};

use ruin::User;
use rune::runtime::{Future, Protocol, VmError, VmResult, budget};
use rune::{Any, ContextError, Module, Value};

use super::hooks::{Resource, is_function, result};
use super::markup::Site;
use super::page;
use super::program::{PATIENCE, Program};
use super::report::Problems;
use super::tree::{Takes, reason, returned};
use super::value::{type_name, value};

/// How often code that waits for something outside the page is asked whether it has it, by a host that gave nothing to wake
/// it with.
const ASK: f64 = 0.05;

/// What's going on in an app.
#[derive(Default)]
pub(super) struct Tasks {
    list: RefCell<Vec<Task>>,
    sleeps: RefCell<Sleeps>,
    host: Arc<Host>,
    /// Whose code runs now: what it begins is told of at its element.
    whose: RefCell<Option<Whose>>,
}

/// The element or component that code is of, and what it is there, as `a handler`.
#[derive(Clone)]
pub(super) struct Whose {
    pub site: Arc<Site>,
    pub what: &'static str,
}

impl Whose {
    pub fn handler(site: &Arc<Site>) -> Whose {
        let what = "a handler";
        Whose {
            site: site.clone(),
            what,
        }
    }

    pub fn effect(site: &Arc<Site>) -> Whose {
        let what = "an effect";
        Whose {
            site: site.clone(),
            what,
        }
    }

    pub fn timer(site: &Arc<Site>) -> Whose {
        let what = "a timer";
        Whose {
            site: site.clone(),
            what,
        }
    }
}

/// When each `sleep` is over, and what goes on then.
#[derive(Default)]
struct Sleeps {
    next: u64,
    all: BTreeMap<u64, (f64, Waker)>,
}

/// The app's window or engine, which may be asleep.
#[derive(Default)]
struct Host {
    waker: Mutex<Option<Waker>>,
    /// Whether the page is being updated, and will look for itself.
    is_awake: AtomicBool,
}

struct Task {
    whose: Whose,
    user: User,
    timer: Timer,
    work: Work,
}

enum Work {
    Timer {
        at: f64,
        every: Option<f64>,
        run: Value,
    },
    Code {
        future: Future,
        woken: Arc<Woken>,
        into: Option<Resource>,
    },
}

/// Whether code that waited can go on.
struct Woken {
    is: AtomicBool,
    host: Arc<Host>,
}

impl Wake for Woken {
    fn wake(self: Arc<Self>) {
        self.is.store(true, Ordering::SeqCst);
        if !self.host.is_awake.load(Ordering::SeqCst) {
            self.host.wake();
        }
    }
}

impl Host {
    fn waker(&self) -> MutexGuard<'_, Option<Waker>> {
        self.waker.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn wake(&self) {
        let waker = self.waker().clone();
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

/// What began, to stop it with.
#[derive(Any, Clone, Default)]
#[rune(item = ::ruin)]
pub(super) struct Timer(Rc<Cell<bool>>);

impl Timer {
    pub fn stop(&self) {
        self.0.set(true);
    }

    pub fn is_running(&self) -> bool {
        !self.0.get()
    }
}

/// Whether `v` is what ends an effect: a function to call, or something that goes on and is stopped.
pub(super) fn is_end(v: &Value) -> bool {
    is_function(v) || v.borrow_ref::<Timer>().is_ok()
}

impl Tasks {
    /// What's told when something can go on while the page isn't updated.
    pub fn wakes(&self, waker: Waker) {
        *self.host.waker() = Some(waker);
    }

    /// Runs `f`, which is `whose` code.
    pub fn during<T>(&self, whose: &Whose, f: impl FnOnce() -> T) -> T {
        let outer = self.whose.replace(Some(whose.clone()));
        let result = f();
        *self.whose.borrow_mut() = outer;
        result
    }

    /// Runs `future`, which `whose` code returned, until it waits. What it's done with by then is returned, and otherwise
    /// what stops it.
    pub fn start(
        &self,
        program: &Program,
        whose: &Whose,
        future: Value,
        into: Option<Resource>,
    ) -> Result<Value, Problems> {
        let future = future
            .into_future()
            .map_err(|e| program.explain(&e.into(), &whose.site))?;
        let woken = self.woken();
        let mut task = Task {
            whose: whose.clone(),
            user: page::user(),
            timer: Timer::default(),
            work: Work::Code { future, woken, into },
        };
        match task.poll(self, program) {
            Poll::Ready(result) => result,
            Poll::Pending => {
                let timer = value(task.timer.clone());
                self.list.borrow_mut().push(task);
                Ok(timer)
            }
        }
    }

    /// Goes on with what can at `now`.
    pub fn go_on(&self, program: &Program, takes: &Takes, now: f64) -> Result<(), Problems> {
        self.host.is_awake.store(true, Ordering::SeqCst);
        let over: Vec<Waker> = {
            let mut sleeps = self.sleeps.borrow_mut();
            let over = sleeps.all.iter().filter(|(_, (at, _))| *at <= now).map(|(id, _)| *id);
            let over: Vec<u64> = over.collect();
            over.iter()
                .filter_map(|id| sleeps.all.remove(id))
                .map(|(_, w)| w)
                .collect()
        };
        over.into_iter().for_each(Waker::wake);
        let mut list = self.list.take();
        // Code in the order it began, and then the timers in that of their times.
        list.sort_by(|a, b| a.at().total_cmp(&b.at()));
        let mut result = Ok(());
        let mut kept = vec![];
        for mut task in list {
            if task.timer.is_running() && task.is_due(now) {
                page::act_as(task.user);
                let (ran, goes_on) = task.go_on(self, program, takes, now);
                result = result.and(ran);
                if !goes_on {
                    task.timer.stop();
                }
            }
            if task.timer.is_running() {
                kept.push(task);
            }
        }
        // What they began meanwhile comes after.
        kept.append(&mut self.list.borrow_mut());
        *self.list.borrow_mut() = kept;
        self.host.is_awake.store(false, Ordering::SeqCst);
        result
    }

    /// Whether [`Tasks::go_on`] has anything to do.
    pub fn is_due(&self, now: f64) -> bool {
        self.sleeps.borrow().all.values().any(|(at, _)| *at <= now)
            || self.list.borrow().iter().any(|t| t.timer.is_running() && t.is_due(now))
    }

    /// Lets go of what was stopped, and says when something goes on next.
    pub fn next(&self, now: f64) -> f64 {
        // What's let go of may have a `sleep` to take out.
        let (list, stopped): (Vec<_>, Vec<_>) = self.list.take().into_iter().partition(|t| t.timer.is_running());
        drop(stopped);
        let sleeps = self.sleeps.borrow();
        let has_waker = self.host.waker().is_some();
        let each = list.iter().map(|t| match &t.work {
            Work::Timer { at, .. } => *at,
            Work::Code { woken, .. } if woken.is.load(Ordering::SeqCst) => now,
            Work::Code { woken, .. } if !has_waker => {
                let data = Arc::as_ptr(woken).cast::<()>();
                let asleep = sleeps.all.values().filter(|(_, w)| w.data() == data).count();
                // Something else holds on to it, to wake it.
                let waits = Arc::strong_count(woken) > 1 + asleep;
                if waits { now + ASK } else { f64::INFINITY }
            }
            Work::Code { .. } => f64::INFINITY,
        });
        let next = each
            .chain(sleeps.all.values().map(|(at, _)| *at))
            .fold(f64::INFINITY, f64::min);
        drop(sleeps);
        *self.list.borrow_mut() = list;
        next
    }

    /// Stops everything, as the page goes away.
    pub fn end(&self) {
        drop(self.list.take());
    }

    /// Runs `future` from the next update on.
    fn spawn(&self, future: Value) -> Result<Timer, VmError> {
        let whose = self.whose.borrow().clone().ok_or_else(|| outside("spawn"))?;
        let timer = Timer::default();
        self.list.borrow_mut().push(Task {
            whose,
            user: page::user(),
            timer: timer.clone(),
            work: Work::Code {
                future: future.into_future()?,
                woken: self.woken(),
                into: None,
            },
        });
        Ok(timer)
    }

    /// For code that can go on now.
    fn woken(&self) -> Arc<Woken> {
        Arc::new(Woken {
            is: AtomicBool::new(true),
            host: self.host.clone(),
        })
    }

    fn after(&self, now: f64, seconds: f64, every: bool, run: Value) -> Result<Timer, VmError> {
        let whose = self.whose.borrow().clone();
        let whose = whose.ok_or_else(|| outside(if every { "every" } else { "after" }))?;
        let timer = Timer::default();
        self.list.borrow_mut().push(Task {
            whose: Whose::timer(&whose.site),
            user: page::user(),
            timer: timer.clone(),
            work: Work::Timer {
                at: now + seconds,
                every: every.then_some(seconds),
                run,
            },
        });
        Ok(timer)
    }
}

impl Task {
    fn at(&self) -> f64 {
        match &self.work {
            Work::Timer { at, .. } => *at,
            Work::Code { .. } => f64::NEG_INFINITY,
        }
    }

    fn is_due(&self, now: f64) -> bool {
        match &self.work {
            Work::Timer { at, .. } => *at <= now,
            Work::Code { woken, .. } => woken.is.load(Ordering::SeqCst),
        }
    }

    /// Runs what's due, and says whether there's more to come.
    fn go_on(&mut self, tasks: &Tasks, program: &Program, takes: &Takes, now: f64) -> (Result<(), Problems>, bool) {
        if let Work::Timer { at, every, run } = &mut self.work {
            if let Some(every) = every {
                *at = next_of(*at, *every, now);
            }
            let goes_on = every.is_some();
            let ran = takes.run(program, &self.whose, run, None);
            return (ran.map(drop), goes_on);
        }
        match self.poll(tasks, program) {
            Poll::Ready(result) => (result.map(drop), false),
            Poll::Pending => (Ok(()), true),
        }
    }

    fn poll(&mut self, tasks: &Tasks, program: &Program) -> Poll<Result<Value, Problems>> {
        let Work::Code { future, woken, into } = &mut self.work else {
            return Poll::Pending;
        };
        // Before it runs: it may be woken again while it does.
        woken.is.store(false, Ordering::SeqCst);
        let waker = Waker::from(woken.clone());
        let mut context = Context::from_waker(&waker);
        let result = tasks.during(&self.whose, || {
            budget::with(PATIENCE, || Pin::new(future).poll(&mut context)).call()
        });
        let Poll::Ready(result) = result else {
            return Poll::Pending;
        };
        let result = result.into_result();
        Poll::Ready(match into {
            Some(resource) => resource.finish(program, &self.whose.site, result).map(|()| value(())),
            None => result
                .map_err(|e| program.explain(&e, &self.whose.site))
                .and_then(|v| checked(program, &self.whose, &v)),
        })
    }
}

/// The time after `at` of what happens `every` so many seconds. What should have happened several times by `now`, as the
/// page wasn't drawn for a while, happened once.
pub(super) fn next_of(at: f64, every: f64, now: f64) -> f64 {
    if at + every > now { at + every } else { now + every }
}

/// What `whose` code returned, when it isn't an `Err`.
pub(super) fn checked(program: &Program, whose: &Whose, v: &Value) -> Result<Value, Problems> {
    returned(v).map_err(|why| {
        let message = format!(
            "{} of this `<{}>` returned an error: {}",
            whose.what,
            whose.site.tag,
            reason(&why)
        );
        program.at("unhandled-error", &whose.site, message).of_returned(why)
    })
}

fn outside(name: &str) -> VmError {
    VmError::panic(format!(
        "`{name}` is for a handler or an effect, and not for while the page is built: a component has `use_timeout`, \
         `use_interval` and `use_resource`"
    ))
}

/// `of` as seconds, whole or not.
pub(super) fn seconds(of: &Value, name: &str) -> Result<f64, VmError> {
    let n = match of.as_integer::<i64>() {
        Ok(n) => Some(n as f64),
        Err(_) => of.as_float().ok(),
    };
    match n {
        Some(n) if n.is_finite() => Ok(n.max(0.0)),
        Some(n) => Err(VmError::panic(format!(
            "`{name}` takes a number of seconds, and not {n}"
        ))),
        None => Err(VmError::panic(format!(
            "`{name}` takes a number of seconds, and not {}",
            type_name(of)
        ))),
    }
}

/// What `sleep` gives, to `.await`.
struct Sleep {
    seconds: f64,
    asleep: Option<(Rc<Tasks>, u64, f64)>,
}

impl std::future::Future for Sleep {
    type Output = VmResult<()>;

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<VmResult<()>> {
        let Some((tasks, now)) = page::tasks() else {
            return Poll::Ready(VmResult::Err(outside("sleep")));
        };
        if let Some((_, id, at)) = &self.asleep {
            if now >= *at {
                return Poll::Ready(VmResult::Ok(()));
            }
            tasks
                .sleeps
                .borrow_mut()
                .all
                .insert(*id, (*at, context.waker().clone()));
            return Poll::Pending;
        }
        // Without a time to wait, it's for the next frame.
        let at = now + self.seconds;
        let id = {
            let mut sleeps = tasks.sleeps.borrow_mut();
            sleeps.next += 1;
            let id = sleeps.next;
            sleeps.all.insert(id, (at, context.waker().clone()));
            id
        };
        self.asleep = Some((tasks, id, at));
        Poll::Pending
    }
}

impl Drop for Sleep {
    fn drop(&mut self) {
        if let Some((tasks, id, _)) = self.asleep.take() {
            tasks.sleeps.borrow_mut().all.remove(&id);
        }
    }
}

fn timer(name: &str, every: bool, after: &Value, run: Value) -> Result<Timer, VmError> {
    let Some((tasks, now)) = page::tasks() else {
        return Err(outside(name));
    };
    let after = seconds(after, name)?;
    if !is_function(&run) {
        return Err(VmError::panic(format!(
            "`{name}` takes a number of seconds and a function: `{name}({after}, || …)`"
        )));
    }
    tasks.after(now, after, every, run)
}

pub(super) fn install(m: &mut Module) -> Result<(), ContextError> {
    m.ty::<Timer>()?;
    m.associated_function("stop", |t: &Timer| t.stop())?;
    m.field_function(&Protocol::GET, "is_running", |t: &Timer| t.is_running())?;
    for (name, every) in [("after", false), ("every", true)] {
        m.function(name, move |seconds: Value, run: Value| -> VmResult<Timer> {
            result(timer(name, every, &seconds, run))
        })
        .build()?;
    }
    m.function("spawn", |code: Value| {
        result(match page::tasks() {
            None => Err(outside("spawn")),
            Some(_) if code.borrow_ref::<Future>().is_err() => Err(VmError::panic(format!(
                "`spawn` takes what an `async` function returns, as in `spawn(save(game))`, and not {}",
                type_name(&code)
            ))),
            Some((tasks, _)) => tasks.spawn(code),
        })
    })
    .build()?;
    m.function("sleep", |after: Value| {
        let after = seconds(&after, "sleep");
        async move {
            match after {
                Ok(seconds) => Sleep { seconds, asleep: None }.await,
                Err(e) => VmResult::Err(e),
            }
        }
    })
    .build()?;
    Ok(())
}
