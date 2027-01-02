# Ruin from Lua

A page shows a plain Lua table. Change the table, and the page follows. This is
[the shop](../examples/lua/shop.lua) of [Values in markup](binding.md):

```lua
local ruin = require "ruin"

local game = {
    name = "Ada",
    gold = 25,
    shop = { { name = "Lamp", price = 12 }, { name = "Map", price = 40 } },
}

local page = ruin.open "examples/binding/shop.html"
page:bind {
    state = game,
    -- {money(gold)} shows what this returns.
    functions = {
        money = function(gold) return gold .. " g" end,
    },
    -- on:activated="{{buy(i)}}" calls this. Markup counts rows from 0, and Lua from 1.
    handlers = {
        buy = function(i)
            local item = table.remove(game.shop, i + 1)
            game.gold = game.gold - item.price
        end,
    },
}

page:update(400, 300) -- once a frame
```

A whole record, `buy(item)`, is given as your own table, `game.shop`'s. `buy(i)` gives its place, and both are of what was
pressed: if the list has changed since the page was drawn, `i` is where that item is now, and nothing is called for one that's
gone.

A function is asked again only when what it's given differs, so give it all that it goes by: `can_buy(item.price, gold)`.

It's for **LuaJIT**, which LÖVE, OpenResty and many games run. There's nothing to compile: two Lua files and Ruin's
library. PUC Lua (5.1 to 5.5) has no `ffi`, so it can't load them.

## Trying it

From the repository's root, with [LuaJIT](https://luajit.org):

```sh
cargo library
RUIN_CAPI_LIB=target/release/libruin_capi.so luajit examples/lua/shop.lua
```

And in [LÖVE](https://love2d.org) 11, where the same shop is in a window with the game's own drawing over it:

```sh
RUIN_CAPI_LIB=$PWD/target/release/libruin_capi.so love examples/lua/love
```

The library is `ruin_capi.dll` on Windows and `libruin_capi.dylib` on macOS.

## In your own game

Copy `ruin.lua` and `ruin_native.lua` from [crates/ruin-capi/bindings/lua](../crates/ruin-capi/bindings/lua) to where
`require` finds them, and put the library where the system finds libraries, or its path in `RUIN_CAPI_LIB`. Use all three
from the same release: `require "ruin"` stops if the library's version is another one.
[`cargo xtask wrappers`](wrappers.md) writes all three for you, with only the features your game needs.

## Pages

`ruin.open(path)` opens an HTML file, and `ruin.page(html)` makes a page from text. Then:

| | |
|---|---|
| `page:bind { state, functions, handlers }` | Connects the markup to Lua, once |
| `page:set_time(seconds)` | The clock its animations run on, before each update |
| `page:update(width, height, scale)` | Calls the handlers, shows the state, and lays the page out. Returns whether it looks different |
| `page:draw()` | An image: `width`, `height`, `pixels` (RGBA, for `ffi.copy`), `size` in bytes, and `image:bytes()` as a string |
| `page:mouse_moved(x, y)`, `mouse_pressed(x, y, button)`, `mouse_released(x, y, button)`, `mouse_left()`, `wheel(dx, dy)` | The mouse, in the target's pixels |
| `page:key(key, press, options)`, `page:type(text)` | The keyboard, with a browser's names for keys: `"Enter"`, `"ArrowLeft"`. `press` is `"down"`, `"up"` or `"held"` |
| `page:pad_button(index, press)`, `page:pad_axis(index, value)` | A gamepad |
| `page:swipe(x, y)`, `page:swipe_end()` | A finger on a remote's or a gamepad's touch surface |
| `page:element(id)`, `page:body()` | [An element](#elements), to read and change |
| `page:click(id)`, `page:text(id)`, `page:rect(id)` | Short for what tests do most with an element |
| `page:shapes()`, `page:outline(i)` | Each letter, box, border and path it drew, and [the curves around one](guide.md#a-pages-shapes) |
| `ruin.solid(outline, bevel)` | Such an outline with thickness, as triangles for a mesh |
| `page:diagnostics()` | What's wrong with the page's HTML and CSS |
| `page:problems()` | What went wrong in your functions |
| `page:is_animating()` | Whether it changes by itself as time goes on |
| `page:next_frame_at()` | When it next does, in seconds on its clock, or `nil`: sleep until then, or until there's input |
| `page:free()` | Frees it now. Lua's garbage collector does it otherwise |

The input calls return whether the page took it, so that a click on a button doesn't also fire a gun.

A failure is a Lua error at the line of your code that made the call.

## Elements

Most of a page follows your table, and needs none of this. For the rest, an element has everything on it:

```lua
local list = page:element "shop"
for _, row in ipairs(list.children) do
    print(row.text)
end

local row = list:add_element("li", { class = "row" })
row.text = "Potion"
row:set_class("new", true)
page:element("name").value = "Grace"
```

- **What it is, you read and set:** `text`, `value`, `checked`, `rect`, `parent`, `next_sibling`. What it does, and what needs
  more said, is a call: `row:remove()`, `row:attribute "title"`, `row:focus()`.
- **A call that changes something returns whether it did.** `row:set_class("new", true)` is `false` when it had the class.
- **An `id` that isn't there says so when it's used:** ``no element has the id `shop` ``. `element.exists` asks without an error, and
  is `false` for an element that was removed too.
- **A misspelled name is an error**, as `row.txet = "Potion"` is: it's never kept in silence.
- **`==`** says whether two are the same element. As a table's key use `tostring(element.node)`, as each lookup makes a new
  table.
- `print(element)` shows `button#play`.
- **To keep one, keep its name:** `local play = ruin.ref "play"`, then `page:element(play).text = "Resume"`. It finds the element again
  after the page was loaded again, where the element itself is gone. `ruin.ref("shop", "potion")` is the row of the list `#shop`
  whose [`data-key`](binding.md#lists-and-records) is `potion`.

An editor with the Lua language server completes all of them, and shows what each does. They're listed at the end of
[`ruin_native.lua`](../crates/ruin-capi/bindings/lua/ruin_native.lua), as `ruin.Element`.

## The state

- A number, a string or a boolean is a value: `{{gold}}`.
- A table with string keys is a record: `{{hero.name}}`.
- An array is a list, for `{{for item in shop}}`, of records or of plain values.
- `nil` shows as nothing.
- What the user types into a field with `value="{{name}}"` is written into `state.name`, and with
  `value="{{item.count}}"` or `value="{{hero.name}}"` into that table.

Every name the page uses must be in the table when you call `bind`, an empty table for an empty list. A name keeps its
kind: a list stays a list. Functions in the table are left out, and so are tables inside records.

[Values in markup](binding.md) has everything that markup can say.

## The rest of the C API

`ruin_native.lua` declares all of [`ruin.h`](../crates/ruin-capi/include/ruin.h). `ruin.C` is the library, `ruin.K` its
constants, `page.doc` the page's `RuinDocument`, and `element.node` an element's number:

```lua
local C, K = ruin.C, ruin.K
C.ruin_document_set_style(page.doc, page:element("health").node, ruin.str "width", ruin.str "40%")
print(page:element(C.ruin_document_focused(page.doc, 1))) -- and from a number to an element
```

LuaJIT has limits of its own there:

- It can't make a callback that takes a struct by value. That's three of them, all for docking: `RuinDockPanel`,
  `RuinDockTabMenu` and `RuinDockMayClose`.
- A callback that Ruin calls from another thread crashes LuaJIT. In `ruin.abi.json` those say `"threads": "any"`.
- A function that makes Ruin call you back can't be compiled: give it to `jit.off`, as `ruin.lua` does.
- An element's number has 64 bits, so use `tostring(node)` as a table's key. Compare it with another number only: LuaJIT says
  that a number and an element are different without an error, so write `page:element(node) == element`.

## Why LuaJIT's FFI

A C module would work with PUC Lua too. But it has to be compiled for each version of Lua and each system, while the FFI
takes the declarations as they are and calls them faster. Most games that have Lua have LuaJIT.

## HTML in Lua

[examples/luax](../examples/luax/README.md) goes the other way: HTML and CSS written inside Lua, as TSX has HTML in TypeScript.
It's a sample to copy, and [front-ends.md](front-ends.md) says how to make another such language. A program in
Rust has [the same with Rune](rnx.md), which Ruin comes with.

## How it's made

`cargo run -p ruin-capi-gen` writes `ruin_native.lua` from [`ruin.abi.json`](../crates/ruin-capi/include/ruin.abi.json), in the
same run that writes `ruin.h`. [Another language](other-languages.md) can be made the same way.
