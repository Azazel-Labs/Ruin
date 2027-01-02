-- Ruin's LuaJIT bindings, tested against the ruin_capi library: every function's export, the structs' sizes, and a
-- page driven as a game drives one. From the repository's root:
--     RUIN_CAPI_LIB=target/debug/libruin_capi.so luajit crates/ruin-capi/bindings/lua/tests/run.lua
local here = arg[0]:match "^(.*)[/\\]tests[/\\]" or "."
package.path = here .. "/?.lua;" .. package.path

local ffi = require "ffi"
local ruin = require "ruin"
local C, K = ruin.C, ruin.K

local failed = 0
local function test(name, f)
    local ok, e = xpcall(f, debug.traceback)
    print((ok and "ok   " or "FAIL ") .. name .. (ok and "" or ": " .. e))
    failed = failed + (ok and 0 or 1)
end

local function equal(got, want)
    if got ~= want then
        error(("got %q, not %q"):format(tostring(got), tostring(want)), 2)
    end
end

local function raises(what, f, ...)
    local ok, e = pcall(f, ...)
    assert(not ok, "it raised nothing")
    assert(tostring(e):find(what, 1, true), ("%q isn't in %q"):format(what, tostring(e)))
end

test("every function is exported", function()
    local file = assert(io.open(here .. "/ruin_native.lua"))
    local source = file:read "*a"
    file:close()
    -- What needs a feature comes after this line.
    source = source:match "^(.-)// Only in a library built with" or source
    local count = 0
    for name in source:gmatch "[ *](ruin_[%w_]+)%(" do
        assert(C[name], name)
        count = count + 1
    end
    assert(count > 300, count)
end)

test("the structs are the sizes the description says", function()
    for name, size in pairs(K.sizes) do
        local want = ffi.abi "64bit" and size[1] or size[2]
        assert(ffi.sizeof(name) == want, name .. " is " .. ffi.sizeof(name) .. " bytes, not " .. want)
    end
end)

test("a page with nothing bound updates and draws", function()
    local page = ruin.page "<html style='background:#f00'></html>"
    equal(page:diagnostics(), "")
    equal(page:update(8, 4), true)
    equal(page:update(8, 4), false)
    local image = page:draw()
    equal(image.width, 8)
    equal(image.height, 4)
    equal(image:bytes(), ("\255\0\0\255"):rep(32))
end)

test("a page's letters and boxes are shapes", function()
    local page = ruin.page "<div id=box style='width: 40px; height: 20px; background: #00f; color: #f00'>o</div>"
    page:update(200, 100, 2)
    local shapes = page:shapes()
    equal(#shapes, 2)
    local box, o = shapes[1], shapes[2]
    equal(box.kind, K.RUIN_SHAPE_BOX)
    assert(page:element(box.element) == page:element "box")
    equal(box.color[2], 1)
    equal(o.kind, K.RUIN_SHAPE_LETTER)
    equal(o.color[0], 1)
    local x, y = page:rect "box"
    equal(box.to_target[4], x)
    equal(box.to_target[5], y)
    equal(box.to_target[0], 2)
    local square = page:outline(1)
    equal(#square, 1)
    equal(square.stroke, 0)
    equal(square.even_odd, false)
    equal(square[1].closed, true)
    equal(#square[1], 2 * 13) -- four sides, each a curve
    equal(#page:outline(2), 2) -- around the o, and around its hole
    local solid = ruin.solid(square, 1)
    equal(#solid.places, #solid.normals)
    equal(#solid.triangles % 3, 0)
    local right, front = 0, 0
    for _, i in ipairs(solid.triangles) do
        right = math.max(right, solid.places[i * 3 - 2])
        front = math.max(front, solid.places[i * 3])
    end
    equal(right, 40)
    equal(front, 1)
    raises("there's no shape 2", page.outline, page, 3)
end)

test("the page follows the state: values, records and lists", function()
    local state = { gold = 3, on = true, hero = { name = "Ada", level = 2 }, bag = { "rope" }, shop = {}, skip = print }
    local page = ruin.page [[
        <p id="a">{{gold}} {{on}} {{hero.name}} {{hero.level}}</p>
        <div id="b">{{for item in bag}}<i>{{item}},</i>{{/for}}</div>
        <div id="c">{{for item in shop}}<i>{{item.name}}={{item.price}};</i>{{/for}}</div>
        {{if !shop}}<p id="d">none</p>{{/if}}]]
    page:bind { state = state }
    page:update(300, 200)
    equal(page:text "a", "3 true Ada 2")
    equal(page:text "b", "rope,")
    equal(page:text "d", "none")
    state.gold, state.on, state.hero = 4, false, { name = "Grace", level = 9 }
    state.bag[2] = "lamp"
    state.shop[1] = { name = "Map", price = 40, notes = { 1, 2 } }
    state.shop[2] = { name = "Key" }
    page:update(300, 200)
    equal(page:text "a", "4 false Grace 9")
    equal(page:text "b", "rope,lamp,")
    equal(page:text "c", "Map=40;Key=;")
    state.gold, state.shop = nil, nil
    page:update(300, 200)
    equal(page:text "a", " false Grace 9")
    equal(page:text "c", "")
end)

test("markup calls Lua functions and handlers", function()
    local state, got = { n = 1 }, {}
    local page = ruin.page [[<p id="p">{{twice(n)}}</p><p id="bad">{{broken(n)}}</p>
        <button id="b" on:activated="{{hit(n, 'x')}}">Go</button>]]
    page:bind {
        state = state,
        functions = {
            twice = function(n) return n * 2 .. "!" end,
            broken = function(n) error("on purpose " .. n) end,
        },
        handlers = {
            hit = function(n, word)
                got[#got + 1] = n .. word
                state.n = n + 1
            end,
        },
    }
    page:update(300, 200)
    equal(page:text "p", "2!")
    assert(page:problems():find "on purpose")
    equal(page:problems(), "")
    assert(page:click "b")
    page:update(300, 200)
    page:click "b"
    page:update(300, 200)
    equal(table.concat(got, " "), "1x 2x")
    equal(page:text "p", "6!")
end)

test("a record is given as the game's own table", function()
    local lamp, rope = { name = "Lamp", price = 12 }, { name = "Rope", price = 3 }
    local state, got = { shop = { lamp, rope }, hero = { name = "Ada" } }, {}
    local page = ruin.page [[<b id="hero">{{hello(hero)}}</b><p id="p">{{for item in shop}}<i>{{tag(item)}},</i>{{/for}}</p>
        <button id="greet" on:activated="{{buy(hero)}}">Go</button>
        {{for item in shop}}<div><button id="{{item.name}}" on:activated="{{buy(item)}}">Buy</button></div>{{/for}}]]
    page:bind {
        state = state,
        functions = {
            hello = function(hero) return "Hello " .. hero.name end,
            tag = function(item) return item.name .. " " .. item.price end,
        },
        handlers = { buy = function(it) got[#got + 1] = it end },
    }
    page:update(300, 200)
    equal(page:problems(), "")
    equal(page:text "hero", "Hello Ada")
    equal(page:text "p", "Lamp 12,Rope 3,")
    assert(page:click "Rope")
    page:update(300, 200)
    assert(page:click "greet")
    page:update(300, 200)
    assert(got[1] == rope and got[2] == state.hero, "the tables themselves")
end)

test("a press is of what was drawn, though the game changed its list since", function()
    local function names(list)
        local all = {}
        for i, item in ipairs(list) do
            all[i] = type(item) == "table" and item.name or item
        end
        return table.concat(all, " ")
    end
    --- Presses Rope once `change` has changed the shop, and says what's left and which place the row had.
    local function press(id, change, key)
        local state, got = { shop = { { name = "Lamp", price = 12 }, { name = "Rope", price = 3 }, { name = "Map", price = 40 } } }, "nothing"
        local page = ruin.page([[{{for item, row in shop]] .. (key or "") .. [[}}<div><button id="{{'item-' + item.name}}"
            on:activated="{{buy(item)}}">{{item.price}}</button><button id="{{'row-' + item.name}}"
            on:activated="{{drop(row)}}">Drop</button></div>{{/for}}]])
        page:bind {
            state = state,
            functions = { id_of = function(item) return item.name end },
            handlers = {
                buy = function(item)
                    for i, it in ipairs(state.shop) do
                        if it == item then
                            table.remove(state.shop, i)
                            got = i - 1
                        end
                    end
                end,
                drop = function(row)
                    table.remove(state.shop, row + 1)
                    got = row
                end,
            },
        }
        page:update(300, 200)
        change(state)
        assert(page:click(id .. "-Rope"))
        page:update(300, 200)
        return names(state.shop) .. ", " .. got
    end
    local function bell() return { name = "Bell", price = 1 } end
    for _, id in ipairs { "item", "row" } do
        equal(press(id, function() end), "Lamp Map, 1")
        equal(press(id, function(s) table.remove(s.shop, 1) end), "Map, 0")
        equal(press(id, function(s) table.insert(s.shop, 1, bell()) end), "Bell Lamp Map, 2")
        equal(press(id, function(s) table.remove(s.shop, 2) end), "Lamp Map, nothing")
        equal(press(id, function(s) s.shop[2] = bell() end), "Lamp Bell Map, nothing")
        equal(press(id, function(s) s.shop[2].price = 2 end), "Lamp Map, 1")
        -- Another table that says nearly the same is another item, as the list still has its own.
        equal(press(id, function(s) s.shop[2] = { name = "Rope", price = 2 } end), "Lamp Rope Map, nothing")
        -- A list that's made anew each time.
        equal(press(id, function(s) s.shop = { bell(), { name = "Rope", price = 3 } } end), "Bell, 1")
        equal(press(id, function(s) s.shop = { bell(), bell() } end), "Bell Bell, nothing")
        equal(press(id, function(s) s.shop = {} end), ", nothing")
        -- A `data-key` alone says which item it is, whatever else about it has changed.
        local key = [[ key item.name]]
        equal(press(id, function(s) s.shop[2].price = 2 end, key), "Lamp Map, 1")
        equal(press(id, function(s) s.shop = { bell(), { name = "Rope", price = 2, made = true } } end, key), "Bell, 1")
        equal(press(id, function(s) s.shop[2] = { name = "Rope 2", price = 3 } end, key), "Lamp Rope 2 Map, nothing")
        equal(press(id, function(s) s.shop = { { name = "Rope 2", price = 3 } } end, key), "Rope 2, nothing")
        equal(press(id, function(s) s.shop[2].name = "Rope 2" end, key), "Lamp Rope 2 Map, nothing")
        -- One that a function makes of the whole table goes by the table, or by one that shows the same.
        key = [[ key id_of(item)]]
        equal(press(id, function(s) s.shop[2].price = 2 end, key), "Lamp Map, 1")
        equal(press(id, function(s) s.shop[2] = { name = "Rope 2", price = 3 } end, key), "Lamp Rope 2 Map, nothing")
        equal(press(id, function(s) s.shop = { bell(), { name = "Rope 2", price = 3 } } end, key), "Bell Rope 2, nothing")
        equal(press(id, function(s) s.shop = { bell(), { name = "Rope", price = 3 } } end, key), "Bell, 1")
    end
end)

test("a press in a list whose key a function makes is of what was drawn too", function()
    --- Clicks Rope and Rope's row once `change` has changed the shop, and says what each handler got.
    local function press(key, change)
        local state = { shop = { { id = 1, name = "Lamp" }, { id = 2, name = "Rope" }, { id = 3, name = "Map" } } }
        local got = {}
        local page = ruin.page([[{{for item, row in shop]] .. key .. [[}}<div><button id="{{'id-' + row}}"
            on:activated="{{buy(item.id)}}">{{item.name}}</button><button id="{{'item-' + row}}"
            on:activated="{{take(item)}}">Take</button></div>{{/for}}]])
        page:bind {
            state = state,
            functions = { slug = function(item) return item.name:lower() end },
            handlers = {
                buy = function(id) got[#got + 1] = id end,
                take = function(item) got[#got + 1] = item.id .. " " .. item.name end,
            },
        }
        page:update(300, 200)
        change(state.shop)
        assert(page:click "id-1" and page:click "item-1")
        page:update(300, 200)
        equal(page:problems(), "")
        return table.concat(got, ", ")
    end
    for _, key in ipairs { [[ key slug(item)]], [[ key item.id]], "" } do
        equal(press(key, function() end), "2, 2 Rope")
        equal(press(key, function(shop) table.remove(shop, 1) end), "2, 2 Rope")
        equal(press(key, function(shop) shop[2], shop[3] = shop[3], shop[2] end), "2, 2 Rope")
        equal(press(key, function(shop) table.insert(shop, 1, { id = 4, name = "Bell" }) end), "2, 2 Rope")
        equal(press(key, function(shop) shop[2].name = "Cord" end), "2, 2 Cord")
        -- What has gone is still what was pressed, for a handler that's given its number alone.
        equal(press(key, function(shop) table.remove(shop, 2) end), "2")
    end
end)

test("typing writes the state", function()
    local state = { name = "Ada" }
    local page = ruin.page [[<input id="i" value="{{name}}"><p id="p">{{name}}</p>]]
    page:bind { state = state }
    page:update(300, 200)
    page:key("Tab", "down")
    page:key("End", "down")
    assert(page:type "é!")
    page:update(300, 200)
    equal(state.name, "Adaé!")
    equal(page:text "p", "Adaé!")
    state.name = "Bo"
    page:update(300, 200)
    equal(page:text "p", "Bo")
end)

test("typing in a list writes the item that it's typed in", function()
    local lamp, rope, map = { name = "Lamp", price = 12 }, { name = "Rope", price = 3 }, { name = "Map", price = 40 }
    local state = { shop = { lamp, rope, map }, notes = { "Shut", "Cold" }, hero = { name = "Ada" } }
    local page = ruin.page [[{{for item in shop key item.name}}<input id="{{item.name}}" value="{{item.price}}">{{/for}}
        {{for n, i in notes}}<input id="{{'note-' + i}}" value="{{n}}">{{/for}}<input id="hero" value="{{hero.name}}">
        <p id="all">{{for item in shop}}{{item.name}} {{item.price}};{{/for}}</p>]]
    page:bind { state = state }
    page:update(300, 200)
    local function type_in(id, typed, meanwhile)
        page:element(id):focus()
        page:key("a", "down", { code = "KeyA", mods = K.RUIN_MOD_CTRL })
        page:type(typed)
        if meanwhile then
            meanwhile()
        end
        page:update(300, 200)
    end
    type_in("Rope", "3.")
    type_in("Rope", "3.50")
    equal(rope.price, 3.5)
    equal(page:text "all", "Lamp 12;Rope 3.5;Map 40;")
    type_in("Lamp", "13", function() state.shop = { map, rope, lamp } end)
    equal(lamp.price .. " " .. map.price, "13 40")
    equal(page:text "all", "Map 40;Rope 3.5;Lamp 13;")
    type_in("Map", "99", function() table.remove(state.shop, 1) end)
    equal(page:text "all", "Rope 3.5;Lamp 13;")
    type_in("note-1", "Warm")
    equal(table.concat(state.notes, " "), "Shut Warm")
    type_in("hero", "Bo")
    equal(state.hero.name, "Bo")
end)

test("an element is read, changed and gone through", function()
    local page = ruin.page [[<style>.on { --size: 4px; color: #f00 }</style><body>
        <button id="play" class="big">Play</button>
        <ul id="list"><li>One</li> and <li id="two">Two</li></ul>
        <input id="name" value="Ada"><input type="checkbox" id="box">]]
    page:update(300, 200)
    local play, list = page:element "play", page:element "list"
    equal(play.text, "Play")
    equal(play.tag, "button")
    equal(play.id, "play")
    equal(tostring(play), "button#play")
    play.text = "Again"
    equal(play.text, "Again")
    play.text = 7
    equal(page:text "play", "7")
    equal(play:set_class("on", true), true)
    equal(play:set_class("on", true), false)
    equal(play:has_class "on", true)
    equal(play:attribute "class", "big on")
    equal(play:attribute "title", nil)
    equal(play:set_attribute("title", "Start"), true)
    equal(play:attribute "title", "Start")
    equal(play:set_attribute "title", true) -- without a value it's removed
    equal(play:attribute "title", nil)
    page:update(300, 200)
    equal(play:custom_property "--size", "4px")
    equal(play:custom_property "--none", nil)
    equal(play:custom_number "--none", nil)
    assert(play.rect.width > 0)
    equal(list.scroll_offset.y, 0)
    local across, down = play:fraction_at(play.rect.x, play.rect.y)
    equal(across, 0)
    equal(down, 0)

    local texts = {}
    for i, row in ipairs(list.children) do
        texts[i] = row.text
        row:set_class("row", true)
    end
    equal(table.concat(texts, ","), "One,Two")
    equal(#list.child_nodes, 3)
    equal(list.child_nodes[2].tag, "")
    local two = page:element "two"
    assert(list.children[2] == two and list.children[1] ~= two)
    assert(two.parent == list)
    assert(page:element(two.node) == two)
    equal(two.next_sibling.exists, false)
    assert(page:body() == list.parent)
    equal(page:body().tag, "body")

    local three = list:add_element("li", { class = "row", id = "three", hidden = true, title = false })
    three.text = "Three"
    equal(three:attribute "hidden", "")
    equal(three:attribute "title", nil)
    three:move_into(list, two)
    local made = list:add_html("<li>Four</li>, <li>Five</li>", list.first_child)
    equal(#made, 3)
    equal(made[3].text, "Five")
    equal(list.text, "Four, FiveOne and ThreeTwo")
    two:remove()
    equal(two.exists, false)
    equal(tostring(two), "an element that was removed")
    raises("run.lua:", function() return two.text end)

    local name, box = page:element "name", page:element "box"
    equal(name.value, "Ada")
    name.value = "Grace"
    equal(name.value, "Grace")
    box.checked = true
    equal(box.checked, true)
    equal(name:focus(), true)
    equal(name:focus(), false)
end)

test("a reference finds its element again", function()
    local html = "<button id=play>Play</button><button id=quit>Quit</button>"
        .. "<ul id=shop><li data-key=7>Sword<li data-key=potion>Potion</ul>"
    local page = ruin.page(html)
    local play, potion, seven = ruin.ref "play", ruin.ref("shop", "potion"), ruin.ref("shop", 7)
    equal(page:element(play).text, "Play")
    equal(page:element(play), page:element "play")
    equal(page:element(potion).text, "Potion")
    equal(page:element(seven).text, "Sword")

    -- The page again, with something before them.
    page:free()
    page = ruin.page("<button id=quit>Quit</button><button id=new>New</button>" .. html:gsub("<button id=quit>Quit</button>", ""))
    page:element(play).text = "Resume"
    equal(page:element "play".text, "Resume")
    equal(page:element "quit".text, "Quit")

    -- Made anew.
    page:element(potion):remove()
    assert(not page:element(potion).exists)
    raises("there's no row `potion` in the list `shop`", function() return page:element(potion).text end)
    raises("no element has the id `none`", function() return page:element(ruin.ref "none").text end)
    page:element "shop":add_html "<li data-key=potion>New"
    equal(page:element(potion).text, "New")

    equal(tostring(play), "#play")
    equal(play, ruin.ref "play")
    equal(seven, ruin.ref("shop", "7"))
    assert(play ~= ruin.ref("play", "7"))
    raises("`id`", ruin.ref)
    page:free()
end)

test("what is wrong with an element is said at the caller's line", function()
    local page = ruin.page "<p id=p>One</p><p id=q>Two</p>"
    page:update(100, 100)
    local p, none = page:element "p", page:element "sadi"
    equal(none.exists, false)
    equal(tostring(none), "no element has the id `sadi`")
    for what, f in pairs {
        ["no element has the id `sadi`"] = function() none.text = "x" end,
        ["`first_child` found none"] = function() return p.first_child.first_child.first_child.text end,
        ["an element has no `txet`"] = function() return p.txet end,
        ["an element has no `onclick`"] = function() p.onclick = print end,
        ["`tag` can't be set"] = function() p.tag = "b" end,
        ["`on` is a boolean, not nil"] = function() p:set_class "on" end,
        ["`text` is a string, not a table"] = function() p.text = {} end,
        ["`parent` is an element, not a string"] = function() p:move_into "q" end,
        ["no element has the id `sadi` "] = function() p:add_text("x", none) local _ = nil end,
        ["with a colon"] = function() p.remove() end,
        ["another page"] = function() p:move_into(ruin.page("<b id=b>"):element "b") end,
    } do
        raises(what:gsub(" $", ""), f)
        raises("run.lua:" .. debug.getinfo(f, "S").linedefined .. ":", f)
    end
    page:free()
    equal(p.exists, false)
    equal(tostring(p), "an element of a page that was freed")
    raises("was freed", function() return p.text end)
    raises("was freed", function() return page:element "p" end)
end)

test("errors say what to do, at the caller's line", function()
    raises("run.lua:", function() local page = ruin.open "nowhere.html" return page end)
    local page = ruin.page "<p id='p'>{{gold}}</p>"
    page:bind { state = { gold = 1 } }
    local function update() page:update(10, 10) end
    raises("bound already", page.bind, page, {})
    raises("no element has the id `q`", page.text, page, "q")
    page.state.gold = {}
    raises("keeps its kind", update)
    raises("run.lua:", update)
    page.state.gold = 1
    page.state.late = 1
    raises("`late`", update)
    raises("must name its parameters", function()
        ruin.page("<p>"):bind { handlers = { any = function(...) end } }
    end)
end)

test("pages are freed, by hand and by the collector", function()
    local page = ruin.page "<p>{{f(1)}}</p>"
    page:bind { functions = { f = function(n) return n end } }
    page:free()
    page:free()
    for i = 1, 200 do
        local p = ruin.page "<p>{{f(1)}}{{n}}</p>"
        p:bind { state = { n = i }, functions = { f = function(n) return n end } }
        p:update(20, 20)
        p:draw()
    end
    collectgarbage()
    collectgarbage()
end)

test("a thousand frames, compiled, are right", function()
    local state = { n = 0, rows = { { v = 0 }, { v = 0 }, { v = 0 } } }
    local page = ruin.page [[<p id="p">{{n}}</p><p id="r">{{for r in rows}}<b>{{r.v}} </b>{{/for}}</p>]]
    page:bind { state = state }
    for i = 1, 1000 do
        state.n = i
        state.rows[i % 3 + 1] = { v = i }
        page:mouse_moved(i % 50, 5)
        page:update(100, 100)
    end
    equal(page:text "p", "1000")
    equal(page:text "r", "999 1000 998 ")
end)

print(failed == 0 and "all passed" or failed .. " failed")
os.exit(failed == 0 and 0 or 1)
