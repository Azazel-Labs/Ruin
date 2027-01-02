# Values in markup

A page can say what it shows of the program behind it: `{{gold}}` in its text, `{{if gold > 10}}…{{/if}}` around part of the page.
The program gives each value a name, and changes it whenever it likes; the page follows. It works the same whoever has
the values: Rust, C, C#, [Lua](lua.md), [Python](python.md), Godot or a script.

**Start with your engine.** In most, a class or a script is its page, by the names of its members, with nothing to register:

| | What you write | |
|---|---|---|
| Unity | `class Shop : RuinPage` on a GameObject | [examples/unity](../examples/unity/README.md#your-class-is-the-page) |
| Unreal | `URuinViewBase::ShowPage(this, TEXT("Pages/shop.html"))`, in C++ or a Blueprint | [examples/unreal](../examples/unreal/README.md#your-class-is-the-page) |
| Godot | `extends RuinView` in GDScript, `class Shop : RuinPage` in C# | [GDScript](../examples/godot/README.md#a-page-that-shows-the-games-values), [C#](../examples/godot/README.md#your-class-is-the-page) |
| Bevy | a component with `#[derive(Bind)]` beside the page | [examples/bevy](../examples/bevy/README.md#your-component-is-the-page) |
| Lumina | `Page.Open(this, "Source/shop.html")` | [examples/lumina](../examples/lumina/README.md#your-class-is-the-page) |
| Rust | `#[derive(Bind)]` and `#[calls]` | [below](#rust) |
| C# anywhere else | `Model.Of(doc, shop)` | [csharp.md](csharp.md#values-in-markup) |
| C++ in an engine of your own | `ruin::ByName` | [below](#a-c-engine) |
| Lua | `page:bind { state = game, handlers = { ... } }` | [lua.md](lua.md) |
| Python | `page["gold"] = 25`, `@page.handler` | [python.md](python.md) |
| C, and any other | names given one by one | [below](#c), [other-languages.md](other-languages.md) |

- [How it works](#how-it-works)
- [One page, three programs](#one-page-three-programs): the same shop in Rust, C and a script
- [What markup can say](#what-markup-can-say)
- [Expressions](#expressions): every operator, and what counts as true
- [Lists and records](#lists-and-records)
- [Functions of your own](#functions-of-your-own): `{{money(gold)}}`
- [Handlers](#handlers): `on:activated="{{buy(item.id)}}"`
- [When things run again](#when-things-run-again)
- [When something's wrong](#when-somethings-wrong)
- [What it can't do](#what-it-cant-do)

## How it works

A **model** is a table of names: values, lists, functions and handlers. **Binding** a page to it reads the page's markup
once and notes which names each piece reads. After that there are three steps a frame:

1. **Take events**, after the frame's input: what was typed or picked goes into its value, and handlers are called.
2. **Flush**: each piece of the page that read a value that changed is worked out again. If nothing changed, nothing
   runs.
3. **Update** the document, as for any page.

Values go to the page as they are: text stays text, so a player called `<b>` is shown as `<b>`.

A script does none of this itself. Its host runs the steps, and what's in the script's `state` is what markup reads.

## One page, three programs

The page, [examples/binding/shop.html](../examples/binding/shop.html):

<!-- examples/binding/shop.html -->
```html
<h1 id="title">{{name}}'s shop</h1>
<p id="gold">You have {{money(gold)}}</p>
<ul id="shop">
  {{for item, i in shop}}<li class:dear="{{item.price > gold}}">
    <span>{{i + 1}}. {{item.name}}</span>
    <span>{{money(item.price)}}</span>
    <button on:activated="{{buy(i)}}" disabled="{{item.price > gold}}">Buy</button>
  </li>{{/for}}
</ul>
{{if !shop}}<p id="empty">Sold out</p>{{/if}}
<input id="name" value="{{name}}" aria-label="Your name">
```

### Rust

With the feature `derive`. [The whole program](../crates/ruin/examples/bind/shop.rs) runs with
`cargo run -p ruin --features derive --example bind_shop`.

<!-- crates/ruin/examples/bind/shop.rs -->
```rust
#[derive(Bind)]
struct Shop {
    name: String,
    gold: u32,
    shop: Vec<Item>,
}

#[derive(Bind)]
struct Item {
    name: String,
    price: u32,
}

#[calls]
impl Shop {
    // {{money(gold)}} shows what this returns.
    fn money(gold: u32) -> String {
        format!("{gold} g")
    }

    // on:activated="{{buy(i)}}" calls this.
    fn buy(&mut self, i: usize) {
        self.gold -= self.shop.remove(i).price;
    }
}
```

The page finds what it names in the struct, so there's nothing to register, and nothing to call when a value changes.
With the feature `window` too, `ruin::window::run_game(path, options, shop, |shop, frame| {})` is the rest of the
program. In Bevy, the struct is [a component beside the page](../examples/bevy/README.md#your-component-is-the-page). Anywhere
else, a `PageOf` goes between the two:

<!-- crates/ruin/examples/bind/shop.rs -->
```rust
let page = PageOf::new(&mut doc, &shop);
```

<!-- crates/ruin/examples/bind/shop.rs -->
```rust
self.page.take_events(&self.doc, &mut self.shop); // what was typed goes to `name`, and `buy` is called
self.page.flush(&mut self.doc, &self.shop); // the page is given what changed
```

- **A field is a value:** a number, text, `bool`, `Option`, `Vec`, or a type of yours with `#[derive(Bind)]`. An enum of plain
  names is its text. `{{maxHealth}}` and `{{max_health}}` are both `max_health`.
- **A field of another type** is fine, as long as the page doesn't ask for it.
- **`fn total(&self) -> u32` is a value too,** `{{total}}`. It runs each frame, but only if the page shows it.
- **A method can say what's shown:** `{{money(gold)}}`, or `{{if can_buy(item.price)}}` with a `can_buy(&self, price: u32)`
  that compares it with `self.gold`. One with `self` is asked again at each flush, and one without only when an argument
  differs.
- **A method can be a handler,** `on:activated="{{buy(i)}}"`, which changes what it likes. One that returns an `Err` is a
  problem.
- **What's wrong is in `take_problems`:** print it each frame while you make the page.
- **`buy(item)` gives the item itself:** a number or a text as it is, a struct as an `Item` or an `&Item`, which is a clone
  (derive `Clone` for it).
- **`buy(i)` gives its row,** a `usize`, to change or remove your own: `{{for item, i in shop}}` names it. It's the row of
  what was pressed, even if the list has changed since it was drawn, and nothing is called for an item that's gone.
- **A `HashMap` or a `BTreeMap`** is a list of its entries, `{{for entry in prices}}`, in the order of their keys:
  `{{entry.key}}`, and `{{entry.value}}` or `{{entry.value.price}}`. `buy(entry.key)` gives the key.
- **`value="{{name}}"`** goes both ways: what's typed is in the field before the handlers run.
- **A wrong name is a problem** with its line: ``hud.html:3:4: `helth`: Hud has no `helth`. Did you mean `health`?``

Each frame, the fields the page uses are compared with what it shows, which copies nothing. For a list of many thousands,
or a program that has no one struct for a page, there's a table to fill yourself, with the feature `bind`:

```rust
let mut binds = Bindings::new();
let gold = binds.var(25); // a shared value that remembers who read it
let model = Model::new(&binds);
model.value("gold", &gold).handler("spend", {
    let gold = gold.clone();
    move |price: u32| gold.update(|g| *g -= price)
});
model.bind(&mut binds, &mut doc, root); // then binds.take_events and binds.flush each frame
```

`Bindings` also binds a page without any names in its markup, to closures: see [the guide](guide.md).

### C

[The whole program](../examples/c/binding.c). The model has copies of the values, so give it what you have each frame:
what's as it was changes nothing.

<!-- examples/c/binding.c -->
```c
typedef struct Item { const char *name; int price; } Item;
typedef struct Game { int gold; Item shop[2]; size_t shop_count; } Game;

/* {money(gold)} shows what this answers. */
static void money(const RuinCall *call, RuinAnswer *answer, void *data) {
    char text[32];
    (void)data; /* the last argument of ruin_model_function */
    snprintf(text, sizeof text, "%d g", (int)call->args[0].number);
    ruin_answer_text(answer, ruin_str(text));
}

/* on:activated="{{buy(i)}}" calls this. */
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
```

And once, at the start:

<!-- examples/c/binding.c -->
```c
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
```

A function is called back, as its answer is needed there and then. A handler isn't: its calls wait for
`ruin_model_next_call`, so there's no callback to be careful in, and `buy` can do anything.

### A C++ engine

An engine that knows the members of its classes can have what C# has: `{{gold}}` finds the class's own `Gold`, and `buy(row)`
calls its `Buy`. [`ruin_by_name.hpp`](../crates/ruin-capi/include/ruin_by_name.hpp) does it, over a dozen questions that the
engine answers, such as which members a class has and what one is now ([a small one](../examples/c/by_name.cpp)). In
[Unreal](../examples/unreal/README.md#your-class-is-the-page) and [Lumina](../examples/lumina/README.md#your-class-is-the-page)
that's done, and a page over the game takes a line or two. The integration kit's plugin for Unreal, which needs no Rust, has
`Page->Bind(this)` ([docs/consoles.md](consoles.md#in-unreal-engine)).

### A script

[This one](../examples/rhai/page/shop.rhai) is in Rhai, a language Ruin doesn't have: [examples/rhai](../examples/rhai)
plugs it in, and any other goes in the same way. The page names the script:
`<script type="text/rhai" src="shop.rhai"></script>`.

<!-- examples/rhai/page/shop.rhai -->
```rust
// The script of docs/binding.md, for the page examples/binding/shop.html.

// The values, by their names in markup. `state` stays when this file is changed while the page runs.
state.name = state.name ?? "Ada";
state.gold = state.gold ?? 25;
state.shop = state.shop ?? [
    #{ name: "Lamp", price: 12 },
    #{ name: "Map", price: 40 },
];

// {{money(gold)}} shows what this returns.
fn money(n) {
    `${n} g`
}

// on:activated="{{buy(i)}}" calls this.
on("buy", |i| {
    let item = state.shop.remove(i);
    state.gold -= item.price;
});
```

A runtime for another language gives the page its values with `Cx::set`, and names functions and handlers with
`Cx::function` and `Cx::handler`. Ruin then asks for them with `Runtime::call` and `Runtime::handle`.

### C# and Godot

C# has a `Model` with the same calls as C's, except that a handler is a delegate `TakeEvents` calls:
[csharp.md](csharp.md#values-in-markup). It can also [follow a view model](csharp.md#a-view-model). `Model.Of(doc, shop)` needs no names given: it finds the page's values and handlers in your
object. In Unity and Godot, a class that inherits `RuinPage` is all of it, with nothing to set up
([Unity](../examples/unity/README.md#your-class-is-the-page), [Godot](../examples/godot/README.md#your-class-is-the-page)). A GDScript
that extends `RuinView` is its page too, or gives it values with `set_data`, `set_function` and `set_handler`:
[examples/godot](../examples/godot/README.md#a-page-that-shows-the-games-values).

## What markup can say

Use double braces wherever the page reads from the program.

| Markup | What it does |
|---|---|
| `{{player.name}}` or `title="Hello {{player.name}}"` | Inserts a value into text or an attribute. |
| `src="{{player.avatar}}"` | Sets the attribute to the value. A boolean removes the attribute when false and sets it empty when true, as in `disabled="{{busy}}"`. |
| `{{if ready}}…{{else if busy}}…{{else}}…{{/if}}` | Puts only the first matching branch in the page. Both alternatives are optional. |
| `{{for item, i in items key item.id}}…{{/for}}` | Repeats the block for each item. The zero-based index and the [key](#lists-and-records) are optional. |
| `{{for item in items}}…{{else}}…{{/for}}` | The part after `{{else}}` is in the page while the list is empty. |
| `{{items[0].name}}`, `{{items.length}}` | One [place in a list](#one-place-in-a-list), and how many it has. |
| `{{let total = item.price * item.count}}` | [Names a value](#naming-a-value) for what comes after it. |
| `class:low="{{health < 10}}"` | Adds the class `low` while the condition is true. |
| `style:width="{{health + '%'}}"` | Sets one CSS property. False or nothing leaves it to the page's CSS. |
| `value="{{name}}"`, `checked="{{ready}}"` | Connects a control to a value. |
| `on:activated="{{buy(item)}}"` | Calls a handler when the event fires. |
| `{{t('welcome', 'Welcome')}}` | Shows a [translation](localization.md), or the words after the key when there's none. |

A block can surround text, one element or several siblings. Open and close it under the same parent.
When a branch goes away, so do its controls. To keep a control and its state, use `hidden="{{!ready}}"`
instead. If a rule sets its display, add `[hidden] { display: none !important }`.

Single braces are text, so JSON in an attribute, code and `{0}` need nothing around them, and CSS and scripts keep their
own syntax. `ruin check` warns of a `{name}` that the page has as `{{name}}` elsewhere. For the rest:

| | |
|---|---|
| `<code>{{raw}}{{name}}{{/raw}}</code>` | Shows `{{name}}`. Nothing between `{{raw}}` and `{{/raw}}` is an expression. Both go in the same text: an element can't be between them. |
| `{{'{{'}}` | Two braces in a sentence. |
| `data-options="{{json({speed: 3, loop: true})}}"` | `data-options` is `{"speed":3,"loop":true}`. Values can go in it: `{{json({speed: speed})}}`. |

The former binding attributes are errors. See [Upgrading a page](#upgrading-a-page).

**`style:…` is made for what changes every frame:** a bar's width, a marker's place, a needle's turn. In
`x + 'px ' + y + 'px'` everything but the numbers is read once, as the page is bound. From then on the numbers go to the
style as they are, and no CSS is parsed again. That's so for any property, and inside `translate(...)`, `calc(...)` or a
gradient too. A value that's text by itself, such as `tint` or `fixed(x, 1) + 'px'`, is read again when it changes, and so
is one with a `var()` and a custom property (`style:--full`). A value CSS doesn't take, such as a width of -4px, is a
problem, and the style stays what it was.

`value` and `checked` go **both ways** when the expression is only a name, or a field of one. `value="{{name}}"` shows `name`
in the field, and typing changes `name`. `value="{{settings.volume}}"` changes that record's `volume`, and a control in a list
changes its own item:

```html
{{for item in bag key item.id}}
  <label>{{item.name}} <input type="number" min="0" value="{{item.count}}"></label>
{{/for}}
```

- **It's your own item that changes:** the object, struct, table or Dictionary that you gave the page, in C#, Unity, Godot, Unreal,
  C++, Lua, Python and for a Rust struct. When your program moved the item since the page was drawn, the change goes with it. An
  item that's gone takes none.
- **An item that's a plain value** is written in its place: `{{for name in names}}<input value="{{name}}">{{/for}}`. So is a field
  of a field, `value="{{item.maker.name}}"`, and a list in a list.
- **A field for a number** takes only what's a number: with anything else typed, the value stays as it was. What's typed stays as it
  is on the way, so "1." doesn't turn into "1" before the 5 of "1.5".
- **Any other expression,** `value="{{volume * 100}}"`, goes one way, and so does a row's number.
- **With `on:edited` on the control or around it,** `on:edited="{{counted(item)}}"`, a field or an item isn't written: the program
  reads the control and makes the change. Nor is one from a `readonly` control. Other handlers don't take over what's typed, so a row
  with `on:activated="{{select(item)}}"` can have fields in it.
- **In a list with a key, use one that isn't typed in.** A new key is a new row, so with `key item.name` and `value="{{item.name}}"`,
  the first letter makes the field anew and the next one has nowhere to go. Give each record an id, `key item.id`, or leave the key out.

What can't be written, such as a property with no setter, is a problem that says so. In Rust, a `Record` of your own says what
it takes in `Record::take`, and the structs of `#[derive(PageOf)]` need nothing. In C the host keeps the values, so
`ruin_model_next_edit` says what was typed where:

```c
RuinOrigin at;
RuinModelValue value;
while (ruin_model_next_edit(model, &at, &value)) {
    if (ruin_str_is(at.name, "bag") && ruin_str_is(at.field, "count")) bag->items[at.row].count = (int)value.number;
}
```

The program gives the name its first value, which also says whether it's a number, a text or a yes or no. A control
doesn't make a name by itself: until the program does, what's typed or dragged in it goes nowhere, and asking an engine's
view for that name (`GetData` in Unreal, `get_data` in Godot) finds nothing. The value follows the control when the
program takes events, once a frame. Unreal's `GetData` takes them first, so it's right even in the middle of a drag.

## Upgrading a page

Run `ruin upgrade` in the project directory to preview edits. Run `ruin upgrade --write` to apply them.
Check the places it leaves for you, especially format strings, markup split across strings and attributes
that would have two values. Then run `ruin check` on the page.

`{{name}}` in text is as it was. In an attribute it was text, and is the value now: put `{{raw}}` and `{{/raw}}` around
one that should show. A page written with single braces, as `{if ready}…{/if}`, between two releases gets double ones.

| Removed | Write instead |
|---|---|
| `data-attr-src="avatar"` | `src="{{avatar}}"` |
| `data-if="ready"` | Wrap the element in `{{if ready}}…{{/if}}`. To keep a hidden control mounted, use `hidden="{{!ready}}"`. |
| `data-for="p in players" data-key="p.id"` | Wrap the row in `{{for p in players key p.id}}…{{/for}}`. |
| `data-on-activated="buy(i)"` | `on:activated="{{buy(i)}}"` |
| `data-class-low="low"`, `data-style-width="width"` | `class:low="{{low}}"`, `style:width="{{width}}"` |
| `data-value="name"`, `data-checked="on"` | `value="{{name}}"`, `checked="{{on}}"` |
| `data-t="title"` | Put `{{t('title')}}` in the element's text, with the page's own words after the key: `{{t('title', 'Settings')}}`. |

The new loop still sets `data-key` on each row. Other application data attributes and the contents of
styles and scripts keep their own meaning.

## Expressions

An expression is a name, a value, or some of them put together:

| | |
|---|---|
| Names | `gold`, and a record's field: `item.price`, or a field's own: `entry.value.price` |
| Numbers | `12`, `0.5` |
| Text | `'sold out'` or `"sold out"`: whichever quote the attribute doesn't use. There are no escapes |
| True, false and nothing | `true`, `false`, `null` |
| An object | `{speed: 3, 'max-speed': limit}`: for a function or a component. JSON is one too |
| A list | `[1, 2, gold]` |
| A call | `fixed(speed, 1)`, `money(gold)` |

The operators, from those that take hold first to those that do last:

| Operator | |
|---|---|
| `( )` | |
| `!a` `-a` | not, minus |
| `a * b` `a / b` `a % b` | |
| `a + b` `a - b` | `+` adds two numbers, and joins anything else as text: `'Level ' + level` |
| `a == b` `a != b` `a < b` `a <= b` `a > b` `a >= b` | |
| `a && b` | `b` if `a` is true, or else `a` |
| `a \|\| b` | `a` if it's true, or else `b`: `name \|\| 'Nobody'` |
| `a ? b : c` | `b` if `a` is true, or else `c` |

An expression has at most 256 operators, 256 choices and 64 levels of parentheses and calls. Have a function of your own work out
a longer one.

**What's true:** `true`, any number but 0, and any text but the empty one. The text `'0'` and the text `'false'` are
both true. A list's name is how many records it has, so `{{if shop}}` shows an element while the shop has something.
A record is true, and nothing is false: `{{if enemy}}` shows an element while there is an enemy.

**Equal** means the same kind too: `1 == '1'` is false.

**Order:** two texts are compared by their characters, so `'10' < '9'`. Anything else is compared as numbers.

**Text as a number:** `*`, `/`, `%` and `-` read text as a number, so `'3' * 2` is 6. Text that isn't one makes the
result `NaN`, which is false, and neither less nor more than anything.

**Numbers as text:** a whole number has no point, 3 and not 3.0. For the rest say how many digits:
`{{fixed(speed, 1)}}`.

Ruin's own functions:

| | |
|---|---|
| `fixed(x, digits)` | the number as text with that many digits after the point |
| `round(x)` | the nearest whole number; a half goes away from 0 |
| `json(x)` | `x` as JSON, with everything in it: `json({speed: 3})`, `json(player)`, `json(shop)`. A list given by `Model::list` is how many records it has |
| `t(key, 'words', name: value, ...)` | a translation, with its named arguments. The words, which can be left out, show when there's none, with `{name}` where a value goes |
| `t_attr(key, attribute, 'words', name: value, ...)` | an attribute of a message: [localization.md](localization.md) |

## Component templates

Give a template a unique lowercase name with a hyphen. Ruin collects definitions before binding, so one can
go in `<head>`, before the first use, or after it. When binding just a subtree, keep the definitions inside it.
Here the card reads the whole player and the caller supplies the button.

```html
<template name="player-card">
  <article>
    <img src="{{player.avatar}}" alt="">
    <h2>{{player.name}}</h2>
    {{if player.online}}
      <span class="online">Online</span>
      <slot></slot>
    {{else if player.away}}
      <span>Away</span>
    {{else}}
      <span>Offline</span>
    {{/if}}
  </article>
</template>

{{for person in players key person.id}}
  <player-card player="{{person}}">
    <button on:activated="{{invite(person)}}">Invite</button>
  </player-card>
{{/for}}
```

A single expression passes its value through, so `player="{{person}}"` keeps the record and its fields.
A literal or a mix of text and expressions passes text. The caller's inputs and children keep their names
even inside a loop that uses the same name.

A template reads what its call gives it, and no other value of the page. If the page has `gold` and the
template reads `{{gold}}`, pass it with `gold="{{gold}}"`: otherwise Ruin gives a `missing-component-input`
warning at the call. So a component works the same on every page, and its tag shows all that it needs.
The app's functions and handlers can be called from any template. Content that the caller puts in a slot
is the caller's, and reads the caller's values.

An unrecognized attribute that the component doesn't read is an error. Check its spelling, or use
`data-*` for your own data. Ordinary HTML attributes such as `id` and `class` stay on the component.

### Inline defaults

```html
<template name="player-card">
  <h2>{{player.name}}</h2>
  <span>{{title ?? 'Adventurer'}}</span>
  {{if showHealth ?? true}}<span>{{player.health}} HP</span>{{/if}}
  <button on:activated="{{emit('inspect', player.id)}}">{{buttonLabel ?? 'Inspect'}}</button>
</template>

<player-card player="{{hero}}" />
<player-card player="{{hero}}" title="Champion" showHealth="{{false}}" />
```

The first card shows the default title and health. The second hides health. Both offer an Inspect
button. An input such as `showHealth` can be written with its capitals; to CSS and to
`Document::attr` it's `showhealth`, as HTML has it. Use `"{{false}}"` to pass a
boolean. The literal attribute `"false"` is text.

`??` uses the right side only when the left side is missing or null. It preserves zero, false and
empty text. The operator works in any binding expression, including a field such as
`{{player.nickname ?? player.name}}`. It binds more loosely than `||` and more tightly than
`? … : …`. Chain alternatives with `{{nickname ?? title ?? 'Guest'}}`.

An input such as `player="{{selected ?? guest}}"` chooses the whole record. If `selected`
exists but has no name, `{{player.name}}` warns and renders empty. It can't borrow the
guest's name. Use `{{player.name ?? 'Unnamed'}}` to give the field its own default.
The same rule applies to a record sent with `emit('choose', selected ?? guest)`
when a listener reads `$event.name`.

Each default belongs to that expression. A name used only with defaults is optional. A single
unguarded read makes the name required. Here `player` is required and `title`, `showHealth`
and `buttonLabel` are optional. No separate declaration is needed.

Omitting a required component input produces a `missing-component-input` warning at the call.
Ruin leaves that value empty and binds the rest of the view. Repeated reads of the same
missing input produce one warning. A filled slot skips its fallback and any inputs only
that fallback needs. Supplying a misspelled input still gives an error with a suggested
name when there's a close match. Malformed expressions and unknown names outside components
remain binding errors.

If the caller passes a player with no `name` field, reading `{{player.name}}` gives a
`missing-component-field` warning at the component call. The name renders as empty text
and the other controls keep working. Use `{{player.name ?? 'Guest'}}` for an optional name.
An explicit `name: null` counts as a supplied field and still selects the default.

Ruin checks fields as the template reads them. An inactive branch or a skipped alternative
in a chain of defaults stays quiet. The warning clears when the field appears or the
branch stops reading it.

### Editing a component input

```html
<template name="volume-slider">
  <input type="range" min="0" max="100" value="{{value}}">
</template>
<volume-slider bind:value="{{settings.volume}}" />
```

`bind:value` connects the control to the caller's writable name or field. Changes travel both ways.
Use the input's own name after `bind:`, for example `bind:enabled` for `checked="{{enabled}}"`.
You can forward the binding through another component, and bind an item of a list or its field,
`bind:value="{{item.count}}"`. A calculation, a row's number, a second
value for the same input or a template with no matching editable control is an error.
For fields, supply an existing scalar in `Model::data` or a nested struct with `PageOf`.
An ordinary control, `<input value="{{name}}">` or `<input value="{{item.count}}">`, writes what it shows without `bind:`.

### A component's own values

A component can keep values of its own, such as whether a part of it is open. Name them on the template with what each
starts as:

```html
<template name="fold-out" state="open: false">
  <button on:activated="{{open = !open}}">{{open ? 'Hide' : 'Show'}} {{title}}</button>
  {{if open}}<slot></slot>{{/if}}
</template>

<fold-out title="Helmets">…</fold-out>
<fold-out title="Shields">…</fold-out>
```

Each `<fold-out>` on the page has its own `open`, so one can be open while the other is closed. A component in a
`{{for}}` with a `key` keeps its values when its row moves, and a new row starts with new ones.

`open = !open` in an `on:` gives the value another. Only the component can do that. Its inputs belong to the caller:
`emit` an event to ask for a change to one. To do several things, put `;` between them. They happen in order:

```html
<template name="confirm-button" state="asked: false">
  {{if asked}}
    <button on:activated="{{emit('confirmed'); asked = false}}">Sure?</button>
    <button on:activated="{{asked = false}}">Keep it</button>
  {{else}}
    <button on:activated="{{asked = true}}">{{label}}</button>
  {{/if}}
</template>

<confirm-button label="Sell" on:confirmed="{{sell(item.id)}}" />
```

- Separate several values with commas, as in `state="open: false, filter: 'all', chosen"`. One with nothing after it,
  like `chosen`, is empty until it's given a value. It can hold a whole record: `chosen = item`.
- In a `{{for}}`, each of several things is about the record that was pressed: `{{take(item.id); log(item.id)}}` gives both the
  same id, though `take` changed the list.
- A start can read the component's inputs, as in `state="count: start ?? 1"`. Ruin reads it once, when the component
  appears.
- A control writes one directly, as in `<input value="{{filter}}">` and `<input type="checkbox" checked="{{open}}">`.
- A component inside can edit one through `bind:`, as in `<search-box bind:text="{{filter}}" />`, and a listener can set one
  from an event, as in `on:picked="{{chosen = $event}}"`.
- The caller can't pass or read them.
- They last as long as the component does. One in an `{{if}}` starts again each time the branch shows, so what should
  last longer belongs in the page's values, passed in.

### Slots and component events

```html
<template name="inventory-item">
  <header><slot name="title">{{gear.name}}</slot></header>
  <slot>No description</slot>
  <button on:activated="{{emit('equip', gear.id)}}">Equip</button>
</template>

{{for item in inventory key item.id}}
  <inventory-item gear="{{item}}" on:equip="{{equip($event)}}">
    <strong slot="title">{{item.name}}</strong>
    <p>{{item.description}}</p>
  </inventory-item>
{{/for}}
```

The direct children marked `slot="title"` fill `<slot name="title">` in their original order. Other children
fill `<slot>`. Use fixed names. Each slot shows its own fallback if the caller passes nothing or just
indentation. Supplying content without a matching slot is an error. A wrapper can pass content along with
`<inner-card><slot name="title" slot="heading"></slot><slot></slot></inner-card>`.

Inside a template, `emit('equip')` connects the button to the caller's `on:equip` at bind time. The name is
one lowercase string literal. Optionally pass one value, including a record or list. The listener can
read it as `$event`, use a field such as `$event.id`, or forward it with `on:equip="{{emit('choose', $event)}}"`.
The payload comes from the live row at the time of the action. Using `$event` without a payload is an error.
The caller can leave the listener off. The original control triggers the handler directly.
This adds no second event to the document log.

Binding resolves the template once. The tag stays in the page and the usual CSS selectors reach
its children, for example `player-card .online`. A component can use other components. A template
that calls itself, even through another, is an error. You can put one card inside another through a slot.

Keep scripts outside the template and its blocks. When migrating a list inside a component
or a block, put the loop around its rows with `{{for …}}…{{/for}}`.

### A component's own styles

A `<style>` right inside the `<template>` styles that component and nothing else, so its rules can be short:

```html
<template name="item-card">
  <style>
    item-card { display: flex; gap: 8px }
    button { background: #2a2a33; color: #fff }
    .rare { color: gold }
  </style>
  <b class:rare="{{item.rare}}">{{item.name}}</b>
  <button on:activated="{{emit('equip', item.id)}}">Equip</button>
  <slot></slot>
</template>
```

- **It reaches what the template makes:** `button` is the card's Equip button, and no other button on the page. What the caller
  puts in a slot is the caller's, and a component used inside this one has its own styles.
- **The component's name is its own element,** the `<item-card>` on the page.
- **Inside, the component's rule wins** over one of the page's that's as specific. On its own element the page's wins, so
  `item-card { gap: 2px }` in the page's styles changes the gap. A more specific rule, such as
  `item-card .rare`, can still change what's inside, and custom properties are inherited as usual: `var(--accent)` in a
  component reads the page's.
- **The rest of CSS works in it:** `@media`, `@container`, `@scope`, nesting, `@import`, and a `media` attribute on the `<style>`.
  `@keyframes`, `@font-face` and `@property` name things for the whole page, so give them names of their own. Addresses in `url()`
  are relative to the page.
- **A rule for `:root`, `html` or `body` reaches nothing from here,** and Ruin warns about it. Put it in the page's styles.

There can be several `<style>` elements, each right inside the `<template>` rather than in an `{{if}}` or another element.

### External component files

Move the `<template>` into a file and link it from the page that uses it. The
[inventory page](../examples/binding/inventory.html) gets its
[item component](../examples/binding/components/inventory.html) this way. For a fuller one, the
[RPG inventory](../examples/inventory/inventory.html) is five components in four files, with filters, a button that asks
first, and a bag to rename: `cargo run -p ruin --features window,derive --example inventory`.

```html
<head>
  <link rel="components" href="components/inventory.html">
</head>
```

Each file holds one or more named `<template>` definitions, each with [its own styles](#a-components-own-styles) inside it. Keep
the document wrapper, scripts, links and the page's styles on the page. Link every file the page needs there, even when a component in one file uses a
component from another. Names must be unique across the bound subtree. Paths are relative to the page.

`Document::open`, `PageFiles::open` and `ruin::page!` load the definitions. With `Document::from_html`,
call `doc.load_links_with` before binding, or supply each address in `doc.wanted_components()` with
`doc.load_components(href, html)` or `doc.components_failed(href, reason)`. In C, handle
`RUIN_FILE_COMPONENTS` in the [file loop](guide.md#files-and-drawing) before binding the model.
Diagnostics in a component point to the file that defines it.

[Sharing HTML components](front-ends.md#sharing-html-components) shows how another language or a Rust builder
can use those same files. A front end passes evaluated inputs to `ruin::bind::ComponentLibrary`. A host using
the model API can bind one component by passing its node to `Model::bind` or `ruin_model_bind`.

## Lists and records

Each `{{for item in items}}…{{/for}}` repeats the whole block in list order. Inside it, `item` is the record
and `item.price` a field of it. Blocks nest. With a list of records in `Data`, for example, a
`{{for tool in player.inventory}}` inside a player loop can read both `{{player.name}}` and `{{tool.name}}`.

An `{{else}}` before the `{{/for}}` is for a list with nothing in it, and for a record that has no such list:

```html
<ul>{{for item in bag key item.id}}<li>{{item.name}}</li>{{else}}<li>Your bag is empty.</li>{{/for}}</ul>
```

### Naming a value

`{{let NAME = VALUE}}` gives a name to what an expression works out, so that what comes after it can read it more than once:

```html
{{for item in cart key item.id}}
  {{let total = item.price * item.count}}
  <li class:dear="{{total > 100}}">{{item.name}}: {{total}} gold{{if total > gold}}, too much for you{{/if}}</li>
{{/for}}
```

- **It's always what the page has now.** When the item's count changes, so does everything that reads `total`. It's another way to
  write the same expression, which is worked out at each place that reads it.
- **It lasts to the end of what it's in:** the element, the branch or the loop. It can read the names given before it, and hides
  a value of the page with its name until then. Give each name once in the same place. Between a component's tags, that's what
  goes into the same slot: for a name that every slot reads, put the `{{let}}` before the component.
- **A name for an item is that item.** After `{{let weapon = hero.weapon}}`, `value="{{weapon.name}}"` changes the hero's own weapon,
  and a handler given `weapon` gets the program's.
- It goes between elements, not in an attribute. A value that a click changes is a component's [`state`](#a-components-own-values).

### One place in a list

`items[0]` is the first item of a list and `items[1]` the second, and `items.length` is how many there are:

```html
<p>Up next: {{queue[0].title ?? 'nothing'}}, and {{queue.length}} in all</p>
<item-card item="{{party[0].weapons[1]}}"></item-card>
<input type="number" value="{{bag[0].count}}">
<button on:activated="{{play(queue[0])}}" disabled="{{queue.length == 0}}">Play</button>
```

- **It follows the place, not the item.** When the list is sorted, `items[0]` is whatever is first now. What's typed and pressed there
  is still for the item that was shown at the time.
- **Where there's nothing, it's nothing,** as a field that a record lacks is. `??` says what to show instead.
- **It's used like any name:** shown, given to a component, gone through with `{{for}}`, typed in, and given to a handler, which gets the
  program's own item.
- **The number is written in the page.** For a place that changes, such as `items[selected]`, give the page the item itself, or
  mark it in the loop: `{{for item, i in items}}<li class:on="{{i == selected}}">`.
- **A record with a `length` of its own** has that one: `{{rope.length}}` is the rope's. A text has none.
- **A map has one too,** in every language where a map is a list of its entries (see below): `{{prices.length}}`. In C# and
  GDScript, a dictionary with an entry called `length` shows that entry, and how many it has once the page also goes through it
  with `{{for}}`. A Python `dict` and a Lua table with names are records, which have only the fields you give them: `len(prices)` is a value of its own.
- In C# and C++, and for `Record` and `ruin_model_set_…`, this is for a list that the page knows by name. A list inside a record needs
  `Data`, `PageOf` or a script.

### What a list is in your program

- In Rust, a list is a field `Vec<T>`, `T` with `#[derive(Bind)]`. With a `Model`, it's a `Var<Vec<T>>`, `T` a `Record`,
  and `Model::list` names it. A list of plain values, `Vec<String>` say, needs neither: markup reads `{{item}}`.
- In C, `ruin_model_set_list` takes a table: the fields' names, and each row's values in their order. With no
  fields it's a list of plain values. `ruin_model_set_list_value` changes a single value.
- In a script, it's whatever the language calls an array, of maps or plain values.

**With `key item.name`, each element stays its record's.** Without one, the elements stay where they are and show whatever is in their
row now: sort a shop, and the row that had the focus has it still, though another item is in it. Give the records something to be known
by, and an element goes where its record goes, with its focus, its scrolling, what was typed in it, and the animation it's in the
middle of:

```html
<ul id="shop">
  {{for item in shop key item.name}}<li>{{item.name}} <button on:activated="{{buy(item)}}">Buy</button></li>{{/for}}
</ul>
```

- The key is any expression that gives each record its own: an id, or a name that's there once. When two have the same, both are shown
  and it's a problem that names the key.
- A record that's new gets a new element, and one that's gone takes its element with it. So a CSS animation starts for what's new, and not
  for what moved.
- The key is on the element as its `data-key` attribute, for CSS (`li[data-key="potion"]`) and for your program:
  [`ElementRef::row("shop", "potion")`](guide.md#an-element-by-its-name) is the row of that item, wherever it is now.
- Leave it out for a list that only grows at its end or has nothing to keep. A key costs a little for each record when the list changes.

### Animating what comes, goes and moves

What `{{if}}` and `{{for}}` add, take away and move is animated with plain CSS, as anything else on a page:

```html
<style>
  li {
    transition: opacity 0.2s, transform 0.2s, -ruin-move 0.25s ease;
    @starting-style { opacity: 0; transform: scale(0.8) }
    @-ruin-exit-style { opacity: 0; transform: scale(0.8) }
  }
</style>
<ul>{{for item in bag key item.id}}<li>{{item.name}}</li>{{/for}}</ul>
```

- **`@starting-style` is what a new one comes in from,** also when the page opens.
- **`@-ruin-exit-style` is what one that's gone goes to.** It's out of the page at once, and what fades is a picture of it that takes no
  room or input.
- **`-ruin-move` slides the others** to their new places, and a row to its own when the list is sorted. Give the list a key: without one,
  the rows stay where they are, so only the last ones come and go.
- **A component does it too,** by rules for its own element (`item-card { … }`) or, where it's made of one element, for that.
- **What holds it goes as one:** when the whole list goes, its rows don't each leave. Give the list an `@-ruin-exit-style` for that.

The satchel of the [inventory](../examples/inventory/components/item-satchel.html) does all three, and leaves them out for someone who asked for less
motion (`@media (prefers-reduced-motion: no-preference)`). [More on each of them](view-transitions.md).

### What a handler is given

**`item` is always the item itself, in its own type.** `pick(item)` in a list of numbers gives the number, and in a list of your
structs the struct: your own object in C# and Python, a clone in Rust, and in C the list's name and the row. For its row, name
that, `{{for item, row in items}}`: `buy(row)` gives the number.

**A press reaches what was drawn.** Your program may have changed the list since. In Rust, C#, Unity, Godot, Unreal, Lumina, Lua
and Python, the row a handler is given is the one the item is in now, and nothing is called for an item that's gone. What says
which item it is:

- **The key alone,** when the list has one. The item with that key gets the press, whatever else about it has changed, and
  when no item has it, nothing is called. Have it read the item's own fields, as `item.id` or `slug(item.name)` does. One that
  hands the whole item to a function of yours, `key slug(item)`, goes by the whole item here: by the object itself, or in
  a list that's made anew each time, by one that's the same in all. So when only its price has changed there, nothing is called.
- **Without one, the object:** an object in C#, GDScript or Python, a Dictionary, a table in Lua or a pointer in C++ is itself
  whatever changes in it. When it has gone from a list that still has others that were drawn, nothing is called.
- **Without one, its fields,** for a struct, and for a list whose objects were all made anew. The item that shows the same gets the
  press, or else the one in the same row when at least half of its fields are as they were drawn. So a new item that's like the
  one that was pressed can get its press. Use a unique, stable key for any list that can change under an action, especially a destructive one.

Give each record a key of its own. Rows that share one are a problem of the page's, and in Rust and Python a press on one of
them reaches it only when they're all still where they were drawn: after that nothing says which it was, so nothing is called.

It's best to hear what was pressed first in each frame, before the program changes its items, and then to show them:
`take_events`, your own changes, `flush`.

**With a `Model` in Rust, and in C, give the list a key.** Then a handler gets the item that was pressed, from the row it's
in now, and isn't called when that item is gone. Without a key it gets whatever is in that row now. In C,
`ruin_model_call_origin` says which list an argument is from and the row it was drawn in, and `ruin_model_call_key` which fields
the list's key reads.

**A map is a list of its entries,** in Rust (`HashMap`, `BTreeMap`), C# (`Dictionary`), GDScript (a Dictionary of the script's
own), Unreal (`TMap`) and Lumina (`THashMap`): `{{for entry in prices}}`, then
`{{entry.key}}` and `{{entry.value}}`, or `{{entry.value.price}}`. `buy(entry.key)` gives the key, which finds the entry
whatever else has changed.

One record by itself is an object, a struct or a map of yours, or `Model::record` and `ruin_model_set_record`: `{{hero.name}}`.
An enum is its name, `class:hurt="{{state == 'Hurt'}}"`, but for GDScript, where an enum is a number.

A list whose shape is only known as the program runs is a `Data`, given with `Model::data`: that's what C's, Godot's and a
script's are.

## Functions of your own

An expression can call a function of the program's: `{{money(gold)}}`, `{{if can_buy(item.price)}}`,
`class:low="{{percent(health, max_health) < 20}}"`.

**Where your class is the page, it's just a method,** of any name but Ruin's own, that takes what the page gives it and returns a
number, a text or a yes or no: C#'s `string Money(int n)`, GDScript's `func money(n)`, a `UFUNCTION()` in Unreal, a
`FUNCTION()` in Lumina. Elsewhere you name it:

| | |
|---|---|
| Rust | `model.function("money", \|n: u32\| format!("{n} g"))` |
| C | `ruin_model_function(model, RUIN_STR("money"), 1, money, NULL)` |
| C# | `model.Function("money", 1, args => $"{args[0]} g")` |
| Godot | `set_function("money", func(n): return "%d g" % n)` |
| Lua | `functions = { money = function(n) return n .. " g" end }` in `page:bind` |
| Rhai | `fn money(n) { `${n} g` }` |

An optional argument can be left out in one place and given in another: `{{money(gold)}}` and `{{money(gold, '!')}}` for
C#'s `string Money(int n, string after = "g")`, or GDScript's `func money(n, after = "g")`. Two methods of a C# or C++ class
can have one name, told apart by how many arguments they take. The same goes for handlers. In C, name a function once for
each number of arguments that a page can give it.

There's one rule: **a function works out an answer, and changes nothing.** In return Ruin keeps the answer and calls it
only when it must. Each place that calls it has its own answer, and so does each row of a list. It's called again when

- an argument is different from last time. A row whose price didn't change isn't asked about again, however often the
  list is set.
- in Rust, a `Var` it read changes. A function can use values markup doesn't give it, and the page follows them.
- it's a method of an object that is the page, which may read the object's fields: `can_buy(item.price)` its gold. So that
  one is asked again at each flush, for each row that shows it, and what it says is compared with what's shown. A `static`
  one, or in Rust one without `self`, has only its arguments to go by, and is asked again when one differs.
- the program says so: `Model::function_changed` or `ruin_model_function_changed`, for a function that goes by something
  Ruin can't see, such as a setting. Naming it again does the same.

In Rust the arguments have types: up to six numbers, texts or bools. One that can't be made into its type is a problem,
not a call. A script's `total(items)` gets the whole array, and so does Godot's, or a Rust function that takes a `Data`
for a list given with `Model::data`. A list of `Model::list`, and any list in C, is its count.

A function that fails returns an `Err` in Rust, calls `ruin_answer_fail` in C, and throws in C# or a script. The page
shows nothing in that place, and the message is [a problem](#when-somethings-wrong).

`t`, `t_attr`, `fixed` and `round` are Ruin's: no function of yours can have those names.

## Handlers

`on:EVENT="{{name(...)}}"` calls a handler when the event happens in the element:

```html
<button on:activated="{{buy(item.id)}}">Buy</button>
<input value="{{message}}" on:submitted="{{say(message)}}">
```

A handler is the opposite of a function: it's called once for each event, returns nothing, and can change anything. The
page says *what* a button does, and the program how. The arguments are worked out as the event is handled, so they're
what the values are now.

Where your class is the page, a handler is a method too: `void Buy(Item item)`, `func buy(item)`, a `UFUNCTION()`, a
`FUNCTION()`. Elsewhere you name it:

| | |
|---|---|
| Rust | `model.handler("buy", move \|id: u32\| ...)` |
| C | `ruin_model_handler(model, RUIN_STR("buy"), 1)`, then `ruin_model_next_call` each frame |
| C# | `model.Handler("buy", 1, args => ...)` |
| Godot | `set_handler("buy", func(id): ...)` |
| Lua | `handlers = { buy = function(id) ... end }` in `page:bind` |
| Rhai | `on("buy", \|id\| ...)` |

The events used most:

| Event | When |
|---|---|
| `activated` | a button or link was clicked, or pressed with a key or a gamepad |
| `clicked` | anything was clicked or tapped, a button or not |
| `submitted` | Enter was pressed in a text field |
| `edited` | what a control holds changed. The value that it's bound to by name is written first, so the handler sees the new one |
| `focused` | the element got the focus |
| `context-menu` | a right click, or a long press |

The rest are in `ruin::document::EVENTS`, and an event of the app's own, `knob-change` say, works by its name.

An event is heard by its element, then by those around it: `on:activated` on a list hears every button in it.
When both have a handler, both are called, the inner one first.

## When things run again

Each ordinary binding and each group of adjacent blocks tracks the values it reads. Changing a value marks
the bindings that read it. The next flush runs those bindings, evaluating only the active branches.
Where the result stays the same, the page needs no change.

- **Set as often as you like.** Ten changes in a frame are one run, at the flush.
- **An equal value marks nothing,** in every language. Only Rust's `Var::update` always marks, and the page is still
  only touched where the result differs.
- **A list** is a single value, and a change to it works out only the rows that read what changed: rename one record of a hundred and
  one row runs, and change a field that nothing shows and none does. Rows that a key moves are moved and not worked out, unless they
  show their number. Without a key, rows are matched by their place, so taking the first of a hundred away changes what every row shows.
  Each row's record is still compared, so for thousands of rows use a virtual list ([the guide](guide.md)).
- **A component** is worked out when something it reads changes: an input's value, a value of its own, or one field of the
  record it was given. When it isn't, neither is anything in it. One that the page fills a slot of from code runs each time.
- **A control in a row** is set back to its record's value when the list changes, as one outside is when its value is set. So what's typed
  in a field that only shows (`value="{{item.price * 2}}"`) goes at the next change of the list.
- **`a && b`, `a ? b : c`** read only what they need: `ready && slow(x)` doesn't call `slow` until `ready` is true.

## When something's wrong

Nothing in the markup stops the page. What's wrong is told once, with its place, and the rest works.

| Problem | What you hear |
|---|---|
| a name the model doesn't have | ``shop.html:14:20: `{{glod}}`: the model has no value named `glod` `` |
| an expression that doesn't parse | the expression, and what was expected |
| a function or handler the model doesn't have | ``there's no function `mony` `` |
| the wrong number of arguments | `` `money` takes 1 argument, not 2 `` |
| an event there isn't | ``there's no event `clicked` ``, and the names there are |
| a style CSS doesn't take | `` `style:width`: `` and what's wrong with it |
| a function or handler that failed | `` `money` failed: `` and its message |
| a control that can't write what it shows | `` `{{settings.volume}}`: what's typed or picked here can't be written back: ``, and why |

The first five, and a property there isn't, are found when the page is bound: `Bound::errors` in Rust,
`ruin_model_problems` in C, an exception from C#'s `Model.Of`. The others are found as the page runs: ask `Model::take_problems`, `ruin_model_take_problems` or `TakeProblems` each
frame while you make the page. A script's are all in `Scripts::take_problems`. The engines tell you all of them themselves: Unity
in its console, Godot as warnings, Unreal and Lumina in the log.

Markup that's wrong when the page is bound stays as it's written, so `{{glod}}` on the screen is a sign of it too. A
function that failed shows nothing, and so does a name a script or a Godot game hasn't given a value yet.

## What it can't do

- **Change a value from an expression.** There's no `gold = gold - 5`: a handler does that.
- **Define functions or store new values.** Those belong in the program or a script. [`{{let}}`](#naming-a-value) only names what's
  worked out from them.
- **Reach into a list by a value, or ask how long a text is:** there's no `items[selected]` or `name.length`. Give the page a value or
  a function for it. [`items[0]` and `items.length`](#one-place-in-a-list) are there. A field's own field, `item.owner.name`, is fine, except with `Model::record`, `Model::list` and the `ruin_model_set_…`
  calls, unless the host gives a field that name.
- **Mix the two in Unreal:** while a view is bound to an object, `SetData`, `SetNumber`, `SetHandler` and the like do nothing,
  and there's no `SetFunction`. The integration kit's plugin binds an object, but its page is opened from memory: it has no
  `ShowPage`.
- **Escape a quote in text,** or write a number as `1e6`.
- **Bind new markup by itself.** Elements added after the page was bound aren't read, unless a block or component made them.
