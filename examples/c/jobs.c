/* C99 scheduler bridge: join native worker threads, then compare against serial Ruin output.
   An engine should dispatch these tasks onto its existing pool rather than create threads per batch. */
#include "ruin.h"
/* The checks below do the work too, so they stay in a release build. */
#undef NDEBUG
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
typedef CRITICAL_SECTION Mutex;
static void lock_init(Mutex *m) { InitializeCriticalSection(m); }
static void lock(Mutex *m) { EnterCriticalSection(m); }
static void unlock(Mutex *m) { LeaveCriticalSection(m); }
static void lock_free(Mutex *m) { DeleteCriticalSection(m); }
#else
#include <pthread.h>
typedef pthread_mutex_t Mutex;
static void lock_init(Mutex *m) { if (pthread_mutex_init(m, NULL)) abort(); }
static void lock(Mutex *m) { if (pthread_mutex_lock(m)) abort(); }
static void unlock(Mutex *m) { if (pthread_mutex_unlock(m)) abort(); }
static void lock_free(Mutex *m) { if (pthread_mutex_destroy(m)) abort(); }
#endif

typedef struct Host { Mutex mutex; size_t batches, tasks; bool released; } Host;
typedef struct Work {
    RuinJobTask task;
    void *context;
    size_t index;
    RuinStatus status;
#ifdef _WIN32
    HANDLE thread;
#else
    pthread_t thread;
#endif
    bool started;
} Work;
#ifdef _WIN32
static DWORD WINAPI worker(void *arg) {
#else
static void *worker(void *arg) {
#endif
    Work *work = (Work *)arg;
    work->status = work->task(work->context, work->index);
    return 0;
}
static RuinStatus dispatch(void *data, size_t count, RuinJobTask task, void *context) {
    Host *host = (Host *)data;
    Work *work = (Work *)calloc(count, sizeof(*work));
    RuinStatus status = RUIN_OK;
    size_t i;
    if (count && !work) return RUIN_ERROR_STATE;
    lock(&host->mutex); ++host->batches; unlock(&host->mutex);
    for (i = 0; i < count; ++i) {
        work[i].task = task; work[i].context = context; work[i].index = count - 1 - i;
#ifdef _WIN32
        work[i].thread = CreateThread(NULL, 0, worker, &work[i], 0, NULL);
        work[i].started = work[i].thread != NULL;
#else
        work[i].started = pthread_create(&work[i].thread, NULL, worker, &work[i]) == 0;
#endif
        /* Resource exhaustion can use the caller; every index must still run exactly once. */
        if (!work[i].started) worker(&work[i]);
    }
    for (i = 0; i < count; ++i) {
        if (work[i].started) {
#ifdef _WIN32
            if (WaitForSingleObject(work[i].thread, INFINITE) != WAIT_OBJECT_0) abort();
            CloseHandle(work[i].thread);
#else
            if (pthread_join(work[i].thread, NULL)) abort();
#endif
        }
        if (work[i].status != RUIN_OK) status = work[i].status;
    }
    lock(&host->mutex); host->tasks += count; unlock(&host->mutex);
    free(work);
    return status; /* Never return while any task can still access context. */
}
static void release_host(void *data) {
    Host *host = (Host *)data;
    lock(&host->mutex); host->released = true; unlock(&host->mutex);
}
/* A scheduler that does nothing. Ruin panics over it, on purpose here: see main. */
static RuinStatus refuse(void *data, size_t count, RuinJobTask task, void *context) {
    (void)data; (void)count; (void)task; (void)context;
    return RUIN_ERROR_STATE;
}
static void collect(RuinDocument *doc, RuinNode *nodes, size_t count) {
    RuinNode grid = ruin_document_element(doc, "grid", RUIN_NUL);
    RuinNode node = ruin_document_first_child(doc, grid);
    size_t i;
    for (i = 0; i < count; ++i) {
        assert(node != RUIN_NO_NODE); nodes[i] = node;
        node = ruin_document_next_sibling(doc, node);
    }
    assert(node == RUIN_NO_NODE);
}
int main(void) {
    const size_t count = 8192, capacity = count * 32 + 512;
    const char *head = "<style>#grid {display:grid;grid-template-columns:repeat(8,1fr)} span {text-align:right}</style><main id='grid'>";
    char *html = (char *)malloc(capacity);
    RuinNode *nodes = (RuinNode *)malloc(count * sizeof(*nodes));
    RuinNode *reference = (RuinNode *)malloc(count * sizeof(*reference));
    Host host;
    RuinJobs *jobs, *serial;
    RuinDocument *doc, *expected, *reload;
    size_t used, i;
    int round;
    memset(&host, 0, sizeof(host)); lock_init(&host.mutex);
    assert(html && nodes && reference);
    used = (size_t)snprintf(html, capacity, "%s", head);
    for (i = 0; i < count; ++i) used += (size_t)snprintf(html + used, capacity - used, "<span>%zu.00</span>", i);
    assert(used + 8 < capacity); memcpy(html + used, "</main>", sizeof("</main>"));
    doc = ruin_document_from_html(html, RUIN_NUL);
    expected = ruin_document_from_html(html, RUIN_NUL);
    assert(doc && expected);
    jobs = ruin_jobs_new(4, dispatch, release_host, &host); serial = ruin_jobs_serial();
    assert(jobs && serial && ruin_jobs_threads(jobs) == 4);
    assert(ruin_document_set_jobs(doc, jobs) == RUIN_OK);
    assert(ruin_document_set_jobs(expected, serial) == RUIN_OK);
    ruin_jobs_free(jobs); ruin_jobs_free(serial); /* Documents retain their pools. */
    collect(doc, nodes, count); collect(expected, reference, count);
    for (round = 0; round < 5; ++round) {
        RuinImage a, b;
        if (round) for (i = 0; i < count; ++i) {
            char value[32]; snprintf(value, sizeof(value), "%zu.%d", i, round);
            assert(ruin_document_set_text(doc, nodes[i], value, RUIN_NUL) == RUIN_OK);
            assert(ruin_document_set_text(expected, reference[i], value, RUIN_NUL) == RUIN_OK);
        }
        assert(ruin_document_update(doc, 800, 600, 1) != RUIN_DAMAGE_ERROR);
        assert(ruin_document_update(expected, 800, 600, 1) != RUIN_DAMAGE_ERROR);
        assert(ruin_document_render_cpu(doc, &a) == RUIN_OK);
        assert(ruin_document_render_cpu(expected, &b) == RUIN_OK);
        assert(a.width == b.width && a.height == b.height && a.len == b.len);
        assert(memcmp(a.pixels, b.pixels, a.len) == 0);
        ruin_image_free(&a); ruin_image_free(&b);
    }
    assert(host.batches > 0 && host.tasks >= 4 && !host.released);
    reload = ruin_document_from_html(html, RUIN_NUL); assert(reload);
    assert(ruin_document_keep_state_from(reload, doc) == RUIN_OK);
    ruin_document_free(doc); assert(!host.released);
    assert(ruin_document_jobs_threads(reload) == 4);
    assert(ruin_document_set_jobs(reload, NULL) == RUIN_OK); assert(host.released);
    /* A panic in Ruin fails the call it happened in and that document, not the program: this is how a new platform shows
       that unwinding works there. The message it prints is meant to be. */
    fputs("One panic follows, on purpose:\n", stderr);
    jobs = ruin_jobs_new(4, refuse, NULL, NULL);
    assert(jobs && ruin_document_set_jobs(expected, jobs) == RUIN_OK);
    ruin_jobs_free(jobs);
    for (i = 0; i < count; ++i) assert(ruin_document_set_text(expected, reference[i], "7.7", RUIN_NUL) == RUIN_OK);
    assert(ruin_document_update(expected, 800, 600, 1) == RUIN_DAMAGE_ERROR);
    assert(strstr(ruin_last_error().ptr, "Ruin panicked") != NULL);
    assert(ruin_document_update(expected, 800, 600, 1) == RUIN_DAMAGE_ERROR);
    ruin_document_free(expected);
    assert(ruin_document_update(reload, 800, 600, 1) != RUIN_DAMAGE_ERROR); /* The other one goes on. */
    ruin_document_free(reload);
    lock_free(&host.mutex); free(html); free(nodes); free(reference);
    puts("C job scheduler: joined workers, serial pixel parity, shared lifetime and a caught panic PASS");
    return 0;
}
