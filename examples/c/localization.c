/* Host-owned translations with typed arguments and reactive markup, using only C99. */
#include "sprig.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef struct Locale { bool french; unsigned calls; } Locale;
static SprigStr str(const char *s) { SprigStr v = {s, SPRIG_NUL}; return v; }
static bool equal(SprigStr s, const char *text) {
    return s.len == strlen(text) && (s.len == 0 || memcmp(s.ptr, text, s.len) == 0);
}
static SprigModelValue number(double n) {
    SprigModelValue v = {SPRIG_VALUE_NUMBER, false, n, {NULL, 0}};
    return v;
}
static bool translate(const SprigTranslation *r, SprigTranslationOutput *out, void *data) {
    Locale *locale = (Locale *)data;
    ++locale->calls;
    if (equal(r->key, "items")) {
        char buffer[128];
        assert(r->arg_count == 1 && equal(r->args[0].name, "count"));
        assert(r->args[0].value.kind == SPRIG_VALUE_NUMBER);
        double n = r->args[0].value.number;
        const char *word = locale->french ? (n == 1 ? "objet" : "objets") : (n == 1 ? "item" : "items");
        int len = snprintf(buffer, sizeof buffer, "%.0f %s", n, word);
        assert(len >= 0 && (size_t)len < sizeof buffer);
        assert(sprig_translation_write(out, buffer, (size_t)len) == SPRIG_OK);
        return true; /* buffer has already been copied */
    }
    if (equal(r->key, "input") && equal(r->attribute, "placeholder")) {
        assert(sprig_translation_write(out, locale->french ? "Choisir" : "Choose", SPRIG_NUL) == SPRIG_OK);
        return true;
    }
    if (equal(r->key, "literal")) {
        assert(sprig_translation_write(out, "{0} {{count}} <b>text</b>", SPRIG_NUL) == SPRIG_OK);
        return true;
    }
    if (equal(r->key, "empty")) return true; /* intentionally empty */
    return false; /* missing: Sprig displays the key */
}
int main(void) {
    SprigDocument *doc = sprig_document_from_html(
        "<p id='items'>{{t('items', count: count)}}</p>"
        "<input id='input' data-value='name' data-attr-placeholder=\"t_attr('input','placeholder')\">"
        "<p id='echo'>{{name}}</p><p id='literal' data-t='literal'></p>"
        "<p id='empty' data-t='empty'>old</p><p id='missing' data-t='missing'></p>", SPRIG_NUL);
    assert(doc);
    SprigModel *model = sprig_model_new(doc);
    Locale locale = {false, 0};
    SprigModelValue name = {SPRIG_VALUE_STRING, false, 0, {"Ada", 3}};
    assert(model);
    assert(sprig_model_set(model, str("count"), number(1)) == SPRIG_OK);
    assert(sprig_model_set(model, str("name"), name) == SPRIG_OK);
    assert(sprig_model_set_translator(model, translate, &locale) == SPRIG_OK);
    assert(sprig_model_bind(model, doc, 0) == SPRIG_OK);
    assert(sprig_model_problems(model).len == 0);
    SprigNode items = sprig_document_element(doc, "items", SPRIG_NUL);
    SprigNode input = sprig_document_element(doc, "input", SPRIG_NUL);
    assert(equal(sprig_document_text_content(doc, items), "1 item"));
    assert(sprig_document_update(doc, 400, 300, 1) != SPRIG_DAMAGE_ERROR);
    assert(sprig_model_set(model, str("count"), number(2)) == SPRIG_OK);
    locale.french = true;
    assert(sprig_model_locale_changed(model) == SPRIG_OK);
    assert(sprig_model_flush(model, doc) == SPRIG_OK);
    assert(equal(sprig_document_text_content(doc, items), "2 objets"));
    assert(equal(sprig_document_attr(doc, input, "placeholder", SPRIG_NUL), "Choisir"));
    assert(equal(sprig_document_text_content(doc, sprig_document_element(doc, "literal", SPRIG_NUL)), "{0} {{count}} <b>text</b>"));
    assert(equal(sprig_document_text_content(doc, sprig_document_element(doc, "empty", SPRIG_NUL)), ""));
    assert(equal(sprig_document_text_content(doc, sprig_document_element(doc, "missing", SPRIG_NUL)), "missing"));
    assert(sprig_document_update(doc, 400, 300, 1) != SPRIG_DAMAGE_ERROR);
    unsigned calls = locale.calls;
    assert(sprig_model_flush(model, doc) == SPRIG_OK && calls == locale.calls);
    assert(sprig_document_update(doc, 400, 300, 1) == SPRIG_DAMAGE_NONE);
    /* Two-way fields share the same values read by expressions and translation arguments. */
    assert(sprig_document_set_event_log(doc, true) == SPRIG_OK);
    assert(sprig_document_focus(doc, 1, input));
    sprig_document_text(doc, "!", SPRIG_NUL);
    assert(sprig_model_take_events(model, doc) == SPRIG_OK);
    assert(sprig_model_flush(model, doc) == SPRIG_OK);
    assert(sprig_model_get(model, str("name"), &name) == SPRIG_OK);
    assert(name.kind == SPRIG_VALUE_STRING && equal(name.text, "Ada!"));
    assert(equal(sprig_document_text_content(doc, sprig_document_element(doc, "echo", SPRIG_NUL)), "Ada!"));
    sprig_model_free(model);
    sprig_document_free(doc);
    puts("Reactive C markup and translation callbacks: passed");
    return 0;
}
