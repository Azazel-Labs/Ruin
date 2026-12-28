// What C++ adds to strings.c: a function that takes text takes a literal, a std::string and, from C++17, a
// std::string_view as they are.
#include "ruin.h"
#include <cassert>
#include <cstdio>
#include <string>
#if __cplusplus >= 201703L
#include <string_view>
#endif

int main() {
    const std::string html = "<body><p id='score'></p></body>";
    RuinDocument *doc = ruin_document_from_html(html);
    assert(doc);
    const RuinNode score = ruin_document_element(doc, "score");
    const auto shows = [&](const char *text) { return ruin_str_is(ruin_document_text_content(doc, score), text); };

    // A std::string goes by its length, so it can be a temporary.
    assert(ruin_document_set_text(doc, score, std::to_string(1200) + " points") == RUIN_CHANGED);
    assert(shows("1200 points"));

    // A buffer goes up to its NUL byte, and a pointer with a length has none.
    char text[32];
    std::snprintf(text, sizeof text, "%d lives", 3);
    assert(ruin_document_set_text(doc, score, text) == RUIN_CHANGED && shows("3 lives"));
    assert(ruin_document_set_text(doc, score, {text, 1}) == RUIN_CHANGED && shows("3"));

#if __cplusplus >= 201703L
    const std::string_view line = "name=Ada;level=3";
    assert(ruin_document_set_text(doc, score, line.substr(5, 3)) == RUIN_CHANGED && shows("Ada"));
#endif

    // What Ruin gives is a RuinStr, which goes back in as it is. A null pointer is no string at all.
    const RuinStr given = ruin_version();
    assert(ruin_document_set_text(doc, score, given) == RUIN_CHANGED);
    assert(std::string(given.ptr, given.len) == ruin_version().ptr);
    assert(ruin_document_set_attr(doc, score, "title", "Score") == RUIN_CHANGED);
    assert(ruin_document_set_attr(doc, score, "title", nullptr) == RUIN_CHANGED);

    ruin_document_free(doc);
}
