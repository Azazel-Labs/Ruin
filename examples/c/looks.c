/* Controls the engine draws: a lever, a button and a gauge that are meshes in a world, and elements of a page. */
#include "ruin.h"
#include <assert.h>
#include <math.h>
#include <stdio.h>
#include <string.h>

/* What the engine keeps of each control: where its mesh is, and how it's drawn now. */
typedef struct Mesh { RuinNode node; const char *look; float value; float lit; unsigned state; int there; } Mesh;

static Mesh meshes[3] = { {0, "brass-lever", 0, 0, 0, 0}, {0, "big-button", 0, 0, 0, 0}, {0, "spine", 0, 0, 0, 0} };

/* Brings the meshes up to date with the page. Returns how many changed. */
static int draw(RuinDocument *doc) {
    RuinControl c;
    int changed = 0;
    assert(ruin_document_update(doc, 800, 600, 2.0f) != RUIN_DAMAGE_ERROR);
    while (ruin_document_take_look_change(doc, &c)) {
        size_t i;
        ++changed;
        for (i = 0; i < 3; ++i) {
            Mesh *m = &meshes[i];
            if (c.change == RUIN_LOOK_GONE) {
                if (m->node == c.node) m->there = 0;
            } else if (strcmp(c.look.ptr, m->look) == 0) {
                m->node = c.node;
                m->value = c.value;
                m->state = c.state;
                m->there = c.visible;
            }
        }
    }
    if (meshes[0].node) (void)ruin_document_custom_number(doc, meshes[0].node, "--lit", RUIN_NUL, &meshes[0].lit);
    return changed;
}

int main(void) {
    const char *html = "<style>#throttle { appearance: host(brass-lever) } #throttle:hover { --lit: 1 }"
        "#throttle { --lit: 0 } #go { appearance: host(big-button) } #health { appearance: host(spine) }</style>"
        "<input id='throttle' type='range' value='0'><button id='go'>Go</button>"
        "<div id='health' role='meter' aria-label='Health' aria-valuenow='75'></div>";
    /* The lever's hinge is at (0, 0, 100), its axis along y; the knob is 40 units out and swings 90 degrees. */
    const RuinControlTrack swing = {RUIN_TRACK_ARC, 0, {0, 0, 100}, {0, 1, 0}, {0, 0, 40}, 90.0};
    const double eye[3] = {300, 0, 100};
    double knob[3], ray[3];
    RuinTrackPoint at = {0.5f, 0.5f};
    RuinRect seen = {500, 100, 80, 120};
    RuinResponse r;
    RuinDocument *doc = ruin_document_from_html(html, RUIN_NUL);
    int i;
    assert(doc);
    for (i = 0; i < 3; ++i) assert(ruin_document_claim_look(doc, meshes[i].look, RUIN_NUL, true) == RUIN_OK);
    assert(draw(doc) == 3);
    assert(meshes[0].value == 0.0f && meshes[1].value == -1.0f && meshes[2].value == 0.75f);
    assert(draw(doc) == 0); /* Nothing changed, so there's nothing to do. */

    /* The player looks at the knob half way through its swing, and pulls it there. */
    assert(ruin_control_track_point(&swing, at, knob) == RUIN_OK);
    for (i = 0; i < 3; ++i) ray[i] = knob[i] - eye[i];
    at.across = meshes[0].value;
    assert(ruin_control_track_at(&swing, eye, ray, &at) == RUIN_OK);
    assert(fabsf(at.across - 0.5f) < 0.001f);
    r = ruin_document_point_on(doc, meshes[0].node, at.across, at.down, RUIN_PHASE_DOWN, RUIN_BUTTON_PRIMARY);
    assert(r.taken && r.outcome == RUIN_OUTCOME_EDITED);
    assert(draw(doc) >= 1);
    assert(meshes[0].value == 0.5f && meshes[0].lit == 1.0f && (meshes[0].state & RUIN_CONTROL_ACTIVE));
    r = ruin_document_point_on(doc, meshes[0].node, at.across, at.down, RUIN_PHASE_UP, RUIN_BUTTON_PRIMARY);

    /* A click on the button is the page's event. */
    r = ruin_document_point_on(doc, meshes[1].node, 0.5f, 0.5f, RUIN_PHASE_DOWN, RUIN_BUTTON_PRIMARY);
    r = ruin_document_point_on(doc, meshes[1].node, 0.5f, 0.5f, RUIN_PHASE_UP, RUIN_BUTTON_PRIMARY);
    assert(r.outcome == RUIN_OUTCOME_ACTIVATED && r.node == meshes[1].node);

    /* Where the camera sees the button now, for the arrow keys and what's anchored to it. */
    assert(ruin_document_place_control(doc, meshes[1].node, &seen) == RUIN_OK);
    assert(ruin_document_place_control(doc, meshes[1].node, NULL) == RUIN_OK);

    ruin_document_free(doc);
    printf("the engine drew %d controls\n", 3);
    return 0;
}
