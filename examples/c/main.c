/*
 * Ruin from C: a page, its input, and a backend that draws it.
 *
 * This program embeds Ruin the way an engine would. It makes a document from HTML, sends it pointer, wheel and
 * text input, and runs the render core each frame. Its backend, backend.h, follows the contract in ruin.h step by
 * step, but draws on the CPU instead of a GPU: each step says what a GPU backend does in its place. Every frame is
 * checked against Ruin's own CPU renderer, so the program exits nonzero if the backend contract and the records
 * drift apart.
 *
 * Build the static library, then compile this file against it (from the repository root):
 *
 *   cargo build -p ruin-capi --release
 *
 *   Linux (gcc or clang):
 *     cc -std=c99 -O2 -Wall -Wextra examples/c/main.c -Icrates/ruin-capi/include \
 *        target/release/libruin_capi.a -lpthread -ldl -lm -o ruin-c
 *   Windows (MSVC, from a developer prompt):
 *     cl /O2 /W3 examples\c\main.c /Icrates\ruin-capi\include target\release\ruin_capi.lib ^
 *        kernel32.lib ntdll.lib userenv.lib ws2_32.lib dbghelp.lib synchronization.lib user32.lib advapi32.lib ^
 *        /Fe:ruin-c.exe
 *   Windows (clang, MSVC target):
 *     clang -std=c99 -O2 -Wall -Wextra -D_CRT_SECURE_NO_WARNINGS examples/c/main.c -Icrates/ruin-capi/include ^
 *        target/release/ruin_capi.lib -lkernel32 -lntdll -luserenv -lws2_32 -ldbghelp -lsynchronization ^
 *        -luser32 -ladvapi32 -o ruin-c.exe
 *
 * The system libraries the static library needs on each platform (macOS included) are printed by
 *   cargo rustc -p ruin-capi --release --crate-type staticlib -- --print native-static-libs
 *
 * Run it as `ruin-c` to check every frame, or `ruin-c out-dir` to also write each frame as a PPM image there.
 */

#include "backend.h"

/* The page: a panel with a button, a text field, a scrolling list, a faded note, an isolated layer, a rounded
 * clip, a tilted badge, shapes cut by clip paths (a circle, a star, and a tilted ellipse), two canvases the host draws
 * in, one rounded, frosted glass over the note and the layer, and a Lottie animation of three gray bars through a
 * tritone. It uses nothing this backend doesn't draw: no shadows, gradients, masks or other effects. */
static const char PAGE[] =
    "<!doctype html><html><head><style>"
    "body { margin: 0; background: #1d2129; color: #e8e8e8; font: 15px sans-serif; }"
    "h1 { position: absolute; left: 16px; top: 8px; margin: 0; font-size: 20px; color: #ffffff; }"
    ".panel { position: absolute; left: 0; top: 120px; width: 210px; height: 164px; background: #232833;"
    "         isolation: isolate; opacity: 0.95; }"
    ".panel div { position: absolute; left: 4px; top: 4px; width: 200px; height: 150px; background: #20252f; }"
    "#go { position: absolute; left: 16px; top: 44px; width: 120px; height: 34px; background: #2f8f5b;"
    "      color: #ffffff; border: 2px solid #9fe0bb; border-radius: 8px; font: 15px sans-serif; }"
    "#go:hover { background: #c4632f; border-color: #ffd0b0; }"
    "#status { position: absolute; left: 150px; top: 52px; }"
    "#name { position: absolute; left: 16px; top: 92px; width: 180px; height: 22px; background: #ffffff;"
    "        color: #111111; border: 1px solid #888888; font: 15px sans-serif; }"
    ".list { position: absolute; left: 16px; top: 128px; width: 180px; height: 96px; overflow: auto;"
    "        background: #262b35; border-radius: 10px; }"
    ".row { height: 24px; padding-left: 8px; border-bottom: 1px dashed #4a5262; }"
    ".note { position: absolute; left: 220px; top: 92px; width: 150px; padding: 6px; background: #3b4a6b;"
    "        opacity: 0.6; }"
    ".layer { position: absolute; left: 220px; top: 150px; width: 150px; height: 40px; isolation: isolate;"
    "         opacity: 0.8; background: #6b3b5a; }"
    ".layer span { position: absolute; left: 10px; top: 10px; }"
    ".badge { position: absolute; left: 300px; top: 14px; padding: 2px 8px; background: #d9b74a;"
    "         color: #1d2129; border-radius: 6px; transform: rotate(-8deg); }"
    ".moved { position: absolute; left: 230px; top: 205px; transform: translate(12px, 3px); color: #9fc4ff; }"
    "canvas { position: absolute; top: 236px; width: 120px; height: 36px; }"
    "#flat { left: 16px; }"
    "#round { left: 150px; border-radius: 12px; }"
    ".shape { position: absolute; top: 50px; width: 28px; height: 28px; background: #4ab3d9; }"
    "#dot { left: 262px; clip-path: circle(45%); }"
    "#star { left: 298px; background: #e0c24a;"
    "        clip-path: polygon(50% 0, 61% 35%, 98% 35%, 68% 57%, 79% 91%, 50% 70%, 21% 91%, 32% 57%, 2% 35%, 39% 35%); }"
    "#egg { left: 336px; width: 40px; background: #c46ab0; transform: rotate(20deg);"
    "       clip-path: ellipse(45% 35% at 50% 50%); }"
    "#tab { left: 262px; top: 82px; width: 60px; height: 8px; background: #9fe0bb; clip-path: inset(0 4px round 4px); }"
    ".glass { position: absolute; left: 196px; top: 118px; width: 130px; height: 44px; border-radius: 8px;"
    "         backdrop-filter: blur(3px) saturate(1.6); background: rgba(255, 255, 255, 0.15); }"
    "lottie { position: absolute; left: 290px; top: 240px; width: 90px; height: 30px; }"
    "</style></head><body>"
    "<div class=\"panel\"><div></div></div><h1>Ruin from C</h1><span class=\"badge\">new</span>"
    "<button id=\"go\">Press me</button><span id=\"status\">Not pressed</span>"
    "<input id=\"name\">"
    "<div class=\"list\" id=\"list\">"
    "<div class=\"row\">One</div><div class=\"row\">Two</div><div class=\"row\">Three</div>"
    "<div class=\"row\">Four</div><div class=\"row\">Five</div><div class=\"row\">Six</div>"
    "<div class=\"row\">Seven</div><div class=\"row\">Eight</div><div class=\"row\">Nine</div>"
    "</div>"
    "<div class=\"note\">Faded by opacity, with no layer</div>"
    "<div class=\"layer\"><span>An isolated layer</span></div>"
    "<span class=\"moved\">Moved by a transform</span>"
    "<div class=\"shape\" id=\"dot\"></div><div class=\"shape\" id=\"star\"></div>"
    "<div class=\"shape\" id=\"egg\"></div><div class=\"shape\" id=\"tab\"></div>"
    "<canvas id=\"flat\"></canvas><canvas id=\"round\"></canvas><div class=\"glass\"></div>"
    "<lottie src=\"tones.json\"></lottie>"
    "</body></html>";

/* The animation: a dark, a middle and a light gray bar, which a tritone maps to blue, red and yellow, mixing a
 * fifth of the grays back in. */
#define BAR(x, gray)                                                                                                 \
    "{\"ty\":\"gr\",\"it\":[{\"ty\":\"rc\",\"p\":{\"a\":0,\"k\":[" x ",15]},\"s\":{\"a\":0,\"k\":[28,30]},"        \
    "\"r\":{\"a\":0,\"k\":0}},{\"ty\":\"fl\",\"c\":{\"a\":0,\"k\":[" gray "," gray "," gray ",1]},"                \
    "\"o\":{\"a\":0,\"k\":100}},{\"ty\":\"tr\"}]}"
#define TONE(color) "{\"ty\":2,\"v\":{\"a\":0,\"k\":[" color "]}}"
static const char TONES[] =
    "{\"v\":\"5.7.0\",\"fr\":30,\"ip\":0,\"op\":30,\"w\":90,\"h\":30,\"layers\":[{\"ty\":4,\"ind\":1,\"ip\":0,"
    "\"op\":30,\"st\":0,\"ks\":{},\"ef\":[{\"ty\":23,\"ef\":[" TONE("1,0.9,0.3,1") "," TONE("0.85,0.2,0.3,1") ","
    TONE("0.1,0.15,0.5,1") ",{\"ty\":0,\"v\":{\"a\":0,\"k\":20}}]}],\"shapes\":["
    BAR("15", "0.15") "," BAR("45", "0.5") "," BAR("75", "0.9") "]}]}";

enum { WIDTH = 400, HEIGHT = 284 };

static const char *out_dir;
static int frame_number;

/* ---------------------------------------------------------------------------------------------------------------
 * Checking: each frame against Ruin's CPU renderer.
 */

static void write_ppm(const char *name, const Texture *t) {
    if (!out_dir) {
        return;
    }
    char path[1024];
    snprintf(path, sizeof path, "%s/%s", out_dir, name);
    FILE *f = fopen(path, "wb");
    if (!f) {
        fprintf(stderr, "can't write %s\n", path);
        exit(1);
    }
    fprintf(f, "P6\n%u %u\n255\n", t->width, t->height);
    for (size_t i = 0; i < (size_t)t->width * t->height; i++) {
        fwrite(t->rgba + i * 4, 1, 3, f);
    }
    fclose(f);
}

/* Draws a frame: the four steps of the contract, then compares it with Ruin's CPU renderer. */
static void frame(RuinDocument *doc, RuinCore *core, const char *what) {
    check_status(ruin_core_update(core, doc), "update the core");
    size_t bytes = 0;
    unsigned items = backend_frame(core, &bytes);
    check(canvases == 2, "the host draws both canvases");
    check(trimmed > 0, "a layer's background is drawn only around the panel over it");

    /* The CPU renderer shows what's under a canvas, so the canvases are compared with the host's stripes, at
     * their middles (inside the rounded one's corners), and left out of the comparison with it. */
    float boxes[2][4];
    const char *ids[2] = {"flat", "round"};
    for (int k = 0; k < 2; k++) {
        RuinNode n = ruin_document_element(doc, ids[k], RUIN_NUL);
        RuinRect r;
        check_status(ruin_document_element_rect(doc, n, &r), "find a canvas");
        boxes[k][0] = r.x;
        boxes[k][1] = r.y;
        boxes[k][2] = r.x + r.width;
        boxes[k][3] = r.y + r.height;
        RuinHostPlace mid = {0};
        mid.rect[0] = r.x;
        mid.rect[1] = r.y;
        for (long qx = (long)(r.x + r.width / 4); qx < (long)(r.x + 3 * r.width / 4); qx++) {
            long qy = (long)(r.y + r.height / 2);
            uint8_t want[4];
            host_color(&mid, qx, qy, want);
            check(memcmp(screen.rgba + ((size_t)qy * screen.width + (size_t)qx) * 4, want, 4) == 0,
                  "a canvas shows the host's drawing");
        }
    }

    RuinImage reference = {0, 0, NULL, 0};
    check_status(ruin_document_render_cpu(doc, &reference), "render on the CPU");
    check(reference.width == screen.width && reference.height == screen.height, "the frames are the same size");
    unsigned worst = 0, off = 0;
    for (size_t i = 0; i < (size_t)screen.width * screen.height; i++) {
        float px = (float)(i % screen.width) + 0.5f, py = (float)(i / screen.width) + 0.5f;
        int in_canvas = 0;
        for (int k = 0; k < 2; k++) {
            in_canvas |= px > boxes[k][0] && px < boxes[k][2] && py > boxes[k][1] && py < boxes[k][3];
        }
        if (in_canvas) {
            continue;
        }
        const uint8_t *ref = reference.pixels + i * 4;
        const uint8_t *ours = screen.rgba + i * 4;
        unsigned pixel = 0;
        for (int k = 0; k < 4; k++) {
            /* The reference is straight alpha; ours is premultiplied. */
            int want = k < 3 ? (ref[k] * ref[3] + 127) / 255 : ref[3];
            unsigned d = (unsigned)abs(want - (int)ours[k]);
            pixel = d > pixel ? d : pixel;
        }
        worst = pixel > worst ? pixel : worst;
        off += pixel > 2;
    }
    char name[64];
    snprintf(name, sizeof name, "frame%d.ppm", frame_number++);
    write_ppm(name, &screen);
    printf("%-28s %3u passes, %3u items, %6zu bytes uploaded, atlas %u, max difference %u, %u pixels past 2\n",
           what, ruin_core_pass_count(core), items, bytes, atlas_side, worst, off);
    ruin_image_free(&reference);
    if (worst > 24 || off > (unsigned)(screen.width * screen.height / 500)) {
        fprintf(stderr, "FAILED: %s differs from Ruin's CPU renderer\n", what);
        exit(1);
    }
}

/* The middle of element `id`, in target pixels. */
static RuinNode middle(RuinDocument *doc, const char *id, float *x, float *y) {
    RuinNode node = ruin_document_element(doc, id, RUIN_NUL);
    check(node != RUIN_NO_NODE, id);
    RuinRect r;
    check_status(ruin_document_element_rect(doc, node, &r), "find an element");
    *x = r.x + r.width / 2;
    *y = r.y + r.height / 2;
    return node;
}

int main(int argc, char **argv) {
    out_dir = argc > 1 ? argv[1] : NULL;
    if (ruin_abi_version() != RUIN_ABI_VERSION) {
        fprintf(stderr, "FAILED: ruin.h is ABI %u, the library %u\n", RUIN_ABI_VERSION, ruin_abi_version());
        return 1;
    }
    RuinStr version = ruin_version();
    RuinStr shader = ruin_shader_wgsl();
    printf("Ruin %.*s, C API %u; the paint shader is %zu bytes of WGSL\n", (int)version.len, version.ptr,
           ruin_abi_version(), shader.len);
    /* A GPU backend makes its pipelines here, once: the paint shader with entry points vs and fs, its vertex
     * buffers and bind groups as ruin.h's records section lists them; and the effect shader likewise. */

    /* The three calls: make a document and a core, then update both every frame. */
    RuinDocument *doc = ruin_document_from_html(PAGE, RUIN_NUL);
    check(doc != NULL, "make the document");
    check_status(ruin_document_load_animation(doc, "tones.json", 10, TONES, sizeof TONES - 1), "load the animation");
    RuinCore *core = ruin_core_new(8192);
    check(core != NULL, "make the core");
    RuinStr problems = ruin_document_diagnostics(doc);
    if (problems.len) {
        printf("diagnostics:\n%.*s\n", (int)problems.len, problems.ptr);
    }

    check(ruin_document_update(doc, WIDTH, HEIGHT, 1.0f) == RUIN_DAMAGE_FULL, "the first update is full");
    frame(doc, core, "first frame");

    /* Hovering the button recolors it: a paint, which the core patches in place. */
    float x, y;
    RuinNode go = middle(doc, "go", &x, &y);
    check(ruin_document_pointer_move(doc, x, y).taken, "the page takes a pointer over the button");
    check(ruin_document_update(doc, WIDTH, HEIGHT, 1.0f) == RUIN_DAMAGE_PAINT, "a hover is a paint");
    frame(doc, core, "hover the button");

    /* Clicking it activates it, and what that does is the host's: here, new text. */
    ruin_document_pointer_down(doc, x, y, RUIN_BUTTON_PRIMARY);
    RuinResponse up = ruin_document_pointer_up(doc, x, y, RUIN_BUTTON_PRIMARY);
    check(up.outcome == RUIN_OUTCOME_ACTIVATED && up.node == go, "a click activates the button");
    RuinNode status = ruin_document_element(doc, "status", RUIN_NUL);
    check_status(ruin_document_set_text(doc, status, "Pressed once", RUIN_NUL), "set the status");
    ruin_document_update(doc, WIDTH, HEIGHT, 1.0f);
    frame(doc, core, "click it");

    /* Typing into the text field. */
    RuinNode name = middle(doc, "name", &x, &y);
    ruin_document_pointer_down(doc, x, y, RUIN_BUTTON_PRIMARY);
    ruin_document_pointer_up(doc, x, y, RUIN_BUTTON_PRIMARY);
    ruin_document_pointer_leave(doc);
    RuinResponse typed = ruin_document_text(doc, "Hello from C", RUIN_NUL);
    check(typed.outcome == RUIN_OUTCOME_EDITED && typed.node == name, "text edits the field");
    RuinStr value = ruin_document_value(doc, name);
    check(value.len == 12 && memcmp(value.ptr, "Hello from C", 12) == 0, "the field has the text");
    ruin_document_update(doc, WIDTH, HEIGHT, 1.0f);
    frame(doc, core, "type into the field");

    /* Scrolling the list. */
    middle(doc, "list", &x, &y);
    ruin_document_pointer_move(doc, x, y);
    ruin_document_wheel(doc, 0.0f, 40.0f);
    check(ruin_document_update(doc, WIDTH, HEIGHT, 1.0f) != RUIN_DAMAGE_NONE, "a scroll redraws");
    frame(doc, core, "scroll the list");

    /* Building without markup: a row made from a template, and the event log read once a frame. */
    check_status(ruin_document_set_event_log(doc, true), "turn on the event log");
    RuinNode list = ruin_document_element(doc, "list", RUIN_NUL);
    RuinTemplate row = ruin_document_template(doc, "<p class=\"row\">Made in C</p>", RUIN_NUL);
    check(row != RUIN_NO_TEMPLATE, "make a template");
    RuinNode made = ruin_document_insert_template(doc, row, list, ruin_document_first_child(doc, list));
    check(made != RUIN_NO_NODE && ruin_document_parent(doc, made) == list, "copy it into the list");
    check_status(ruin_document_drop_template(doc, row), "drop the template");
    ruin_document_update(doc, WIDTH, HEIGHT, 1.0f);
    frame(doc, core, "insert a row");
    middle(doc, "go", &x, &y);
    ruin_document_pointer_down(doc, x, y, RUIN_BUTTON_PRIMARY);
    ruin_document_pointer_up(doc, x, y, RUIN_BUTTON_PRIMARY);
    int activated = 0;
    for (size_t i = 0; i < ruin_document_event_count(doc); i++) {
        RuinEvent e;
        check(ruin_document_event(doc, i, &e), "read an event");
        activated += e.kind == RUIN_EVENT_ACTIVATED && e.node == go;
    }
    check(activated == 1, "the log has the click");
    check_status(ruin_document_remove(doc, made), "remove the row");
    check(ruin_document_parent(doc, made) == RUIN_NO_NODE && ruin_last_status() == RUIN_ERROR_RANGE,
          "a removed node's handle names nothing");
    ruin_document_update(doc, WIDTH, HEIGHT, 1.0f);
    frame(doc, core, "remove the row");

    /* Twice the pixels: a new scale draws everything again. */
    ruin_document_update(doc, WIDTH * 2, HEIGHT * 2, 2.0f);
    frame(doc, core, "at scale 2");

    ruin_core_free(core);
    ruin_document_free(doc);
    backend_drop();
    printf("ok: every frame matches Ruin's CPU renderer\n");
    return 0;
}
