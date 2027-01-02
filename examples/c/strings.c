/* How text goes to Ruin and comes back, in C99. strings.cpp has what C++ adds. */
#include "ruin.h"
#include <assert.h>
#include <stdio.h>
#include <string.h>

int main(void) {
    /* A literal, whose length is known when it's compiled. */
    RuinDocument *doc = ruin_document_from_html(RUIN_STR("<body><p id='score'></p><p id='name'></p></body>"));
    assert(doc);
    RuinNode score = ruin_document_element(doc, RUIN_STR("score"));
    RuinNode name = ruin_document_element(doc, RUIN_STR("name"));
    assert(score != RUIN_NO_NODE && name != RUIN_NO_NODE);

    /* A C string, up to its NUL byte and not to the end of the buffer. */
    char text[32];
    snprintf(text, sizeof text, "%d points", 1200);
    assert(ruin_document_set_text(doc, score, ruin_str(text)) == RUIN_CHANGED);
    assert(ruin_str_is(ruin_document_text_content(doc, score), "1200 points"));
    assert(ruin_document_set_text(doc, score, ruin_str(text)) == RUIN_UNCHANGED);

    /* A part of a longer string, which has no NUL byte after it. */
    const char *line = "name=Ada;level=3";
    RuinStr part = {line + 5, 3};
    assert(ruin_document_set_text(doc, name, part) == RUIN_CHANGED);

    /* What Ruin gives is a pointer and a length too. It's Ruin's, and here it's valid until the next call on `doc`. */
    RuinStr shown = ruin_document_text_content(doc, name);
    assert(shown.len == 3 && memcmp(shown.ptr, "Ada", 3) == 0);
    printf("%.*s\n", (int)shown.len, shown.ptr);

    /* An empty string isn't the same as none: one sets the attribute to nothing, and the other takes it off. */
    assert(ruin_document_set_attr(doc, name, RUIN_STR("title"), RUIN_STR("")) == RUIN_CHANGED);
    assert(ruin_document_attr(doc, name, RUIN_STR("title")).ptr != NULL);
    assert(ruin_document_set_attr(doc, name, RUIN_STR("title"), ruin_str(NULL)) == RUIN_CHANGED);
    assert(ruin_document_attr(doc, name, RUIN_STR("title")).ptr == NULL);

    ruin_document_free(doc);
    return 0;
}
