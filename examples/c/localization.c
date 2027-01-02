/* Host-owned translations with typed arguments and reactive markup, using only C99. */
#include "ruin.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef struct Locale { bool french; unsigned calls; } Locale;
static RuinModelValue number(double n) {
    RuinModelValue v = {RUIN_VALUE_NUMBER, false, n, {NULL, 0}};
    return v;
}
static bool translate(const RuinTranslation *r, RuinTranslationOutput *out, void *data) {
    Locale *locale = (Locale *)data;
    ++locale->calls;
    if (ruin_str_is(r->key, "items")) {
        char buffer[128];
        assert(r->arg_count == 1 && ruin_str_is(r->args[0].name, "count"));
        assert(r->args[0].value.kind == RUIN_VALUE_NUMBER);
        double n = r->args[0].value.number;
        const char *word = locale->french ? (n == 1 ? "objet" : "objets") : (n == 1 ? "item" : "items");
        int len = snprintf(buffer, sizeof buffer, "%.0f %s", n, word);
        assert(len >= 0 && (size_t)len < sizeof buffer);
        assert(ruin_translation_write(out, ruin_str(buffer)) == RUIN_OK);
        return true; /* buffer has already been copied */
    }
    if (ruin_str_is(r->key, "input") && ruin_str_is(r->attribute, "placeholder")) {
        assert(ruin_translation_write(out, ruin_str(locale->french ? "Choisir" : "Choose")) == RUIN_OK);
        return true;
    }
    if (ruin_str_is(r->key, "literal")) {
        assert(ruin_translation_write(out, RUIN_STR("{0} {{count}} <b>text</b>")) == RUIN_OK);
        return true;
    }
    if (ruin_str_is(r->key, "empty")) return true; /* intentionally empty */
    return false; /* missing: Ruin displays the page's own words, or the key where it has none */
}
int main(void) {
    RuinDocument *doc = ruin_document_from_html(
        RUIN_STR("<p id='items'>{{t('items', count: count)}}</p>"
        "<input id='input' value='{{name}}' placeholder=\"{{t_attr('input','placeholder')}}\">"
        "<p id='echo'>{{name}}</p><p id='literal'>{{t('literal')}}</p>"
        "<p id='empty'>{{t('empty')}}</p><p id='missing'>{{t('missing')}}</p>"
        "<p id='own'>{{t('own', 'Own {count}', count: count)}}</p>"));
    assert(doc);
    RuinModel *model = ruin_model_new(doc);
    Locale locale = {false, 0};
    RuinModelValue name = {RUIN_VALUE_TEXT, false, 0, {"Ada", 3}};
    assert(model);
    /* What there is to translate, for a tool that gathers it: before the page is bound. */
    size_t messages = 0;
    RuinMessage message;
    assert(ruin_model_find_messages(model, doc, 0, &messages) == RUIN_OK && messages == 6);
    assert(ruin_model_message_at(model, 5, &message));
    assert(ruin_str_is(message.key, "own") && ruin_str_is(message.source, "Own {count}") && ruin_str_is(message.args, "count"));
    assert(ruin_model_set(model, RUIN_STR("count"), number(1)));
    assert(ruin_model_set(model, RUIN_STR("name"), name));
    assert(ruin_model_set_translator(model, translate, &locale));
    assert(ruin_model_bind(model, doc, 0) == RUIN_OK);
    assert(ruin_model_problems(model).len == 0);
    RuinNode items = ruin_document_element(doc, RUIN_STR("items"));
    RuinNode input = ruin_document_element(doc, RUIN_STR("input"));
    assert(ruin_str_is(ruin_document_text_content(doc, items), "1 item"));
    assert(ruin_document_update(doc, 400, 300, 1) != RUIN_DAMAGE_ERROR);
    assert(ruin_model_set(model, RUIN_STR("count"), number(2)));
    locale.french = true;
    assert(ruin_model_locale_changed(model) == RUIN_OK);
    assert(ruin_model_flush(model, doc) == RUIN_OK);
    assert(ruin_str_is(ruin_document_text_content(doc, items), "2 objets"));
    assert(ruin_str_is(ruin_document_attr(doc, input, RUIN_STR("placeholder")), "Choisir"));
    assert(ruin_str_is(ruin_document_text_content(doc, ruin_document_element(doc, RUIN_STR("literal"))), "{0} {{count}} <b>text</b>"));
    assert(ruin_str_is(ruin_document_text_content(doc, ruin_document_element(doc, RUIN_STR("empty"))), ""));
    assert(ruin_str_is(ruin_document_text_content(doc, ruin_document_element(doc, RUIN_STR("missing"))), "missing"));
    assert(ruin_str_is(ruin_document_text_content(doc, ruin_document_element(doc, RUIN_STR("own"))), "Own 2"));
    assert(ruin_document_update(doc, 400, 300, 1) != RUIN_DAMAGE_ERROR);
    unsigned calls = locale.calls;
    assert(ruin_model_flush(model, doc) == RUIN_OK && calls == locale.calls);
    assert(ruin_document_update(doc, 400, 300, 1) == RUIN_DAMAGE_NONE);
    /* Two-way fields share the same values read by expressions and translation arguments. */
    assert(ruin_document_focus(doc, 1, input));
    ruin_document_text(doc, RUIN_STR("!"));
    assert(ruin_model_take_events(model, doc) == RUIN_OK);
    assert(ruin_model_flush(model, doc) == RUIN_OK);
    assert(ruin_model_get(model, RUIN_STR("name"), &name) == RUIN_OK);
    assert(name.kind == RUIN_VALUE_TEXT && ruin_str_is(name.text, "Ada!"));
    assert(ruin_str_is(ruin_document_text_content(doc, ruin_document_element(doc, RUIN_STR("echo"))), "Ada!"));
    ruin_model_free(model);
    ruin_document_free(doc);
    puts("Reactive C markup and translation callbacks: passed");
    return 0;
}
