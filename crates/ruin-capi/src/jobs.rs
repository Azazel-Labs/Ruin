//! ## Worker job pools
//! Document ownership and worker scheduling are independent. An update may invoke run for eligible large
//! text batches; smaller work stays on the caller. The callback may schedule tasks on engine workers or
//! execute them on the calling thread, but must join every started task before returning. A shared pool
//! may receive simultaneous batches from different documents. Callbacks/data must support that and remain
//! valid until release. Never re-enter a document/core from a callback, throw, or longjmp across Rust.

use crate::document::RuinDocument;
use crate::ffi::{Fail, RuinStatus, free, guard, with, with_status};
use ruin::{Jobs, Pool};
use std::ffi::c_void;
mod batch;
#[cfg(test)]
mod tests;

/// One task, supplied non-null by Ruin. Call with the supplied task_data and an index below count,
/// exactly once per index. RUIN_OK means it finished. Other statuses flag a rejected index/duplicate or
/// a caught worker panic. Errors are also remembered by the batch even if the scheduler ignores them.
/// This function pointer and task_data are borrowed only until the run callback returns; never retain them.
/// Task statuses do not set the worker thread's ruin_last_error; the outer document call reports failures.
#[cfg_attr(abi, called(by_host, any_thread))]
pub type RuinJobTask = Option<unsafe extern "C" fn(task_data: *mut c_void, index: usize) -> RuinStatus>;
/// Schedule count tasks and JOIN them before returning RUIN_OK. Return another status on host failure,
/// after joining all started work. Task execution may be concurrent and in any order. No task may start
/// or continue after this callback returns, including on error; task_data borrows Ruin's stack.
#[cfg_attr(abi, called(later, any_thread))]
pub type RuinJobsRun = Option<
    unsafe extern "C" fn(data: *mut c_void, count: usize, task: RuinJobTask, task_data: *mut c_void) -> RuinStatus,
>;
/// Optional final release, once after the last pool/document reference dies, possibly on another thread.
/// It runs after all batches using the pool have joined. It must not unwind or re-enter Ruin.
#[cfg_attr(abi, called(once, any_thread))]
pub type RuinJobsRelease = Option<unsafe extern "C" fn(data: *mut c_void)>;

/// An immutable shared pool reference. Attaching it retains the pool; free this handle when done with it.
/// Pool handles may be read/shared across threads, but freeing requires exclusive access to the handle.
pub struct RuinJobs {
    pool: Pool,
}

struct HostJobs {
    threads: usize,
    run: unsafe extern "C" fn(*mut c_void, usize, RuinJobTask, *mut c_void) -> RuinStatus,
    release: RuinJobsRelease,
    data: *mut c_void,
}
// SAFETY: creation requires callbacks/data to remain valid across threads until final release; Pool's Arc
// retains them while any document or batch uses the scheduler.
unsafe impl Send for HostJobs {}
// SAFETY: the creation contract explicitly permits simultaneous batches on the same host data.
unsafe impl Sync for HostJobs {}
impl Drop for HostJobs {
    fn drop(&mut self) {
        if let Some(release) = self.release {
            // SAFETY: one release obligation was transferred on successful creation; the final Arc is gone.
            unsafe { release(self.data) };
        }
    }
}
impl Jobs for HostJobs {
    fn threads(&self) -> usize {
        self.threads
    }
    fn run(&self, count: usize, task: &(dyn Fn(usize) + Sync)) {
        batch::run(self, count, task);
    }
}

/// Create a pool using a host scheduler. threads must be positive; it is a concurrency hint, not a request
/// to create OS threads. run is required. Null on failure; invalid arguments do not transfer data or call release.
/// After success release owns final cleanup; if null, the host keeps data alive until all references are gone.
/// A failed batch (host error, missed/duplicate/out-of-range task, worker panic) poisons the invoking document
/// and its outer call reports RUIN_ERROR_PANIC. No worker panic unwinds through the C scheduler.
/// # Safety
/// Callbacks/data obey this module's concurrent, joined-batch and lifetime contract until final release.
#[unsafe(no_mangle)]
#[cfg_attr(abi, optional(release), returns(owned))]
pub unsafe extern "C" fn ruin_jobs_new(
    threads: usize,
    run: RuinJobsRun,
    release: RuinJobsRelease,
    data: *mut c_void,
) -> *mut RuinJobs {
    guard(std::ptr::null_mut(), || {
        if threads == 0 {
            return Err(Fail::range("job thread count must be positive"));
        }
        let run = run.ok_or_else(|| Fail::null("job run callback"))?;
        Ok(Box::into_raw(Box::new(RuinJobs {
            pool: Pool::new(HostJobs {
                threads,
                run,
                release,
                data,
            }),
        })))
    })
}

/// Create a pool that keeps all document work on its caller. Does not change which thread owns the document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, returns(owned))]
pub extern "C" fn ruin_jobs_serial() -> *mut RuinJobs {
    guard(std::ptr::null_mut(), || {
        Ok(Box::into_raw(Box::new(RuinJobs { pool: Pool::serial() })))
    })
}

/// Drop this reference; attached documents keep theirs. Null does nothing.
/// # Safety
/// jobs is null or a live handle, not concurrently used and not used after this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_jobs_free(jobs: *mut RuinJobs) {
    // SAFETY: the caller transfers its live handle exclusively, or null.
    unsafe { free(jobs) };
}

/// Read a pool's concurrency hint. Zero on error; null is an error.
/// # Safety
/// jobs is null or a live handle, not freed during this call. Concurrent reads are allowed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_jobs_threads(jobs: *const RuinJobs) -> usize {
    guard(0, || {
        // SAFETY: the caller lends a live immutable handle, or null.
        let jobs = unsafe { jobs.as_ref() }.ok_or_else(|| Fail::null("jobs"))?;
        Ok(jobs.pool.threads())
    })
}

/// Retain jobs for future eligible batches. Null restores the library's default pool: rayon's, or the caller's thread
/// alone in a library built without its feature `threads`.
/// The previous pool is released when its last reference dies. Live reload shares the old document's pool.
/// This changes scheduling, not styles or cached frames; it does not force a redraw.
/// # Safety
/// doc is null or live and exclusive; jobs is null or a live handle not freed during this call.
#[unsafe(no_mangle)]
#[cfg_attr(abi, optional(jobs))]
pub unsafe extern "C" fn ruin_document_set_jobs(doc: *mut RuinDocument, jobs: *const RuinJobs) -> RuinStatus {
    // SAFETY: the caller lends the exclusive document and an immutable pool reference for this call.
    unsafe {
        with_status(doc, |d| {
            let pool = jobs.as_ref().map_or_else(Pool::default, |j| j.pool.clone());
            d.doc.set_jobs(pool);
            Ok(())
        })
    }
}

/// Read the document's current worker concurrency hint. Zero on error.
/// # Safety
/// doc is null or live and exclusive for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_jobs_threads(doc: *mut RuinDocument) -> usize {
    // SAFETY: the caller lends a live exclusive document, or null.
    unsafe { with(doc, 0, |d| Ok(d.doc.jobs().threads())) }
}
