// ruin_by_name.hpp: a page whose values and handlers are those of an object of the game's, found by their names. For C++
// engines that know their classes' members while the game runs. C++17, over ruin.h, with no exceptions and no RTTI.
//
//     {{gold}}                            its member Gold
//     {{for item in items}}                its list Items, and {{item.price}} the Price of each
//     {{for entry in prices}}             its map Prices, and {{entry.key}} and {{entry.value.price}} of each
//     on:activated="{{buy(item)}}"        calls its Buy with the item, or for `item, row in items` buy(row) with its row
//     {{money(gold)}}                     shows what its Money returns
//     value="{{name}}"                    what's typed is set on its Name
//     value="{{item.count}}"              and on the Count of the item that the field is in
//
// Nothing is registered, and nothing has to be told when a value changes. A name is the same whatever its case and
// underscores: `max_health` and `maxHealth` are both MaxHealth, and `poisoned` is a bool bPoisoned. One the class doesn't
// have is a problem with its line, and what to write.
//
// An engine says what its classes have by implementing `ruin::Reflection`: examples/lumina/Source/RuinByName.h is
// Lumina's. Everything here belongs to the page's thread.

#ifndef RUIN_BY_NAME_HPP
#define RUIN_BY_NAME_HPP

#include "ruin.h"

#include <algorithm>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <functional>
#include <limits>
#include <memory>
#include <string>
#include <utility>
#include <vector>

namespace ruin {

/// A value of the game's as a page has it.
struct Value {
    enum class Kind : uint8_t { Nothing, Bool, Number, Text };

    Kind kind = Kind::Nothing;
    bool on = false;
    /// The number is a float's: the page shows 0.1, not the double nearest to it, 0.10000000149011612.
    bool single = false;
    double number = 0;
    std::string text;

    void clear() { kind = Kind::Nothing; }
    void set_bool(bool now) {
        kind = Kind::Bool;
        on = now;
    }
    void set_number(double now) {
        kind = Kind::Number;
        number = now;
        single = false;
    }
    void set_float(float now) {
        set_number(now);
        single = true;
    }
    void set_text(const char *now, size_t length) {
        kind = Kind::Text;
        text.assign(now, length);
    }

    bool operator==(const Value &other) const {
        if (kind != other.kind) return false;
        switch (kind) {
        case Kind::Bool: return on == other.on;
        case Kind::Number: return number == other.number || (number != number && other.number != other.number);
        case Kind::Text: return text == other.text;
        case Kind::Nothing: break;
        }
        return true;
    }
    bool operator!=(const Value &other) const { return !(*this == other); }

    /// Whether it counts as true in markup.
    bool is_true() const {
        switch (kind) {
        case Kind::Bool: return on;
        case Kind::Number: return number != 0 && number == number;
        case Kind::Text: return !text.empty();
        case Kind::Nothing: break;
        }
        return false;
    }

    /// The number it is, or that its text says and nothing else.
    bool to_number(double &out) const {
        if (kind == Kind::Number) {
            out = number;
            return true;
        }
        if (kind != Kind::Text || text.empty()) return false;
        char *end = nullptr;
        out = std::strtod(text.c_str(), &end);
        return end == text.c_str() + text.size();
    }

    /// The same as a `T`, or false where it has no such number: an int has no 1.5, which isn't made 2 while it's typed.
    template <typename T> bool to(T &out) const {
        double n = 0;
        if (!to_number(n)) return false;
        if constexpr (std::numeric_limits<T>::is_integer) {
            const double past = std::ldexp(1.0, std::numeric_limits<T>::digits);
            if (!(n >= static_cast<double>(std::numeric_limits<T>::lowest()) && n < past) || n != std::floor(n)) return false;
        }
        out = static_cast<T>(n);
        return true;
    }

    /// It as text, as the page would show it.
    std::string to_text() const {
        switch (kind) {
        case Kind::Bool: return on ? "true" : "false";
        case Kind::Number: {
            char digits[40];
            std::snprintf(digits, sizeof digits, "%.15g", shown());
            return digits;
        }
        case Kind::Text: return text;
        case Kind::Nothing: break;
        }
        return std::string();
    }

    /// The number the page is given.
    double shown() const {
        if (!single || number != number || number == std::floor(number)) return number;
        const float wanted = static_cast<float>(number);
        char digits[40];
        for (int precision = 6; precision < 9; ++precision) {
            std::snprintf(digits, sizeof digits, "%.*g", precision, number);
            if (std::strtof(digits, nullptr) == wanted) return std::strtod(digits, nullptr);
        }
        return number;
    }

    /// It for ruin.h, whose text is this one's until it changes. Nothing is no text.
    RuinModelValue view() const {
        if (kind == Kind::Bool) return ruin_value_bool(on);
        if (kind == Kind::Number) return ruin_value_number(shown());
        RuinModelValue value = ruin_value_text("");
        value.text = kind == Kind::Text ? RuinStr{text.c_str(), text.size()} : RuinStr{"", 0};
        return value;
    }

    void read(const RuinModelValue &from) {
        switch (from.kind) {
        case RUIN_VALUE_BOOL: set_bool(from.boolean); break;
        case RUIN_VALUE_NUMBER: set_number(from.number); break;
        case RUIN_VALUE_TEXT: set_text(from.text.ptr, from.text.len); break;
        default: clear(); break;
        }
    }
};

/// What a member has for a page.
enum class Holds : uint8_t {
    Value,
    /// Members of its own: a struct, or an object.
    Record,
    List,
    /// What a page can't show.
    Other,
};

/// Where a value is: a member, as the engine has it, and what has it. A row of a list is its element's type and the row.
struct Place {
    const void *member = nullptr;
    void *in = nullptr;
};

/// Something with members: its class or struct, and where it is. There's nothing at null.
struct Object {
    const void *type = nullptr;
    void *at = nullptr;
    /// It's one that lists point to, so it's at `at` whatever becomes of the list.
    bool stays = false;
};

/// A member of a class: a value, or a method that takes nothing and works one out.
struct Member {
    /// As the class writes it.
    std::string name;
    /// The engine's own, for `Place::member`.
    const void *member = nullptr;
    /// Of a method that works the value out.
    const void *method = nullptr;
    Holds holds = Holds::Value;
    bool can_set = true;
    /// A bool, whose name may start with a `b` that markup leaves out.
    bool is_bool = false;
};

struct Method {
    std::string name;
    const void *method = nullptr;
    size_t takes = 0;
    /// As the class writes it, for a message: `CShop::Buy(int32 Row)`.
    std::string written;
    /// It's called with no object, so what it returns goes by its arguments alone: it's asked again only when one differs.
    /// Any other that says what's shown, `can_buy(item.price)`, may read the object's members, so it's asked at each flush.
    bool is_static = false;
};

/// What a page gives a method.
struct Argument {
    /// A plain value: `item` in a list of numbers, `item.price`, `row`, or 5.
    Value value;
    /// For a record, `item` in a list of structs or `entry.value` in a map of them, where the game's own is now. A method
    /// that takes a number isn't given its row for it, which markup names: `item, row in items`.
    bool is_record = false;
    Place place;
};

/// What an engine knows of its classes.
class Reflection {
public:
    virtual ~Reflection() = default;

    /// The name of a class or a struct.
    virtual std::string name_of(const void *type) = 0;
    /// Its members, those it inherits after its own.
    virtual void members_of(const void *type, std::vector<Member> &out) = 0;
    virtual void methods_of(const void *type, std::vector<Method> &out) = 0;
    /// The lines to add to a class for a name it doesn't have.
    virtual std::string declare_member(const std::string &name) = 0;
    virtual std::string declare_method(const std::string &name, size_t takes, bool handler) = 0;

    /// Calls a method that works a value out. The answer stays where it is until it's asked for again.
    virtual Place work_out(const Member &member, void *object) = 0;
    virtual void read(Place place, Value &out) = 0;
    /// Sets what someone typed, or returns false where that's no value of the member's.
    virtual bool write(Place place, const Value &value) = 0;
    /// What's there when a place holds a record.
    virtual Object record(Place place) = 0;
    /// What each row of a list is. A map's are records with a `Key` and a `Value`.
    virtual Holds rows_hold(const Member &list) = 0;
    /// Whether a row may be changed where it is, when someone types in it. Not a set's, which finds it by what it has.
    virtual bool can_set_rows(const Member &) { return true; }
    virtual size_t count(Place list) = 0;
    virtual Place row(Place list, size_t row) = 0;
    /// Calls a method, or says in `wrong` why it can't be called with these.
    virtual bool call(
        const Method &method, void *object, const std::vector<Argument> &arguments, Value &answer, std::string &wrong) = 0;
};

/// What `Reflection::call` says is wrong with an argument, where `takes` is the parameter's type as the class writes it.
inline std::string wrong_argument(
    Reflection &engine, const Argument &given, const Method &method, const std::string &takes, bool takes_number) {
    std::string was = "\"" + given.value.to_text() + "\"";
    if (given.is_record) {
        const Object record = engine.record(given.place);
        was = record.type ? engine.name_of(record.type) : "nothing";
    }
    return "was given " + was + ", and " + method.written + " takes " + takes +
           (given.is_record && takes_number ? ". For its row, name it, {{for item, row in items}}, and give it row" : "");
}

/// A page bound to an object. Make it once the page is open, call `take_events` and `flush` each frame, as with any model,
/// and let go of it before the page and the object.
class ByName {
public:
    /// `problem` is told of each problem once, a line without its end. `set_up` has the model before the page is bound to it,
    /// for what the names don't cover, such as `ruin_model_set_translator`.
    ByName(Reflection &engine, RuinDocument *page, Object game, std::function<void(const std::string &)> problem,
        const std::function<void(RuinModel *)> &set_up = {})
        : engine(engine), page(page), game(game), problem(std::move(problem)), model(ruin_model_new(page)) {
        if (!model) {
            failed("ruin_model_new");
            return;
        }
        engine.members_of(game.type, members);
        engine.methods_of(game.type, methods);
        find();
        show();
        if (set_up) set_up(model);
        if (ruin_model_bind(model, page, 0) != RUIN_OK) {
            const RuinStr wrong = ruin_model_problems(model);
            if (wrong.len == 0) failed("ruin_model_bind");
            lines(wrong); // The rest of the page is bound.
        }
    }

    ~ByName() {
        *alive = false;
        ruin_model_free(model);
    }

    ByName(const ByName &) = delete;
    ByName &operator=(const ByName &) = delete;

    /// Sets what was typed, then calls the methods that the page's events name. After the frame's input. One of those
    /// may close the page, and this with it: false says that it did, and then nothing here may be used again.
    bool take_events() {
        if (!model) return true;
        if (ruin_model_take_events(model, page) != RUIN_OK) failed("ruin_model_take_events");
        for (auto &s : shown) take_typed(*s);
        RuinOrigin edited;
        RuinModelValue typed;
        while (ruin_model_next_edit(model, &edited, &typed)) take_edit(edited, typed);
        const std::shared_ptr<bool> here = alive;
        RuinCall next;
        while (ruin_model_next_call(model, &next)) {
            const auto found = std::find_if(called.begin(), called.end(), [&next](const std::unique_ptr<Called> &c) {
                return c->handler && c->method && c->method->takes == next.arg_count && same_text(next.name, c->name);
            });
            if (found == called.end()) continue;
            // Of its own, for a method that ends the page.
            const Method method = *(*found)->method;
            std::vector<Argument> arguments(next.arg_count);
            bool gone = false;
            for (size_t i = 0; i < next.arg_count && !gone; ++i) {
                RuinOrigin from;
                const bool known = ruin_model_call_origin(model, i, &from);
                gone = !read_argument(next.args[i], known ? &from : nullptr, i, arguments[i]);
            }
            if (gone) continue;
            std::string wrong;
            Value answer;
            const bool ran = engine.call(method, game.at, arguments, answer, wrong);
            if (!*here) return false;
            if (!ran) say(std::string(), (*found)->name + "()", wrong);
        }
        return true;
    }

    /// Reads the values the page shows, and gives it those that changed. Before the page is updated. Returns whether any
    /// did, for an engine that has more to do then.
    bool flush() {
        if (!model) return false;
        const bool first = !flushed;
        flushed = true;
        gave = false;
        show();
        for (const auto &c : called) {
            if (c->asked_again()) ruin_model_function_changed(model, ruin_str(c->name.c_str()));
        }
        const size_t before = answers;
        answers = 0;
        if (ruin_model_flush(model, page) != RUIN_OK) failed("ruin_model_flush");
        gave = gave || answers != before;
        lines(ruin_model_take_problems(model));
        return gave || first;
    }

    /// The player's language is another: the next `flush` asks the translator for every text again.
    void language_changed() {
        if (model && ruin_model_locale_changed(model) != RUIN_OK) failed("ruin_model_locale_changed");
    }

private:
    /// The field of a record that the page reads none of, but hands to a method: as a record it says which it is.
    static constexpr const char *WHOLE = "_";
    static constexpr size_t NONE = static_cast<size_t>(-1);

    /// A value the page has.
    struct Cell {
        Value value;
        bool given = false;
    };

    /// A field of a record that the page reads: `price`, or `value.price`, a step for each name in it.
    struct Field {
        struct Step {
            std::string name;
            /// The type of record that the member is of, the last time: a list's are nearly always of one.
            const void *type = nullptr;
            size_t member = NONE;
        };
        std::string name;
        std::string place;
        std::vector<Step> steps;
    };

    /// The members of a type of record.
    struct Type {
        const void *type = nullptr;
        std::vector<Member> members;
    };

    /// One name of the page's: a plain value, a record's fields, or a list's.
    struct Shown {
        std::string name;
        /// Null where the class has none: the page shows nothing there.
        const Member *member = nullptr;
        Holds holds = Holds::Value;
        /// A list whose rows have fields.
        bool of_records = false;
        bool edited = false;
        bool given = false;
        /// What a field shows, or what was typed into it.
        Value known;
        std::vector<Field> fields;
        /// Each record's fields after another's.
        std::vector<Cell> cells;
        size_t rows = 0;
        /// Each row's object, for those that stay where they are.
        std::vector<const void *> objects;
        /// Where it was read last: a list's rows are there.
        Place at;
        bool there = false;
        std::vector<size_t> changed;
    };

    /// A name the page calls.
    struct Called {
        ByName *of = nullptr;
        std::string name;
        bool handler = false;
        const Method *method = nullptr;

        /// Whether it says what's shown, and may go by the object.
        bool asked_again() const { return !handler && method && !method->is_static; }
    };

    Reflection &engine;
    RuinDocument *page;
    Object game;
    std::function<void(const std::string &)> problem;
    RuinModel *model;
    std::shared_ptr<bool> alive = std::make_shared<bool>(true);
    bool gave = false, flushed = false;
    /// A sum of what the methods that go by the object answered in the last flush, in whatever order.
    size_t answers = 0;
    std::vector<Member> members;
    std::vector<Method> methods;
    std::vector<std::unique_ptr<Shown>> shown;
    std::vector<std::unique_ptr<Called>> called;
    std::vector<std::string> said;
    std::vector<std::unique_ptr<Type>> types;
    // Kept, so that a frame allocates nothing once they're big enough.
    Value now;
    std::vector<RuinStr> names;
    std::vector<RuinModelValue> values;

    // What went wrong.

    void say(const std::string &place, const std::string &name, const std::string &wrong) {
        line((place.empty() ? std::string() : place + ": ") + "`" + name + "`: " + wrong);
    }

    void line(const std::string &text) {
        if (std::find(said.begin(), said.end(), text) != said.end()) return;
        said.push_back(text);
        if (problem) problem(text);
    }

    void lines(RuinStr text) {
        const std::string all(text.ptr ? text.ptr : "", text.len);
        for (size_t start = 0; start < all.size();) {
            const size_t end = std::min(all.find('\n', start), all.size());
            if (end > start) line(all.substr(start, end - start));
            start = end + 1;
        }
    }

    void failed(const char *what) {
        const RuinStr why = ruin_last_error();
        line(std::string(what) + ": " + std::string(why.ptr ? why.ptr : "", why.len));
    }

    // Names.

    static char lower(char c) { return c >= 'A' && c <= 'Z' ? static_cast<char>(c - 'A' + 'a') : c; }
    static char upper(char c) { return c >= 'a' && c <= 'z' ? static_cast<char>(c - 'a' + 'A') : c; }

    /// Without what doesn't count.
    static std::string bare(const std::string &name) {
        std::string out;
        for (char c : name) {
            if (c != '_') out += lower(c);
        }
        return out;
    }

    static std::string pascal(const std::string &name) {
        std::string out;
        bool start = true;
        for (char c : name) {
            if (c != '_') out += start ? upper(c) : c;
            start = c == '_';
        }
        return out;
    }

    /// `bPoisoned` without its `b`.
    static std::string plain(const Member &member) {
        const std::string &name = member.name;
        const bool marked = member.is_bool && name.size() > 1 && name[0] == 'b' && name[1] >= 'A' && name[1] <= 'Z';
        return marked ? name.substr(1) : name;
    }

    static bool same_text(RuinStr a, const std::string &b) {
        return a.len == b.size() && b.compare(0, b.size(), a.ptr, a.len) == 0;
    }

    static size_t find_member(const std::vector<Member> &in, const std::string &name) {
        const std::string wanted = bare(name);
        for (size_t i = 0; i < in.size(); ++i) {
            if (bare(in[i].name) == wanted) return i;
        }
        for (size_t i = 0; i < in.size(); ++i) {
            if (bare(plain(in[i])) == wanted) return i;
        }
        return NONE;
    }

    /// How many letters to add, take away, change or swap with the next make one the other.
    static size_t apart(const std::string &a, const std::string &b) {
        const size_t width = b.size() + 1;
        std::vector<size_t> d((a.size() + 1) * width);
        for (size_t i = 0; i <= a.size(); ++i) {
            for (size_t j = 0; j <= b.size(); ++j) {
                size_t &here = d[i * width + j];
                if (i == 0 || j == 0) {
                    here = i + j;
                    continue;
                }
                here = std::min(d[(i - 1) * width + j - 1] + (a[i - 1] == b[j - 1] ? 0 : 1),
                                std::min(d[(i - 1) * width + j], d[i * width + j - 1]) + 1);
                if (i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1]) {
                    here = std::min(here, d[(i - 2) * width + j - 2] + 1);
                }
            }
        }
        return d.back();
    }

    /// The one of `known` that a slip of the keyboard would make `name`, or an empty text.
    static std::string closest(const std::string &name, const std::vector<std::string> &known) {
        const std::string wanted = bare(name);
        std::string found;
        size_t least = std::max<size_t>(1, wanted.size() / 3) + 1;
        for (const std::string &k : known) {
            const size_t off = apart(wanted, bare(k));
            if (off < least) {
                found = k;
                least = off;
            }
        }
        return found;
    }

    static std::string missing(const std::string &has, const std::string &name, const std::vector<Member> &in) {
        std::vector<std::string> known;
        for (const Member &m : in) known.push_back(plain(m));
        const std::string close = closest(name, known);
        return close.empty() ? has : has + ". Did you mean " + close + "?";
    }

    // Finding what the page asks for.

    void find() {
        size_t count = 0;
        if (ruin_model_find_uses(model, page, 0, &count) != RUIN_OK) {
            failed("ruin_model_find_uses");
            return;
        }
        RuinUse use;
        for (size_t i = 0; ruin_model_use_at(model, i, &use); ++i) {
            const std::string name(use.name.ptr, use.name.len);
            const std::string field(use.field.ptr, use.field.len);
            const std::string place(use.place.ptr, use.place.len);
            if (use.kind == RUIN_USE_FUNCTION || use.kind == RUIN_USE_HANDLER) {
                find_method(name, use.arg_count, use.kind == RUIN_USE_HANDLER, place);
            } else {
                find_value(use.kind, name, field, place);
            }
        }
        for (auto &s : shown) {
            if (s->of_records && s->fields.empty()) add_field(*s, WHOLE, std::string());
        }
    }

    Shown *shown_as(const std::string &name) {
        for (auto &s : shown) {
            if (s->name == name) return s.get();
        }
        return nullptr;
    }

    void find_value(uint32_t kind, const std::string &name, const std::string &field, const std::string &place) {
        Shown *s = shown_as(name);
        if (!s) {
            shown.push_back(std::make_unique<Shown>());
            s = shown.back().get();
            s->name = name;
            const size_t at = find_member(members, name);
            if (at != NONE) {
                s->member = &members[at];
                s->holds = s->member->holds;
                if (s->holds == Holds::Record) s->holds = Holds::Value; // Until one of its fields is read.
                if (s->holds == Holds::List) s->of_records = engine.rows_hold(*s->member) == Holds::Record;
            } else {
                const std::string wanted = pascal(name);
                const std::string has = engine.name_of(game.type) + " has no " + wanted;
                const std::string close = missing(has, name, members);
                say(place, name, close != has ? close : has + ". It would be: " + engine.declare_member(wanted));
            }
        }
        const Holds has = s->member ? s->member->holds : Holds::Other;
        const char *wrong = nullptr;
        switch (kind) {
        case RUIN_USE_LIST:
        case RUIN_USE_ITEM:
        case RUIN_USE_ITEM_FIELD:
            s->holds = Holds::List;
            if (has != Holds::List && kind == RUIN_USE_LIST) wrong = "isn't a list";
            break;
        case RUIN_USE_FIELD:
            if (has == Holds::List && field == "length") return; // How many it has, which the page counts itself.
            if (s->holds != Holds::List) s->holds = Holds::Record;
            if (has != Holds::Record) wrong = has == Holds::List ? "is a list: `{{for item in items}}` reads its rows, and `items[0]` is one of them" : "has no fields";
            break;
        case RUIN_USE_EDITED:
            s->edited = true;
            if (has != Holds::Value) {
                wrong = "is more than one value, which nothing can be typed into";
            } else if (!s->member->can_set) {
                wrong = "can't be set, so what's typed there is lost";
            }
            break;
        default: break;
        }
        if (s->member && has == Holds::Other) wrong = "is of a type that a page can't show";
        if (s->member && wrong) say(place, name, engine.name_of(game.type) + "::" + s->member->name + " " + wrong);
        if (!field.empty()) add_field(*s, field, place);
    }

    static void add_field(Shown &s, const std::string &name, const std::string &place) {
        for (const Field &f : s.fields) {
            if (f.name == name) return;
        }
        Field field;
        field.name = name;
        field.place = place;
        for (size_t start = 0; start <= name.size();) {
            const size_t end = std::min(name.find('.', start), name.size());
            field.steps.emplace_back();
            field.steps.back().name = name.substr(start, end - start);
            start = end + 1;
        }
        s.fields.push_back(std::move(field));
    }

    void find_method(const std::string &name, size_t arguments, bool handler, const std::string &place) {
        const std::string wanted = bare(name);
        const Method *found = nullptr, *other = nullptr;
        for (const Method &m : methods) {
            if (bare(m.name) != wanted) continue;
            if (m.takes == arguments) {
                found = &m;
                break;
            }
            other = other ? other : &m;
        }
        if (!found) {
            std::string wrong;
            if (other) {
                wrong = "it's given " + std::to_string(arguments) + (arguments == 1 ? " value" : " values") + " here, and " +
                        other->written + " takes " + std::to_string(other->takes);
            } else {
                std::vector<std::string> known;
                for (const Method &m : methods) known.push_back(m.name);
                const std::string close = closest(name, known);
                wrong = engine.name_of(game.type) + " has no method " + pascal(name) + ". " +
                        (close.empty() ? "It would be: " + engine.declare_method(pascal(name), arguments, handler)
                                       : "Did you mean " + close + "?");
            }
            say(place, name + "()", wrong);
        }
        called.push_back(std::make_unique<Called>());
        Called *c = called.back().get();
        c->of = this;
        c->name = name;
        c->handler = handler;
        c->method = found;
        const RuinStatus status = handler ? ruin_model_handler(model, ruin_str(name.c_str()), arguments)
                                          : ruin_model_function(model, ruin_str(name.c_str()), arguments, &answer, c);
        if (status != RUIN_OK) failed(handler ? "ruin_model_handler" : "ruin_model_function");
    }

    // Calling its methods.

    /// Reads argument `i` of a handler, which is `from` one of the page's values. False when it's an item, or the row of
    /// one, that its list no longer has: the game may have changed the list since the page was drawn, and what was pressed
    /// is what was drawn.
    bool read_argument(const RuinModelValue &given, const RuinOrigin *from, size_t i, Argument &out) {
        out.value.read(given);
        if (!from) return true;
        Shown *s = shown_as(std::string(from->name.ptr, from->name.len));
        if (!s || !s->member) return true;
        const bool in_list = from->part != RUIN_PART_VALUE;
        if (in_list && s->holds != Holds::List) return true;
        Place at = s->at;
        const std::string field(from->field.ptr, from->field.len);
        // A plain value is itself, wherever it came from.
        const bool record = in_list ? s->of_records : s->member->holds == Holds::Record;
        if (from->part != RUIN_PART_ROW && !record) return true;
        if (in_list) {
            const auto key = key_of(*s, [this, i](size_t k, RuinStr &name) { return ruin_model_call_key(model, i, k, &name); });
            const size_t row = find_row(*s, from->row, key);
            if (from->part == RUIN_PART_ROW) out.value.set_number(static_cast<double>(row));
            if (row == NONE) return is_plain(*s, from->row, field);
            at = engine.row(s->at, row);
            if (from->part == RUIN_PART_ROW) return true;
        }
        if (!field.empty()) {
            const auto found =
                std::find_if(s->fields.begin(), s->fields.end(), [&field](const Field &f) { return f.name == field; });
            Holds holds = Holds::Other;
            if (found == s->fields.end()) return true;
            at = field_of(*found, engine.record(at), holds);
            if (holds != Holds::Record) return true;
        }
        out.is_record = true;
        out.place = at;
        return true;
    }

    /// Whether a field of a row that's gone was a plain value, which is as good as it was.
    static bool is_plain(const Shown &s, size_t row, const std::string &field) {
        for (size_t f = 0; f < s.fields.size(); ++f) {
            const size_t at = row * s.fields.size() + f;
            if (s.fields[f].name == field && at < s.cells.size()) return s.cells[at].value.kind != Value::Kind::Nothing;
        }
        return false;
    }

    /// Which of the fields that the page shows of a list's rows the list's `key` reads, whose names `next` gives. None without
    /// a key, and `NONE` for the whole record, as in `id_of(item)`.
    template <typename Next> static std::vector<size_t> key_of(const Shown &s, const Next &next) {
        std::vector<size_t> key;
        RuinStr name;
        for (size_t k = 0; next(k, name); ++k) {
            size_t f = 0;
            while (f < s.fields.size() && !same_text(name, s.fields[f].name)) ++f;
            const bool itself = name.len == 0 && !s.of_records;
            key.push_back(itself ? 0 : f == s.fields.size() ? NONE : f);
        }
        return key;
    }

    /// Where what was drawn as row `drawn` of a list is in it now, or `NONE`. The fields in `key`, if any, alone say which it
    /// is.
    size_t find_row(Shown &s, size_t drawn, const std::vector<size_t> &key) {
        const size_t count = engine.count(s.at);
        if (drawn >= s.rows) return NONE;
        // One that's worked out from a whole record says no more than that it's the same one.
        const bool whole = std::find(key.begin(), key.end(), NONE) != key.end();
        if (!key.empty() && !whole) return nearest(count, drawn, [&](size_t row) { return alike(s, row, drawn, key) == key.size(); });
        const size_t width = std::max<size_t>(s.fields.size(), 1);
        const void *object = s.of_records ? s.objects[drawn] : nullptr;
        const auto object_at = [&](size_t row) -> const void * {
            const Object it = engine.record(engine.row(s.at, row));
            return it.stays ? it.at : nullptr;
        };
        const auto was_drawn = [&](const void *it) { return it && std::find(s.objects.begin(), s.objects.end(), it) != s.objects.end(); };
        // The object itself. When the list has others that were drawn, one that looks like it is another.
        if (object) {
            const size_t at = nearest(count, drawn, [&](size_t row) { return object_at(row) == object; });
            if (at != NONE) return at;
            for (size_t row = 0; row < count; ++row) {
                if (was_drawn(object_at(row))) return NONE;
            }
        }
        // In a list that's made anew each time, one that shows the same.
        const size_t at = nearest(count, drawn, [&](size_t row) { return alike(s, row, drawn) == width; });
        if (at != NONE || whole) return at;
        // It changed where it is, unless what's there now is another. A cheaper lamp is still that lamp, and a bell isn't.
        if (drawn >= count) return NONE;
        for (size_t other = 0; other < s.rows; ++other) {
            if (alike(s, drawn, other) == width) return NONE;
        }
        return (width == 1 && !object) || alike(s, drawn, drawn) * 2 >= width ? drawn : NONE;
    }

    template <typename Is> static size_t nearest(size_t count, size_t row, const Is &is) {
        for (size_t by = 0; by <= std::max(row, count); ++by) {
            if (by <= row && row - by < count && is(row - by)) return row - by;
            if (row + by < count && is(row + by)) return row + by;
        }
        return NONE;
    }

    /// How many of the values that the page shows of what was drawn as row `drawn` are so of row `row` now, of the fields in
    /// `only` if there are any.
    size_t alike(Shown &s, size_t row, size_t drawn, const std::vector<size_t> &only = {}) {
        const Place at = engine.row(s.at, row);
        const size_t width = std::max<size_t>(s.fields.size(), 1);
        const Object record = s.of_records ? engine.record(at) : Object();
        size_t same = 0;
        for (size_t i = 0; i < (only.empty() ? width : only.size()); ++i) {
            const size_t f = only.empty() ? i : only[i];
            if (s.of_records) {
                read_field(s.fields[f], record);
            } else {
                engine.read(at, now);
            }
            if (now == s.cells[drawn * width + f].value) ++same;
        }
        return same;
    }

    static void answer(const RuinCall *call, RuinAnswer *answer, void *data) {
        const Called &c = *static_cast<const Called *>(data);
        if (!c.method) {
            ruin_answer_text(answer, ""); // Said once, as the page was bound.
            return;
        }
        ByName &of = *c.of;
        std::vector<Argument> arguments(call->arg_count);
        for (size_t i = 0; i < call->arg_count; ++i) {
            // It's asked as the page is given its values, so a record's row is where it is.
            const RuinModelValue &given = call->args[i];
            arguments[i].value.read(given);
            if (given.kind != RUIN_VALUE_RECORD) continue;
            const Shown *s = of.shown_as(std::string(given.text.ptr, given.text.len));
            if (!s || !s->member) continue;
            const size_t row = static_cast<size_t>(given.number);
            if (s->holds == Holds::List && row >= of.engine.count(s->at)) continue;
            arguments[i].is_record = true;
            arguments[i].place = s->holds == Holds::List ? of.engine.row(s->at, row) : s->at;
        }
        Value value;
        std::string wrong;
        if (of.engine.call(*c.method, of.game.at, arguments, value, wrong)) {
            if (c.asked_again()) of.answers += std::hash<std::string>()(value.to_text());
            ruin_answer_set(answer, value.view());
        } else {
            ruin_answer_fail(answer, wrong);
        }
    }

    // Showing its values.

    void show() {
        for (auto &s : shown) show(*s);
    }

    void show(Shown &s) {
        s.changed.clear();
        s.at = Place();
        if (s.member) s.at = s.member->method ? engine.work_out(*s.member, game.at) : Place{s.member->member, game.at};
        const Holds has = s.member ? s.member->holds : Holds::Other;
        size_t cell = 0;
        s.objects.clear();
        const RuinStr name{s.name.c_str(), s.name.size()};
        RuinChange change = RUIN_UNCHANGED;
        if (s.holds == Holds::List) {
            const size_t count = has == Holds::List ? engine.count(s.at) : 0;
            for (size_t row = 0; row < count; ++row) {
                const Place at = engine.row(s.at, row);
                show_row(s, at, s.of_records, cell);
            }
            const bool whole = !s.given || count != s.rows || s.changed.size() > count / 2 + 1;
            s.rows = count;
            s.cells.resize(cell);
            const size_t width = std::max<size_t>(s.fields.size(), 1);
            if (whole) {
                fill(s);
                change = ruin_model_set_list(model, name, names.data(), names.size(), values.data(), count);
            } else {
                for (size_t at : s.changed) {
                    const RuinStr field = s.fields.empty() ? RuinStr{"", 0} : ruin_str(s.fields[at % width].name.c_str());
                    change = ruin_model_set_list_value(model, name, at / width, field, s.cells[at].value.view());
                    if (change == RUIN_CHANGE_FAILED) break;
                }
            }
        } else if (s.holds == Holds::Record) {
            const bool there = has == Holds::Record && show_row(s, s.at, true, cell);
            if (!s.given || there != s.there || !s.changed.empty()) {
                fill(s);
                change = ruin_model_set_record(model, name, names.data(), values.data(), there ? names.size() : 0);
            }
            s.there = there;
        } else {
            if (has == Holds::Value || has == Holds::Record) {
                engine.read(s.at, now);
            } else {
                now.clear();
            }
            keep(s, cell);
            if (!s.given || !s.changed.empty()) {
                s.known.read(s.cells[0].value.view());
                change = ruin_model_set(model, name, s.known.view());
            }
        }
        if (change == RUIN_CHANGE_FAILED) failed(s.name.c_str());
        gave = gave || !s.given || !s.changed.empty();
        s.given = true;
    }

    /// The names of the fields, and every cell, for ruin.h.
    void fill(const Shown &s) {
        names.clear();
        values.clear();
        for (const Field &field : s.fields) names.push_back(RuinStr{field.name.c_str(), field.name.size()});
        for (const Cell &cell : s.cells) values.push_back(cell.value.view());
    }

    /// Reads a row's fields, or the row itself when it's a plain value. False when there's nothing in it.
    bool show_row(Shown &s, Place at, bool is_record, size_t &cell) {
        Object record;
        if (is_record) {
            record = engine.record(at);
            s.objects.push_back(record.stays ? record.at : nullptr);
        }
        if (s.fields.empty()) {
            engine.read(at, now);
            keep(s, cell);
            return true;
        }
        for (Field &field : s.fields) {
            read_field(field, record);
            keep(s, cell);
        }
        return record.at != nullptr;
    }

    /// Reads a field of a record into `now`: nothing, where it has none.
    void read_field(Field &field, Object record) {
        Holds holds = Holds::Other;
        const Place at = field_of(field, record, holds);
        now.clear();
        if (at.member) engine.read(at, now);
    }

    /// Where a field of a record is, and what it holds. Nowhere, where the record has none. `kept`, which says whether what's
    /// set in what has the record is kept, is then that of the field: an object keeps it, whatever gave the page the object.
    Place field_of(Field &field, Object record, Holds &holds, bool *kept = nullptr) {
        Place at;
        for (Field::Step &step : field.steps) {
            if (at.member) record = engine.record(at);
            if (!record.at || !record.type) return Place();
            if (kept && record.stays) *kept = true;
            const std::vector<Member> &all = members_of(record.type);
            if (step.type != record.type) find_step(field, step, record.type, all, &step == &field.steps.back());
            if (step.member == NONE) return Place();
            const Member &member = all[step.member];
            at = member.method ? engine.work_out(member, record.at) : Place{member.member, record.at};
            holds = member.holds;
            if (kept) *kept = *kept && member.can_set;
        }
        return at;
    }

    void find_step(const Field &field, Field::Step &step, const void *type, const std::vector<Member> &in, bool last) {
        step.type = type;
        step.member = NONE;
        if (field.name == WHOLE) return;
        step.member = find_member(in, step.name);
        if (step.member == NONE) {
            say(field.place, "." + field.name, missing(engine.name_of(type) + " has no " + pascal(step.name), step.name, in));
            return;
        }
        const Holds holds = in[step.member].holds;
        const char *wrong = holds == Holds::Other || holds == Holds::List ? " is of a type that a page can't show"
                            : !last && holds != Holds::Record             ? " has no fields"
                                                                          : nullptr;
        if (!wrong) return;
        say(field.place, "." + field.name, engine.name_of(type) + "::" + in[step.member].name + wrong);
        step.member = NONE;
    }

    const std::vector<Member> &members_of(const void *type) {
        for (const auto &t : types) {
            if (t->type == type) return t->members;
        }
        types.push_back(std::make_unique<Type>());
        types.back()->type = type;
        engine.members_of(type, types.back()->members);
        return types.back()->members;
    }

    void keep(Shown &s, size_t &at) {
        if (at == s.cells.size()) s.cells.emplace_back();
        Cell &cell = s.cells[at];
        if (!cell.given || cell.value != now) {
            std::swap(cell.value, now);
            cell.given = true;
            s.changed.push_back(at);
        }
        ++at;
    }

    /// Sets what someone typed. What the class makes of it is on the page at the next flush.
    void take_typed(Shown &s) {
        if (!s.edited || s.holds != Holds::Value || !s.member || s.member->holds != Holds::Value || !s.member->can_set) return;
        RuinModelValue typed;
        if (ruin_model_get(model, RuinStr{s.name.c_str(), s.name.size()}, &typed) != RUIN_OK) return;
        now.read(typed);
        if (now == s.known) return;
        s.known = now;
        const Place at{s.member->member, game.at};
        const Value before = s.cells[0].value;
        // Half of a number, say, isn't taken: the field keeps it, and the class what it had.
        if (!engine.write(at, s.known)) return;
        // So the page is given it only if the class made something else of it: 1.50 isn't made 1.5 while it's typed.
        s.cells[0].value = as(s.known, before);
    }

    /// Sets what someone typed in a field of a record or of a list's item, or in an item that's a plain value.
    void take_edit(const RuinOrigin &from, const RuinModelValue &typed) {
        Shown *s = shown_as(std::string(from.name.ptr, from.name.len));
        if (!s || s->holds == Holds::Value || !s->member || s->member->holds != s->holds) return;
        const size_t width = std::max<size_t>(s->fields.size(), 1);
        size_t f = 0;
        while (f < s->fields.size() && !same_text(from.field, s->fields[f].name)) ++f;
        const size_t cell = from.row * width + f;
        if (f == width || cell >= s->cells.size()) return;
        Value value;
        value.read(typed);
        const Value before = s->cells[cell].value;
        Place at = s->at;
        bool kept = s->member->can_set;
        if (s->holds == Holds::List) {
            const auto key = key_of(*s, [this](size_t k, RuinStr &name) { return ruin_model_edit_key(model, k, &name); });
            const size_t row = find_row(*s, from.row, key);
            if (row == NONE) {
                // The game has taken it from its list since it was drawn, and the page does at the next flush.
                s->cells[cell].value = as(value, before);
                return;
            }
            at = engine.row(at, row);
            kept = kept && engine.can_set_rows(*s->member);
        }
        if (!s->fields.empty()) {
            Holds holds = Holds::Other;
            at = field_of(s->fields[f], engine.record(at), holds, &kept);
            if (!at.member || holds != Holds::Value) return;
        }
        if (!kept) {
            const Field *field = s->fields.empty() ? nullptr : &s->fields[f];
            say(field ? field->place : std::string(), s->name + (field ? "." + field->name : std::string()),
                "can't be set, so what's typed there is lost");
            return;
        }
        // As in `take_typed`.
        if (engine.write(at, value)) s->cells[cell].value = as(value, before);
    }

    /// What was typed as the member has it: a number typed in a field of text is a number there.
    static Value as(const Value &typed, const Value &like) {
        Value out;
        double number = 0;
        switch (like.kind) {
        case Value::Kind::Bool: out.set_bool(typed.is_true()); break;
        case Value::Kind::Number:
            if (typed.to_number(number)) {
                like.single ? out.set_float(static_cast<float>(number)) : out.set_number(number);
            }
            break;
        default: {
            const std::string text = typed.to_text();
            out.set_text(text.data(), text.size());
        }
        }
        return out;
    }
};

} // namespace ruin

#endif // RUIN_BY_NAME_HPP
