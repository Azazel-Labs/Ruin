//
// An element of a page, as a value with everything on it. C++17, over ruin.h, with no exceptions and no RTTI.
//
//     for (ruin::Element row : ruin::element(doc, "shop").children()) std::puts(row.text().c_str());
//     ruin::Element row = ruin::element(doc, "shop").add_element("li", {{"class", "row"}});
//     row.set_text("Potion");
//     if (row.set_class("new", true)) std::puts("it wasn't new before");
//     ruin::Element pressed(doc, event.node);
//
// A setter returns whether it changed anything. What fails is said to `ruin::on_failure`, which prints it until the program
// sets one of its own, and gives an empty value: nothing is thrown. The comments are the C functions' own.
#pragma once

#include "ruin.h"

#include <atomic>
#include <cstdint>
#include <cstdio>
#include <initializer_list>
#include <optional>
#include <string>
#include <utility>
#include <vector>

namespace ruin {

/// What's told why a call here failed, on the thread that made it: `no element has the id "shop"`. Set it once, before the first
/// page, to the program's own log, or to something that stops or throws while it's being developed.
inline void (*on_failure)(const std::string &why) = [](const std::string &why) {
    std::fprintf(stderr, "ruin: %s\n", why.c_str());
};

/// An element of a page, or a piece of text in one. It's a page and a number, so it's free to make, copy and compare, and doesn't
/// keep the element on the page, nor the page itself: don't use one after `ruin_document_free`.
///
/// What isn't there is an element too, which `exists` says: the `next_sibling` of the last one, or what `find` gives for an `id`
/// that isn't in the page. A call on it fails.
///
/// It goes wherever a `RuinNode` does, such as `event.node == play` or a C function, and is `RUIN_NO_NODE` when it isn't there.
class Element {
public:
    /// An attribute of an element that's made: `{"class", "row"}`, or `{"disabled", ""}`.
    struct Attribute {
        RuinText name;
        RuinText value;
    };

    /// No element.
    Element() : doc_(nullptr), node_(RUIN_NO_NODE) {}
    /// The element with a number that the C API gave.
    Element(RuinDocument *doc, RuinNode node) : doc_(doc), node_(node) {}

    /// Its number, as the C API has it.
    RuinNode node() const { return node_; }
    operator RuinNode() const { return node_; }
    /// The page it's in.
    RuinDocument *document() const { return doc_; }

    /// Whether it was found, and is in its page still. This never fails.
    bool exists() const { return doc_ && node_ != RUIN_NO_NODE && ruin_document_contains(doc_, node_); }

    /// Whether both are the same element of the same page. All that aren't there are the same.
    friend bool operator==(const Element &a, const Element &b) {
        return a.node_ == b.node_ && (a.node_ == RUIN_NO_NODE || a.doc_ == b.doc_);
    }
    friend bool operator!=(const Element &a, const Element &b) { return !(a == b); }

    /// Its `id`, if it has one. `closest_id` is its own or the nearest one's around it.
    std::optional<std::string> id() const { return attribute("id"); }

    /// The elements directly in it, in order, without the text between them: those there are now, so the page can be changed while
    /// they're gone through.
    std::vector<Element> children() const { return inside(false); }

    /// `children`, and the pieces of text among them, whose `tag` is empty.
    std::vector<Element> child_nodes() const { return inside(true); }

    /// Its tag and its `id`, for a log: `button#play`. This never fails.
    std::string describe() const {
        if (node_ == RUIN_NO_NODE) return "no element";
        if (!exists()) return "an element that was removed";
        std::string said = tag();
        if (said.empty()) return '"' + text() + '"';
        if (const std::optional<std::string> own = id()) said += '#' + *own;
        return said;
    }

    /// Makes an element `tag` with `attributes`, puts it into this one before its child `before` (after its last when that's left
    /// out), and returns it: `list.add_element("li", {{"class", "row"}})`. Nothing is parsed.
    ///
    /// In C: `ruin_document_create_element`.
    Element add_element(RuinText tag, std::initializer_list<Attribute> attributes = {}, Element before = {}) const {
        RuinDocument *doc = page("add_element");
        if (!doc || !other(before, "add_element", "before", true)) return {};
        std::vector<RuinAttr> attrs;
        attrs.reserve(attributes.size());
        for (const Attribute &a : attributes) attrs.push_back(RuinAttr{a.name, a.value});
        const RuinNode r = ruin_document_create_element(doc, node_, before, tag, attrs.data(), attrs.size());
        answered();
        return Element(doc_, r);
    }

    /// Parses `html`, puts what it makes into this element before its child `before` (after its last when that's left out), and
    /// returns that: the elements and pieces of text that aren't in another of them. What's wrong with the markup is in
    /// `ruin_document_diagnostics`.
    ///
    /// In C: `ruin_document_insert_html`.
    std::vector<Element> add_html(RuinText html, Element before = {}) const {
        std::vector<Element> made;
        RuinDocument *doc = page("add_html");
        if (!doc || !other(before, "add_html", "before", true)) return made;
        RuinNode first = RUIN_NO_NODE;
        size_t count = 0;
        if (!worked(ruin_document_insert_html(doc, node_, before, html, &first, 1, &count))) return made;
        // They're one after another, so the first leads to the rest.
        made.reserve(count);
        for (Element at(doc_, first); made.size() < count; at = at.next_sibling()) made.push_back(at);
        return made;
    }
@members
private:
    RuinDocument *doc_;
    RuinNode node_;

    std::vector<Element> inside(bool texts) const {
        std::vector<Element> found;
        for (Element at = first_child(); at.node_ != RUIN_NO_NODE; at = at.next_sibling()) {
            if (texts || !at.tag().empty()) found.push_back(at);
        }
        return found;
    }

    /// The page for a call of `member`, or null when there's no element to call it on. A call's own failure can then be told from
    /// an answer that looks like one.
    RuinDocument *page(const char *member) const {
        if (!doc_ || node_ == RUIN_NO_NODE) {
            on_failure(std::string("`") + member + "` was called on an element that isn't there");
            return nullptr;
        }
        ruin_clear_last_error();
        return doc_;
    }

    /// Whether `element` can be given to a call of `member`: it's there, or `none` may be, and it's in the same page.
    bool other(const Element &element, const char *member, const char *name, bool none) const {
        const char *wrong = element.node_ == RUIN_NO_NODE ? (none ? nullptr : "an element that isn't there")
                            : element.doc_ != doc_        ? "an element of another page"
                                                          : nullptr;
        if (wrong) on_failure(std::string("`") + member + "` was given " + wrong + " as `" + name + '`');
        return !wrong;
    }

    static std::string copy(RuinStr s) { return s.len ? std::string(s.ptr, s.len) : std::string(); }

    static std::optional<std::string> copy_or_none(RuinStr s) {
        return s.ptr ? std::optional<std::string>(copy(s)) : std::nullopt;
    }

    static bool answered() {
        if (ruin_last_status() == RUIN_OK) return true;
        on_failure(copy(ruin_last_error()));
        return false;
    }

    static bool worked(RuinStatus status) { return status == RUIN_OK || answered(); }

    static bool changed(RuinChange change) {
        if (change == RUIN_CHANGE_FAILED) answered();
        return change == RUIN_CHANGED;
    }
};

/// The element whose `id` is `id`, or none, which isn't a failure: `if (ruin::Element tip = ruin::find(doc, "tip"))`.
inline Element find(RuinDocument *doc, RuinText id) { return Element(doc, ruin_document_element(doc, id)); }

/// The element whose `id` is `id`: `ruin::element(doc, "play").set_text("Go")`. It fails when there's none, so a misspelled `id` is
/// said by its name. `find` is for one that may not be there.
inline Element element(RuinDocument *doc, RuinText id) {
    const Element found = find(doc, id);
    if (found.node() == RUIN_NO_NODE) {
        on_failure("no element has the id `" + (id.len == RUIN_NUL ? std::string(id.ptr) : std::string(id.ptr, id.len)) + '`');
    }
    return found;
}

/// An element by its name, to keep in a variable: it's found again when the page was loaded again, or the element was taken away
/// and made anew.
///
///     static const ruin::ElementRef play = ruin::ElementRef::id("play");
///     static const ruin::ElementRef potion = ruin::ElementRef::row("shop", "potion"); // the row with that key in the list #shop
///
///     play.in(doc).set_text("Resume");
///     if (ruin::Element row = potion.find(doc)) row.set_class("new", true);
///
/// It remembers which element it found, so finding that again costs little. For something that may be any element, keep the
/// `Element`: it's that one alone, and nothing once it's gone.
class ElementRef {
public:
    /// The element whose `id` is `id`.
    static ElementRef id(std::string id) { return ElementRef(std::move(id), std::nullopt); }

    /// The row with `key` in the list whose `id` is `list`: `<ul id="shop">` with `<li data-for="item in shop" data-key="item.name">`
    /// in it.
    static ElementRef row(std::string list, std::string key) { return ElementRef(std::move(list), std::move(key)); }

    /// `row`, for a key that's a whole number.
    static ElementRef row(std::string list, long long key) { return row(std::move(list), std::to_string(key)); }

    ElementRef(const ElementRef &other) : id_(other.id_), key_(other.key_), last_(other.last_.load(std::memory_order_relaxed)) {}
    ElementRef &operator=(const ElementRef &other) {
        id_ = other.id_;
        key_ = other.key_;
        last_.store(other.last_.load(std::memory_order_relaxed), std::memory_order_relaxed);
        return *this;
    }

    /// The element in `doc`, or none, which isn't a failure.
    Element find(RuinDocument *doc) const {
        const RuinNode last = last_.load(std::memory_order_relaxed);
        const RuinNode found = ruin_document_find(doc, id_, key_ ? RuinText(*key_) : RuinText(nullptr), last);
        if (found != last) last_.store(found, std::memory_order_relaxed);
        return Element(doc, found);
    }

    /// The element in `doc`. It fails when there's none, and says its name.
    Element in(RuinDocument *doc) const {
        const Element found = find(doc);
        if (found.node() == RUIN_NO_NODE) on_failure(key_ ? "there's no " + describe() : "no element has the id `" + id_ + '`');
        return found;
    }

    /// Whether both name the same.
    friend bool operator==(const ElementRef &a, const ElementRef &b) { return a.id_ == b.id_ && a.key_ == b.key_; }
    friend bool operator!=(const ElementRef &a, const ElementRef &b) { return !(a == b); }

    /// What it names, for a log: `#play`, or ``row `potion` in the list `shop` ``.
    std::string describe() const { return key_ ? "row `" + *key_ + "` in the list `" + id_ + '`' : '#' + id_; }

private:
    std::string id_;
    std::optional<std::string> key_;
    /// The number of the element it was last.
    mutable std::atomic<RuinNode> last_{RUIN_NO_NODE};

    ElementRef(std::string id, std::optional<std::string> key) : id_(std::move(id)), key_(std::move(key)) {}
};

/// The page's `<body>`.
inline Element body(RuinDocument *doc) { return Element(doc, ruin_document_body(doc)); }

} // namespace ruin
