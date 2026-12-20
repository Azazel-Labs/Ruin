/* A custom C effect: typed CSS inputs, antialiased shapes and explicit host-data ownership. */
#include "ruin.h"
#include <assert.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

typedef struct EffectData { unsigned *released; } EffectData;

static float reach(const RuinEffectValue *inputs, size_t count, void *data) {
    (void)count; (void)data;
    return fmaxf(inputs[0].number, 0.0f) + 4.0f;
}

static RuinStatus paint(RuinFx *fx, const RuinEffectFrame *frame, void *data) {
    RuinFxPoint center;
    RuinFxPaint fill = {0, 0, 0, 0, 0, false, false};
    (void)data;
    center.x = frame->rect.x + frame->rect.width * 0.5f + (float)sin(frame->time) * 12.0f;
    center.y = frame->rect.y + frame->rect.height * 0.5f;
    fill.color = frame->inputs[1].color;
    fill.glow_radius = 3.0f;
    fill.glow_strength = 0.2f;
    return ruin_fx_disc(fx, center, fmaxf(frame->inputs[0].number, 0.0f), fill);
}

static void release(void *data) {
    EffectData *owned = (EffectData *)data;
    ++*owned->released;
    free(owned);
}

static uint64_t image_hash(RuinDocument *doc) {
    RuinImage image = {0, 0, NULL, 0};
    uint64_t hash = UINT64_C(14695981039346656037);
    size_t i;
    assert(ruin_document_render_cpu(doc, &image) == RUIN_OK);
    for (i = 0; i < image.len; ++i) hash = (hash ^ image.pixels[i]) * UINT64_C(1099511628211);
    ruin_image_free(&image);
    return hash;
}

int main(void) {
    const char *html = "<body style='margin:0;background:#101020'><div id='dot' "
        "style='width:100px;height:80px;effect:pulse;--pulse-radius:9px;--pulse-color:gold'></div></body>";
    RuinDocument *doc = ruin_document_from_html(html, RUIN_NUL);
    RuinCore *core = ruin_core_new(1024);
    RuinEffectParam params[] = {
        { {"radius", RUIN_NUL}, RUIN_EFFECT_LENGTH, {5.0f, 0} },
        { {"color", RUIN_NUL}, RUIN_EFFECT_COLOR, {0, UINT32_C(0xffffffff)} }
    };
    RuinStr name = {"pulse", RUIN_NUL};
    unsigned released = 0;
    EffectData *data = (EffectData *)malloc(sizeof(*data));
    uint64_t first, animated;
    assert(doc && core && data);
    data->released = &released;
    assert(ruin_document_register_effect(doc, name, params, 2, reach, paint, release, data) == RUIN_OK);
    assert(ruin_document_update(doc, 200, 160, 2.0f) != RUIN_DAMAGE_ERROR);
    assert(ruin_core_update(core, doc) == RUIN_OK);
    first = image_hash(doc);
    assert(ruin_document_set_time(doc, 1.0) == RUIN_OK);
    assert(ruin_document_update(doc, 200, 160, 2.0f) != RUIN_DAMAGE_ERROR);
    assert(ruin_core_update(core, doc) == RUIN_OK);
    animated = image_hash(doc);
    assert(first != animated);
    {
        RuinNode dot = ruin_document_element(doc, "dot", RUIN_NUL);
        RuinStr radius = {"radius", RUIN_NUL};
        RuinEffectValue value = {17.0f, 0};
        assert(ruin_document_set_effect_input(doc, dot, name, radius, RUIN_EFFECT_LENGTH, value) == RUIN_OK);
        assert(ruin_document_update(doc, 200, 160, 2.0f) != RUIN_DAMAGE_ERROR);
        assert(image_hash(doc) != animated);
        assert(ruin_document_clear_effect_input(doc, dot, name, radius) == RUIN_OK);
        assert(ruin_document_update(doc, 200, 160, 2.0f) != RUIN_DAMAGE_ERROR);
        assert(image_hash(doc) == animated);
    }
    assert(ruin_document_unregister_effect(doc, "pulse", RUIN_NUL));
    assert(ruin_document_update(doc, 200, 160, 2.0f) != RUIN_DAMAGE_ERROR);
    assert(image_hash(doc) != animated);
    ruin_document_free(doc);
    ruin_core_free(core);
    assert(released == 1);
    puts("Custom C effect: CSS and typed inputs, animation, CPU rendering and final release passed.");
    return 0;
}
