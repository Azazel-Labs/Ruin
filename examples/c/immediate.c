/* Markup and ImGui-style widgets, together through the C ABI. Also compiled as C++ in CI. */
#include "ruin.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef struct App {
    RuinNode button;
    RuinNode input;
    unsigned clicks;
    bool enabled;
    float volume;
    double exposure;
    RuinString *name;
    RuinString *notes;
    RuinUiResponse multiline;
} App;

static RuinStr text(const char *value) {
    RuinStr s = { value, RUIN_NUL };
    return s;
}

static void controls(RuinUi *ui, void *data) {
    App *app = (App *)data;
    // The widget inspector shows this line as where the button was built.
    RUIN_UI_SITE(ui);
    RuinUiResponse r = ruin_ui_button(ui, text("Press###press"));
    app->button = r.node;
    if (r.clicked) ++app->clicks;
    ruin_ui_checkbox(ui, text("Enabled"), &app->enabled);
    ruin_ui_slider(ui, text("Volume"), &app->volume, 0.0f, 1.0f);
    RuinSpinSpec spin = ruin_ui_spin_defaults();
    spin.step = 0.25;
    spin.min = 0.0;
    spin.max = 10.0;
    spin.decimals = 2;
    ruin_ui_spin(ui, text("Exposure"), &app->exposure, spin);
    app->input = ruin_ui_input_text(ui, text("Name"), app->name).node;
    app->multiline = ruin_ui_input_text_multiline(ui, text("Notes"), app->notes);
}

static void frame(RuinUi *ui, void *data) {
    ruin_ui_panel(ui, text("Immediate controls"), controls, data);
}

static RuinNode find_input(RuinDocument *doc, RuinNode node) {
    RuinStr tag = ruin_document_tag(doc, node);
    if (tag.len == 5 && memcmp(tag.ptr, "input", 5) == 0) return node;
    for (RuinNode child = ruin_document_first_child(doc, node); child;
         child = ruin_document_next_sibling(doc, child)) {
        RuinNode found = find_input(doc, child);
        if (found) return found;
    }
    return RUIN_NO_NODE;
}

int main(void) {
    RuinDocument *doc = ruin_document_from_html(
        "<body><p id=\"markup\">Retained markup</p><input id=\"retained-field\" value=\"before\">"
        "<div id=\"tools\"></div></body>", RUIN_NUL);
    assert(doc);
    RuinNode retained = ruin_document_element(doc, "markup", RUIN_NUL);
    RuinNode root = ruin_document_element(doc, "tools", RUIN_NUL);
    RuinIm *im = ruin_im_new(doc, root);
    RuinCore *core = ruin_core_new(8192);
    App app = { 0, 0, 0, true, 0.5f, 1.0, NULL, NULL, { 0, false, false, false, false, false } };
    app.name = ruin_string_new("hello", RUIN_NUL);
    app.notes = ruin_string_new("first\nsecond", RUIN_NUL);
    assert(im && core && app.name && app.notes);
    assert(ruin_document_set_theme(doc, "editor", RUIN_NUL) == RUIN_OK);
    assert(ruin_im_frame(im, doc, frame, &app) == RUIN_OK);
    assert(ruin_document_update(doc, 600, 500, 1.0f) != RUIN_DAMAGE_ERROR);
    assert(ruin_core_update(core, doc) == RUIN_OK);
    RuinNode original_button = app.button;
    assert(ruin_im_frame(im, doc, frame, &app) == RUIN_OK);
    assert(app.button == original_button);
    assert(ruin_document_update(doc, 600, 500, 1.0f) == RUIN_DAMAGE_NONE);

    RuinRect rect;
    assert(ruin_document_element_rect(doc, app.button, &rect) == RUIN_OK);
    float x = rect.x + rect.width * 0.5f, y = rect.y + rect.height * 0.5f;
    ruin_document_pointer_down(doc, x, y, RUIN_BUTTON_PRIMARY);
    ruin_document_pointer_up(doc, x, y, RUIN_BUTTON_PRIMARY);
    assert(ruin_im_frame(im, doc, frame, &app) == RUIN_OK);
    assert(app.clicks == 1);
    ruin_document_update(doc, 600, 500, 1.0f);

    RuinNode field = find_input(doc, app.input);
    assert(field);
    assert(ruin_document_focus(doc, 1, field));
    ruin_document_text(doc, "!", RUIN_NUL);
    assert(ruin_im_frame(im, doc, frame, &app) == RUIN_OK);
    RuinStr name = ruin_string_get(app.name);
    assert(name.len == 6 && memcmp(name.ptr, "hello!", 6) == 0);
    assert(app.clicks == 1);
    RuinNode area = ruin_document_first_child(doc, app.multiline.node);
    RuinStr tag = ruin_document_tag(doc, area);
    assert(tag.len == 8 && memcmp(tag.ptr, "textarea", 8) == 0);
    assert(ruin_document_focus(doc, 1, area));
    ruin_document_key(doc, "Enter", RUIN_NUL, "Enter", RUIN_NUL, true, false, 0);
    ruin_document_text(doc, "third", RUIN_NUL);
    assert(ruin_im_frame(im, doc, frame, &app) == RUIN_OK);
    assert(app.multiline.changed && !app.multiline.submitted);
    RuinStr notes = ruin_string_get(app.notes);
    assert(notes.len == 18 && memcmp(notes.ptr, "first\nsecond\nthird", 18) == 0);
    assert(ruin_string_set(app.notes, "host\nreplacement", RUIN_NUL) == RUIN_OK);
    assert(ruin_im_frame(im, doc, frame, &app) == RUIN_OK);
    assert(!app.multiline.changed);
    notes = ruin_document_value(doc, area);
    assert(notes.len == 16 && memcmp(notes.ptr, "host\nreplacement", 16) == 0);
    assert(ruin_document_element(doc, "markup", RUIN_NUL) == retained);
    RuinNode retained_field = ruin_document_element(doc, "retained-field", RUIN_NUL);
    assert(ruin_document_set_value(doc, retained_field, "after", RUIN_NUL));
    assert(ruin_document_set_text(doc, retained, "Updated markup", RUIN_NUL) == RUIN_OK);
    assert(ruin_document_update(doc, 600, 500, 1.0f) != RUIN_DAMAGE_ERROR);
    assert(ruin_core_update(core, doc) == RUIN_OK);
    RuinImage image;
    assert(ruin_document_render_cpu(doc, &image) == RUIN_OK);
    assert(image.width == 600 && image.height == 500);
    ruin_image_free(&image);
    assert(ruin_im_problems(im).len == 0);
    ruin_string_free(app.name);
    ruin_string_free(app.notes);
    ruin_im_free(im);
    ruin_core_free(core);
    ruin_document_free(doc);
    puts("Markup and immediate-mode C API: passed");
    return 0;
}
