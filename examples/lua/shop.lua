-- A page of markup bindings, its values from Lua: the shop of docs/binding.md. From the repository's root:
--     cargo build -p ruin-capi
--     RUIN_CAPI_LIB=target/debug/libruin_capi.so luajit examples/lua/shop.lua
package.path = "crates/ruin-capi/bindings/lua/?.lua;" .. package.path
local ruin = require "ruin"

-- What the page shows: an ordinary table, changed however the game likes.
local game = {
    name = "Ada",
    gold = 25,
    shop = { { name = "Lamp", price = 12 }, { name = "Map", price = 40 } },
}

local page = ruin.open "examples/binding/shop.html"
page:bind {
    state = game,
    -- {{money(gold)}} shows what this returns.
    functions = {
        money = function(gold) return gold .. " g" end,
    },
    -- data-on-activated="buy(i)" calls this. Markup counts rows from 0, and Lua from 1.
    handlers = {
        buy = function(i)
            local item = table.remove(game.shop, i + 1)
            game.gold = game.gold - item.price
        end,
    },
}

page:update(400, 300)
assert(page:text "title" == "Ada's shop")
assert(page:text "gold" == "You have 25 g")

-- The first Buy button, from the keyboard.
page:key("Tab", "down")
page:key("Enter", "down")
page:key("Enter", "up")
page:update(400, 300)
assert(#game.shop == 1 and page:text "gold" == "You have 13 g")

local image = page:draw()
assert(image.width == 400 and image.height == 300)
print "A page's values from Lua: passed"
