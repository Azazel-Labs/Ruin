use super::*;
use crate::ffi::{RUIN_CHANGE_FAILED, RUIN_CHANGED, ruin_last_status};
use crate::{document::*, ffi::*};
use std::collections::HashSet;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};

#[derive(Default)]
struct Stats {
    batches: AtomicUsize,
    joined: AtomicUsize,
    released: AtomicUsize,
    threads: Mutex<HashSet<std::thread::ThreadId>>,
}
#[derive(Clone, Copy)]
struct Work {
    task: unsafe extern "C" fn(*mut c_void, usize) -> RuinStatus,
    data: *mut c_void,
    index: usize,
}
// SAFETY: Work carries only the active batch's shared context; every worker is joined before run returns.
unsafe impl Send for Work {}
impl Work {
    fn call(self) -> RuinStatus {
        // SAFETY: run supplies the active context, a valid index, and joins this worker before returning.
        unsafe { (self.task)(self.data, self.index) }
    }
}
unsafe extern "C" fn parallel(data: *mut c_void, count: usize, task: RuinJobTask, context: *mut c_void) -> RuinStatus {
    // SAFETY: tests register a boxed Arc kept alive until the release callback.
    let stats = unsafe { &*data.cast::<Arc<Stats>>() };
    stats.batches.fetch_add(1, Ordering::SeqCst);
    std::thread::scope(|scope| {
        for index in (0..count).rev() {
            let work = Work {
                task: task.expect("supplied task"),
                data: context,
                index,
            };
            scope.spawn(move || {
                stats.threads.lock().unwrap().insert(std::thread::current().id());
                let _ = work.call();
                stats.joined.fetch_add(1, Ordering::SeqCst);
            });
        }
    });
    RUIN_OK
}
unsafe extern "C" fn release(data: *mut c_void) {
    // SAFETY: exactly one final release of the Box transferred on successful creation.
    let stats = unsafe { Box::from_raw(data.cast::<Arc<Stats>>()) };
    stats.released.fetch_add(1, Ordering::SeqCst);
}
fn custom(stats: &Arc<Stats>) -> *mut RuinJobs {
    // SAFETY: callback/data support concurrent, joined batches; release owns the Box on success.
    unsafe {
        ruin_jobs_new(
            4,
            Some(parallel),
            Some(release),
            Box::into_raw(Box::new(stats.clone())).cast(),
        )
    }
}

#[test]
fn pool_handles_validate_share_replace_and_survive_reload() {
    let stats = Arc::new(Stats::default());
    // SAFETY: handles are live/exclusive, callback data stays alive through its last retained reference.
    unsafe {
        let data = Box::into_raw(Box::new(stats.clone())).cast();
        assert!(ruin_jobs_new(0, Some(parallel), Some(release), data).is_null());
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert!(ruin_jobs_new(4, None, Some(release), data).is_null());
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
        assert_eq!(stats.released.load(Ordering::SeqCst), 0);
        drop(Box::from_raw(data.cast::<Arc<Stats>>()));
        let pool = custom(&stats);
        assert!(!pool.is_null());
        assert_eq!(ruin_jobs_threads(pool), 4);
        let doc = ruin_document_from_html(c"<div>old</div>".as_ptr(), RUIN_NUL);
        let next = ruin_document_from_html(c"<div>new</div>".as_ptr(), RUIN_NUL);
        assert_eq!(ruin_document_set_jobs(doc, pool), RUIN_CHANGED);
        assert_eq!(ruin_document_set_jobs(std::ptr::null_mut(), pool), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
        assert_eq!(ruin_document_keep_state_from(next, doc), RUIN_OK);
        ruin_jobs_free(pool);
        ruin_document_free(doc);
        assert_eq!(stats.released.load(Ordering::SeqCst), 0);
        assert_eq!(ruin_document_jobs_threads(next), 4);
        let serial = ruin_jobs_serial();
        assert_eq!(ruin_jobs_threads(serial), 1);
        assert_eq!(ruin_document_set_jobs(next, serial), RUIN_CHANGED);
        ruin_jobs_free(serial);
        assert_eq!(stats.released.load(Ordering::SeqCst), 1);
        assert_eq!(ruin_document_jobs_threads(next), 1);
        assert_eq!(ruin_document_set_jobs(next, std::ptr::null()), RUIN_CHANGED);
        assert_eq!(ruin_document_jobs_threads(next), Pool::default().threads());
        ruin_document_free(next);
        ruin_jobs_free(std::ptr::null_mut());
        assert_eq!(ruin_jobs_threads(std::ptr::null()), 0);
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
    }
}

#[test]
fn joined_batches_allow_concurrent_callers_and_catch_worker_panics() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<RuinJobs>();
    fn send<T: Send>() {}
    send::<ruin::Document>();
    let stats = Arc::new(Stats::default());
    let handle = custom(&stats);
    // SAFETY: borrow a live handle, cloning its Arc before freeing the handle.
    let pool = unsafe { (*handle).pool.clone() };
    // SAFETY: no other access to this handle; the cloned pool retains the callback.
    unsafe { ruin_jobs_free(handle) };
    let calls: Vec<_> = (0..32).map(|_| AtomicUsize::new(0)).collect();
    std::thread::scope(|s| {
        for part in 0..2 {
            let pool = &pool;
            let calls = &calls;
            s.spawn(move || {
                pool.run(16, &|i| {
                    calls[part * 16 + i].fetch_add(1, Ordering::SeqCst);
                })
            });
        }
    });
    assert!(calls.iter().all(|v| v.load(Ordering::SeqCst) == 1));
    let before = stats.joined.load(Ordering::SeqCst);
    let result = catch_unwind(AssertUnwindSafe(|| {
        pool.run(4, &|i| {
            if i == 1 || i == 3 {
                panic!("worker {i} failed");
            }
        })
    }));
    assert!(result.is_err());
    assert_eq!(stats.joined.load(Ordering::SeqCst), before + 4);
    assert!(stats.threads.lock().unwrap().len() >= 2);
    drop(pool);
    assert_eq!(stats.released.load(Ordering::SeqCst), 1);
}

unsafe extern "C" fn malformed(data: *mut c_void, count: usize, task: RuinJobTask, context: *mut c_void) -> RuinStatus {
    // SAFETY: tests lend a live mode and only use the active context; all calls are synchronous.
    let mode = unsafe { *data.cast::<u8>() };
    let task = task.unwrap();
    if mode == 3 {
        return RUIN_ERROR_STATE;
    }
    for i in 0..count - usize::from(mode == 0) {
        // SAFETY: supplied active context; tasks finish before this callback returns.
        unsafe { task(context, i) };
    }
    if mode == 1 || mode == 2 {
        // SAFETY: active context; invalid indices are checked by the trampoline and never reach the closure.
        unsafe { task(context, if mode == 1 { 0 } else { count }) };
    }
    RUIN_OK
}
#[test]
fn broken_schedulers_are_detected_and_poison_the_outer_document() {
    for mode in 0u8..4 {
        let host = HostJobs {
            threads: 4,
            run: malformed,
            release: None,
            data: (&mode as *const u8).cast_mut().cast(),
        };
        let mut doc = RuinDocument::new(ruin::Document::new());
        let calls: Vec<_> = (0..4).map(|_| AtomicUsize::new(0)).collect();
        // SAFETY: exclusive stack document; callback mode lives through the synchronous joined batch.
        let status = unsafe {
            with_status(&mut doc, |_| {
                host.run(4, &|i| {
                    calls[i].fetch_add(1, Ordering::SeqCst);
                });
                Ok(())
            })
        };
        assert_eq!(status, RUIN_ERROR_PANIC);
        assert!(calls.iter().all(|v| v.load(Ordering::SeqCst) <= 1));
        // SAFETY: the poisoned document is still live; access must now fail.
        assert_eq!(unsafe { ruin_document_jobs_threads(&mut doc) }, 0);
        assert_eq!(ruin_last_status(), RUIN_ERROR_STATE);
    }
}

#[test]
fn real_text_batches_match_serial_and_fresh_frames_through_c_job_registration() {
    let stats = Arc::new(Stats::default());
    let pool = custom(&stats);
    let html = format!(
        "<style>main {{display:grid;grid-template-columns:repeat(8,1fr)}} span {{text-align:right}}</style><main>{}</main>",
        (0..8192).map(|i| format!("<span>{i}.00</span>")).collect::<String>()
    );
    let mut doc = RuinDocument::new(ruin::Document::from_html("parallel.html", &html));
    let mut serial = ruin::Document::from_html("serial.html", &html);
    serial.set_jobs(Pool::serial());
    // SAFETY: live exclusive document and live pool; attaching retains the pool.
    unsafe {
        assert_eq!(ruin_document_set_jobs(&mut doc, pool), RUIN_CHANGED);
        ruin_jobs_free(pool);
    }
    let nodes: Vec<_> = doc
        .doc
        .tree()
        .descendants(doc.doc.tree().root())
        .filter(|&n| matches!(doc.doc.tree().node(n).kind, ruin::dom::NodeKind::Text(_)))
        .filter(|&n| {
            doc.doc.tree().node(n).parent().is_some_and(|p| {
                doc.doc
                    .tree()
                    .element(p)
                    .is_some_and(|e| doc.doc.atoms().name(e.tag) == "span")
            })
        })
        .collect();
    let serial_nodes: Vec<_> = serial
        .tree()
        .descendants(serial.tree().root())
        .filter(|&n| matches!(serial.tree().node(n).kind, ruin::dom::NodeKind::Text(_)))
        .filter(|&n| {
            serial.tree().node(n).parent().is_some_and(|p| {
                serial
                    .tree()
                    .element(p)
                    .is_some_and(|e| serial.atoms().name(e.tag) == "span")
            })
        })
        .collect();
    let vp = ruin::Viewport {
        width: 800.0,
        height: 600.0,
        auto_height: false,
    };
    for round in 0..5 {
        if round > 0 {
            for (i, (&a, &b)) in nodes.iter().zip(&serial_nodes).enumerate() {
                let text = format!("{}.{}", i, round);
                doc.doc.set_text(a, &text);
                serial.set_text(b, &text);
            }
        }
        // SAFETY: exclusive document; update joins all scheduler work before returning.
        let damage = unsafe { ruin_document_update(&mut doc, 800, 600, 1.0) };
        assert_ne!(damage, RUIN_DAMAGE_ERROR);
        serial.update(vp);
        let live = doc.doc.current().unwrap().display_list.clone();
        assert_eq!(live, serial.current().unwrap().display_list, "round {round}");
        assert_eq!(live, doc.doc.frame(vp).display_list, "fresh {round}");
    }
    assert!(
        stats.batches.load(Ordering::SeqCst) > 0,
        "must exercise actual worker batches, not merely configure a pool"
    );
    assert!(stats.threads.lock().unwrap().len() >= 2);
    drop(doc);
    assert_eq!(stats.released.load(Ordering::SeqCst), 1);
}
