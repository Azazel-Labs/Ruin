# Worker pools

A document has one exclusive owner during an update. Its worker pool is a separate choice: Ruin can keep
work on that caller, use its default workers, or dispatch eligible text batches to an engine scheduler.
This does not split parsing, style, layout and paint into independent tasks. Small batches stay on the caller.

Rust hosts use `Document::set_jobs(Pool::new(host_jobs))` or `Pool::serial()`, and inspect `Document::jobs()`.
The default uses rayon with the `threads` feature and serial execution without it. The C library has the feature
on unless it's built with `--no-default-features`, which leaves rayon out of it altogether: Ruin then starts no
threads, and a document given the engine's workers still uses those. With rayon in the library, C hosts can explicitly
select serial execution:

```c
RuinJobs *jobs = ruin_jobs_serial();
if (jobs) {
    RuinStatus status = ruin_document_set_jobs(doc, jobs);
    ruin_jobs_free(jobs); /* doc retained its own reference on success */
    /* Handle status before continuing. */
}
/* Restore the default worker pool. */
RuinStatus status = ruin_document_set_jobs(doc, NULL);
```

Use `ruin_jobs_new(concurrency, run, release, data)` for a host scheduler. The positive concurrency hint
controls batch splitting; Ruin does not create host threads. Failed validation leaves ownership with the
caller. On success, the optional `release(data)` runs once after the last reference is gone, possibly on a
thread other than the creator. Both Rust and C reloads preserve the old document's pool. A host can free its
pool handle immediately after attaching it to any number of documents.

The run callback receives a task function, borrowed context and task count. It must execute each index in
`[0, count)` exactly once and join **all started tasks before returning**, even if a task or host operation
fails. Tasks may run in any order or concurrently, including on the caller. Neither the context nor the task
function may be retained for later execution. Returning with outstanding workers violates the API's memory
safety contract; the library cannot detect or repair that violation.

A pool shared by documents can receive simultaneous run callbacks. The host's data and callbacks must support
this. Do not re-enter a document or render core, throw a C++ exception, or longjmp through Ruin from callbacks.
If the document update itself runs on the engine pool, the scheduler must let nested tasks finish while that
update waits; otherwise select serial execution inside that document to avoid exhausting the pool with waiting
parents.

Task statuses report invalid/duplicate indices and caught worker panics. They do not set the worker's
`ruin_last_error`; errors are remembered by the batch. A host failure, missing task, invalid/duplicate index
or worker panic makes the outer document call report `RUIN_ERROR_PANIC` after the host callback returns.
That document is poisoned and subsequent operations report `RUIN_ERROR_STATE`; free and recreate it.
No Rust worker panic unwinds through the C scheduler. The release callback must not unwind or re-enter Ruin.

[The complete C99 example](../examples/c/jobs.c) uses joined native workers on Windows or POSIX, changes
8,192 text elements across five frames, compares the rendered pixels with serial execution, and checks pool
ownership through reload and replacement. It creates threads for clarity; an engine should use its existing
workers. CI compiles and runs it as C99 and C23 and checks C++11 inclusion.
