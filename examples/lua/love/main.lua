-- A page in a LÖVE game: the shop of docs/binding.md, with the game's own drawing over it. ../README.md says how to run
-- it.
local here = love.filesystem.getSource()
package.path = here .. "/../../../crates/ruin-capi/bindings/lua/?.lua;" .. package.path
local ffi = require "ffi"
local ruin = require "ruin"

local game = {
    name = "Ada",
    gold = 60,
    shop = {
        { name = "Lamp", price = 12 },
        { name = "Rope", price = 8 },
        { name = "Map", price = 40 },
    },
}

local page, picture, pixels
local checking, frame = false, 0

function love.load(args)
    checking = args[1] == "--check"
    love.keyboard.setKeyRepeat(true)
    page = ruin.open(here .. "/../../binding/shop.html")
    page:bind {
        state = game,
        functions = {
            money = function(gold) return gold .. " g" end,
        },
        handlers = {
            buy = function(i)
                local item = table.remove(game.shop, i + 1)
                game.gold = game.gold - item.price
            end,
        },
    }
end

function love.update()
    local width, height = love.graphics.getPixelDimensions()
    page:set_time(love.timer.getTime())
    -- Drawn again only when it looks different.
    if page:update(width, height, love.graphics.getDPIScale()) or not picture then
        local image = page:draw()
        if not picture or image.width ~= pixels:getWidth() or image.height ~= pixels:getHeight() then
            pixels = love.image.newImageData(image.width, image.height)
            picture = love.graphics.newImage(pixels)
        end
        ffi.copy(pixels:getFFIPointer(), image.pixels, image.size)
        picture:replacePixels(pixels)
    end
end

-- What CI runs, `love examples/lua/love --check`: buys the lamp, keeps a picture and quits.
local function check()
    frame = frame + 1
    if frame == 2 then
        love.keypressed "tab"
        love.keypressed "return"
        love.keyreleased "return"
    elseif frame == 4 then
        love.graphics.captureScreenshot "shop.png"
    elseif frame == 6 then
        local ok = #game.shop == 2 and page:text "gold" == "You have 48 g"
        print(ok and "The page in LÖVE: passed" or "The page in LÖVE says: " .. page:text "gold")
        print(love.filesystem.getSaveDirectory() .. "/shop.png")
        love.event.quit(ok and 0 or 1)
    end
end

function love.draw()
    love.graphics.draw(picture, 0, 0, 0, 1 / love.graphics.getDPIScale())
    -- The game's own: a coin for each piece of gold.
    love.graphics.setColor(1, 0.8, 0.2)
    for i = 0, game.gold - 1 do
        love.graphics.circle("fill", 400 + i % 6 * 11, 40 + math.floor(i / 6) * 11, 4)
    end
    love.graphics.setColor(1, 1, 1)
    if checking then
        check()
    end
end

-- LÖVE's mouse is in its own units, and the page's in pixels.
function love.mousemoved(x, y)
    page:mouse_moved(love.window.toPixels(x, y))
end

function love.mousepressed(x, y, button)
    x, y = love.window.toPixels(x, y)
    page:mouse_pressed(x, y, button)
end

function love.mousereleased(x, y, button)
    x, y = love.window.toPixels(x, y)
    page:mouse_released(x, y, button)
end

function love.mousefocus(inside)
    if not inside then
        page:mouse_left()
    end
end

function love.wheelmoved(x, y)
    page:wheel(-x, -y)
end

-- LÖVE's names for keys that a browser names otherwise. A letter or a digit is itself in both.
local KEYS = {
    ["return"] = "Enter", kpenter = "Enter", tab = "Tab", escape = "Escape", backspace = "Backspace", delete = "Delete",
    up = "ArrowUp", down = "ArrowDown", left = "ArrowLeft", right = "ArrowRight", home = "Home", ["end"] = "End",
    pageup = "PageUp", pagedown = "PageDown", space = " ",
}

local function key(name, down, repeating)
    local is, mods = love.keyboard.isDown, 0
    if is("lshift", "rshift") then mods = mods + ruin.K.RUIN_MOD_SHIFT end
    if is("lctrl", "rctrl") then mods = mods + ruin.K.RUIN_MOD_CTRL end
    if is("lalt", "ralt") then mods = mods + ruin.K.RUIN_MOD_ALT end
    if is("lgui", "rgui") then mods = mods + ruin.K.RUIN_MOD_META end
    page:key(KEYS[name] or name, down, { repeating = repeating, mods = mods })
end

function love.keypressed(name, _, repeating)
    key(name, true, repeating)
end

function love.keyreleased(name)
    key(name, false)
end

function love.textinput(typed)
    page:type(typed)
end
