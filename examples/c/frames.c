/* Owned packets outlive the document and cross to a render thread. C99, C23 and C++11.
   A real app uses a bounded queue and returns consumed packets to the producer for reuse. */
#include "ruin.h"
#include <assert.h>
#include <stdio.h>
#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#else
#include <pthread.h>
#endif

typedef struct Frames { RuinFrame *packets[5]; } Frames;
static void consume(RuinCore *core, RuinFrame *frame) {
    RuinPass pass;
    RuinFrameInfo info;
    size_t count, i, bytes = 0;
    const RuinBufferWrite *writes;
    assert(ruin_core_apply_frame(core, frame) == RUIN_OK);
    assert(ruin_core_pass_count(core) > 0);
    assert(ruin_core_pass(core, 0, &pass) == RUIN_OK && pass.item_count > 0);
    writes = ruin_core_writes(core, &count);
    for (i = 0; i < count; ++i) { assert(writes[i].data != NULL); bytes += writes[i].len; }
    assert(bytes > 0);
    assert(ruin_frame_info(frame, &info) == RUIN_OK);
    if (info.sequence == 1) {
        (void)ruin_core_image_writes(core, &count); assert(count > 0);
        (void)ruin_core_atlas_writes(core, &count); assert(count > 0);
    }
    /* The engine copies writes/atlas writes and draws here, using the ordinary render-core API.
       All pointed-to bytes must be copied before another core mutation. */
    assert(ruin_core_clear_writes(core) == RUIN_OK);
}
#ifdef _WIN32
static DWORD WINAPI render_thread(void *data) {
#else
static void *render_thread(void *data) {
#endif
    Frames *frames = (Frames *)data;
    RuinCore *core = ruin_core_new(1024);
    size_t i;
    assert(core);
    consume(core, frames->packets[0]);
    assert(ruin_core_apply_frame(core, frames->packets[2]) == RUIN_ERROR_STATE);
    consume(core, frames->packets[1]);
    consume(core, frames->packets[2]);
    /* Packet 4 is full: deliberately drop packet 3 and recover without resetting the core. */
    consume(core, frames->packets[4]);
    assert(ruin_core_apply_frame(core, frames->packets[3]) == RUIN_ERROR_STATE);
    assert(ruin_core_image_atlas_size(core) > 1);
    for (i = 0; i < 5; ++i) ruin_frame_free(frames->packets[i]);
    ruin_core_free(core);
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
    RuinDocument *doc = ruin_document_from_html(ruin_str(html));
    RuinFrameRecorder *recorder = ruin_frame_recorder_new();
    RuinNode box;
    Frames frames;
    size_t i;
#ifdef _WIN32
    HANDLE thread;
#else
    pthread_t thread;
#endif
    assert(doc && recorder);
    box = ruin_document_element(doc, RUIN_STR("box"));
    assert(ruin_document_set_image_rgba(doc, RUIN_STR("pixels"), 1, 1, rgba));
    for (i = 0; i < 5; ++i) {
        RuinFrameInfo info;
        frames.packets[i] = ruin_frame_new(); assert(frames.packets[i]);
        assert(ruin_document_set_attr(doc, box, RUIN_STR("style"), ruin_str(styles[i])));
        assert(ruin_document_update(doc, 320, 160, 1) != RUIN_DAMAGE_ERROR);
        assert(ruin_document_record_frame(doc, recorder, frames.packets[i], i == 4 ? RUIN_FRAME_KIND_FULL : RUIN_FRAME_KIND_CHANGES) == RUIN_OK);
        assert(ruin_frame_info(frames.packets[i], &info) == RUIN_OK && info.sequence == i + 1);
        assert(info.damage == (i == 0 || i == 4 ? RUIN_DAMAGE_FULL : RUIN_DAMAGE_PAINT));
    }
    ruin_document_free(doc);
    ruin_frame_recorder_free(recorder);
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
