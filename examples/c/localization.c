/* Host-owned translations with typed arguments and reactive markup, using only C99. */
#include "ruin.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef struct Locale { bool french; unsigned calls; } Locale;
static RuinStr str(const char *s) { RuinStr v = {s, RUIN_NUL}; return v; }
static bool equal(RuinStr s, const char *text) {
    return s.len == strlen(text) && (s.len == 0 || memcmp(s.ptr, text, s.len) == 0);
}
static RuinModelValue number(double n) {
    RuinModelValue v = {RUIN_VALUE_NUMBER, false, n, {NULL, 0}};
    return v;
}
static bool translate(const RuinTranslation *r, RuinTranslationOutput *out, void *data) {
    Locale *locale = (Locale *)data;
    ++locale->calls;
    if (equal(r->key, "items")) {
        char buffer[128];
        assert(r->arg_count == 1 && equal(r->args[0].name, "count"));
        assert(r->args[0].value.kind == RUIN_VALUE_NUMBER);
        double n = r->args[0].value.number;
        const char *word = locale->french ? (n == 1 ? "objet" : "objets") : (n == 1 ? "item" : "items");
        int len = snprintf(buffer, sizeof buffer, "%.0f %s", n, word);
        assert(len >= 0 && (size_t)len < sizeof buffer);
        assert(ruin_translation_write(out, buffer, (size_t)len) == RUIN_OK);
        return true; /* buffer has already been copied */
    }
    if (equal(r->key, "input") && equal(r->attribute, "placeholder")) {
        assert(ruin_translation_write(out, locale->french ? "Choisir" : "Choose", RUIN_NUL) == RUIN_OK);
        return true;
    }
    if (equal(r->key, "literal")) {
        assert(ruin_translation_write(out, "{0} {{count}} <b>text</b>", RUIN_NUL) == RUIN_OK);
        return true;
    }
    if (equal(r->key, "empty")) return true; /* intentionally empty */
    return false; /* missing: Ruin displays the key */
}
int main(void) {
    RuinDocument *doc = ruin_document_from_html(
        "<p id='items'>{{t('items', count: count)}}</p>"
        "<input id='input' data-value='name' data-attr-placeholder=\"t_attr('input','placeholder')\">"
        "<p id='echo'>{{name}}</p><p id='literal' data-t='literal'></p>"
        "<p id='empty' data-t='empty'>old</p><p id='missing' data-t='missing'></p>", RUIN_NUL);
    assert(doc);
    RuinModel *model = ruin_model_new(doc);
    Locale locale = {false, 0};
    RuinModelValue name = {RUIN_VALUE_STRING, false, 0, {"Ada", 3}};
    assert(model);
    assert(ruin_model_set(model, str("count"), number(1)) == RUIN_OK);
    assert(ruin_model_set(model, str("name"), name) == RUIN_OK);
    assert(ruin_model_set_translator(model, translate, &locale) == RUIN_OK);
    assert(ruin_model_bind(model, doc, 0) == RUIN_OK);
    assert(ruin_model_problems(model).len == 0);
    RuinNode items = ruin_document_element(doc, "items", RUIN_NUL);
    RuinNode input = ruin_document_element(doc, "input", RUIN_NUL);
    assert(equal(ruin_document_text_content(doc, items), "1 item"));
    assert(ruin_document_update(doc, 400, 300, 1) != RUIN_DAMAGE_ERROR);
    assert(ruin_model_set(model, str("count"), number(2)) == RUIN_OK);
    locale.french = true;
    assert(ruin_model_locale_changed(model) == RUIN_OK);
    assert(ruin_model_flush(model, doc) == RUIN_OK);
    assert(equal(ruin_document_text_content(doc, items), "2 objets"));
    assert(equal(ruin_document_attr(doc, input, "placeholder", RUIN_NUL), "Choisir"));
    assert(equal(ruin_document_text_content(doc, ruin_document_element(doc, "literal", RUIN_NUL)), "{0} {{count}} <b>text</b>"));
    assert(equal(ruin_document_text_content(doc, ruin_document_element(doc, "empty", RUIN_NUL)), ""));
    assert(equal(ruin_document_text_content(doc, ruin_document_element(doc, "missing", RUIN_NUL)), "missing"));
    assert(ruin_document_update(doc, 400, 300, 1) != RUIN_DAMAGE_ERROR);
    unsigned calls = locale.calls;
    assert(ruin_model_flush(model, doc) == RUIN_OK && calls == locale.calls);
    assert(ruin_document_update(doc, 400, 300, 1) == RUIN_DAMAGE_NONE);
    /* Two-way fields share the same values read by expressions and translation arguments. */
    assert(ruin_document_set_event_log(doc, true) == RUIN_OK);
    assert(ruin_document_focus(doc, 1, input));
    ruin_document_text(doc, "!", RUIN_NUL);
    assert(ruin_model_take_events(model, doc) == RUIN_OK);
    assert(ruin_model_flush(model, doc) == RUIN_OK);
    assert(ruin_model_get(model, str("name"), &name) == RUIN_OK);
    assert(name.kind == RUIN_VALUE_STRING && equal(name.text, "Ada!"));
    assert(equal(ruin_document_text_content(doc, ruin_document_element(doc, "echo", RUIN_NUL)), "Ada!"));
    ruin_model_free(model);
    ruin_document_free(doc);
    puts("Reactive C markup and translation callbacks: passed");
    return 0;
}
