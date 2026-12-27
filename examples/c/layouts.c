/* Custom layouts from C: Ruin's radial layout, and an arc of cards laid out by a C callback. */
#include "ruin.h"
#include <assert.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>

typedef struct ArcData { unsigned *released; } ArcData;

/* Lays the items out side by side along an arc: each `--arc-gap` after the last, dipping `--arc-dip` pixels
   lower toward the ends, the way a hand of cards fans. */
static RuinStatus arc(RuinLayoutItems *items, const RuinLayoutRoom *room, RuinExtent *out, void *data) {
    RuinEffectValue gap, dip;
    size_t i, count = ruin_layout_items_count(items);
    float x = 0.0f, height = 0.0f, width;
    RuinStatus status;
    (void)data;
    if ((status = ruin_layout_items_input(items, 0, &gap)) != RUIN_OK) return status;
    if ((status = ruin_layout_items_input(items, 1, &dip)) != RUIN_OK) return status;
    for (i = 0; i < count; ++i) {
        RuinExtent size;
        float middle = count > 1 ? (float)i / (float)(count - 1) * 2.0f - 1.0f : 0.0f;
        float y = dip.number * middle * middle;
        if ((status = ruin_layout_items_measure(items, i, NAN, &size)) != RUIN_OK) return status;
        if ((status = ruin_layout_items_place(items, i, x, y, NAN)) != RUIN_OK) return status;
        x += size.width + gap.number;
        height = fmaxf(height, y + size.height);
    }
    width = count > 0 ? x - gap.number : 0.0f;
    out->width = isnan(room->width) ? width : room->width;
    out->height = isnan(room->height) ? height : room->height;
    return RUIN_OK;
}

static void release(void *data) {
    ArcData *owned = (ArcData *)data;
    ++*owned->released;
    free(owned);
}

static RuinRect rect(RuinDocument *doc, const char *id) {
    RuinRect r = {0, 0, 0, 0};
    assert(ruin_document_element_rect(doc, ruin_document_element(doc, ruin_str(id)), &r) == RUIN_OK);
    return r;
}

int main(void) {
    const char *html = "<body style='margin:0'>"
        "<div id='wheel' style='display:-ruin-layout(radial);--radial-radius:60px;width:160px;height:160px'>"
        "<p id='n' style='margin:0;width:20px;height:20px'></p><p style='margin:0;width:20px;height:20px'></p>"
        "<p id='s' style='margin:0;width:20px;height:20px'></p><p style='margin:0;width:20px;height:20px'></p></div>"
        "<div id='hand' style='display:-ruin-layout(arc);--arc-gap:4px;--arc-dip:12px;width:fit-content'>"
        "<p id='first' style='margin:0;width:30px;height:40px'></p><p id='mid' style='margin:0;width:30px;height:40px'></p>"
        "<p id='last' style='margin:0;width:30px;height:40px'></p></div></body>";
    RuinDocument *doc = ruin_document_from_html(ruin_str(html));
    RuinEffectParam params[] = {
        { {"gap", RUIN_NUL}, RUIN_EFFECT_LENGTH, {0.0f, 0} },
        { {"dip", RUIN_NUL}, RUIN_EFFECT_LENGTH, {0.0f, 0} }
    };
    RuinStr name = RUIN_STR("arc");
    unsigned released = 0;
    ArcData *data = (ArcData *)malloc(sizeof(*data));
    RuinRect wheel, n, s, hand, first, mid, last;
    assert(doc && data);
    data->released = &released;
    assert(ruin_document_define_radial_layout(doc, RUIN_STR("radial")) == RUIN_OK);
    assert(ruin_document_define_layout(doc, name, params, 2, NULL, 0, arc, release, data) == RUIN_OK);
    assert(ruin_document_update(doc, 400, 400, 1.0f) != RUIN_DAMAGE_ERROR);

    /* Four items around the wheel: the first at the top, the third at the bottom. */
    wheel = rect(doc, "wheel");
    n = rect(doc, "n");
    s = rect(doc, "s");
    assert(fabsf(n.x - wheel.x - 70.0f) < 0.01f && fabsf(n.y - wheel.y - 10.0f) < 0.01f);
    assert(fabsf(s.y - wheel.y - 130.0f) < 0.01f);

    /* The hand: three cards 4px apart, the ends 12px lower than the middle, and the box around them. */
    hand = rect(doc, "hand");
    first = rect(doc, "first");
    mid = rect(doc, "mid");
    last = rect(doc, "last");
    assert(mid.x - hand.x == 34.0f && mid.y == hand.y);
    assert(first.y - hand.y == 12.0f && last.y - hand.y == 12.0f);
    assert(hand.width == 98.0f && hand.height == 52.0f);

    ruin_document_free(doc);
    assert(released == 1);
    printf("custom layouts placed %s\n", "every item");
    return 0;
}
