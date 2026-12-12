//! Scoped callback trampoline. Catch panics on workers and resume only after returning from C and joining.
use super::*;
use crate::ffi::{SPRIG_ERROR_NULL, SPRIG_ERROR_PANIC, SPRIG_ERROR_RANGE, SPRIG_ERROR_STATE, SPRIG_OK};
use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::{
    Mutex, PoisonError,
    atomic::{AtomicBool, AtomicU8, Ordering},
};

struct Batch<'a> {
    task: &'a (dyn Fn(usize) + Sync),
    states: Vec<AtomicU8>,
    invalid: AtomicBool,
    panics: Mutex<Vec<Box<dyn Any + Send>>>,
}

pub(super) fn run(host: &HostJobs, count: usize, task: &(dyn Fn(usize) + Sync)) {
    let batch = Batch {
        task,
        states: (0..count).map(|_| AtomicU8::new(0)).collect(),
        invalid: AtomicBool::new(false),
        panics: Mutex::new(Vec::new()),
    };
    let context = (&batch as *const Batch<'_>).cast_mut().cast();
    // SAFETY: creation guarantees the host joins all started work before returning, even on error. The
    // batch and its borrowed closure remain live until then; its shared state is synchronized.
    let status = unsafe { (host.run)(host.data, count, Some(execute), context) };
    let mut panics = batch.panics.into_inner().unwrap_or_else(PoisonError::into_inner);
    if let Some(payload) = panics.pop() {
        resume_unwind(payload);
    }
    assert_eq!(status, SPRIG_OK, "host job scheduler returned an error");
    assert!(
        !batch.invalid.load(Ordering::Acquire),
        "host job scheduler used an invalid or duplicate task index"
    );
    assert!(
        batch.states.iter().all(|s| s.load(Ordering::Acquire) == 2),
        "host job scheduler did not finish every task"
    );
}

unsafe extern "C" fn execute(context: *mut c_void, index: usize) -> SprigStatus {
    if context.is_null() {
        return SPRIG_ERROR_NULL;
    }
    // SAFETY: the host may call this only with the active batch's context, before joining and returning.
    // Access is shared; the closure is Sync and the bookkeeping uses atomics/a mutex.
    let batch = unsafe { &*context.cast::<Batch<'_>>() };
    let Some(state) = batch.states.get(index) else {
        batch.invalid.store(true, Ordering::Release);
        return SPRIG_ERROR_RANGE;
    };
    if state
        .compare_exchange(0, 1, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        batch.invalid.store(true, Ordering::Release);
        return SPRIG_ERROR_STATE;
    }
    let result = catch_unwind(AssertUnwindSafe(|| (batch.task)(index)));
    let status = match result {
        Ok(()) => SPRIG_OK,
        Err(payload) => {
            // Keep all payloads alive until C has returned; even their destructors then run on the Rust side.
            batch
                .panics
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(payload);
            SPRIG_ERROR_PANIC
        }
    };
    state.store(2, Ordering::Release);
    status
}
