// A page whose values and methods are those of a C++ object, found by their names with ruin_by_name.hpp. An engine that
// knows its classes' members while the game runs tells Ruin of them in one class like `Tables` here, and its games then
// register nothing. This one's knowledge is tables made by hand, which a real engine generates.
//
// It runs the page of docs/binding.md and checks what it shows.
#include "ruin_by_name.hpp"

#include <iterator>
#include <map>

namespace {

// An engine's reflection ----------------------------------------------------------------------------------------------

enum class Type { Int, Byte, Float, Bool, Text, Struct, Pointer, List, Other };

struct Class;

struct Field {
    const char *name;
    Type type;
    size_t offset;
    /// Of a struct, a pointer or a list of them.
    const Class *of;
    /// Of a list, or a map, whose rows are its entries.
    const Field *row;
    size_t (*count)(const void *list);
    void *(*row_at)(void *list, size_t row);
};

struct Function {
    const char *name;
    const char *written;
    size_t takes;
    bool (*run)(void *object, const std::vector<ruin::Argument> &with, ruin::Value &answer, std::string &wrong);
    bool is_static = false;
};

struct Class {
    const char *name;
    std::vector<Field> fields;
    std::vector<Function> functions;
};

/// What Ruin asks an engine.
class Tables : public ruin::Reflection {
public:
    std::string name_of(const void *type) override { return static_cast<const Class *>(type)->name; }

    void members_of(const void *type, std::vector<ruin::Member> &out) override {
        for (const Field &f : static_cast<const Class *>(type)->fields) {
            ruin::Member member;
            member.name = f.name;
            member.member = &f;
            member.holds = holds(f);
            member.is_bool = f.type == Type::Bool;
            member.can_set = f.name != std::string("Key"); // A map finds its entries by those.
            out.push_back(member);
        }
        // A method that takes nothing and returns something could be one too, with `Member::method`.
    }

    void methods_of(const void *type, std::vector<ruin::Method> &out) override {
        for (const Function &f : static_cast<const Class *>(type)->functions) {
            out.push_back({f.name, &f, f.takes, f.written, f.is_static});
        }
    }

    std::string declare_member(const std::string &name) override { return "int " + name + ";"; }

    std::string declare_method(const std::string &name, size_t takes, bool handler) override {
        std::string with;
        for (size_t i = 0; i < takes; ++i) with += (i ? ", int " : "int ") + std::string(1, static_cast<char>('a' + i));
        return (handler ? "void " : "std::string ") + name + "(" + with + ");";
    }

    ruin::Place work_out(const ruin::Member &, void *) override { return {}; }

    void read(ruin::Place place, ruin::Value &out) override {
        const Field &f = *static_cast<const Field *>(place.member);
        void *at = static_cast<char *>(place.in) + f.offset;
        switch (f.type) {
        case Type::Int: out.set_number(*static_cast<int *>(at)); break;
        case Type::Byte: out.set_number(*static_cast<uint8_t *>(at)); break;
        case Type::Float: out.set_float(*static_cast<float *>(at)); break;
        case Type::Bool: out.set_bool(*static_cast<bool *>(at)); break;
        case Type::Text: {
            const std::string &text = *static_cast<std::string *>(at);
            out.set_text(text.data(), text.size());
            break;
        }
        case Type::Pointer: out.set_bool(*static_cast<void **>(at) != nullptr); break;
        default: out.clear(); break;
        }
    }

    bool write(ruin::Place place, const ruin::Value &value) override {
        const Field &f = *static_cast<const Field *>(place.member);
        void *at = static_cast<char *>(place.in) + f.offset;
        switch (f.type) {
        case Type::Int: return value.to(*static_cast<int *>(at));
        case Type::Byte: return value.to(*static_cast<uint8_t *>(at));
        case Type::Float: return value.to(*static_cast<float *>(at));
        case Type::Bool: *static_cast<bool *>(at) = value.is_true(); return true;
        case Type::Text: *static_cast<std::string *>(at) = value.to_text(); return true;
        default: return false;
        }
    }

    ruin::Object record(ruin::Place place) override {
        const Field &f = *static_cast<const Field *>(place.member);
        void *at = static_cast<char *>(place.in) + f.offset;
        const bool points = f.type == Type::Pointer;
        return {f.of, points ? *static_cast<void **>(at) : at, points};
    }

    ruin::Holds rows_hold(const ruin::Member &list) override { return holds(*static_cast<const Field *>(list.member)->row); }

    size_t count(ruin::Place list) override {
        const Field &f = *static_cast<const Field *>(list.member);
        return f.count(static_cast<char *>(list.in) + f.offset);
    }

    ruin::Place row(ruin::Place list, size_t row) override {
        const Field &f = *static_cast<const Field *>(list.member);
        return {f.row, f.row_at(static_cast<char *>(list.in) + f.offset, row)};
    }

    bool call(const ruin::Method &method, void *object, const std::vector<ruin::Argument> &with, ruin::Value &answer,
        std::string &wrong) override {
        return static_cast<const Function *>(method.method)->run(object, with, answer, wrong);
    }

private:
    static ruin::Holds holds(const Field &f) {
        switch (f.type) {
        case Type::Struct:
        case Type::Pointer: return ruin::Holds::Record;
        case Type::List: return ruin::Holds::List;
        case Type::Other: return ruin::Holds::Other;
        default: return ruin::Holds::Value;
        }
    }
};

// A game --------------------------------------------------------------------------------------------------------------

struct Item {
    std::string name;
    int price;
};

struct Shop {
    std::string name = "Ada";
    int gold = 25;
    std::vector<Item> items = {{"Lamp", 12}, {"Map", 40}, {"Rope", 5}};
    std::vector<std::string> notes = {"Closed on Sundays"};
    float max_speed = 0.1f;
    bool bOpen = true;
    uint8_t volume = 40;
    Item best = {"Crown", 900};
    Item *chosen = nullptr;
    int stock = 0; // Its type here is one no page can show.
    std::map<std::string, int> prices = {{"Oil", 4}, {"Ink", 9}};
    std::map<std::string, Item> shelf = {{"a", {"Axe", 7}}, {"b", {"Saw", 8}}};
    Item twins[2] = {{"Dove", 3}, {"Dove", 3}};
    std::vector<Item *> cages = {&twins[0], &twins[1]};
    std::string did;
    ruin::ByName **page = nullptr;

    std::string money(int n) const { return std::to_string(n) + " g"; }
    bool can_buy(int price) const { return price <= gold; }
    static std::string shout(const std::string &text) { return text + "!"; }
    void buy(size_t row) {
        gold -= items[row].price;
        items.erase(items.begin() + static_cast<std::ptrdiff_t>(row));
    }
    void close() {
        delete *page;
        *page = nullptr;
    }
};

template <typename L> size_t count_of(const void *list) { return static_cast<const L *>(list)->size(); }
template <typename L> void *row_of(void *list, size_t row) {
    return &*std::next(static_cast<L *>(list)->begin(), static_cast<std::ptrdiff_t>(row));
}

// What an engine's build would write. `offsetof` is for these classes too in every compiler of note.
#if defined(__GNUC__)
#pragma GCC diagnostic ignored "-Winvalid-offsetof"
#endif
const Class ITEM = {"Item",
    {{"Name", Type::Text, offsetof(Item, name), nullptr, nullptr, nullptr, nullptr},
        {"Price", Type::Int, offsetof(Item, price), nullptr, nullptr, nullptr, nullptr}},
    {}};
const Field ITEM_ROW = {"", Type::Struct, 0, &ITEM, nullptr, nullptr, nullptr};
const Field TEXT_ROW = {"", Type::Text, 0, nullptr, nullptr, nullptr, nullptr};
const Field CAGE_ROW = {"", Type::Pointer, 0, &ITEM, nullptr, nullptr, nullptr};
// A map's entries are records with a Key and a Value.
using Prices = std::map<std::string, int>;
using Shelf = std::map<std::string, Item>;
const Class PRICE = {"Prices",
    {{"Key", Type::Text, offsetof(Prices::value_type, first), nullptr, nullptr, nullptr, nullptr},
        {"Value", Type::Int, offsetof(Prices::value_type, second), nullptr, nullptr, nullptr, nullptr}},
    {}};
const Class SHELVED = {"Shelf",
    {{"Key", Type::Text, offsetof(Shelf::value_type, first), nullptr, nullptr, nullptr, nullptr},
        {"Value", Type::Struct, offsetof(Shelf::value_type, second), &ITEM, nullptr, nullptr, nullptr}},
    {}};
const Field PRICE_ROW = {"", Type::Struct, 0, &PRICE, nullptr, nullptr, nullptr};
const Field SHELF_ROW = {"", Type::Struct, 0, &SHELVED, nullptr, nullptr, nullptr};
/// A method's parameter, as an engine's own code would read it.
template <typename T>
bool read_number(const ruin::Argument &given, const Function &method, const char *takes, T &out, std::string &wrong);
/// How often the page asked for what a method answers.
int asked = 0, shouted = 0;
extern const Class SHOP;
const Class SHOP = {"Shop",
    {{"Name", Type::Text, offsetof(Shop, name), nullptr, nullptr, nullptr, nullptr},
        {"Gold", Type::Int, offsetof(Shop, gold), nullptr, nullptr, nullptr, nullptr},
        {"Items", Type::List, offsetof(Shop, items), nullptr, &ITEM_ROW, count_of<std::vector<Item>>, row_of<std::vector<Item>>},
        {"Notes", Type::List, offsetof(Shop, notes), nullptr, &TEXT_ROW, count_of<std::vector<std::string>>,
            row_of<std::vector<std::string>>},
        {"Prices", Type::List, offsetof(Shop, prices), nullptr, &PRICE_ROW, count_of<Prices>, row_of<Prices>},
        {"Shelf", Type::List, offsetof(Shop, shelf), nullptr, &SHELF_ROW, count_of<Shelf>, row_of<Shelf>},
        {"Cages", Type::List, offsetof(Shop, cages), nullptr, &CAGE_ROW, count_of<std::vector<Item *>>,
            row_of<std::vector<Item *>>},
        {"MaxSpeed", Type::Float, offsetof(Shop, max_speed), nullptr, nullptr, nullptr, nullptr},
        {"bOpen", Type::Bool, offsetof(Shop, bOpen), nullptr, nullptr, nullptr, nullptr},
        {"Volume", Type::Byte, offsetof(Shop, volume), nullptr, nullptr, nullptr, nullptr},
        {"Best", Type::Struct, offsetof(Shop, best), &ITEM, nullptr, nullptr, nullptr},
        {"Chosen", Type::Pointer, offsetof(Shop, chosen), &ITEM, nullptr, nullptr, nullptr},
        {"Stock", Type::Other, offsetof(Shop, stock), nullptr, nullptr, nullptr, nullptr}},
    {{"Money", "Shop::Money(int n)", 1,
         [](void *shop, const std::vector<ruin::Argument> &with, ruin::Value &answer, std::string &wrong) {
             int n = 0;
             if (!read_number(with[0], SHOP.functions[0], "an int", n, wrong)) return false;
             const std::string text = static_cast<Shop *>(shop)->money(n);
             answer.set_text(text.data(), text.size());
             return true;
         }},
        {"Buy", "Shop::Buy(size_t row)", 1,
            [](void *shop, const std::vector<ruin::Argument> &with, ruin::Value &, std::string &wrong) {
                size_t row = 0;
                if (!read_number(with[0], SHOP.functions[1], "a number", row, wrong)) return false;
                static_cast<Shop *>(shop)->buy(row);
                return true;
            }},
        {"Praise", "Shop::Praise(Item &item)", 1,
            [](void *, const std::vector<ruin::Argument> &with, ruin::Value &, std::string &wrong) {
                Tables engine;
                const ruin::Object item = with[0].is_record ? engine.record(with[0].place) : ruin::Object();
                if (item.type != &ITEM) {
                    const Function &f = SHOP.functions[2];
                    wrong = ruin::wrong_argument(engine, with[0], {f.name, &f, f.takes, f.written}, "an Item", false);
                    return false;
                }
                static_cast<Item *>(item.at)->name += "!";
                return true;
            }},
        {"Note", "Shop::Note(std::string text)", 1,
            [](void *shop, const std::vector<ruin::Argument> &with, ruin::Value &, std::string &) {
                static_cast<Shop *>(shop)->did += with[0].value.to_text() + ";";
                return true;
            }},
        {"CanBuy", "Shop::CanBuy(int price)", 1,
            [](void *shop, const std::vector<ruin::Argument> &with, ruin::Value &answer, std::string &wrong) {
                int price = 0;
                if (!read_number(with[0], SHOP.functions[4], "an int", price, wrong)) return false;
                asked++;
                answer.set_bool(static_cast<Shop *>(shop)->can_buy(price));
                return true;
            }},
        {"Shout", "static Shop::Shout(std::string text)", 1,
            [](void *, const std::vector<ruin::Argument> &with, ruin::Value &answer, std::string &) {
                shouted++;
                const std::string text = Shop::shout(with[0].value.to_text());
                answer.set_text(text.data(), text.size());
                return true;
            },
            true},
        {"Close", "Shop::Close()", 0,
            [](void *shop, const std::vector<ruin::Argument> &, ruin::Value &, std::string &) {
                static_cast<Shop *>(shop)->close();
                return true;
            }},
        // Two of one name, as C++ has them.
        {"Money", "Shop::Money(int n, std::string sign)", 2,
            [](void *, const std::vector<ruin::Argument> &with, ruin::Value &answer, std::string &) {
                const std::string text = with[0].value.to_text() + with[1].value.to_text();
                answer.set_text(text.data(), text.size());
                return true;
            }},
        {"Close", "Shop::Close(std::string why)", 1,
            [](void *shop, const std::vector<ruin::Argument> &with, ruin::Value &, std::string &) {
                static_cast<Shop *>(shop)->did += "closed " + with[0].value.to_text() + ";";
                return true;
            }},
        {"NameOf", "Shop::NameOf(const Item &item)", 1,
            [](void *, const std::vector<ruin::Argument> &with, ruin::Value &answer, std::string &) {
                const std::string &name = static_cast<const Item *>(Tables().record(with[0].place).at)->name;
                answer.set_text(name.data(), name.size());
                return true;
            }}}};

template <typename T>
bool read_number(const ruin::Argument &given, const Function &method, const char *takes, T &out, std::string &wrong) {
    if (!given.is_record && given.value.to(out)) return true;
    Tables engine;
    wrong = ruin::wrong_argument(engine, given, {method.name, &method, method.takes, method.written}, takes, true);
    return false;
}

// The checks ----------------------------------------------------------------------------------------------------------

int failures = 0;

void check(const std::string &is, const std::string &wanted, int line) {
    if (is == wanted) return;
    std::fprintf(stderr, "by_name.cpp:%d: \"%s\", not \"%s\"\n", line, is.c_str(), wanted.c_str());
    failures++;
}
#define CHECK(is, wanted) check(is, wanted, __LINE__)

const char *const PAGE = R"html(<body style="margin: 0; font: 16px sans-serif">
<p id="gold">{{name}} has {{money(gold)}}</p>
<ul id="items">{{for item, row in items}}<li>{{item.name}}: {{money(item.price)}}
  <button id="{{item.name}}" on:activated="{{buy(row)}}">Buy</button></li>{{/for}}</ul>
<p id="notes">{{for note in notes}}<span>{{note}}</span>{{/for}}</p>
<p id="values">{{max_speed}} {{maxSpeed}} {{open ? 'open' : 'shut'}} {{best.name}} {{chosen ? 'chosen:' : ''}} {{chosen.name}}|{{items}}</p>
<input id="name" value="{{name}}"><input id="volume" value="{{volume}}">
<button id="close" on:activated="{{close()}}">Close</button>
</body>)html";

/// A page, its shop, and the three steps of a frame.
struct Game {
    Tables engine;
    Shop shop;
    std::vector<std::string> problems;
    RuinDocument *page;
    ruin::ByName *binding;

    explicit Game(const char *html) : page(ruin_document_from_html(html)) {
        shop.page = &binding;
        binding = new ruin::ByName(
            engine, page, {&SHOP, &shop}, [this](const std::string &line) { problems.push_back(line); });
        frame();
    }
    ~Game() {
        delete binding;
        ruin_document_free(page);
    }
    Game(const Game &) = delete;
    Game &operator=(const Game &) = delete;

    void frame() {
        if (!binding || !binding->take_events()) return;
        binding->flush();
        ruin_document_update(page, 600, 600, 1);
    }
    RuinNode find(const char *id) { return ruin_document_element(page, id); }
    std::string text(const char *id) {
        const RuinStr text = ruin_document_text_content(page, find(id));
        std::string out;
        for (const char c : std::string(text.ptr, text.len)) {
            if (c != '\n' && !(c == ' ' && (out.empty() || out.back() == ' '))) out += c;
        }
        while (!out.empty() && out.back() == ' ') out.pop_back();
        return out;
    }
    void press(const char *id) {
        ruin_document_focus(page, 1, find(id));
        ruin_document_key(page, "Enter", "", RUIN_PRESS_DOWN, 0);
        ruin_document_key(page, "Enter", "", RUIN_PRESS_UP, 0);
        frame();
    }
    void type(const char *id, const char *text) {
        ruin_document_focus(page, 1, find(id));
        ruin_document_key(page, "a", "", RUIN_PRESS_DOWN, RUIN_MOD_CTRL);
        ruin_document_text(page, text);
        frame();
    }
    std::string said() {
        std::string all;
        for (const std::string &line : problems) all += line + "\n";
        problems.clear();
        return all;
    }
};

void shows_an_object() {
    Game game(PAGE);
    CHECK(game.said(), "");
    CHECK(game.text("gold"), "Ada has 25 g");
    CHECK(game.text("items"), "Lamp: 12 g BuyMap: 40 g BuyRope: 5 g Buy");
    CHECK(game.text("notes"), "Closed on Sundays");
    CHECK(game.text("values"), "0.1 0.1 open Crown |3");

    // What changes is on the page a frame later, and nobody has to say so.
    game.shop.items[1].price = 7;
    game.shop.bOpen = false;
    game.shop.chosen = &game.shop.best;
    game.shop.notes.push_back(", nor today");
    game.frame();
    CHECK(game.text("items"), "Lamp: 12 g BuyMap: 7 g BuyRope: 5 g Buy");
    CHECK(game.text("values"), "0.1 0.1 shut Crown chosen: Crown|3");
    CHECK(game.text("notes"), "Closed on Sundays, nor today");

    game.press("Lamp");
    CHECK(game.text("gold"), "Ada has 13 g");
    CHECK(game.text("items"), "Map: 7 g BuyRope: 5 g Buy");
    game.shop.items.clear();
    game.shop.chosen = nullptr;
    game.frame();
    CHECK(game.text("items"), "");
    CHECK(game.text("values"), "0.1 0.1 shut Crown |0");
    CHECK(game.said(), "");
}

/// Two methods may have one name, and a call that fits neither takes nothing from those that fit.
void tells_methods_apart() {
    Game game(R"html(<body style="margin: 0; font: 16px sans-serif">
<p id="gold">{{money(gold)}} {{money(gold, '!')}} {{money(gold, 1, 2)}}|</p>
<button id="why" on:activated="{{close('early')}}">Close</button>
<button id="close" on:activated="{{close()}}">Close</button></body>)html");
    const std::string said = game.said();
    CHECK(said.find("`money()`: it's given 3 values here") != std::string::npos ? "said" : said, "said");
    CHECK(game.text("gold"), "25 g 25! |");
    game.press("why");
    CHECK(game.shop.did, "closed early;");
    CHECK(game.binding ? "open" : "closed", "open");
    game.press("close");
    CHECK(game.binding ? "open" : "closed", "closed");
}

/// A method may go by what the page never names, and what it says is on the page a frame later.
void asks_methods_again() {
    Game game(R"html(<body style="margin: 0; font: 16px sans-serif">
<p id="items">{{for item in items}}<span>{{item.name}} {{can_buy(item.price) ? 'yes' : 'no'}};</span>{{/for}}</p>
<p id="shout">{{shout(name)}}</p></body>)html");
    CHECK(game.said(), "");
    CHECK(game.text("items"), "Lamp yes;Map no;Rope yes;");
    game.shop.gold = 6;
    CHECK(game.binding->flush() ? "changed" : "the same", "changed");
    CHECK(game.text("items"), "Lamp no;Map no;Rope yes;");
    asked = 0;
    CHECK(game.binding->flush() ? "changed" : "the same", "the same");
    CHECK(std::to_string(asked), "3");
    // A static one goes by its arguments alone.
    CHECK(std::to_string(shouted), "1");
    CHECK(game.text("shout"), "Ada!");
    CHECK(game.said(), "");
}

/// What's pressed is what was drawn, though the game has changed its list since.
void presses_what_was_drawn() {
    Game game(PAGE);
    game.shop.items.erase(game.shop.items.begin());
    game.press("Rope");
    CHECK(game.text("items"), "Map: 40 g Buy");
    game.shop.items = {{"Lamp", 12}, {"Rope", 5}, {"Map", 40}};
    game.frame();
    // It's gone, with another in its place.
    game.shop.items.erase(game.shop.items.begin() + 1);
    game.press("Rope");
    CHECK(game.text("items"), "Lamp: 12 g BuyMap: 40 g Buy");
    // It's cheaper, and still that one.
    game.shop.items[0].price = 2;
    game.press("Lamp");
    CHECK(game.text("items"), "Map: 40 g Buy");
    CHECK(game.said(), "");
}

/// `items[1]` is the second item, and `items.length` how many there are.
void reads_one_place_in_a_list() {
    Game game(R"html(<body style="margin: 0; font: 16px sans-serif">
<p id="items">{{items.length}} {{items[1].name}} {{items[3].name ?? 'none'}} {{notes[0]}}</p>
<button id="praise" on:activated="{{praise(items[1])}}">Praise</button>
</body>)html");
    CHECK(game.text("items"), "3 Map none Closed on Sundays");
    game.press("praise");
    CHECK(game.text("items"), "3 Map! none Closed on Sundays");
    game.shop.items = {{"Rope", 5}};
    game.frame();
    CHECK(game.text("items"), "1 none Closed on Sundays");
    CHECK(game.said(), "");
}

/// In a list with a `data-key`, the key alone says which item was pressed.
void presses_go_by_the_key() {
    Game game(R"html(<body style="margin: 0; font: 16px sans-serif">
<p id="items">{{for item, i in items key item.name}}<button id="{{item.name}}" on:activated="{{buy(i)}}">{{item.name}} {{item.price}};</button>{{/for}}</p>
</body>)html");
    CHECK(game.said(), "");
    // The same item, with another price and in another place.
    game.shop.items = {{"Map", 40}, {"Lamp", 12}, {"Rope", 9}};
    game.press("Rope");
    CHECK(game.text("items"), "Map 40;Lamp 12;");
    // Another in its row, which has its price.
    game.shop.items = {{"Map", 40}, {"Lamp 2", 12}};
    game.press("Lamp");
    CHECK(game.text("items"), "Map 40;Lamp 2 12;");
    CHECK(game.said(), "");
}

/// A key that a method makes of the whole item goes by the item: an object itself, and a struct that shows the same.
void presses_go_by_the_whole_item() {
    Game game(R"html(<body style="margin: 0; font: 16px sans-serif">
<p id="items">{{for item, i in items key name_of(item)}}<button id="{{item.name}}" on:activated="{{buy(i)}}">{{item.name}} {{item.price}};</button>{{/for}}</p>
<p id="cages">{{for bird, i in cages key name_of(bird)}}<button id="{{'cage-' + i}}" on:activated="{{praise(bird)}}">{{bird.name}} {{bird.price}};</button>{{/for}}</p>
</body>)html");
    CHECK(game.said().find("two records") == std::string::npos ? "" : "same key", "same key"); // The two doves.
    game.shop.items = {{"Rope", 5}, {"Lamp", 12}};
    game.press("Lamp");
    CHECK(game.text("items"), "Rope 5;");
    // One that's like it.
    game.shop.items = {{"Rope 2", 5}};
    game.press("Rope");
    CHECK(game.text("items"), "Rope 2 5;");
    game.shop.twins[1].price = 99;
    game.press("cage-1");
    CHECK(game.text("cages"), "Dove 3;Dove! 99;");
    Item another = {"Dove 2", 99};
    game.shop.cages[1] = &another;
    game.press("cage-1");
    CHECK(game.text("cages"), "Dove 3;Dove 2 99;");
    CHECK(game.said(), "");
}

/// So does a press whose handler is given a plain value: it's the one that was drawn, whatever the key's method says of the
/// list as it is now.
void a_key_from_a_method_keeps_what_was_drawn() {
    for (const char *key : {"name_of(item)", "item.name"}) {
        const std::string page = std::string(R"html(<body style="margin: 0; font: 16px sans-serif">
<p id="items">{{for item in items key )html") + key +
                                 R"html(}}<button id="{{item.name}}" on:activated="{{note(item.name)}}">{{item.name}}</button>{{/for}}</p></body>)html";
        const auto pressed = [&page](std::vector<Item> now) {
            Game game(page.c_str());
            game.shop.items = std::move(now);
            game.press("Map");
            CHECK(game.said(), "");
            return game.shop.did;
        };
        CHECK(pressed({{"Lamp", 12}, {"Map", 40}, {"Rope", 5}}), "Map;");
        CHECK(pressed({{"Map", 40}, {"Rope", 5}}), "Map;");
        CHECK(pressed({{"Lamp", 12}, {"Rope", 5}, {"Map", 40}}), "Map;");
        CHECK(pressed({{"Bell", 1}, {"Lamp", 12}, {"Map", 40}, {"Rope", 5}}), "Map;");
        CHECK(pressed({{"Lamp", 12}, {"Chart", 40}, {"Rope", 5}}), "Map;");
    }
}

const char *const STOCK = R"html(<body style="margin: 0; font: 16px sans-serif">
<p id="prices">{{for e in prices}}<button id="{{e.key}}" on:activated="{{note(e.key)}}">{{e.key}} {{e.value}}</button>{{/for}}</p>
<p id="shelf">{{for e in shelf}}<button id="{{e.key}}" on:activated="{{praise(e.value)}}">{{e.value.name}} {{e.value.price}}</button>{{/for}}</p>
<p id="cages">{{for bird, i in cages}}<button id="{{'cage-' + i}}" on:activated="{{praise(bird)}}">{{bird.name}}</button>{{/for}}</p>
<p id="notes">{{for n in notes}}<button id="{{'note'}}" on:activated="{{note(n)}}">{{n}}</button>{{/for}}</p>
<p>{{for item in items}}<button id="{{item.name}}" on:activated="{{buy(item)}}">{{item.name}}</button>{{/for}}</p>
</body>)html";

/// An item is itself: a number, a text, a struct, an object, or the entry of a map.
void gives_the_item_itself() {
    Game game(STOCK);
    CHECK(game.said(), "");
    CHECK(game.text("prices"), "Ink 9Oil 4");
    CHECK(game.text("shelf"), "Axe 7Saw 8");
    game.press("Oil");
    game.press("note");
    CHECK(game.shop.did, "Oil;Closed on Sundays;");
    // An entry is found by what the page shows of it.
    game.shop.shelf["0"] = {"Hoe", 1};
    game.press("b");
    CHECK(game.shop.shelf["b"].name, "Saw!");
    CHECK(game.text("shelf"), "Hoe 1Axe 7Saw! 8");
    // Two that look the same are still two.
    game.shop.cages.erase(game.shop.cages.begin());
    game.press("cage-1");
    CHECK(game.shop.twins[0].name + game.shop.twins[1].name, "DoveDove!");
    CHECK(game.said(), "");
    // A struct isn't its row.
    game.press("Lamp");
    CHECK(game.said(), "`buy()`: was given Item, and Shop::Buy(size_t row) takes a number. For its row, name it, "
                       "{{for item, row in items}}, and give it row\n");
}

/// A method that one place gives too little is still called from another.
void calls_from_where_its_right() {
    Game game(R"html(<button on:activated="{{buy()}}">Buy</button>
{{for item, i in items}}<button id="{{item.name}}" on:activated="{{buy(i)}}">{{item.name}}</button>{{/for}})html");
    CHECK(game.said().find("it's given 0 values here, and Shop::Buy(size_t row) takes 1") != std::string::npos ? "said" : "", "said");
    const size_t before = game.shop.items.size();
    game.press("Lamp");
    CHECK(std::to_string(before - game.shop.items.size()), "1");
}

void takes_what_is_typed() {
    Game game(PAGE);
    game.type("name", "Grace");
    CHECK(game.shop.name, "Grace");
    CHECK(game.text("gold"), "Grace has 25 g");
    game.type("volume", "70");
    CHECK(std::to_string(game.shop.volume), "70");
    // No byte has this, so the shop keeps its own.
    game.type("volume", "700");
    CHECK(std::to_string(game.shop.volume), "70");
    CHECK(game.said(), "");
}

/// What's typed in a list goes to the item that it's typed in, wherever the game has that by then.
void takes_what_is_typed_in_a_list() {
    Game game(R"html(<body style="margin: 0; font: 16px sans-serif">
{{for item, i in items key item.name}}<input id="{{item.name}}" value="{{item.price}}">{{/for}}
{{for item, i in items key item.name}}<input id="{{'name-' + i}}" value="{{item.name}}">{{/for}}
{{for bird, i in cages}}<input id="{{'cage-' + i}}" value="{{bird.name}}">{{/for}}
{{for n in notes}}<input id="note" value="{{n}}">{{/for}}
{{for e in prices}}<input id="{{e.key}}" value="{{e.value}}"><input id="{{'key-' + e.key}}" value="{{e.key}}">{{/for}}
{{for e in shelf}}<input id="{{e.key}}" value="{{e.value.price}}">{{/for}}
<input id="best" value="{{best.name}}"><input id="chosen" value="{{chosen.name}}">
<p id="all">{{for item in items}}{{item.name}} {{item.price}};{{/for}}</p></body>)html");
    CHECK(game.said(), "");
    const auto items = [&game] {
        std::string all;
        for (const Item &item : game.shop.items) all += item.name + " " + std::to_string(item.price) + ";";
        return all;
    };
    game.type("Map", "44");
    CHECK(items(), "Lamp 12;Map 44;Rope 5;");
    CHECK(game.text("all"), "Lamp 12;Map 44;Rope 5;");
    // The game moves it in the frame that it's typed in.
    game.shop.items = {{"Rope", 5}, {"Map", 44}, {"Bell", 1}, {"Lamp", 12}};
    game.type("Lamp", "13");
    CHECK(items(), "Rope 5;Map 44;Bell 1;Lamp 13;");
    CHECK(game.text("all"), "Rope 5;Map 44;Bell 1;Lamp 13;");
    // It's gone, and the one in its place isn't it.
    game.shop.items = {{"Map", 44}, {"Bell", 1}};
    game.type("Rope", "99");
    CHECK(items(), "Map 44;Bell 1;");
    CHECK(game.text("all"), "Map 44;Bell 1;");
    // The key itself.
    game.type("name-1", "Gong");
    CHECK(items(), "Map 44;Gong 1;");
    game.type("Gong", "2");
    CHECK(items(), "Map 44;Gong 2;");

    game.type("cage-1", "Robin");
    CHECK(game.shop.twins[0].name + game.shop.twins[1].name, "DoveRobin");
    game.type("note", "Open");
    CHECK(game.shop.notes[0], "Open");
    game.type("Oil", "6");
    CHECK(std::to_string(game.shop.prices["Oil"]), "6");
    game.type("b", "70");
    CHECK(std::to_string(game.shop.shelf["b"].price), "70");
    game.type("best", "Tiara");
    CHECK(game.shop.best.name, "Tiara");
    game.shop.chosen = &game.shop.twins[0];
    game.frame();
    game.type("chosen", "Wren");
    CHECK(game.shop.twins[0].name, "Wren");
    CHECK(game.said(), "");
    game.type("key-Oil", "Tar");
    CHECK(std::to_string(game.shop.prices.size()) + game.shop.prices.begin()->first, "2Ink");
    CHECK(game.said().find("`prices.key`: can't be set, so what's typed there is lost") != std::string::npos ? "said" : "", "said");
}

void may_close_its_own_page() {
    Game game(PAGE);
    game.press("close");
    CHECK(game.binding ? "open" : "closed", "closed");
}

void says_what_is_wrong() {
    Game game(R"html(<p>{{glod}} {{weather}} {{gold.x}} {{stock}}</p><p>{{money(name)}}</p>
{{for item in items}}<p>{{item.prise}}</p>{{/for}}
{{for e in shelf}}<p>{{e.value.nam}} {{e.key.size}}</p>{{/for}}
{{for item in gold}}<p>{{item}}</p>{{/for}}
<button on:activated="{{sell(1, 2)}}">Sell</button><button on:activated="{{buy()}}">Buy</button>)html");
    std::string said = game.said();
    for (const char *wanted : {"`glod`: Shop has no Glod. Did you mean Gold?",
             "`weather`: Shop has no Weather. It would be: int Weather;", "`gold`: Shop::Gold has no fields",
             "`stock`: Shop::Stock is of a type that a page can't show", "was given \"Ada\", and Shop::Money(int n) takes an int",
             "`.prise`: Item has no Prise. Did you mean Price?", "`gold`: Shop::Gold isn't a list",
             "`.value.nam`: Item has no Nam. Did you mean Name?", "`.key.size`: Shelf::Key has no fields",
             "`sell()`: Shop has no method Sell. It would be: void Sell(int a, int b);",
             "`buy()`: it's given 0 values here, and Shop::Buy(size_t row) takes 1"}) {
        if (said.find(wanted) == std::string::npos) {
            std::fprintf(stderr, "nothing said \"%s\"\n", wanted);
            failures++;
        }
    }
    if (failures) std::fprintf(stderr, "it said:\n%s", said.c_str());
    game.frame();
    CHECK(game.said(), ""); // Once.
}

} // namespace

int main() {
    shows_an_object();
    asks_methods_again();
    tells_methods_apart();
    presses_what_was_drawn();
    reads_one_place_in_a_list();
    presses_go_by_the_key();
    presses_go_by_the_whole_item();
    a_key_from_a_method_keeps_what_was_drawn();
    gives_the_item_itself();
    calls_from_where_its_right();
    takes_what_is_typed();
    takes_what_is_typed_in_a_list();
    may_close_its_own_page();
    says_what_is_wrong();
    if (!failures) std::puts("A page found its values and methods in a C++ object");
    return failures ? 1 : 0;
}
