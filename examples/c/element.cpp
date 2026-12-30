// An element of a page as a value in C++ (ruin_element.hpp): a list that's gone through, added to and changed, and what's said
// when something isn't there.
#include "ruin_element.hpp"

#ifdef NDEBUG
#undef NDEBUG
#endif
#include <cassert>
#include <cstdio>
#include <string>
#include <string_view>
#include <vector>

static std::vector<std::string> failures;

// Whether what was just called failed once, and said this.
static bool failed(std::string_view with) {
    const bool so = failures.size() == 1 && failures[0].find(with) != std::string::npos;
    if (!so) {
        for (const std::string &f : failures) std::fprintf(stderr, "said: %s\n", f.c_str());
    }
    failures.clear();
    return so;
}

int main() {
    // A game sends these to its own log.
    ruin::on_failure = [](const std::string &why) { failures.push_back(why); };

    RuinDocument *doc = ruin_document_from_html(
        "<body><h1 id='title'>Shop</h1>"
        "<ul id='shop'><li id='sword' class='row'>Sword</li> <li class='row'>Shield</li></ul>"
        "<input id='name' value='Ada'><input id='sound' type='checkbox'></body>");
    assert(doc);

    // What's in a list, and one more row.
    const ruin::Element shop = ruin::element(doc, "shop");
    for (ruin::Element row : shop.children()) std::printf("%s: %s\n", row.describe().c_str(), row.text().c_str());
    ruin::Element potion = shop.add_element("li", {{"class", "row"}, {"title", "Heals"}});
    assert(potion.set_text("Potion"));
    assert(shop.children().size() == 3 && shop.children()[2] == potion);
    assert(shop.child_nodes().size() == 4);
    assert(potion.parent() == shop && potion.attribute("title") == "Heals" && !potion.id());

    // A setter says whether it changed anything, and setting what's there already isn't a failure.
    assert(potion.set_class("new", true) && !potion.set_class("new", true) && potion.has_class("new"));
    assert(potion.set_attribute("title", nullptr) && !potion.attribute("title"));

    // Text is taken as a literal, a std::string or a std::string_view.
    ruin::Element name = ruin::element(doc, std::string("name"));
    assert(name.value() == "Ada" && name.set_value(std::string_view("Grace Hopper").substr(0, 5)) && name.value() == "Grace");
    ruin::Element sound = ruin::element(doc, "sound");
    assert(!sound.checked() && sound.set_checked(true) && sound.checked());

    // Several results are a struct with their names.
    ruin_document_update(doc, 320, 240, 1.0f);
    const RuinRect rect = shop.rect();
    assert(rect.width > 0);
    const auto [x, y] = shop.scroll_offset();
    assert(x == 0 && y == 0);

    // Markup, before a row that's there: what it made is what's returned.
    const std::vector<ruin::Element> made = shop.add_html("<li>Bow</li>and<li>Arrow</li>", shop.first_child());
    assert(made.size() == 3 && made[0] == shop.first_child() && made[1].tag().empty() && made[2].text() == "Arrow");

    // It's a number wherever the C API takes one, and an event's number is an element.
    assert(ruin_document_contains(doc, potion));
    assert(ruin::Element(doc, potion.node()) == potion && potion != shop);
    if (ruin::Element tip = ruin::find(doc, "tip")) assert(!"there's no tip");
    assert(ruin::body(doc).first_child().text() == "Shop");
    assert(failures.empty());

    // What isn't there says so, by its name.
    ruin::Element misspelled = ruin::element(doc, "sohp");
    assert(failed("no element has the id `sohp`") && !misspelled.exists());
    assert(!misspelled.set_text("x") && failed("`set_text` was called on an element that isn't there"));
    assert(misspelled.text().empty() && failed("`text`"));

    // A name that's kept finds its element again in a page that was loaded again, wherever it is there.
    static const ruin::ElementRef heading = ruin::ElementRef::id("name");
    const ruin::ElementRef bow = ruin::ElementRef::row("shop", "bow"), seven = ruin::ElementRef::row("shop", 7);
    assert(heading.in(doc) == name && !bow.find(doc) && failures.empty());
    assert(!bow.in(doc).exists() && failed("there's no row `bow` in the list `shop`"));
    shop.add_html("<li data-key='bow'>Bow</li><li data-key='7'>Seven</li>");
    assert(bow.in(doc).text() == "Bow" && seven.in(doc).text() == "Seven");
    RuinDocument *again = ruin_document_from_html("<body><p id='new'>New</p><p id='name'>Ada</p></body>");
    assert(heading.in(again).text() == "Ada" && heading.in(doc) == name);
    assert(heading == ruin::ElementRef::id("name") && heading != bow && heading.describe() == "#name");
    ruin_document_free(again);
    assert(failures.empty());

    // So does an element that was removed, and one of another page.
    potion.remove();
    assert(failures.empty() && !potion.exists() && potion.describe() == "an element that was removed");
    assert(!potion.set_text("x") && failures.size() == 1);
    failures.clear();
    RuinDocument *other = ruin_document_from_html("<body><p id='far'></p></body>");
    ruin::element(other, "far").move_into(shop);
    assert(failed("`move_into` was given an element of another page as `parent`"));

    ruin_document_free(other);
    ruin_document_free(doc);
    std::puts("an element is a value with everything on it");
    return 0;
}
