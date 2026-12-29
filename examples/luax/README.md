# Lua with HTML and CSS in it

Another way to write Ruin's pages, made outside Ruin: what TSX is to TypeScript, this is to Lua. It's a sample of
[adding a way of your own](../../docs/front-ends.md), small enough to read whole and to copy.

```lua
local function Item(props)
    local item, game = props.item, props.game
    return <li>
        <span>{item.name}</span>
        <button onclick={function() game:buy(item) end}>{item.price} g</button>
    </li>
end

return function(game)
    local items = {}
    for i, item in ipairs(game.shop) do
        items[i] = <Item key={item.name} item={item} game={game}/>
    end
    return <main>
        <style>li { display: flex; justify-content: space-between }</style>
        <h1>{game.name}'s shop</h1>
        {#items > 0 and <ul>{items}</ul> or <p>Sold out</p>}
    </main>
end
```

Run it from the repository's root, with [LuaJIT](https://luajit.org):

```sh
cargo build --release -p ruin-capi
RUIN_CAPI_LIB=target/release/libruin_capi.so luajit examples/luax/shop.lua
```

[shop.lua](shop.lua) opens [shop.luax](shop.luax), searches it, buys a rope, edits the file while it's open, and makes
mistakes in it to see what's said of them. On Windows the library is `target/release/ruin_capi.dll`, and on macOS
`target/release/libruin_capi.dylib`.

## The language

A file is Lua, and returns a function that's given the game's state and returns the page.

- An element is a value, wherever Lua has one: `local row = <li>…</li>`. `<>…</>` holds several without one around them.
- `{…}` is Lua: a string, a number, an element, or a list of them. `nil` and `false` show nothing, so
  `{open and <p>…</p>}` works.
- `name={…}` is an attribute from Lua: `true` is there with no value, and `nil` or `false` isn't there.
- `<Item …>`, with a capital or a dot, calls the Lua function of that name with a table of its attributes. `children` is
  what's inside.
- `key` tells an item of a list from the others, so that it keeps its focus and scroll offset when they move.
- `onclick`, `oninput`, `onsubmit` and `onfocus` are Lua functions, given the field's value. An event goes to the
  element, then to those around it.
- `<style>` has the page's CSS.

## In a game

```lua
local ui = require("luax").open("shop.luax", game)

ui.page:mouse_pressed(x, y, 1)      -- input, as docs/lua.md has it
if ui:update(width, height) then    -- once a frame: true when it looks different
    local image = ui.page:draw()
end
ui:reload()                         -- reads the file again, if it changed
print(ui:problems())                -- what's wrong, at the lines of shop.luax
```

It needs `luax.lua` and `compile.lua` from here, and [what docs/lua.md lists](../../docs/lua.md#in-your-own-game).
