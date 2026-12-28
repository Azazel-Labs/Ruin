/* A page of markup bindings, its values from C, using only C99: the C of docs/binding.md, whose Rust is
 * crates/ruin/examples/bind/shop.rs. Run it with the page: binding examples/binding/shop.html */
#include "ruin.h"
#include <stdio.h>
#include <string.h>

typedef struct Item { const char *name; int price; } Item;
typedef struct Game { int gold; Item shop[2]; size_t shop_count; } Game;

/* {{money(gold)}} shows what this answers. */
static void money(const RuinCall *call, RuinAnswer *answer, void *data) {
    char text[32];
    (void)data; /* the last argument of ruin_model_function */
    snprintf(text, sizeof text, "%d g", (int)call->args[0].number);
    ruin_answer_text(answer, ruin_str(text));
}

/* data-on-activated="buy(i)" calls this. */
static void buy(Game *game, size_t i) {
    game->gold -= game->shop[i].price;
    game->shop_count--;
    memmove(&game->shop[i], &game->shop[i + 1], (game->shop_count - i) * sizeof(Item));
}

/* The game's values, by their names in markup. What's as it was costs a comparison. A list is a table: its fields'
 * names once, then each row's values in that order. */
static void give(RuinModel *model, const Game *game) {
    RuinStr fields[2];
    RuinModelValue values[2 * 2];
    ruin_model_set(model, RUIN_STR("gold"), ruin_value_number(game->gold));
    fields[0] = RUIN_STR("name");
    fields[1] = RUIN_STR("price");
    for (size_t i = 0; i < game->shop_count; i++) {
        values[2 * i] = ruin_value_text(ruin_str(game->shop[i].name));
        values[2 * i + 1] = ruin_value_number(game->shop[i].price);
    }
    ruin_model_set_list(model, RUIN_STR("shop"), fields, 2, values, game->shop_count);
}

/* Each frame, after its input. */
static void frame(RuinModel *model, RuinDocument *doc, Game *game) {
    RuinCall call;
    ruin_model_take_events(model, doc); /* what was typed goes to `name` */
    while (ruin_model_next_call(model, &call)) {
        if (ruin_str_is(call.name, "buy")) buy(game, (size_t)call.args[0].number);
    }
    give(model, game);
    ruin_model_flush(model, doc);
    ruin_document_update(doc, 400, 300, 1);
}

static bool shows(RuinDocument *doc, const char *id, const char *text) {
    RuinStr s = ruin_document_text_content(doc, ruin_document_element(doc, ruin_str(id)));
    if (ruin_str_is(s, text)) return true;
    fprintf(stderr, "#%s shows \"%.*s\", not \"%s\"\n", id, (int)s.len, s.ptr, text);
    return false;
}

int main(int argc, char **argv) {
    Game game = { 25, { { "Lamp", 12 }, { "Map", 40 } }, 2 };
    RuinDocument *doc = ruin_document_open(ruin_str(argc > 1 ? argv[1] : "examples/binding/shop.html"));
    if (!doc) {
        fprintf(stderr, "%s\n", ruin_last_error().ptr);
        return 1;
    }

    /* Once: every name the page uses, then the page bound to them. */
    RuinModel *model = ruin_model_new(doc);
    ruin_model_set(model, RUIN_STR("name"), ruin_value_text(RUIN_STR("Ada")));
    give(model, &game);
    ruin_model_function(model, RUIN_STR("money"), 1, money, NULL);
    ruin_model_handler(model, RUIN_STR("buy"), 1);
    if (ruin_model_bind(model, doc, 0) != RUIN_OK) {
        fprintf(stderr, "%s\n", ruin_model_problems(model).ptr);
        return 1;
    }

    frame(model, doc, &game);
    bool ok = shows(doc, "title", "Ada's shop") && shows(doc, "gold", "You have 25 g");

    /* The first Buy button, from the keyboard. */
    ruin_document_key(doc, RUIN_STR("Tab"), RUIN_STR("Tab"), RUIN_PRESS_DOWN, 0);
    ruin_document_key(doc, RUIN_STR("Enter"), RUIN_STR("Enter"), RUIN_PRESS_DOWN, 0);
    ruin_document_key(doc, RUIN_STR("Enter"), RUIN_STR("Enter"), RUIN_PRESS_UP, 0);
    frame(model, doc, &game);
    ok = ok && game.shop_count == 1 && shows(doc, "gold", "You have 13 g");

    ruin_model_free(model);
    ruin_document_free(doc);
    if (ok) puts("A page's values from C: passed");
    return ok ? 0 : 1;
}
