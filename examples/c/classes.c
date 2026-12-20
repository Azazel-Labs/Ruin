/* Register once and reuse a document-scoped class value, in C99 or C23. */
#include "ruin.h"
#include <assert.h>
#include <string.h>

int main(void) {
    RuinDocument *doc = ruin_document_from_html("<body><button id='save'>Save</button></body>", RUIN_NUL);
    RuinDocument *other = ruin_document_from_html("<body></body>", RUIN_NUL);
    assert(doc && other);
    RuinNode button = ruin_document_element(doc, "save", RUIN_NUL);
    RuinClass selected = ruin_document_class(doc, "selected", RUIN_NUL);
    RuinClass again = ruin_document_class(doc, "selected", RUIN_NUL);
    assert(selected.document && selected.value);
    assert(selected.document == again.document && selected.value == again.value);
    assert(ruin_document_set_class_id(doc, button, selected, true) == RUIN_OK);
    bool present = false;
    assert(ruin_document_has_class_id(doc, button, selected, &present) == RUIN_OK && present);
    RuinStr name = ruin_document_class_name(doc, selected);
    assert(name.len == 8 && memcmp(name.ptr, "selected", 8) == 0);
    ruin_document_update(doc, 200, 100, 1.0);
    assert(ruin_document_set_class_id(doc, button, selected, true) == RUIN_OK);
    assert(ruin_document_update(doc, 200, 100, 1.0) == RUIN_DAMAGE_NONE);
    assert(ruin_document_set_class_id(other, ruin_document_body(other), selected, true) == RUIN_ERROR_RANGE);
    assert(ruin_document_set_class_id(doc, button, selected, false) == RUIN_OK);
    assert(ruin_document_has_class_id(doc, button, selected, &present) == RUIN_OK && !present);
    assert(ruin_document_remove(doc, button) == RUIN_OK);
    assert(ruin_document_set_class_id(doc, button, selected, true) == RUIN_ERROR_RANGE);
    ruin_document_free(doc);
    assert(ruin_document_set_class_id(other, ruin_document_body(other), selected, true) == RUIN_ERROR_RANGE);
    ruin_document_free(other);
    return 0;
}
