/* Owned packets outlive the document and cross to a render thread. C99, C23 and C++11.
   A real app uses a bounded queue and returns consumed packets to the producer for reuse. */
#include "sprig.h"
#include <assert.h>
#include <stdio.h>
#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#else
#include <pthread.h>
#endif

typedef struct Frames { SprigFrame *packets[5]; } Frames;
static void consume(SprigCore *core, SprigFrame *frame) {
    SprigPass pass;
    SprigFrameInfo info;
    size_t count, i, bytes = 0;
    const SprigBufferWrite *writes;
    assert(sprig_core_apply_frame(core, frame) == SPRIG_OK);
    assert(sprig_core_pass_count(core) > 0);
    assert(sprig_core_pass(core, 0, &pass) == SPRIG_OK && pass.item_count > 0);
    writes = sprig_core_writes(core, &count);
    for (i = 0; i < count; ++i) { assert(writes[i].data != NULL); bytes += writes[i].len; }
    assert(bytes > 0);
    assert(sprig_frame_info(frame, &info) == SPRIG_OK);
    if (info.sequence == 1) {
        (void)sprig_core_image_writes(core, &count); assert(count > 0);
        (void)sprig_core_atlas_writes(core, &count); assert(count > 0);
    }
    /* The engine copies writes/atlas writes and draws here, using the ordinary render-core API.
       All pointed-to bytes must be copied before another core mutation. */
    assert(sprig_core_clear_writes(core) == SPRIG_OK);
}
#ifdef _WIN32
static DWORD WINAPI render_thread(void *data) {
#else
static void *render_thread(void *data) {
#endif
    Frames *frames = (Frames *)data;
    SprigCore *core = sprig_core_new(1024);
    size_t i;
    assert(core);
    consume(core, frames->packets[0]);
    assert(sprig_core_apply_frame(core, frames->packets[2]) == SPRIG_ERROR_STATE);
    consume(core, frames->packets[1]);
    consume(core, frames->packets[2]);
    /* Packet 4 is full: deliberately drop packet 3 and recover without resetting the core. */
    consume(core, frames->packets[4]);
    assert(sprig_core_apply_frame(core, frames->packets[3]) == SPRIG_ERROR_STATE);
    assert(sprig_core_image_atlas_size(core) > 1);
    for (i = 0; i < 5; ++i) sprig_frame_free(frames->packets[i]);
    sprig_core_free(core);
    return 0;
}
int main(void) {
    const char *html = "<body style='margin:0'><div id='box' style='width:100px;height:40px;background:#f00'>Owned fonts</div><img src='pixels'></body>";
    const char *styles[] = {
        "width:100px;height:40px;background:#f00", "width:100px;height:40px;background:#0f0",
        "width:100px;height:40px;background:#00f", "width:100px;height:40px;background:#ff0",
        "width:100px;height:40px;background:#f0f"
    };
    const unsigned char rgba[] = {255, 128, 0, 255};
    SprigDocument *doc = sprig_document_from_html(html, SPRIG_NUL);
    SprigFrameRecorder *recorder = sprig_frame_recorder_new();
    SprigNode box;
    Frames frames;
    size_t i;
#ifdef _WIN32
    HANDLE thread;
#else
    pthread_t thread;
#endif
    assert(doc && recorder);
    box = sprig_document_element(doc, "box", SPRIG_NUL);
    assert(sprig_document_set_image_rgba(doc, "pixels", SPRIG_NUL, 1, 1, rgba) == SPRIG_OK);
    for (i = 0; i < 5; ++i) {
        SprigFrameInfo info;
        frames.packets[i] = sprig_frame_new(); assert(frames.packets[i]);
        assert(sprig_document_set_attr(doc, box, "style", SPRIG_NUL, styles[i], SPRIG_NUL) == SPRIG_OK);
        assert(sprig_document_update(doc, 320, 160, 1) != SPRIG_DAMAGE_ERROR);
        assert(sprig_document_record_frame(doc, recorder, frames.packets[i], i == 4) == SPRIG_OK);
        assert(sprig_frame_info(frames.packets[i], &info) == SPRIG_OK && info.sequence == i + 1);
        assert(info.damage == (i == 0 || i == 4 ? SPRIG_DAMAGE_FULL : SPRIG_DAMAGE_PAINT));
    }
    sprig_document_free(doc);
    sprig_frame_recorder_free(recorder);
#ifdef _WIN32
    thread = CreateThread(NULL, 0, render_thread, &frames, 0, NULL); assert(thread);
    assert(WaitForSingleObject(thread, INFINITE) == WAIT_OBJECT_0); CloseHandle(thread);
#else
    assert(pthread_create(&thread, NULL, render_thread, &frames) == 0);
    assert(pthread_join(thread, NULL) == 0);
#endif
    puts("C frame handoff: owned fonts/images, render thread, ordered deltas and full recovery PASS");
    return 0;
}
