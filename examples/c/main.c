/*
 * Ruin from C: a page, its input, and a backend that draws it.
 *
 * This program embeds Ruin the way an engine would. It makes a document from HTML, sends it pointer, wheel and
 * text input, and runs the render core each frame. Its backend follows the contract in ruin.h step by step, but
 * draws on the CPU instead of a GPU: each step says what a GPU backend does in its place. The fragment shading
 * below is a port of part of the paint shader (ruin_shader_wgsl), enough for this page: fills, borders, glyphs,
 * layers, clips, clip paths, fades and transforms. Every frame is checked against Ruin's own CPU renderer, so the program
 * exits nonzero if the backend contract and the records drift apart.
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

#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "ruin.h"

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

/* Stops with Ruin's last error when a call fails. */
static void fail(const char *what) {
    RuinStr e = ruin_last_error();
    fprintf(stderr, "FAILED: %s (status %u: %.*s)\n", what, ruin_last_status(), (int)e.len, e.ptr ? e.ptr : "");
    exit(1);
}

static void check(int ok, const char *what) {
    if (!ok) {
        fail(what);
    }
}

static void check_status(RuinStatus s, const char *what) {
    if (s != RUIN_OK) {
        fail(what);
    }
}

/* ---------------------------------------------------------------------------------------------------------------
 * The backend's resources. A GPU backend has the same things as GPU objects: nine buffers, an R8 atlas texture,
 * one RGBA8 texture per layer target, and its own render target.
 */

typedef struct {
    uint8_t *data;
    size_t size;
} Buffer;

/* An RGBA8 texture, premultiplied, as a non-sRGB GPU target holds it. */
typedef struct {
    uint32_t width, height;
    uint8_t *rgba;
} Texture;

static Buffer buffers[RUIN_BUFFER_COUNT];
static uint8_t *atlas;
static uint32_t atlas_side, atlas_layers;
static Texture *layers; /* layers[t - 1] is the texture of target t */
static size_t layer_count; /* allocated */
static size_t target_count; /* in use */
static Texture screen; /* target 0: the backend's own */
static unsigned canvases; /* drawn by the host, in the last frame */
static unsigned trimmed; /* instances drawn scissored to what shows of them, in the last frame */
static unsigned unsupported; /* things this backend doesn't draw, in the last frame */
static const char *skipped; /* the last of them */

static void skip(const char *what) {
    unsupported++;
    skipped = what;
}

static void *grow(void *p, size_t bytes) {
    void *q = realloc(p, bytes ? bytes : 1);
    if (!q) {
        fprintf(stderr, "out of memory\n");
        exit(1);
    }
    return q;
}

static void texture_size(Texture *t, uint32_t width, uint32_t height) {
    if (t->width != width || t->height != height || !t->rgba) {
        t->width = width;
        t->height = height;
        t->rgba = grow(t->rgba, (size_t)width * height * 4);
    }
}

/* Step 1 of the contract: make each buffer at least ruin_core_capacity bytes and the atlas
 * ruin_core_atlas_layers layers ruin_core_atlas_size texels square. A GPU backend creates a bigger buffer (usage:
 * vertex, storage or uniform, plus copy destination) and drops the old one; the core writes a grown buffer's contents whole, so nothing is
 * copied across. An atlas texture of another size starts empty: the core sends every mask again. One with more layers
 * starts with the old one's, which a GPU backend copies into it. */
static void backend_resize(RuinCore *core) {
    for (RuinBuffer b = 0; b < RUIN_BUFFER_COUNT; b++) {
        size_t need = (size_t)ruin_core_capacity(core, b);
        if (buffers[b].size < need) {
            buffers[b].data = grow(buffers[b].data, need);
            memset(buffers[b].data, 0, need);
            buffers[b].size = need;
        }
    }
    uint32_t side = ruin_core_atlas_size(core);
    uint32_t array = ruin_core_atlas_layers(core);
    if (side != atlas_side || array != atlas_layers) {
        size_t layer = (size_t)side * side, kept = side == atlas_side && array > atlas_layers ? atlas_layers : 0;
        atlas = grow(atlas, layer * array);
        memset(atlas + layer * kept, 0, layer * (array - kept));
        atlas_side = side;
        atlas_layers = array;
    }
}

/* Step 2: copy the atlas writes and the buffer writes, in order, then clear them. A GPU backend calls
 * queue.writeTexture / vkCmdCopyBufferToImage / UpdateSubresource for each mask (rows of `width` bytes), and
 * queue.writeBuffer or a staging copy for each byte range. Returns the bytes copied into buffers. */
static size_t backend_upload(RuinCore *core) {
    size_t count = 0, bytes = 0;
    const RuinAtlasWrite *masks = ruin_core_atlas_writes(core, &count);
    for (size_t i = 0; i < count; i++) {
        const RuinAtlasWrite *m = &masks[i];
        check(m->x + m->width <= atlas_side && m->y + m->height <= atlas_side && m->layer < atlas_layers,
              "an atlas write fits the atlas");
        uint8_t *layer = atlas + (size_t)m->layer * atlas_side * atlas_side;
        for (uint32_t row = 0; row < m->height; row++) {
            memcpy(layer + (size_t)(m->y + row) * atlas_side + m->x, m->pixels + (size_t)row * m->width, m->width);
        }
    }
    const RuinBufferWrite *writes = ruin_core_writes(core, &count);
    for (size_t i = 0; i < count; i++) {
        const RuinBufferWrite *w = &writes[i];
        check(w->buffer < RUIN_BUFFER_COUNT && w->offset + w->len <= buffers[w->buffer].size,
              "a buffer write fits its buffer");
        memcpy(buffers[w->buffer].data + w->offset, w->data, w->len);
        bytes += w->len;
    }
    check_status(ruin_core_clear_writes(core), "clear the writes");
    return bytes;
}

/* Step 3: a texture for each layer target. A GPU backend makes them RGBA8 unorm (not sRGB), usable as a render
 * attachment and a sampled texture, and may keep them while the sizes stay the same. */
static void backend_targets(RuinCore *core) {
    size_t count = 0;
    const RuinSize *sizes = ruin_core_targets(core, &count);
    if (count > layer_count) {
        layers = grow(layers, count * sizeof *layers);
        memset(layers + layer_count, 0, (count - layer_count) * sizeof *layers);
        layer_count = count;
    }
    for (size_t t = 0; t < count; t++) {
        texture_size(&layers[t], sizes[t].width, sizes[t].height);
    }
    target_count = count;
    RuinView view = ruin_core_view(core);
    texture_size(&screen, view.width, view.height);
}

/* ---------------------------------------------------------------------------------------------------------------
 * Reading the records: what the vertex and fragment shaders read from the buffers. Out-of-range reads give
 * zeros, as a GPU's robust buffer access does.
 */

static void fetch(RuinBuffer b, uint32_t index, size_t stride, void *out, size_t size) {
    size_t at = (size_t)index * stride;
    if (at + size <= buffers[b].size) {
        memcpy(out, buffers[b].data + at, size);
    } else {
        memset(out, 0, size);
    }
}

static RuinInstance instance_at(uint32_t i) {
    RuinInstance r;
    fetch(RUIN_BUFFER_INSTANCES, i, RUIN_INSTANCE_STRIDE, &r, sizeof r);
    return r;
}

static uint32_t color_at(uint32_t i) {
    uint32_t c;
    fetch(RUIN_BUFFER_COLORS, i, RUIN_COLOR_STRIDE, &c, sizeof c);
    return c;
}

static RuinCold cold_at(uint32_t i) {
    RuinCold r;
    fetch(RUIN_BUFFER_COLDS, i, RUIN_COLD_STRIDE, &r, sizeof r);
    return r;
}

static RuinClip clip_at(uint32_t i) {
    RuinClip r;
    fetch(RUIN_BUFFER_CLIPS, i, RUIN_CLIP_STRIDE, &r, sizeof r);
    return r;
}

static RuinXform xform_at(uint32_t i) {
    RuinXform r;
    fetch(RUIN_BUFFER_XFORMS, i, RUIN_XFORM_STRIDE, &r, sizeof r);
    return r;
}

static float clamp01(float f) {
    return f < 0.0f ? 0.0f : f > 1.0f ? 1.0f : f;
}

static RuinStop stop_at(uint32_t i) {
    RuinStop r;
    fetch(RUIN_BUFFER_STOPS, i, RUIN_STOP_STRIDE, &r, sizeof r);
    return r;
}

static uint32_t bits_of(float f) {
    uint32_t u;
    memcpy(&u, &f, sizeof u);
    return u;
}

static float float_of(uint32_t u) {
    float f;
    memcpy(&f, &u, sizeof f);
    return f;
}

/* A straight-alpha RGBA8 color, red in the low byte, premultiplied (the shader's `premul`). */
static void premul(uint32_t c, float out[4]) {
    float a = (float)(c >> 24) / 255.0f;
    out[0] = (float)(c & 0xff) / 255.0f * a;
    out[1] = (float)((c >> 8) & 0xff) / 255.0f * a;
    out[2] = (float)((c >> 16) & 0xff) / 255.0f * a;
    out[3] = a;
}

static float atlas_texel(int x, int v) {
    /* A mask's corner counts its rows through the array's layers. */
    uint32_t layer = (uint32_t)v / RUIN_ATLAS_LAYER_ROWS, y = (uint32_t)v % RUIN_ATLAS_LAYER_ROWS;
    if (x < 0 || v < 0 || (uint32_t)x >= atlas_side || y >= atlas_side || layer >= atlas_layers) {
        return 0.0f;
    }
    return (float)atlas[((size_t)layer * atlas_side + y) * atlas_side + (size_t)x] / 255.0f;
}

static void texture_load(const Texture *t, int x, int y, float out[4]) {
    if (!t || !t->rgba || x < 0 || y < 0 || (uint32_t)x >= t->width || (uint32_t)y >= t->height) {
        out[0] = out[1] = out[2] = out[3] = 0.0f;
        return;
    }
    const uint8_t *p = t->rgba + ((size_t)y * t->width + (size_t)x) * 4;
    for (int i = 0; i < 4; i++) {
        out[i] = (float)p[i] / 255.0f;
    }
}

/* ---------------------------------------------------------------------------------------------------------------
 * The paint shader's coverage math, ported from ruin_shader_wgsl: the same names, the same steps.
 */

/* Transform record x, composed with its parent's when it only moves from it (the shader's `xform`). */
static RuinXform xform(uint32_t x) {
    RuinXform f = xform_at(x);
    if (f.it[3] == 0.0f) {
        return f;
    }
    RuinXform p = xform_at(bits_of(f.it[2]));
    float dx = f.t[0], dy = f.t[1];
    RuinXform r = p;
    r.t[0] = p.m[0] * dx + p.m[2] * dy + p.t[0];
    r.t[1] = p.m[1] * dx + p.m[3] * dy + p.t[1];
    r.it[0] = p.it[0] - dx;
    r.it[1] = p.it[1] - dy;
    r.it[2] = 0.0f;
    r.it[3] = 0.0f;
    return r;
}

static void to_device(const RuinXform *f, float x, float y, float out[2]) {
    out[0] = f->m[0] * x + f->m[2] * y + f->t[0];
    out[1] = f->m[1] * x + f->m[3] * y + f->t[1];
}

/* The device point (cx, cy) in transform x's local coordinates. This page has no transform seen in perspective
 * (t[3] == 2, which the shader takes back through its projective inverse in `frame`), which this port leaves out. */
static void local(uint32_t x, float cx, float cy, float out[2]) {
    if (x == 0) {
        out[0] = cx;
        out[1] = cy;
        return;
    }
    RuinXform f = xform(x);
    if (f.t[3] == 0.0f) {
        out[0] = cx - f.t[0];
        out[1] = cy - f.t[1];
        return;
    }
    out[0] = f.im[0] * cx + f.im[2] * cy + f.it[0];
    out[1] = f.im[1] * cx + f.im[3] * cy + f.it[1];
}

/* The device pixels the local box b (x0, y0, x1, y1) may touch through transform x. */
static void device_bounds(uint32_t x, float b[4]) {
    if (x == 0) {
        return;
    }
    RuinXform f = xform(x);
    if (f.t[3] == 0.0f) {
        b[0] += f.t[0];
        b[1] += f.t[1];
        b[2] += f.t[0];
        b[3] += f.t[1];
        return;
    }
    float p[4][2];
    to_device(&f, b[0], b[1], p[0]);
    to_device(&f, b[2], b[1], p[1]);
    to_device(&f, b[0], b[3], p[2]);
    to_device(&f, b[2], b[3], p[3]);
    float lo[2] = {p[0][0], p[0][1]}, hi[2] = {p[0][0], p[0][1]};
    for (int i = 1; i < 4; i++) {
        for (int k = 0; k < 2; k++) {
            lo[k] = fminf(lo[k], p[i][k]);
            hi[k] = fmaxf(hi[k], p[i][k]);
        }
    }
    b[0] = lo[0] - 1.0f;
    b[1] = lo[1] - 1.0f;
    b[2] = hi[0] + 1.0f;
    b[3] = hi[1] + 1.0f;
}

/* A corner's radii, across and down: r's own, or, of a negative one, the two packed in it (RuinCold's radii). */
static void corner_radii(float r, float out[2]) {
    out[0] = out[1] = r;
    if (r < 0.0f) {
        uint32_t bits;
        memcpy(&bits, &r, sizeof bits);
        float unit = (float)(1u << (2 * (bits >> 14 & 3u))) / 64.0f;
        out[0] = (float)((bits >> 16 & 0x7fffu) - 128u) * unit;
        out[1] = (float)(bits & 0x3fffu) * unit;
    }
}

/* Two radii in one number, as corner_radii reads them. */
static float corner_pair(float x, float y) {
    float need = fmaxf(x / 32511.0f, y / 16383.0f) * 64.0f;
    uint32_t step = (need >= 1.0f) + (need >= 4.0f) + (need >= 16.0f);
    float unit = (float)(1u << (2 * step)) / 64.0f;
    uint32_t across = (uint32_t)fminf(fmaxf(floorf(x / unit + 0.5f), 1.0f), 32511.0f);
    uint32_t down = (uint32_t)fminf(fmaxf(floorf(y / unit + 0.5f), 1.0f), 16383.0f);
    uint32_t bits = 0x80000000u | (across + 128u) << 16 | step << 14 | down;
    float r;
    memcpy(&r, &bits, sizeof r);
    return r;
}

static float ellipse_edge(const float c[2], const float r[2], float px, float py, float n[2]);

/* `edge` of a box with a corner of two radii: the edge the point is farthest out from, or least far in from, of its
 * sides and of the ellipse of each corner whose box it's in. */
static float elliptical_edge(const float rect[4], const float radii[4], float px, float py, float n[2]) {
    float hx = rect[2] * 0.5f, hy = rect[3] * 0.5f;
    float cx = px - (rect[0] + hx), cy = py - (rect[1] + hy);
    float qx = fabsf(cx) - hx, qy = fabsf(cy) - hy;
    float d = fmaxf(qx, qy);
    n[0] = qx > qy ? (cx < 0.0f ? -1.0f : 1.0f) : 0.0f;
    n[1] = qx > qy ? 0.0f : (cy < 0.0f ? -1.0f : 1.0f);
    for (int k = 0; k < 4; k++) {
        float r[2], e[2], center[2] = {0.0f, 0.0f};
        float sx = k == 1 || k == 2 ? 1.0f : -1.0f, sy = k >= 2 ? 1.0f : -1.0f;
        corner_radii(radii[k], r);
        float ux = sx * cx - hx + r[0], uy = sy * cy - hy + r[1];
        if (r[0] > 0.0f && ux > 0.0f && uy > 0.0f) {
            float at = ellipse_edge(center, r, ux, uy, e);
            if (at > d) {
                d = at;
                n[0] = sx * e[0];
                n[1] = sy * e[1];
            }
        }
    }
    return d;
}

/* Distance from (px, py) to a rounded rectangle's edge (negative inside), and the edge's outward normal there. */
static float edge(const float rect[4], const float radii[4], float px, float py, float n[2]) {
    if (radii[0] < 0.0f || radii[1] < 0.0f || radii[2] < 0.0f || radii[3] < 0.0f) {
        return elliptical_edge(rect, radii, px, py, n);
    }
    float hx = rect[2] * 0.5f, hy = rect[3] * 0.5f;
    float qx0 = px - (rect[0] + hx), qy0 = py - (rect[1] + hy);
    float r = qx0 < 0.0f ? (qy0 < 0.0f ? radii[0] : radii[3]) : (qy0 < 0.0f ? radii[1] : radii[2]);
    r = fminf(r, fminf(hx, hy));
    float qx = fabsf(qx0) - hx + r, qy = fabsf(qy0) - hy + r;
    float sx = qx0 < 0.0f ? -1.0f : 1.0f, sy = qy0 < 0.0f ? -1.0f : 1.0f;
    if (qx > 0.0f && qy > 0.0f) {
        float l = sqrtf(qx * qx + qy * qy);
        n[0] = sx * qx / l;
        n[1] = sy * qy / l;
        return l - r;
    }
    float d = fmaxf(qx, qy) - r;
    n[0] = qx > qy ? sx : 0.0f;
    n[1] = qx > qy ? 0.0f : sy;
    return d;
}

/* How much of a pixel lies inside a straight edge d pixels from its center whose outward normal is n. */
static float edge_coverage(float d, const float n[2]) {
    float mx = fabsf(n[0]), my = fabsf(n[1]);
    float a = fmaxf(mx, my), b = fminf(mx, my);
    float flat = (a - b) * 0.5f, end = (a + b) * 0.5f;
    float t = fabsf(d);
    float near = 1.0f;
    if (t <= flat) {
        near = 0.5f + t / a;
    } else if (t < end) {
        float u = end - t;
        near = 1.0f - u * u / (2.0f * a * b);
    }
    return d <= 0.0f ? near : 1.0f - near;
}

/* How much of the pixel whose top-left corner is (px, py) a rounded rectangle covers. */
static float coverage(const float rect[4], const float radii[4], float px, float py) {
    if (radii[0] == 0.0f && radii[1] == 0.0f && radii[2] == 0.0f && radii[3] == 0.0f) {
        float w = fminf(fmaxf(fminf(px + 1.0f, rect[0] + rect[2]) - fmaxf(px, rect[0]), 0.0f), 1.0f);
        float h = fminf(fmaxf(fminf(py + 1.0f, rect[1] + rect[3]) - fmaxf(py, rect[1]), 0.0f), 1.0f);
        return w * h;
    }
    float n[2];
    float d = edge(rect, radii, px + 0.5f, py + 0.5f, n);
    return edge_coverage(d, n);
}

/* `edge_coverage` of an edge d local units from a pixel's center, where g is how fast that distance changes across
 * the device (the local normal through the inverse's transpose): d / |g| device pixels away, along g / |g|. */
static float affine_edge_coverage(float d, const float g[2]) {
    float len2 = g[0] * g[0] + g[1] * g[1];
    if (len2 <= 0.0f) {
        return 0.0f;
    }
    float k = 1.0f / sqrtf(len2);
    float n[2] = {g[0] * k, g[1] * k};
    return edge_coverage(d * k, n);
}

/* The same through transform x: the distance and normal carried into device pixels. */
static float coverage_x(const float rect[4], const float radii[4], uint32_t x, float px, float py) {
    if (x == 0) {
        return coverage(rect, radii, px, py);
    }
    RuinXform f = xform(x);
    if (f.t[3] == 0.0f) {
        return coverage(rect, radii, px - f.t[0], py - f.t[1]);
    }
    float l[2], n[2];
    local(x, px + 0.5f, py + 0.5f, l);
    float d = edge(rect, radii, l[0], l[1], n);
    float g[2] = {f.im[0] * n[0] + f.im[1] * n[1], f.im[2] * n[0] + f.im[3] * n[1]};
    return affine_edge_coverage(d, g);
}

/* Mask texel (ix, iy) of a mask at atlas corner base, size big: 0 outside it. */
static float mask_texel(const float base[2], const float size[2], float ix, float iy) {
    if (ix < 0.0f || iy < 0.0f || ix >= size[0] || iy >= size[1]) {
        return 0.0f;
    }
    return atlas_texel((int)(base[0] + ix), (int)(base[1] + iy));
}

/* A mask at local point (ux + 0.5, uy + 0.5), filtered bilinearly. */
static float bilinear(const float base[2], const float size[2], float ux, float uy) {
    float ix = floorf(ux), iy = floorf(uy), fx = ux - ix, fy = uy - iy;
    float top = mask_texel(base, size, ix, iy) * (1 - fx) + mask_texel(base, size, ix + 1, iy) * fx;
    float bottom = mask_texel(base, size, ix, iy + 1) * (1 - fx) + mask_texel(base, size, ix + 1, iy + 1) * fx;
    return top * (1 - fy) + bottom * fy;
}

/* Clip paths covered exactly by a clip program in the stops (the shader's `exact_clip`): its parts' kinds in bits 0
 * and 1 of each part's first stop's color word, the even-odd rule in bit 2, a polygon that's a cut in bit 3, the op
 * in bits 5 and 6 (union, subtract, intersect, difference), inverted in bit 7, a transform after the shape in bit
 * 8, and a polygon's point count from bit 16. */
enum {
    PART_POLYGON = 1u,
    PART_ROUNDED = 3u,
    PART_EVEN_ODD = 4u,
    PART_WHOLE = 8u,
    PART_INVERTED = 128u,
    PART_MATRIX = 256u,
};

/* The two floats stop i holds: one in its offset, the other's bits in its color. */
static void stop_pair(uint32_t i, float out[2]) {
    RuinStop s = stop_at(i);
    out[0] = s.offset;
    out[1] = float_of(s.color);
}

/* Stop i's pair through transform f, to device pixels. */
static void stop_device(const RuinXform *f, uint32_t i, float out[2]) {
    float l[2];
    stop_pair(i, l);
    to_device(f, l[0], l[1], out);
}

/* The mean of u clamped to 0..1 as u goes evenly from u0 to u1. */
static float mean_clamped(float u0, float u1) {
    float lo = fminf(u0, u1), hi = fmaxf(u0, u1);
    if (hi <= 0.0f) {
        return 0.0f;
    }
    if (lo >= 1.0f) {
        return 1.0f;
    }
    float span = hi - lo;
    if (span < 1e-6f) {
        return clamp01(0.5f * (lo + hi));
    }
    float t0 = clamp01(-lo / span), t1 = clamp01((1.0f - lo) / span);
    return (t1 - t0) * 0.5f * (fmaxf(lo, 0.0f) + fminf(hi, 1.0f)) + (1.0f - t1);
}

/* The signed area of the pixel whose top-left corner is (px, py) to the right of the edge from p0 to p1, within the
 * rows the edge spans: positive going down. */
static float edge_area(const float p0[2], const float p1[2], float px, float py) {
    if (p0[1] == p1[1]) {
        return 0.0f;
    }
    float dir = 1.0f;
    const float *a = p0, *b = p1;
    if (p0[1] > p1[1]) {
        dir = -1.0f;
        a = p1;
        b = p0;
    }
    float y0 = fmaxf(a[1], py), y1 = fminf(b[1], py + 1.0f);
    if (y1 <= y0) {
        return 0.0f;
    }
    float dx = b[0] - a[0], dy = b[1] - a[1];
    float x0 = a[0] + (y0 - a[1]) / dy * dx;
    float x1 = a[0] + (y1 - a[1]) / dy * dx;
    return dir * (y1 - y0) * mean_clamped(px + 1.0f - x0, px + 1.0f - x1);
}

/* How much of the pixel whose top-left corner is (px, py) a polygon covers, its n points from stop at in transform
 * x's coordinates: each edge's signed area to its right within the pixel, summed and taken by the fill rule. */
static float polygon_coverage(uint32_t at, uint32_t n, int even_odd, uint32_t x, float px, float py) {
    if (n == 0) {
        return 0.0f;
    }
    RuinXform f = xform(x);
    float prev[2], q[2];
    stop_device(&f, at + n - 1, prev);
    float a = 0.0f;
    for (uint32_t i = 0; i < n; i++) {
        stop_device(&f, at + i, q);
        a += edge_area(prev, q, px, py);
        prev[0] = q[0];
        prev[1] = q[1];
    }
    if (!even_odd) {
        return fminf(fabsf(a), 1.0f);
    }
    float s = fmodf(fabsf(a), 2.0f);
    return s > 1.0f ? 2.0f - s : s;
}

/* How much of the pixel whose top-left corner is (px, py) a convex polygon covers, its n points from stop at in
 * transform x's coordinates, each edge k covering it as bits 2k and 2k + 1 of edges say (0 by its center, 1 any of
 * it, 2 antialiased), the pixel taking the least of them: a cut through a plane of a 3D scene. */
static float cut_coverage(uint32_t at, uint32_t n, uint32_t edges, uint32_t x, float px, float py) {
    if (n < 3) {
        return 0.0f;
    }
    RuinXform f = xform(x);
    float o[2], a[2], b[2];
    stop_device(&f, at, o);
    stop_device(&f, at + 1, a);
    float area = 0.0f;
    for (uint32_t i = 2; i < n; i++) {
        stop_device(&f, at + i, b);
        area += (a[0] - o[0]) * (b[1] - o[1]) - (b[0] - o[0]) * (a[1] - o[1]);
        a[0] = b[0];
        a[1] = b[1];
    }
    if (area == 0.0f) {
        return 0.0f;
    }
    float turn = area > 0.0f ? 1.0f : -1.0f;
    float cx = px + 0.5f, cy = py + 0.5f;
    float v = 1.0f;
    float prev[2] = {o[0], o[1]};
    for (uint32_t i = 0; i < n; i++) {
        float q[2];
        stop_device(&f, at + (i + 1) % n, q);
        float ex = q[0] - prev[0], ey = q[1] - prev[1];
        float len = sqrtf(ex * ex + ey * ey);
        if (len > 0.0f) {
            float m[2] = {-ey * turn / len, ex * turn / len};
            float d = (cx - prev[0]) * m[0] + (cy - prev[1]) * m[1];
            uint32_t mode = (edges >> (2 * i)) & 3u;
            float e = 0.0f;
            if (mode == 0) {
                if (d > 0.0f || (d == 0.0f && (m[0] > 0.0f || (m[0] == 0.0f && m[1] > 0.0f)))) {
                    e = 1.0f;
                }
            } else if (mode == 1) {
                if (d + 0.5f * (fabsf(m[0]) + fabsf(m[1])) > 0.0f) {
                    e = 1.0f;
                }
            } else {
                e = edge_coverage(-d, m);
            }
            v = fminf(v, e);
        }
        prev[0] = q[0];
        prev[1] = q[1];
    }
    return v;
}

/* Distance from (px, py) to the edge of the ellipse centered at c with radii r (negative inside), to first order
 * (exact for a circle), and the edge's outward normal there. */
static float ellipse_edge(const float c[2], const float r[2], float px, float py, float n[2]) {
    float ux = (px - c[0]) / r[0], uy = (py - c[1]) / r[1];
    float gx = ux / r[0], gy = uy / r[1];
    float k1 = sqrtf(ux * ux + uy * uy), k2 = sqrtf(gx * gx + gy * gy);
    if (k2 <= 0.0f) {
        n[0] = 1.0f;
        n[1] = 0.0f;
        return -fminf(r[0], r[1]);
    }
    n[0] = gx / k2;
    n[1] = gy / k2;
    return k1 * (k1 - 1.0f) / k2;
}

/* How much of device pixel (px, py) an ellipse or rounded rectangle covers, its shape from stop at in transform
 * x's coordinates, or in those the transform after it takes them to. */
static float shape_coverage(uint32_t kind, uint32_t at, int matrix, uint32_t x, float px, float py) {
    float a[2], b[2];
    stop_pair(at, a);
    stop_pair(at + 1, b);
    float rect[4] = {a[0], a[1], b[0], b[1]};
    float radii[4] = {0.0f, 0.0f, 0.0f, 0.0f};
    uint32_t m = at + 2;
    if (kind == PART_ROUNDED) {
        stop_pair(at + 2, radii);
        stop_pair(at + 3, radii + 2);
        m = at + 4;
        if (!matrix) {
            return coverage_x(rect, radii, x, px, py);
        }
    }
    RuinXform f = xform(x);
    int moves = f.t[3] == 0.0f;
    float l[2];
    if (moves) {
        l[0] = px - f.t[0] + 0.5f;
        l[1] = py - f.t[1] + 0.5f;
    } else {
        local(x, px + 0.5f, py + 0.5f, l);
    }
    float s[4] = {1.0f, 0.0f, 0.0f, 1.0f};
    if (matrix) {
        float st[2];
        stop_pair(m, s);
        stop_pair(m + 1, s + 2);
        stop_pair(m + 2, st);
        float lx = s[0] * l[0] + s[2] * l[1] + st[0];
        float ly = s[1] * l[0] + s[3] * l[1] + st[1];
        l[0] = lx;
        l[1] = ly;
    }
    float e[2];
    float d = kind == PART_ROUNDED ? edge(rect, radii, l[0], l[1], e) : ellipse_edge(a, b, l[0], l[1], e);
    if (!matrix && moves) {
        return edge_coverage(d, e);
    }
    /* The normal back through the shape's transform, then the page's: each inverse's transpose. */
    float n[2] = {s[0] * e[0] + s[1] * e[1], s[2] * e[0] + s[3] * e[1]};
    float g[2] = {n[0], n[1]};
    if (!moves) {
        g[0] = f.im[0] * n[0] + f.im[1] * n[1];
        g[1] = f.im[2] * n[0] + f.im[3] * n[1];
    }
    return affine_edge_coverage(d, g);
}

/* A clip path covered exactly: the radii[1] parts of its program, from stop radii[0], each covering the pixel
 * exactly and combined with those before it in order, from 0. */
static float exact_clip(const RuinClip *k, float px, float py) {
    uint32_t at = (uint32_t)k->radii[0];
    uint32_t parts = (uint32_t)k->radii[1];
    float c = 0.0f;
    for (uint32_t i = 0; i < parts; i++) {
        RuinStop head = stop_at(at);
        uint32_t word = head.color, kind = word & 3u;
        int matrix = (word & PART_MATRIX) != 0;
        float v = 0.0f;
        uint32_t next = at + 1;
        if (kind == PART_POLYGON) {
            uint32_t count = word >> 16;
            if (word & PART_WHOLE) {
                v = cut_coverage(at + 2, count, stop_at(at + 1).color, k->xform, px, py);
                next = at + 2 + count;
            } else {
                v = polygon_coverage(at + 1, count, (word & PART_EVEN_ODD) != 0, k->xform, px, py);
                next = at + 1 + count;
            }
        } else if (kind != 0) {
            v = shape_coverage(kind, at + 1, matrix, k->xform, px, py);
            next = at + (kind == PART_ROUNDED ? 5 : 3) + (matrix ? 3 : 0);
        }
        if (word & PART_INVERTED) {
            v = 1.0f - v;
        }
        v *= head.offset;
        uint32_t op = (word >> 5) & 3u;
        if (op == 0) {
            c = fmaxf(c, v);
        } else if (op == 1) {
            c = c * (1.0f - v);
        } else if (op == 2) {
            c = fminf(c, v);
        } else {
            c = fabsf(c - v);
        }
        at = next;
    }
    return c;
}

static float clip_coverage(uint32_t clip, float px, float py) {
    float c = 1.0f;
    for (uint32_t i = clip; i != 0 && c > 0.0f;) {
        RuinClip k = clip_at(i);
        if (k.flags & RUIN_CLIP_FADES) {
            /* A fade, which doesn't clip. */
        } else if (k.radii[3] == -2.0f) {
            /* A clip path covered exactly by its program (-2). */
            c *= exact_clip(&k, px, py);
        } else if (k.radii[3] == -1.0f) {
            /* A clip path from its mask (-1). */
            /* One too big for the atlas is kept at a lower resolution, radii[2] pixels a side to a texel. */
            float l[2], sc = fmaxf(k.radii[2], 1.0f);
            float size[2] = {k.rect[2] / sc, k.rect[3] / sc};
            local(k.xform, px + 0.5f, py + 0.5f, l);
            c *= bilinear(k.radii, size, (l[0] - k.rect[0]) / sc - 0.5f, (l[1] - k.rect[1]) / sc - 0.5f);
        } else {
            c *= coverage_x(k.rect, k.radii, k.xform, px, py);
        }
        i = k.parent;
    }
    return c;
}

/* Transitions and keyframe animations: their records follow the cold records, from the pass' `tracks` on, and
 * record 0 holds the time. */

static uint32_t tracks; /* the pass' RuinGlobals::tracks */


static RuinTrack track(uint32_t k) {
    RuinTrack r;
    fetch(RUIN_BUFFER_COLDS, tracks + k * (RUIN_TRACK_STRIDE / RUIN_COLD_STRIDE), RUIN_COLD_STRIDE, &r, sizeof r);
    return r;
}

static float bezier(float a, float b, float s) {
    float r = 1.0f - s;
    return 3.0f * r * r * s * a + 3.0f * r * s * s * b + s * s * s;
}

/* How far along transition tr is at t of the way through: steps, or a curve solved by halving. */
static float ease(const RuinTrack *tr, float t0) {
    float t = clamp01(t0);
    if ((tr->head[0] & 0xff) == 1) {
        float n = (float)(tr->head[1] > 1 ? tr->head[1] : 1);
        uint32_t position = (tr->head[0] >> 8) & 3;
        float step = floorf(t * n);
        if (position == 0 || position == 3) {
            step += 1.0f;
        }
        float jumps = position == 2 ? fmaxf(n - 1.0f, 1.0f) : position == 3 ? n + 1.0f : n;
        return fminf(step, jumps) / jumps;
    }
    const float *p = tr->ease;
    if ((p[0] == p[1] && p[2] == p[3]) || t == 0.0f || t == 1.0f) {
        return t;
    }
    float lo = 0.0f, hi = 1.0f;
    for (int k = 0; k < 20; k++) {
        float mid = 0.5f * (lo + hi);
        if (bezier(p[0], p[2], mid) < t) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    return bezier(p[1], p[3], 0.5f * (lo + hi));
}

static float now(void) {
    RuinTrack clock = track(0);
    return float_of(clock.head[2]);
}

static float progress(const RuinTrack *tr) {
    float time = now(), start = float_of(tr->head[2]), duration = float_of(tr->head[3]);
    if (time < start) {
        return 0.0f;
    }
    return ease(tr, duration > 0.0f ? (time - start) / duration : 1.0f);
}

static float directed(uint32_t d, float n, float f) {
    int odd = (n - 2.0f * floorf(n * 0.5f)) == 1.0f;
    int backward = d == 2 ? odd : d == 3 ? !odd : d == 1;
    return backward ? 1.0f - f : f;
}

/* Where keyframe animation tr is through its keyframes, 0 to 1, or -1 when it has no effect. */
static float animation_progress(const RuinTrack *tr) {
    uint32_t d = (tr->head[1] >> 8) & 3, fill = (tr->head[1] >> 10) & 3;
    float elapsed = (tr->head[1] & 0x1000) ? tr->ease[1] : now() - float_of(tr->head[2]);
    if (elapsed < 0.0f) {
        return (fill & 2) ? directed(d, 0.0f, 0.0f) : -1.0f;
    }
    float duration = float_of(tr->head[3]), iterations = tr->ease[0];
    if (duration <= 0.0f || (iterations >= 0.0f && elapsed >= duration * iterations)) {
        if ((fill & 1) == 0 || iterations < 0.0f) {
            return iterations < 0.0f && (fill & 1) ? directed(d, 0.0f, 1.0f) : -1.0f;
        }
        int whole = iterations > 0.0f && iterations - floorf(iterations) == 0.0f;
        return directed(d, whole ? iterations - 1.0f : floorf(iterations),
                        whole ? 1.0f : iterations - floorf(iterations));
    }
    float it = elapsed / duration;
    return directed(d, floorf(it), it - floorf(it));
}

/* What track k draws now: from a to b, e of the way. */
typedef struct {
    uint32_t a[4], b[4];
    float e;
} Mix;

static Mix track_mix(uint32_t k) {
    RuinTrack tr = track(k);
    Mix m;
    if ((tr.head[0] & RUIN_TRACK_ANIMATION) == 0) {
        memcpy(m.a, tr.from, sizeof m.a);
        memcpy(m.b, tr.to, sizeof m.b);
        m.e = progress(&tr);
        return m;
    }
    float p = animation_progress(&tr);
    if (p < 0.0f) {
        memcpy(m.a, tr.to, sizeof m.a);
        memcpy(m.b, tr.to, sizeof m.b);
        m.e = 0.0f;
        return m;
    }
    uint32_t first = bits_of(tr.ease[2]), n = (tr.head[1] & 0xff) | (tr.head[1] >> 13) << 8, at = 0;
    for (uint32_t i = 1; i + 1 < n; i++) {
        RuinTrack stop = track(first + i);
        if (float_of(stop.head[2]) <= p) {
            at = i;
        }
    }
    RuinTrack a = track(first + at);
    RuinTrack b = track(first + (at + 1 < n - 1 ? at + 1 : n - 1));
    float span = float_of(b.head[2]) - float_of(a.head[2]);
    memcpy(m.a, a.from, sizeof m.a);
    memcpy(m.b, b.from, sizeof m.b);
    m.e = ease(&a, span > 0.0f ? (p - float_of(a.head[2])) / span : 1.0f);
    return m;
}

/* Colors a to b, e of the way, mixed premultiplied. */
static uint32_t mix_color(uint32_t a, uint32_t b, float e) {
    float pa[4], pb[4], m[4];
    premul(a, pa);
    premul(b, pb);
    for (int i = 0; i < 4; i++) {
        m[i] = clamp01(pa[i] + (pb[i] - pa[i]) * e);
    }
    if (m[3] <= 0.0f) {
        return 0;
    }
    uint32_t out = (uint32_t)(m[3] * 255.0f + 0.5f) << 24;
    for (int i = 0; i < 3; i++) {
        out |= (uint32_t)(fminf(m[i] / m[3], 1.0f) * 255.0f + 0.5f) << (8 * i);
    }
    return out;
}

/* The opacities of the fades clip c is in, multiplied, each its transition's now if it has one. */
static float fade_of(uint32_t c) {
    float a = 1.0f;
    uint32_t k = clip_at(c).alpha;
    while (k != 0 && a > 0.0f) {
        RuinClip r = clip_at(k);
        float o = r.rect[0];
        if (r.flags >> 16) {
            Mix m = track_mix(r.flags >> 16);
            float start = float_of(m.a[0]);
            o = clamp01(start + (float_of(m.b[0]) - start) * m.e);
        }
        a *= o;
        k = clip_at(r.parent).alpha;
    }
    return a;
}

/* A corner's radii shorter by x across and y down: a circle's stays one when they're the same. */
static float inset_corner(float r, float x, float y) {
    if (r >= 0.0f && fabsf(x - y) <= 1.0f / 128.0f) {
        return fmaxf(r - fmaxf(x, y), 0.0f);
    }
    float c[2];
    corner_radii(r, c);
    c[0] -= x;
    c[1] -= y;
    return c[0] > 1.0f / 64.0f && c[1] > 1.0f / 64.0f ? corner_pair(c[0], c[1]) : 0.0f;
}

static void inset_radii(const float r[4], const float s[4], float out[4]) {
    out[0] = inset_corner(r[0], s[3], s[0]);
    out[1] = inset_corner(r[1], s[1], s[0]);
    out[2] = inset_corner(r[2], s[1], s[2]);
    out[3] = inset_corner(r[3], s[3], s[2]);
}

/* A local unit is `scale` device pixels: the dot's edge is antialiased over a device pixel. */
static float dot_coverage(float along, float across, float w, float len, float scale) {
    float r = 0.5f * w;
    float steps = fmaxf(floorf((len - w) / (2.0f * w) + 0.5f), 0.0f);
    float center = 0.5f * len;
    if (steps > 0.0f) {
        float step = (len - w) / steps;
        center = r + fminf(fmaxf(floorf((along - r) / step + 0.5f), 0.0f), steps) * step;
    }
    float dx = along - center, dy = across - r;
    return fminf(fmaxf((r - sqrtf(dx * dx + dy * dy)) * scale + 0.5f, 0.0f), 1.0f);
}

/* What the vertex shader hands the fragment shader for one instance. */
typedef struct {
    float rect[4];
    RuinCold cold;
    uint32_t color, kind, clip, transform;
    float alpha;
} Varyings;

/* A BLUR's layer at q, its pixel's offset from the corner of its rectangle (aux0): transparent outside it. In its
 * texture, the rectangle's corner is at radii.xy (the shader's `blur_texel`). */
static void blur_texel(const RuinCold *c, const Texture *layer, float qx, float qy, float out[4]) {
    out[0] = out[1] = out[2] = out[3] = 0.0f;
    if (qx >= 0.0f && qy >= 0.0f && qx < c->aux0[2] && qy < c->aux0[3]) {
        texture_load(layer, (int)(qx + c->radii[0]), (int)(qy + c->radii[1]), out);
    }
}

/* A blur shrunk by f, grown back at its page pixel (qx, qy): bilinearly between the four shrunk pixels around
 * (q + 0.5) / f - 0.5 (the shader's `grown_texel`); the shrunk rectangle (aux0) is in shrunk pixels. */
static void grown_texel(const RuinCold *c, const Texture *layer, float qx, float qy, float f, float out[4]) {
    float ux = (qx + 0.5f) / f - 0.5f, uy = (qy + 0.5f) / f - 0.5f;
    float kx = floorf(ux), ky = floorf(uy), tx = ux - kx, ty = uy - ky;
    float sx = kx - c->aux0[0], sy = ky - c->aux0[1], a[4], b[4], d[4], e[4];
    blur_texel(c, layer, sx, sy, a);
    blur_texel(c, layer, sx + 1.0f, sy, b);
    blur_texel(c, layer, sx, sy + 1.0f, d);
    blur_texel(c, layer, sx + 1.0f, sy + 1.0f, e);
    for (int k = 0; k < 4; k++) {
        float top = a[k] + (b[k] - a[k]) * tx, bottom = d[k] + (e[k] - d[k]) * tx;
        out[k] = top + (bottom - top) * ty;
    }
}

/* A BLUR that shrinks its layer by f along x, or y with RUIN_BLUR_DOWN (RUIN_BLUR_SHRINK), or grows it back
 * (RUIN_BLUR_GROW), at page pixel (px, py) (the shader's `blur_resample`). Shrinking, each of the 2f layer pixels
 * around the shrunk pixel's center along the axis counts f - |d|. */
static void blur_resample(const RuinCold *c, const Texture *layer, float px, float py, float out[4]) {
    float f = c->param, t[4];
    out[0] = out[1] = out[2] = out[3] = 0.0f;
    if (c->flags & RUIN_BLUR_SHRINK) {
        int n = 2 * (int)f, down = (c->flags & RUIN_BLUR_DOWN) != 0;
        /* The first layer pixel the tent reaches, from the rectangle's corner. */
        float fx = (down ? px : (px + 0.5f) * f - f) - c->aux0[0];
        float fy = (down ? (py + 0.5f) * f - f : py) - c->aux0[1];
        for (int i = 0; i < n; i++) {
            float w = f - fabsf((float)i + 0.5f - f);
            blur_texel(c, layer, fx + (down ? 0.0f : (float)i), fy + (down ? (float)i : 0.0f), t);
            for (int k = 0; k < 4; k++) {
                out[k] += w * t[k];
            }
        }
        for (int k = 0; k < 4; k++) {
            out[k] /= f * f;
        }
        return;
    }
    grown_texel(c, layer, px, py, f, out);
}

/* How much a blur of sigma runs shrunk: 1 for not at all (the shader's `blur_level`). */
static uint32_t blur_level(float sigma) {
    if (sigma < 4.0f || sigma > 512.0f / 3.0f) return 1;
    return sigma >= 32.0f ? 8 : sigma >= 14.0f ? 4 : 2;
}

/* The param a gated blur (RUIN_BLUR_GATED) draws with, from its sigma, or -1 while its sigma's level isn't its
 * chain's (the shader's `gated_blur`). */
static float gated_blur(const RuinCold *c) {
    float sigma = c->param;
    uint32_t f = (c->flags >> RUIN_BLUR_LEVEL_SHIFT) & 0xff, level = blur_level(sigma);
    int open = level == f || (level < f && (c->flags & RUIN_BLUR_FLOOR)) || (level > f && (c->flags & RUIN_BLUR_CEIL));
    if (!open) return -1.0f;
    if (f == 1) return sigma;
    float ff = (float)f;
    if (c->flags & (RUIN_BLUR_SHRINK | RUIN_BLUR_GROW)) return ff;
    return sqrtf(fmaxf(sigma * sigma / (ff * ff) - 1.0f / 3.0f - 1.0f / (6.0f * ff * ff), 0.0f));
}

/* The premultiplied color of page pixel (px, py) for instance v, before its fades (the shader's `shade`). */
static void shade(const Varyings *v, const Texture *layer, float px, float py, float out[4]) {
    float src[4] = {0, 0, 0, 0}, cov = 0.0f;
    uint32_t x = v->transform;
    out[0] = out[1] = out[2] = out[3] = 0.0f;
    if (x != 0) {
        RuinXform f = xform(x);
        if (f.t[2] <= 0.0f) {
            return; /* a transform that flattens everything */
        }
    }
    float lc[2];
    local(x, px + 0.5f, py + 0.5f, lc);
    const RuinCold *c = &v->cold;
    switch (v->kind) {
    case RUIN_KIND_FILL:
        cov = coverage_x(v->rect, c->radii, x, px, py);
        premul(v->color, src);
        break;
    case RUIN_KIND_BORDER: {
        const float *w = c->aux0, *r = v->rect;
        float inner[4] = {r[0] + w[3], r[1] + w[0], fmaxf(r[2] - w[1] - w[3], 0.0f), fmaxf(r[3] - w[2] - w[0], 0.0f)};
        float iradii[4];
        inset_radii(c->radii, w, iradii);
        cov = coverage_x(r, c->radii, x, px, py) - coverage_x(inner, iradii, x, px, py);
        /* The side whose edge is nearest, in that side's widths: corners split on the diagonal. */
        float d[4] = {(lc[1] - r[1]) / w[0], (r[0] + r[2] - lc[0]) / w[1], (r[1] + r[3] - lc[1]) / w[2],
                      (lc[0] - r[0]) / w[3]};
        uint32_t side = 0;
        for (uint32_t i = 1; i < 4; i++) {
            if (w[i] > 0.0f && (w[side] <= 0.0f || d[i] < d[side])) {
                side = i;
            }
        }
        if ((c->flags >> side) & RUIN_BORDER_DASHED) {
            float dw = fmaxf(w[side], 1.0f), dash = 3.0f * dw;
            float t = side % 2 == 0 ? lc[0] - r[0] : lc[1] - r[1];
            float corner = side % 2 == 0 ? w[3] : w[0];
            float m = (t - corner) - floorf((t - corner) / (2.0f * dash)) * (2.0f * dash);
            if (t > corner && m >= dash) {
                cov = 0.0f;
            }
        }
        if ((c->flags >> side) & RUIN_BORDER_DOTTED) {
            float along = lc[0] - r[0], across = lc[1] - r[1], len = r[2];
            if (side == 1) {
                along = lc[1] - r[1];
                across = r[0] + r[2] - lc[0];
                len = r[3];
            } else if (side == 2) {
                across = r[1] + r[3] - lc[1];
            } else if (side == 3) {
                along = lc[1] - r[1];
                across = lc[0] - r[0];
                len = r[3];
            }
            cov = fminf(cov, dot_coverage(along, across, w[side], len, x == 0 ? 1.0f : xform(x).t[2]));
        }
        premul((c->flags & RUIN_BORDER_ONE_COLOR) ? v->color : c->aux1[side], src);
        break;
    }
    case RUIN_KIND_GLYPH:
        if (x == 0) {
            cov = atlas_texel((int)(c->aux0[0] + (px - v->rect[0])), (int)(c->aux0[1] + (py - v->rect[1])));
        } else {
            cov = bilinear(c->aux0, v->rect + 2, lc[0] - v->rect[0] - 0.5f, lc[1] - v->rect[1] - 0.5f);
        }
        if (c->flags != 0) {
            skip("a path gradient (the shader's path_paint)");
        }
        premul(v->color, src);
        break;
    case RUIN_KIND_LAYER:
        /* The layer's top-left corner is at rect.xy on the page, and at radii.xy in its texture. */
        if (c->flags & RUIN_LAYER_GROW) {
            /* A blur still shrunk by aux1[0], grown back at the page pixel this one shows of it unmoved. */
            grown_texel(c, layer, px - v->rect[0] + float_of(c->aux1[1]), py - v->rect[1] + float_of(c->aux1[2]),
                        (float)c->aux1[0], src);
        } else {
            texture_load(layer, (int)(px - v->rect[0] + c->radii[0]), (int)(py - v->rect[1] + c->radii[1]), src);
        }
        cov = c->param;
        if (c->flags & RUIN_LAYER_MATRIX) {
            /* A filter's color matrix: its rows in the matrix record's radii, aux0, aux1 and its last four words
             * (f32 bits), clamped to a premultiplied color. */
            RuinCold m = cold_at(c->stops);
            float a4[4] = {m.param, float_of(m.stops), float_of(m.tracks), float_of(m.flags)};
            float b4[4] = {float_of(m.aux1[0]), float_of(m.aux1[1]), float_of(m.aux1[2]), float_of(m.aux1[3])};
            const float *rows[4] = {m.radii, m.aux0, b4, a4};
            float t[4];
            for (int r = 0; r < 4; r++) {
                t[r] = rows[r][0] * src[0] + rows[r][1] * src[1] + rows[r][2] * src[2] + rows[r][3] * src[3];
            }
            float alpha = clamp01(t[3]);
            for (int r = 0; r < 3; r++) {
                src[r] = t[r] < 0.0f ? 0.0f : t[r] > alpha ? alpha : t[r];
            }
            src[3] = alpha;
        }
        if (c->flags & RUIN_LAYER_TRITONE) {
            /* A tritone, in the record after the matrix's: the straight color's luminance picks a tone between
             * the dark color (radii) and the midtone (aux0), or the midtone and the bright color (aux1, f32 bits),
             * which keeps the alpha and is mixed radii[3] of the way back to the color. */
            RuinCold t = cold_at(c->stops + ((c->flags & RUIN_LAYER_MATRIX) ? 1u : 0u));
            float a = src[3];
            if (a <= 0.0f) {
                src[0] = src[1] = src[2] = src[3] = 0.0f;
            } else {
                float l = clamp01((0.2126f * src[0] + 0.7152f * src[1] + 0.0722f * src[2]) / a);
                float bright[3] = {float_of(t.aux1[0]), float_of(t.aux1[1]), float_of(t.aux1[2])};
                const float *from = l < 0.5f ? t.radii : t.aux0, *to = l < 0.5f ? t.aux0 : bright;
                float k = l < 0.5f ? 2.0f * l : 2.0f * l - 1.0f;
                for (int r = 0; r < 3; r++) {
                    float tone = (from[r] + (to[r] - from[r]) * k) * a;
                    float mixed = tone + (src[r] - tone) * t.radii[3];
                    src[r] = mixed < 0.0f ? 0.0f : mixed > a ? a : mixed;
                }
            }
        }
        break;
    case RUIN_KIND_BLUR: {
        if (c->flags & (RUIN_BLUR_SHRINK | RUIN_BLUR_GROW)) {
            blur_resample(c, layer, px, py, src);
            cov = 1.0f;
            break;
        }
        /* One pass of a Gaussian blur: the layer, whose page rectangle is aux0 and whose corner is at radii.xy
         * in its texture, summed along x (or y) as far as its reach each way, over the sum of the weights. */
        float sigma = c->param;
        int reach = (int)ceilf(3.0f * sigma);
        reach = reach > 512 ? 512 : reach;
        int down = (c->flags & RUIN_BLUR_DOWN) != 0;
        float total = 0.0f;
        for (int i = -reach; i <= reach; i++) {
            float w = expf(-(float)(i * i) / (2.0f * sigma * sigma));
            total += w;
            float qx = px + 0.5f + (down ? 0.0f : (float)i) - c->aux0[0];
            float qy = py + 0.5f + (down ? (float)i : 0.0f) - c->aux0[1];
            if (qx >= 0.0f && qy >= 0.0f && qx < c->aux0[2] && qy < c->aux0[3]) {
                float t[4];
                texture_load(layer, (int)(qx + c->radii[0]), (int)(qy + c->radii[1]), t);
                for (int k = 0; k < 4; k++) {
                    src[k] += w * t[k];
                }
            }
        }
        for (int k = 0; k < 4; k++) {
            src[k] /= total;
        }
        cov = 1.0f;
        break;
    }
    case RUIN_KIND_HOST:
        /* A canvas the host drew into a texture of its own, whose top-left corner is page pixel aux0.xy, shown
         * inside its rounded corners. */
        texture_load(layer, (int)(px - c->aux0[0]), (int)(py - c->aux0[1]), src);
        cov = coverage(v->rect, c->radii, px, py);
        break;
    default:
        /* Gradients, shadows, masked composites, paths covered from their edges and host canvases: the rest of
         * the shader. */
        skip("a gradient, shadow, masked composite, path or host canvas");
        return;
    }
    cov = fmaxf(cov, 0.0f) * clip_coverage(v->clip, px, py);
    for (int i = 0; i < 4; i++) {
        out[i] = src[i] * cov;
    }
}

static uint8_t unorm(float f) {
    f = f < 0.0f ? 0.0f : f > 1.0f ? 1.0f : f;
    return (uint8_t)(f * 255.0f + 0.5f);
}

/* One instance, as the vertex shader places it and the fragment shader colors it, blended with premultiplied
 * alpha (one, one minus source alpha) into `dst`, inside `scissor` (x0, y0, x1, y1 in target pixels). */
static void draw_instance(Texture *dst, const RuinGlobals *g, const uint32_t scissor[4], uint32_t index,
                          const Texture *layer) {
    RuinInstance inst = instance_at(index);
    Varyings v;
    memcpy(v.rect, inst.rect, sizeof v.rect);
    v.kind = inst.kind & RUIN_KIND_MASK;
    uint32_t follows = inst.kind >> RUIN_KIND_TRACK_SHIFT;
    if (v.kind == RUIN_KIND_BARE_GLYPH) {
        memset(&v.cold, 0, sizeof v.cold);
        v.kind = RUIN_KIND_GLYPH;
        v.cold.aux0[0] = (float)(inst.more & 0xffff);
        v.cold.aux0[1] = (float)(inst.more >> 16);
    } else {
        v.cold = cold_at(inst.more);
    }
    v.color = color_at(index);
    v.clip = inst.clip;
    v.transform = inst.transform;
    /* A transition sets what it changes, from the time: a layer's opacity, a border's colors, or the color of
     * anything else. */
    if (follows != 0) {
        Mix m = track_mix(follows);
        if (v.kind == RUIN_KIND_LAYER) {
            float a = float_of(m.a[0]);
            v.cold.param = clamp01(a + (float_of(m.b[0]) - a) * m.e);
        } else if (v.kind == RUIN_KIND_BORDER) {
            for (int i = 0; i < 4; i++) {
                v.cold.aux1[i] = mix_color(m.a[i], m.b[i], m.e);
            }
            v.cold.flags &= ~RUIN_BORDER_ONE_COLOR;
        } else {
            v.color = mix_color(m.a[0], m.b[0], m.e);
        }
    }

    /* A pass of an animated blur's chain draws only while its sigma's level is the chain's. */
    if (v.kind == RUIN_KIND_BLUR && (v.cold.flags & RUIN_BLUR_GATED)) {
        v.cold.param = gated_blur(&v.cold);
        if (v.cold.param < 0.0f) {
            return;
        }
    }

    /* The vertex shader: the pixels it may touch, inside its clips, out to whole pixels. */
    float b[4] = {inst.rect[0], inst.rect[1], inst.rect[0] + inst.rect[2], inst.rect[1] + inst.rect[3]};
    device_bounds(inst.transform, b);
    RuinClip clip = clip_at(inst.clip);
    b[0] = floorf(fmaxf(b[0], clip.bounds[0]));
    b[1] = floorf(fmaxf(b[1], clip.bounds[1]));
    b[2] = ceilf(fminf(b[2], clip.bounds[2]));
    b[3] = ceilf(fminf(b[3], clip.bounds[3]));
    v.alpha = fade_of(inst.clip);
    if (v.alpha <= 0.0f || b[2] <= b[0] || b[3] <= b[1]) {
        return;
    }

    /* Rasterization: the target pixels whose centers the quad covers, page pixel origin + q at target pixel q. */
    long x0 = (long)ceilf(b[0] - g->origin[0] - 0.5f), x1 = (long)ceilf(b[2] - g->origin[0] - 0.5f);
    long y0 = (long)ceilf(b[1] - g->origin[1] - 0.5f), y1 = (long)ceilf(b[3] - g->origin[1] - 0.5f);
    if (x0 < (long)scissor[0]) x0 = (long)scissor[0];
    if (y0 < (long)scissor[1]) y0 = (long)scissor[1];
    if (x1 > (long)scissor[2]) x1 = (long)scissor[2];
    if (y1 > (long)scissor[3]) y1 = (long)scissor[3];
    for (long qy = y0; qy < y1; qy++) {
        for (long qx = x0; qx < x1; qx++) {
            float src[4];
            shade(&v, layer, (float)qx + g->origin[0], (float)qy + g->origin[1], src);
            uint8_t *d = dst->rgba + ((size_t)qy * dst->width + (size_t)qx) * 4;
            float keep = 1.0f - src[3] * v.alpha;
            for (int i = 0; i < 4; i++) {
                d[i] = unorm(src[i] * v.alpha + (float)d[i] / 255.0f * keep);
            }
        }
    }
}

/* The host's own drawing in a canvas: stripes, opaque, in the target pixels `place` lets it draw (a GPU host
 * sets its scissor to them, and its viewport to the canvas' rect). Where the canvas starts on the page, the
 * stripes start too, so they're where they were whichever target the canvas is drawn in. */
static void host_color(const RuinHostPlace *place, long qx, long qy, uint8_t out[4]) {
    long band = (long)floorf(((float)qx - place->rect[0] + (float)qy - place->rect[1]) / 8.0f);
    static const uint8_t stripes[2][4] = {{0xe0, 0x6c, 0x3a, 0xff}, {0x2a, 0x6f, 0xd6, 0xff}};
    memcpy(out, stripes[band & 1], 4);
}

static void host_draw(Texture *dst, const RuinHostPlace *place) {
    const uint32_t *s = place->scissor;
    for (uint32_t qy = s[1]; qy < s[1] + s[3] && qy < dst->height; qy++) {
        for (uint32_t qx = s[0]; qx < s[0] + s[2] && qx < dst->width; qx++) {
            host_color(place, (long)qx, (long)qy, dst->rgba + ((size_t)qy * dst->width + qx) * 4);
        }
    }
}

/* The texture a pass draws into. */
static Texture *target_texture(uint32_t target) {
    if (target == 0) {
        return &screen;
    }
    return target <= target_count ? &layers[target - 1] : NULL;
}

static unsigned draw_pass(RuinCore *core, uint32_t p, long target);

static void clear_texture(Texture *t) {
    memset(t->rgba, 0, (size_t)t->width * t->height * 4);
}

/* A RUIN_ITEM_BACKDROP: a GPU backend ends the render pass here, copies the rectangle out of the target texture
 * (copy_texture_to_texture, CopySubresourceRegion and the like: the target needs to allow copies out), draws the
 * backdrop's passes, each a render pass of its own into its own cleared texture, and begins its pass again,
 * loading. */
static unsigned draw_backdrop(RuinCore *core, uint32_t p, const RuinPassItem *item, const Texture *src) {
    RuinBackdropCopy copy;
    check_status(ruin_core_backdrop_copy(core, p, item->index, &copy), "read a backdrop's copy");
    check(copy.pass == item->pass, "a backdrop copies into its item's pass");
    RuinPass into;
    check_status(ruin_core_pass(core, copy.pass, &into), "read a backdrop's pass");
    check(into.composited == 2, "a backdrop's passes are its own to draw");
    Texture *dst = target_texture(into.target);
    if (!copy.covers) {
        clear_texture(dst);
    }
    for (uint32_t y = 0; y < copy.src[3]; y++) {
        memcpy(dst->rgba + (((size_t)copy.dst[1] + y) * dst->width + copy.dst[0]) * 4,
               src->rgba + (((size_t)copy.src[1] + y) * src->width + copy.src[0]) * 4, (size_t)copy.src[2] * 4);
    }
    unsigned drawn = 0;
    for (uint32_t q = copy.first_pass; q < copy.end_pass; q++) {
        RuinPass pass;
        check_status(ruin_core_pass(core, q, &pass), "read a backdrop's pass");
        clear_texture(target_texture(pass.target));
        drawn += draw_pass(core, q, (long)pass.target);
    }
    return drawn;
}

/* Draws pass p into target texture `target`: with its uniforms, its items in order. A GPU backend binds group 0
 * at dynamic offset globals_offset and sets the scissor; instances are a draw of four vertices per instance,
 * first..end, as a triangle strip. Returns the items drawn. */
static unsigned draw_pass(RuinCore *core, uint32_t p, long target) {
    Texture *dst = target_texture((uint32_t)target);
    unsigned drawn = 0;
    RuinPass pass;
    check_status(ruin_core_pass(core, p, &pass), "read a pass");
    /* The uniforms as the shader reads them: from the globals buffer, at the pass' dynamic offset. */
    RuinGlobals g;
    check(pass.globals_offset + sizeof g <= buffers[RUIN_BUFFER_GLOBALS].size, "the globals fit");
    memcpy(&g, buffers[RUIN_BUFFER_GLOBALS].data + pass.globals_offset, sizeof g);
    tracks = g.tracks;
    check(g.size[0] == (float)pass.frame_size[0] && g.origin[0] == pass.frame_origin[0],
          "a pass' uniforms are what ruin_core_pass says");
    uint32_t scissor[4] = {0, 0, dst->width, dst->height};
    if (target != 0) {
        scissor[0] = pass.offset[0];
        scissor[1] = pass.offset[1];
        scissor[2] = pass.offset[0] + pass.size[0];
        scissor[3] = pass.offset[1] + pass.size[1];
    }
    /* The trimmed getter: an instance that opaque ones drawn after it hide in part comes as RUIN_ITEM_TRIMMED
     * items, one for each rectangle of it that shows. A backend that draws them whole may use
     * ruin_core_pass_items instead, which has none: the frame is the same. */
    size_t count = 0;
    const RuinPassItem *items = ruin_core_pass_items_trimmed(core, p, &count);
    for (size_t i = 0; i < count; i++) {
        /* A backdrop's passes read items too, which reuses the list: keep this one's item by value. */
        RuinPassItem item = items[i];
        if (item.kind == RUIN_ITEM_INSTANCES) {
            for (uint32_t k = item.first; k < item.end; k++) {
                draw_instance(dst, &g, scissor, k, NULL);
            }
        } else if (item.kind == RUIN_ITEM_TRIMMED) {
            /* A GPU backend sets the scissor to the rectangle (within the pass' own), draws the one instance, and
             * sets the pass' scissor back. */
            size_t trims = 0;
            const RuinTrim *trim = ruin_core_pass_trims(core, p, &trims);
            check(item.index < trims && trim[item.index].instance == item.first, "a trimmed item names its rectangle");
            const RuinTrim t = trim[item.index];
            uint32_t cut[4] = {t.origin[0], t.origin[1], t.origin[0] + t.size[0], t.origin[1] + t.size[1]};
            for (int k = 0; k < 2; k++) {
                if (cut[k] < scissor[k]) cut[k] = scissor[k];
                if (cut[k + 2] > scissor[k + 2]) cut[k + 2] = scissor[k + 2];
            }
            draw_instance(dst, &g, cut, item.first, NULL);
            trimmed++;
        } else if (item.kind == RUIN_ITEM_LAYER) {
            /* A composite: bind the child pass' target texture at group 1, draw its one instance. */
            RuinPass child;
            check_status(ruin_core_pass(core, item.pass, &child), "read a layer's pass");
            if (child.composited) {
                draw_instance(dst, &g, scissor, item.first, target_texture(child.target));
            }
        } else if (item.kind == RUIN_ITEM_HOST) {
            /* A GPU backend ends the render pass here, and the host records its own (loading what's drawn), in
             * the target the place names; then the backend begins its pass again, loading. A rounded canvas is
             * drawn into a layer, which a RUIN_KIND_HOST instance composites. */
            RuinHostPlace place;
            check_status(ruin_core_host_place(core, p, item.index, &place), "place a canvas");
            check(place.target == (uint32_t)target, "a canvas is drawn in its pass' target");
            if (place.visible) {
                host_draw(dst, &place);
                canvases++;
            }
        } else if (item.kind == RUIN_ITEM_BACKDROP) {
            drawn += draw_backdrop(core, p, &item, dst);
            items = ruin_core_pass_items_trimmed(core, p, &count);
        } else {
            /* RUIN_ITEM_MASKED binds a mask's texture too; RUIN_ITEM_EFFECT switches to the effect pipeline
             * (ruin_core_effect_place); RUIN_ITEM_IMAGE binds a picture's texture (ruin_core_texture_writes) and
             * draws its instances. This page has none of them. */
            skip("a masked composite, effect or picture item");
        }
        drawn++;
    }
    return drawn;
}

/* Step 4: draw. Targets from the last to the first, then the backend's own; in each, the passes that draw into
 * it from the last to the first (but not a backdrop's, which its item draws). A GPU backend begins one render
 * pass per target here (a layer's cleared, its own loaded or cleared to a backdrop) and sets the viewport to
 * the target's size. Returns the items drawn. */
static unsigned backend_draw(RuinCore *core) {
    uint32_t passes = ruin_core_pass_count(core);
    unsigned drawn = 0;
    for (long target = (long)target_count; target >= 0; target--) {
        /* Layers start transparent. The backend's own would be loaded, to draw over an engine's frame, or cleared
         * to a backdrop of the host's; here nothing is under the page, so it starts transparent too. The page's
         * canvas color, when it has one, is pass 0's first instance. */
        clear_texture(target_texture((uint32_t)target));
        for (long p = (long)passes - 1; p >= 0; p--) {
            RuinPass pass;
            check_status(ruin_core_pass(core, (uint32_t)p, &pass), "read a pass");
            if (pass.target == (uint32_t)target && pass.composited == 1) {
                drawn += draw_pass(core, (uint32_t)p, target);
            }
        }
    }
    return drawn;
}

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
    backend_resize(core);
    size_t bytes = backend_upload(core);
    backend_targets(core);
    unsupported = 0;
    canvases = 0;
    trimmed = 0;
    unsigned items = backend_draw(core);
    if (unsupported) {
        fprintf(stderr, "FAILED: %s: %u things this backend doesn't draw, such as %s\n", what, unsupported, skipped);
        exit(1);
    }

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
    for (int b = 0; b < (int)RUIN_BUFFER_COUNT; b++) {
        free(buffers[b].data);
    }
    for (size_t t = 0; t < layer_count; t++) {
        free(layers[t].rgba);
    }
    free(layers);
    free(screen.rgba);
    free(atlas);
    printf("ok: every frame matches Ruin's CPU renderer\n");
    return 0;
}
