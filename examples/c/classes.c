/* Register once and reuse a document-scoped class value, in C99 or C23. */
#include "sprig.h"
#include <assert.h>
#include <string.h>

int main(void) {
    SprigDocument *doc = sprig_document_from_html("<body><button id='save'>Save</button></body>", SPRIG_NUL);
    SprigDocument *other = sprig_document_from_html("<body></body>", SPRIG_NUL);
    assert(doc && other);
    SprigNode button = sprig_document_element(doc, "save", SPRIG_NUL);
    SprigClass selected = sprig_document_class(doc, "selected", SPRIG_NUL);
    SprigClass again = sprig_document_class(doc, "selected", SPRIG_NUL);
    assert(selected.document && selected.value);
    assert(selected.document == again.document && selected.value == again.value);
    assert(sprig_document_set_class_id(doc, button, selected, true) == SPRIG_OK);
    bool present = false;
    assert(sprig_document_has_class_id(doc, button, selected, &present) == SPRIG_OK && present);
    SprigStr name = sprig_document_class_name(doc, selected);
    assert(name.len == 8 && memcmp(name.ptr, "selected", 8) == 0);
    sprig_document_update(doc, 200, 100, 1.0);
    assert(sprig_document_set_class_id(doc, button, selected, true) == SPRIG_OK);
    assert(sprig_document_update(doc, 200, 100, 1.0) == SPRIG_DAMAGE_NONE);
    assert(sprig_document_set_class_id(other, sprig_document_body(other), selected, true) == SPRIG_ERROR_RANGE);
    assert(sprig_document_set_class_id(doc, button, selected, false) == SPRIG_OK);
    assert(sprig_document_has_class_id(doc, button, selected, &present) == SPRIG_OK && !present);
    assert(sprig_document_remove(doc, button) == SPRIG_OK);
    assert(sprig_document_set_class_id(doc, button, selected, true) == SPRIG_ERROR_RANGE);
    sprig_document_free(doc);
    assert(sprig_document_set_class_id(other, sprig_document_body(other), selected, true) == SPRIG_ERROR_RANGE);
    sprig_document_free(other);
    return 0;
}
