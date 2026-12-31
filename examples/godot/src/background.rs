//! Calls to Godot that take seconds, on threads of their own: Godot's threads and Godot's methods, called by name, so
//! none of this library's code runs outside the main thread.

use godot::classes::{ClassDb, RenderingDevice};
use godot::global::Error;
use godot::prelude::*;

/// `Thread.PRIORITY_LOW`: the game goes first.
const PRIORITY_LOW: i64 = 0;

/// A call that's running, or what it returned. It must come to [`Job::wait`]: Godot can't let go of a thread before.
pub enum Job {
    /// Its `Thread`, a class godot-rust leaves out, so it's called by name.
    Running(Gd<RefCounted>),
    Done(Variant),
}

impl Job {
    /// Calls `method` of `rd` with `args`. Godot compiles its own shaders and pipelines on RenderingDevice from other
    /// threads the same way.
    pub fn start(rd: &Gd<RenderingDevice>, method: &str, args: &[Variant]) -> Job {
        let args: VarArray = args.iter().cloned().collect();
        let call = Callable::from_object_method(rd, method);
        let thread = ClassDb::singleton().instantiate("Thread").try_to::<Gd<RefCounted>>();
        if let Ok(mut thread) = thread {
            let started = thread.call("start", &[call.bindv(&args).to_variant(), PRIORITY_LOW.to_variant()]);
            if started == Error::OK.to_variant() {
                return Job::Running(thread);
            }
        }
        // With no thread to be had, it's done here.
        Job::Done(call.callv(&args))
    }

    /// Whether [`Job::wait`] returns at once.
    pub fn is_done(&mut self) -> bool {
        match self {
            Job::Running(thread) => thread.call("is_alive", &[]) == false.to_variant(),
            Job::Done(_) => true,
        }
    }

    /// What the call returned, once it has; nil when it failed.
    pub fn wait(self) -> Variant {
        match self {
            Job::Running(mut thread) => thread.call("wait_to_finish", &[]),
            Job::Done(value) => value,
        }
    }
}
