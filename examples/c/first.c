/*
 * The first thing to run on a platform that Ruin has never been on.
 *
 * It asks for as little as Ruin can: memory, and arithmetic. The page, its style sheet, its font and its picture are in
 * the program, so there are no files to install, no window, no GPU, no threads and no installed fonts. ruin_first()
 * checks that the library is the one this was compiled for, opens the page, hands over its files, draws it on the CPU at
 * two moments of an animation, looks at the pixels, and frees everything. Once it returns 0, go on to main.c, which
 * drives a page and shows what a GPU backend does with it.
 *
 * Where a program has no main() or nowhere to print, compile this with -DRUIN_FIRST_NO_MAIN and call ruin_first() from
 * the platform's own start, then show `why` in whatever way it has.
 *
 *   cc -std=c99 examples/c/first.c -Icrates/ruin-capi/include target/release/libruin_capi.a -lpthread -ldl -lm
 */
#include "first_files.h"
#include "ruin.h"
#include <string.h>

/* What went wrong, for a caller with nothing but memory: the step, and Ruin's own words for it. */
static char first_why[512];

static void say(const char *text) {
    size_t at = strlen(first_why), len = strlen(text);
    if (len > sizeof first_why - 1 - at) {
        len = sizeof first_why - 1 - at;
    }
    memcpy(first_why + at, text, len);
    first_why[at + len] = 0;
}

#define CHECK(what, ok)                                                                                                \
    do {                                                                                                               \
        if (!(ok)) {                                                                                                   \
            say(what);                                                                                                 \
            if (ruin_last_status() != RUIN_OK) {                                                                       \
                say(": ");                                                                                             \
                say(ruin_last_error().ptr);                                                                            \
            }                                                                                                          \
            goto done;                                                                                                 \
        }                                                                                                              \
    } while (0)

static const char page[] =
    "<!doctype html><link rel='stylesheet' href='first.css'>\n"
    "<body><p>A</p><img src='first.png'><div id='box'></div>\n"
    "<img src='never.png'></body>\n";

/* 20 pixels each: the letter, the picture, and a box that takes a second to go from black to white. */
static const char css[] =
    "@font-face { font-family: First; src: url('first.ttf') }\n"
    "body { margin: 0; display: flex; background: #102030 }\n"
    "p, img, #box { width: 20px; height: 20px; margin: 0; flex: none }\n"
    "p { font: 20px/1 First; color: #ff8000 }\n"
    "#box { animation: rise 1s linear }\n"
    "@keyframes rise { from { background-color: black } to { background-color: white } }\n";

struct file {
    uint32_t kind;
    const char *name;
    const void *bytes;
    size_t len;
};

static const struct file files[] = {
    {RUIN_FILE_STYLESHEET, "first.css", css, sizeof css - 1},
    {RUIN_FILE_IMAGE, "first.png", first_picture, sizeof first_picture},
    {RUIN_FILE_FONT, "first.ttf", first_font, sizeof first_font},
};

/* Whether the pixel at x, y is red, green, blue, and opaque, give or take rounding. */
static bool is(const RuinImage *image, uint32_t x, uint32_t y, int red, int green, int blue) {
    const uint8_t *p = image->pixels + (y * (size_t)image->width + x) * 4;
    int want[4], i;
    want[0] = red, want[1] = green, want[2] = blue, want[3] = 255;
    for (i = 0; i < 4; i++) {
        if (p[i] < want[i] - 2 || p[i] > want[i] + 2) {
            return false;
        }
    }
    return true;
}

/* 0 when Ruin works here. When it doesn't, *why (which may be null) says at which step. */
int ruin_first(const char **why) {
    RuinDocument *doc = NULL;
    RuinImage image = {0, 0, NULL, 0};
    RuinStr name = {NULL, 0};
    uint32_t kind;
    bool worked = false;

    first_why[0] = 0;
    /* Before anything else: a header and a library that differ would only crash later. */
    if (ruin_abi_version() != RUIN_ABI_VERSION) {
        say("the library isn't of this ruin.h: their RUIN_ABI_VERSION differ");
        goto done;
    }

    doc = ruin_document_from_html(page, sizeof page - 1);
    CHECK("opening the page", doc != NULL);
    while ((kind = ruin_document_wanted_file(doc, &name)) != RUIN_FILE_NONE) {
        size_t i, n = sizeof files / sizeof files[0];
        for (i = 0; i < n && !(files[i].kind == kind && strcmp(files[i].name, name.ptr) == 0); i++) {
        }
        if (i < n) {
            CHECK("loading a file", ruin_document_load_file(doc, kind, name.ptr, name.len, (const uint8_t *)files[i].bytes,
                                                            files[i].len) == RUIN_OK);
        } else {
            CHECK("doing without a file",
                  ruin_document_file_failed(doc, kind, name.ptr, name.len, "the program hasn't got it", RUIN_NUL) ==
                      RUIN_OK);
        }
    }
    /* The one it hasn't got is the page's only problem. */
    name = ruin_document_diagnostics(doc);
    CHECK("asking for the page's problems", name.ptr != NULL);
    if (strstr(name.ptr, "missing-image") == NULL || strstr(name.ptr, "never.png") == NULL ||
        strstr(name.ptr, "first.") != NULL) {
        say("the page's problems should be never.png alone: ");
        say(name.ptr);
        goto done;
    }

    CHECK("setting the clock", ruin_document_set_time(doc, 0.0) == RUIN_OK);
    CHECK("the first update", ruin_document_update(doc, 80, 20, 1.0f) == RUIN_DAMAGE_FULL);
    CHECK("drawing", ruin_document_render_cpu(doc, &image) == RUIN_OK);
    CHECK("the image's size", image.width == 80 && image.height == 20 && image.len == 80 * 20 * 4);
    CHECK("the letter", is(&image, 2, 2, 0xff, 0x80, 0) && is(&image, 10, 10, 0xff, 0x80, 0) &&
                            is(&image, 17, 17, 0xff, 0x80, 0));
    CHECK("the picture", is(&image, 20, 0, 255, 0, 0) && is(&image, 39, 0, 0, 255, 0) &&
                             is(&image, 20, 19, 0, 0, 255) && is(&image, 39, 19, 255, 255, 255));
    CHECK("the box at the start", is(&image, 50, 10, 0, 0, 0));
    CHECK("the background", is(&image, 70, 10, 0x10, 0x20, 0x30));
    ruin_image_free(&image);

    CHECK("setting the clock again", ruin_document_set_time(doc, 0.5) == RUIN_OK);
    /* It may well say that nothing changed: a running animation moves with the clock alone. */
    CHECK("the second update", ruin_document_update(doc, 80, 20, 1.0f) != RUIN_DAMAGE_ERROR);
    CHECK("drawing again", ruin_document_render_cpu(doc, &image) == RUIN_OK);
    CHECK("the box halfway", is(&image, 50, 10, 128, 128, 128) && is(&image, 10, 10, 0xff, 0x80, 0));
    worked = true;

done:
    ruin_image_free(&image);
    ruin_document_free(doc);
    if (why) {
        *why = first_why;
    }
    return worked ? 0 : 1;
}

#ifndef RUIN_FIRST_NO_MAIN
#include <stdio.h>

int main(void) {
    const char *why = "";
    int failed = ruin_first(&why);
    if (failed) {
        printf("Ruin doesn't work here: %s\n", why);
    } else {
        printf("Ruin %s works here.\n", ruin_version().ptr);
    }
    return failed;
}
#endif
