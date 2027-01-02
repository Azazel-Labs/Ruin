-- Uses the shop of shop.luax as a player and its author would, and checks what it does. From the repository's root:
--     cargo build -p ruin-capi
--     RUIN_CAPI_LIB=target/debug/libruin_capi.so luajit examples/luax/shop.lua
package.path = "examples/luax/?.lua;crates/ruin-capi/bindings/lua/?.lua;" .. package.path
local luax = require "luax"

local function equal(got, want)
    if got ~= want then
        error(("got:\n%s\nnot:\n%s"):format(tostring(got), tostring(want)), 2)
    end
end

local game = {
    name = "Ada",
    gold = 25,
    search = "",
    shop = { { name = "Lamp", price = 12 }, { name = "Map", price = 40 }, { name = "Rope", price = 8 } },
}
function game:buy(item)
    for i, other in ipairs(self.shop) do
        if other == item then
            table.remove(self.shop, i)
            self.gold = self.gold - item.price
        end
    end
end

-- The author's file, as a copy to edit while it's open.
local path = os.tmpname()
local function write(source)
    local f = assert(io.open(path, "wb"))
    f:write(source)
    f:close()
end
local f = assert(io.open "examples/luax/shop.luax")
local source = f:read "*a"
f:close()
local function edited(from, to)
    local a, b = source:find(from, 1, true)
    return source:sub(1, assert(a, from) - 1) .. to .. source:sub(b + 1)
end
write(source)

local ui = luax.open(path, game)
local page = ui.page
local function press(key)
    page:key(key, "down")
    page:key(key, "up")
end

-- What the state says is on the page, and the same page again is no work to lay out or draw.
equal(ui:update(400, 300), true)
equal(ui:problems(), "")
equal(page:text "title", "Ada's shop")
equal(page:text "gold", "You have 25 g")
equal(page:text "items", "Lamp12 gMap40 gRope8 g")
equal(ui:update(400, 300), false)

-- Typing in the field filters the list, and the row that stays is the one it was.
press "Tab"
page:type "ro"
ui:update(400, 300)
equal(game.search, "ro")
equal(page:text "items", "Rope8 g")

-- The file is edited while the player is typing, who goes on in the same field.
local field = page:element "search"
write(edited("You have {game.gold} g", "{game.gold} gold left"))
equal(ui:reload(), true)
ui:update(400, 300)
equal(ui:problems(), "")
equal(page:text "gold", "25 gold left")
assert(page:element "search" == field)
page:type "p"
ui:update(400, 300)
equal(game.search, "rop")

-- The rope, bought from the keyboard.
press "Tab"
press "Enter"
ui:update(400, 300)
equal(game.gold, 17)
equal(page:text "none", "Nothing here & nothing there")
game.search = ""
ui:update(400, 300)
equal(page:text "items", "Lamp12 gMap40 g")

--- Reloads the file with a mistake in it, and says what was wrong and what the page shows meanwhile.
local function mistake(from, to)
    write(edited(from, to))
    ui:reload()
    ui:update(400, 300)
    return (ui:problems():gsub(path:gsub("%p", "%%%0"), "shop.luax")), page:text "gold"
end

-- Each kind of mistake is at the author's own line, and the page goes on showing what it last could.
local problems, gold = mistake("{game.gold} g</p>", "{game.gold} g</b>")
equal(problems, "shop.luax:28:44: `</b>` doesn't close the `<p>` of line 28\n")
equal(gold, "17 gold left")

problems, gold = mistake("{game.gold} g</p>", "{game.purse.gold} g</p>")
assert(problems:find("shop.luax:28: attempt to index field 'purse' (a nil value)", 1, true), problems)
equal(gold, "17 gold left")

problems, gold = mistake('<p id="gold">', '<p id="gold" onclik={print}>')
equal(problems, "shop.luax:28:9: there's no `onclik`: a handler is onclick, oninput, onsubmit or onfocus\n")
equal(gold, "17 gold left")

-- Ruin's own errors show the author's text too: for an element it doesn't know, a property, and two rows of one key.
equal(mistake("<span>{item.name}</span>", "<spam>{item.name}</spam>"), [[
shop.luax:7:9: warning[unknown-element]: `<spam>` isn't an element Ruin knows
  7 |         <spam>{item.name}</spam>
    |         ^^^^^
  help: did you mean `<span>`?
]])
equal(mistake("opacity: 0.5 }", "opactiy: 0.5 }"), [[
shop.luax:25:21: error[unknown-property]: `opactiy` isn't a property Ruin knows
  25 |             .dear { opactiy: 0.5 }
     |                     ^^^^^^^
  help: did you mean `opacity`?
]])
equal(mistake("key={item.name}", 'key="item"'), [[
shop.luax:6:12: warning[duplicate-key]: two `<li>` in one parent have the key "item"
  6 |     return <li class={dear and "dear"}>
    |            ^^^
  help: give each a key of its own: with the same one, either may be taken for the other
]])

-- And right again.
write(source)
ui:reload()
ui:update(400, 300)
equal(ui:problems(), "")
equal(page:text "gold", "You have 17 g")

os.remove(path)
print "Lua with HTML and CSS in it: passed"
