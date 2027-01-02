-- ruin.lua: Ruin for LuaJIT. A page of HTML and CSS that shows a plain Lua table, calls your functions, takes input
-- and draws an image. docs/lua.md has how to use it, and ruin_native.lua beside this file the whole C API.
--
--     local ruin = require "ruin"
--     local game = { gold = 25, shop = { { name = "Lamp", price = 12 }, { name = "Map", price = 40 } } }
--     local page = ruin.open "shop.html"
--     page:bind {
--         state = game,
--         functions = { money = function(n) return n .. " g" end },            -- {money(gold)}
--         handlers = { buy = function(i) table.remove(game.shop, i + 1) end }, -- on:activated="{{buy(i)}}"
--     }
--     page:update(400, 300) -- once a frame, after the frame's input
--
-- The library is ruin_capi (ruin_capi.dll, libruin_capi.so, libruin_capi.dylib), built by `cargo build -p ruin-capi`:
-- where the system looks for libraries, or at the path in the environment variable RUIN_CAPI_LIB.

local ffi = require "ffi"
local K = require "ruin_native"
local C = ffi.load(os.getenv "RUIN_CAPI_LIB" or "ruin_capi")

if C.ruin_abi_version() ~= K.RUIN_ABI_VERSION then
    error(("ruin.lua is for version %d of Ruin's C API, and the ruin_capi library has version %d: use both from the " ..
        "same release"):format(K.RUIN_ABI_VERSION, C.ruin_abi_version()))
end

---@class ruin
---@field C ffi.namespace* the library, for the C API's own functions: `ruin.C.ruin_document_focus(page.doc, node)`
---@field K table the C API's constants: `ruin.K.RUIN_MOD_SHIFT`
local ruin = { C = C, K = K }

--------------------------------------------------------------------------------------------------- strings and values

local function text(s)
    return s.len > 0 and ffi.string(s.ptr, s.len) or ""
end

--- Raises Ruin's last error, at the line that called the function that calls this.
local function fail()
    error("ruin: " .. text(C.ruin_last_error()), 3)
end

local Str = ffi.typeof "RuinStr"

--- A Lua string as the C API takes text, for its own functions: `ruin.C.ruin_document_element(page.doc, ruin.str "menu")`.
--- It's a view of the string, which has to be held for as long as the view is used. A literal always is.
---@param s string
---@return ffi.cdata* a `RuinStr`
function ruin.str(s)
    return Str(s, #s)
end
local view = ruin.str

local function read(v)
    if v.kind == K.RUIN_VALUE_NUMBER then
        return v.number
    elseif v.kind == K.RUIN_VALUE_BOOL then
        return v.boolean
    end
    return text(v.text)
end

--- Writes a Lua value into a RuinModelValue; nil is empty text. False for a type markup has no value of.
local function write(out, v)
    local kind = type(v)
    if kind == "number" then
        out.kind, out.number = K.RUIN_VALUE_NUMBER, v
    elseif kind == "boolean" then
        out.kind, out.boolean = K.RUIN_VALUE_BOOL, v
    elseif kind == "string" or v == nil then
        out.kind, out.text.ptr, out.text.len = K.RUIN_VALUE_TEXT, v or "", v and #v or 0
    else
        return false
    end
    return true
end

--- The arguments of a function that `state` is for.
local function arguments(call, state)
    local args = {}
    for i = 1, tonumber(call.arg_count) do
        local arg = call.args[i - 1]
        if arg.kind == K.RUIN_VALUE_RECORD then
            -- The game's own table: the record of that name, or a row of the list.
            local of = state and state[text(arg.text)]
            local row = of and of[tonumber(arg.number) + 1]
            args[i] = type(row) == "table" and row or of
        else
            args[i] = read(arg)
        end
    end
    return args
end

--- What a list had when the page was given it: its rows, and what they showed, `width` fields after another for each.
local function keep(kept, list, fields)
    kept = kept or { rows = {}, cells = {} }
    kept.width = math.max(#fields, 1)
    for i = 1, math.max(#kept.rows, #list) do
        local row = list[i]
        kept.rows[i] = row
        for f = 1, kept.width do
            local cell = row
            if #fields > 0 then
                cell = row and row[fields[f]]
            end
            kept.cells[(i - 1) * kept.width + f] = cell
        end
    end
    return kept
end

--- How many of what the page shows of row `i` is so of `row` too.
local function alike(kept, fields, row, i)
    if #fields == 0 then
        return row == kept.rows[i] and 1 or 0
    end
    local same = 0
    for f = 1, #fields do
        if type(row) == "table" and row[fields[f]] == kept.cells[(i - 1) * kept.width + f] then
            same = same + 1
        end
    end
    return same
end

--- The place nearest to `at` for which `is_it` is true, of `count`.
local function nearest(count, at, is_it)
    for by = 0, math.max(at, count) do
        for _, i in ipairs { at - by, at + by } do
            if i >= 1 and i <= count and is_it(i) then
                return i
            end
        end
    end
end

--- Where the fields in `key` are in `fields`, or nil when there are none, and for a key that's worked out from a whole table:
--- that says nothing more than that it's the same table.
local function key_places(key, fields, was)
    local places = {}
    for k, name in ipairs(key) do
        if name == "" and #fields == 0 and type(was) ~= "table" then
            places[k] = 1
        end
        for f = 1, #fields do
            if fields[f] == name then
                places[k] = f
            end
        end
        if not places[k] then
            return nil
        end
    end
    return places[1] and places
end

--- Where what was drawn as row `i` is in `list` now, or nil when it's gone. The fields in `key` alone say which it is. Without
--- any, it's that table itself, or in a list that's made anew each time, one that shows the same.
local function row_now(kept, fields, list, i, key)
    local was, width = kept.rows[i], kept.width
    local places = key_places(key, fields, was)
    if places then
        return nearest(#list, i, function(at)
            local row = list[at]
            for _, f in ipairs(places) do
                local cell = row
                if #fields > 0 then
                    cell = type(row) == "table" and row[fields[f]] or nil
                end
                if cell ~= (kept.cells[(i - 1) * width + f] or nil) then
                    return false
                end
            end
            return true
        end)
    end
    local found = nearest(#list, i, function(at) return rawequal(list[at], was) end)
    if found or #list == 0 then
        return found
    end
    local here, before, same_tables = {}, {}, false
    for at = 1, #list do
        if type(list[at]) == "table" then
            here[list[at]] = true
        end
    end
    for _, row in ipairs(kept.rows) do
        if row == row then -- NaN can't be a key.
            before[row] = true
        end
        same_tables = same_tables or here[row] == true
    end
    if same_tables and type(was) == "table" then
        return nil -- The list still has its own tables, so one that looks like it is another.
    end
    found = nearest(#list, i, function(at) return alike(kept, fields, list[at], i) == width end)
    if found or key[1] then
        return found
    end
    -- It changed where it is, unless what's there now is another. A cheaper lamp is still that lamp, and a bell isn't.
    local there = list[i]
    if there == nil or before[there] then
        return nil
    end
    for other = 1, #kept.rows do
        if alike(kept, fields, there, other) == width then
            return nil
        end
    end
    return (#fields == 0 or alike(kept, fields, there, i) * 2 >= width) and i or nil
end

local origin, key_field = ffi.new "RuinOrigin", ffi.new "RuinStr"

--- The fields that say which item argument `i` is from, which its list's `key` reads. Without `i`, which one was typed in.
local function key_of(model, i)
    local key = {}
    while i and C.ruin_model_call_key(model, i - 1, #key, key_field)
        or not i and C.ruin_model_edit_key(model, #key, key_field) do
        key[#key + 1] = text(key_field)
    end
    return key
end

--- The arguments of a handler, and how many. Nil when one is an item, or the row of one, that its list no longer has: the
--- game may have changed the list since the page was drawn, and what was pressed is what was drawn.
local function pressed(self, call)
    local args, count = arguments(call, self.state), tonumber(call.arg_count)
    for i = 1, count do
        if C.ruin_model_call_origin(self.model, i - 1, origin) then
            local name, is_row = text(origin.name), origin.part == K.RUIN_PART_ROW
            local kept = self.shown.rows[name]
            if kept and (is_row or origin.part == K.RUIN_PART_ITEM and call.args[i - 1].kind == K.RUIN_VALUE_RECORD) then
                local list = self.state[name] or {}
                local now = row_now(kept, self.shown.fields[name], list, tonumber(origin.row) + 1, key_of(self.model, i))
                if not now then
                    return nil
                end
                -- Markup counts from 0.
                args[i] = is_row and now - 1 or list[now]
            end
        end
    end
    return args, count
end

--- Sets what was typed in a field of a record or of a list's item, or in an item that's a plain value: in the item that it was
--- typed in, wherever the game has that by now.
local function take_edit(self, at, value)
    local name, field = text(at.name), text(at.field)
    local list, kind = self.state[name], self.shown.kinds[name]
    if type(list) ~= "table" then
        return
    elseif kind == "record" then
        list[field] = value
        return
    elseif kind ~= "list" then
        return
    end
    local kept, fields, i = self.shown.rows[name], self.shown.fields[name], tonumber(at.row) + 1
    local now = row_now(kept, fields, list, i, key_of(self.model))
    if not now then
        return
    elseif #fields == 0 then
        list[now], kept.rows[i], kept.cells[i] = value, value, value
        return
    end
    list[now][field] = value
    for f = 1, #fields do
        if fields[f] == field then
            kept.cells[(i - 1) * kept.width + f] = value
        end
    end
end

--- How many arguments a function names.
local function arity(name, f)
    local info = debug.getinfo(f, "u")
    if info.isvararg then
        error(("ruin: `%s` must name its parameters, as Ruin checks each call in the page: function(a, b)"):format(name), 3)
    end
    return info.nparams
end

------------------------------------------------------------------------------------- functions that markup calls

-- LuaJIT has room for few C callbacks, and never gives one back by itself: this one answers for every page, by the
-- number each function was given.
local answers, next_answer = {}, 1
-- The state of the page each of them is for, which only the page keeps.
local states = setmetatable({}, { __mode = "v" })

local answer_value = ffi.new "RuinModelValue"

local answer_callback = ffi.cast("RuinFunction", function(call, answer, data)
    -- An error can't go through Ruin.
    local ok, result = pcall(function()
        local id = tonumber(ffi.cast("intptr_t", data))
        return answers[id](unpack(arguments(call, states[id])))
    end)
    if not ok then
        result = tostring(result)
        C.ruin_answer_fail(answer, view(result))
    elseif write(answer_value, result) then
        C.ruin_answer_set(answer, answer_value)
    else
        result = "it returned a " .. type(result)
        C.ruin_answer_fail(answer, view(result))
    end
end)

------------------------------------------------------------------------------------------------------------ pages

---@class ruin.Page
---@field doc ffi.cdata* the RuinDocument, for the C API's own functions
---@field model ffi.cdata*? the RuinModel, once the page is bound
---@field state table what the page shows, as given to `bind`
local Page = {}
Page.__index = Page

local function release(held)
    if held.doc then
        C.ruin_model_free(held.model)
        C.ruin_document_free(held.doc)
        for _, id in ipairs(held.functions) do
            answers[id] = nil
        end
        held.doc = nil
    end
end

local function page(doc)
    if doc == nil then
        error("ruin: " .. text(C.ruin_last_error()), 3)
    end
    -- One finalizer for both handles, as the model goes before its document.
    local held = { doc = doc, model = nil, functions = {} }
    local alive = newproxy(true)
    getmetatable(alive).__gc = function() release(held) end
    return setmetatable({ doc = doc, model = nil, held = held, alive = alive }, Page)
end

--- Makes a page from HTML, with its `<style>` elements.
---@param html string
---@return ruin.Page
function ruin.page(html)
    local made = page(C.ruin_document_from_html(view(html)))
    return made
end

--- Opens an HTML file, with the style sheets and pictures it links.
---@param path string
---@return ruin.Page
function ruin.open(path)
    local made = page(C.ruin_document_open(view(path)))
    return made
end

--- The library's version.
---@return string
function ruin.version()
    return text(C.ruin_version())
end

--- Frees the page now, and not when Lua next collects it. Don't use it, its `doc` or its `model` afterwards.
function Page:free()
    release(self.held)
    self.doc, self.model = nil, nil
end

--- What's wrong with the page's HTML and CSS, with lines and fixes: empty when nothing is.
---@return string
function Page:diagnostics()
    return text(C.ruin_document_diagnostics(self.doc))
end

------------------------------------------------------------------------------------------------- what a page shows

local scratch = ffi.new "RuinModelValue"

-- Arrays that every call shares and that grow to the longest list, so handing one over makes no garbage.
local values, value_room = ffi.new("RuinModelValue[?]", 64), 64
local names, name_room = ffi.new("RuinStr[?]", 16), 16

local function make_room(for_values, for_names)
    if for_values > value_room then
        value_room = math.max(for_values, value_room * 2)
        values = ffi.new("RuinModelValue[?]", value_room)
    end
    if for_names > name_room then
        name_room = math.max(for_names, name_room * 2)
        names = ffi.new("RuinStr[?]", name_room)
    end
end

local SCALARS = { number = true, string = true, boolean = true }

local function kind_of(v)
    if type(v) ~= "table" then
        return "value"
    end
    return (#v > 0 or next(v) == nil) and "list" or "record"
end

--- Notes the fields of `t` that markup can read and `fields` doesn't have yet.
local function add_fields(fields, t)
    for k, v in pairs(t) do
        if type(k) == "string" and not fields[k] and SCALARS[type(v)] then
            fields[#fields + 1] = k
            fields[k] = true
        end
    end
end

local function bad(name, what)
    error(("ruin: `%s` %s"):format(name, what), 0)
end

--- Gives the page a list or a record.
local function give_table(self, name, kind, v)
    if type(v) ~= "table" then
        bad(name, ("was a %s, and is now a %s: a name keeps its kind"):format(kind, type(v)))
    end
    local fields = self.shown.fields[name]
    if not fields then
        fields = {}
        self.shown.fields[name] = fields
    end
    local rows = kind == "list" and #v or 1
    if kind == "record" then
        add_fields(fields, v)
    else
        for i = 1, rows do
            if type(v[i]) == "table" then
                add_fields(fields, v[i])
            end
        end
    end
    local count = #fields
    make_room(rows * math.max(count, 1), count)
    for f = 1, count do
        names[f - 1].ptr, names[f - 1].len = fields[f], #fields[f]
    end
    if kind == "record" then
        for f = 1, count do
            if not write(values[f - 1], v[fields[f]]) then
                bad(name .. "." .. fields[f], "is now a " .. type(v[fields[f]]))
            end
        end
        return C.ruin_model_set_record(self.model, view(name), names, values, count)
    end
    for i = 1, rows do
        local row = v[i]
        if count == 0 then
            if not write(values[i - 1], row) then
                bad(name, "has a row with nothing to show: a " .. type(row))
            end
        elseif type(row) ~= "table" then
            bad(name, "has rows that are tables and rows that aren't")
        else
            for f = 1, count do
                if not write(values[(i - 1) * count + f - 1], row[fields[f]]) then
                    bad(name .. "." .. fields[f], "is now a " .. type(row[fields[f]]))
                end
            end
        end
    end
    self.shown.rows[name] = keep(self.shown.rows[name], v, fields)
    return C.ruin_model_set_list(self.model, view(name), names, count, values, rows)
end

--- Gives the page one name of its state, if it isn't what the page has.
local function give(self, name, v)
    local shown = self.shown
    local kind = shown.kinds[name]
    if not kind then
        kind = kind_of(v)
        shown.kinds[name] = kind
    elseif kind == "value" and shown.values[name] == v then
        return
    end
    local status
    if kind == "value" then
        if not write(scratch, v) then
            bad(name, ("was a value, and is now a %s: a name keeps its kind"):format(type(v)))
        end
        status = C.ruin_model_set(self.model, view(name), scratch)
        shown.values[name] = v
    else
        status = give_table(self, name, kind, v == nil and {} or v)
    end
    if status == K.RUIN_CHANGE_FAILED then
        bad(name, "can't be shown: " .. text(C.ruin_last_error()))
    end
end

--- Gives the page what `state` has now. An error is at the line that called what calls this.
local function show(self)
    local state, kinds = self.state, self.shown.kinds
    local ok, e = pcall(function()
        for name, v in pairs(state) do
            if type(name) == "string" and (kinds[name] or type(v) == "table" or SCALARS[type(v)]) then
                give(self, name, v)
            end
        end
        for name in pairs(kinds) do
            if state[name] == nil then
                give(self, name, nil)
            end
        end
    end)
    if not ok then
        error(e, 3)
    end
end

--- Connects the page's markup to a Lua table and functions.
---
--- `state`'s names are what markup reads: a number, string or boolean as `{{gold}}`, a table with string keys as a
--- record, `{{hero.name}}`, and an array as a list, `{{for item in shop}}`, of records or plain values. Change it
--- however you like: the page follows at the next `update`. What the user types into a field with `value="{{name}}"`,
--- `"{{hero.name}}"` or `"{{item.count}}"` is written back into it, and into that item's own table. Functions, and tables inside records, are left out; every name the page uses must be
--- there by now, an empty table for an empty list.
---
--- `functions` work out what a page shows, `{{money(gold)}}`, and change nothing. `handlers` are called for the page's
--- events, `on:activated="{{buy(i)}}"`, during `update`, and may do anything. Both name their parameters. A whole record,
--- `buy(item)`, is given as your own table, and `buy(row)` its place, from 0, even if you changed the list since the page was
--- drawn. Nothing is called for an item that's gone.
---@param with { state?: table, functions?: table<string, function>, handlers?: table<string, function> }
---@return ruin.Page
function Page:bind(with)
    if self.model then
        error("ruin: the page is bound already", 2)
    end
    self.model = C.ruin_model_new(self.doc)
    if self.model == nil then
        fail()
    end
    self.held.model = self.model
    self.state = with.state or {}
    self.handlers = with.handlers or {}
    self.shown = { kinds = {}, values = {}, fields = {}, rows = {} }
    for name, f in pairs(with.functions or {}) do
        local id, count = next_answer, arity(name, f)
        next_answer = id + 1
        answers[id], states[id] = f, self.state
        self.held.functions[#self.held.functions + 1] = id
        local data = ffi.cast("void *", ffi.cast("intptr_t", id))
        if C.ruin_model_function(self.model, view(name), count, answer_callback, data) ~= K.RUIN_OK then
            fail()
        end
    end
    for name, f in pairs(self.handlers) do
        if C.ruin_model_handler(self.model, view(name), arity(name, f)) ~= K.RUIN_OK then
            fail()
        end
    end
    show(self)
    if C.ruin_model_bind(self.model, self.doc, 0) ~= K.RUIN_OK then
        fail()
    end
    return self
end

--- Sets the page's clock, in seconds: what its animations and transitions run on. Before each `update`.
---@param seconds number
function Page:set_time(seconds)
    C.ruin_document_set_time(self.doc, seconds)
end

--- Brings the page up to date, for a target this many pixels big, at `scale` pixels for each CSS pixel (1 when left
--- out): calls the handlers that the input since the last time asks for, then shows the state. Once a frame, after its
--- input.
---@param width integer
---@param height integer
---@param scale? number
---@return boolean changed whether it looks different, and needs drawing again
function Page:update(width, height, scale)
    if self.model then
        local shown = self.shown
        if C.ruin_model_take_events(self.model, self.doc) ~= K.RUIN_OK then
            fail()
        end
        for name, kind in pairs(shown.kinds) do
            if kind == "value" and C.ruin_model_get(self.model, view(name), scratch) == K.RUIN_OK then
                -- What the page has and wasn't given is what the user typed. Nil was given as empty text.
                local now, given = read(scratch), shown.values[name]
                if now ~= given and not (given == nil and now == "") then
                    self.state[name], shown.values[name] = now, now
                end
            end
        end
        while C.ruin_model_next_edit(self.model, origin, scratch) do
            take_edit(self, origin, read(scratch))
        end
        local call = ffi.new "RuinCall"
        while self.model and C.ruin_model_next_call(self.model, call) do
            local args, count = pressed(self, call)
            if args then
                self.handlers[text(call.name)](unpack(args, 1, count))
            end
        end
        if not self.model then
            return false -- a handler freed the page
        end
        show(self)
        if C.ruin_model_flush(self.model, self.doc) ~= K.RUIN_OK then
            fail()
        end
    end
    local damage = C.ruin_document_update(self.doc, width, height, scale or 1)
    if damage == K.RUIN_DAMAGE_ERROR then
        fail()
    end
    return damage ~= K.RUIN_DAMAGE_NONE
end

--- What went wrong in the page's `functions` since this was last asked, with each one's place in the page.
---@return string
function Page:problems()
    return self.model and text(C.ruin_model_take_problems(self.model)) or ""
end

--- Whether an animation or a transition is running or an animated picture plays, so that it needs another `update` as time
--- goes on.
---@return boolean
function Page:is_animating()
    return C.ruin_document_is_animating(self.doc)
end

--- When it next changes by itself, in seconds on its own clock: the current time while something moves with every frame, the
--- time of its next frame when only animated pictures play, and nil when nothing does.
---@return number?
function Page:next_frame_at()
    local at = C.ruin_document_next_frame_at(self.doc)
    return at >= 0 and at or nil
end

---------------------------------------------------------------------------------------------------------- elements

-- An element is a page and a node's number. What it can do is mostly in ruin_native.lua, for each of the C API's functions
-- that is an element's own. This has the rest: how one is found, compared and counted among its parent's children, and
-- what says why a call can't be made.

---@class ruin.Element
---@field page ruin.Page the page it's in
---@field node ffi.cdata* its number, a `uint64_t`, for the C API's own functions: `ruin.K.RUIN_NO_NODE`, 0, for one that wasn't found
---@field exists boolean whether it was found, and is in its page still: this is never an error for one that isn't
---@field id string? its `id`: `closest_id` is its own or the nearest one's around it
---@field children ruin.Element[] the elements directly in it, in order, without the text between them: those there are now, so the page can be changed while they're gone through
---@field child_nodes ruin.Element[] its `children`, and the pieces of text among them, whose `tag` is empty
---@operator eq(ruin.Element): boolean
local Element = {}

--- An element of `page`. `asked` is the `id` or the `ruin.ref` it was looked up by, or the member that gave it: for saying what
--- isn't there.
local function element(page, node, asked, by_id)
    return setmetatable({ page = page, node = node, asked = asked or false, by_id = by_id or false }, Element)
end

-- The files that an error isn't at: it's at the line that called them.
local ours = { [debug.getinfo(1, "S").source] = true, [debug.getinfo(K.elements, "S").source] = true }

local function raise(message)
    local level, info = 1, nil
    repeat
        level = level + 1
        info = debug.getinfo(level, "S")
    until not info or not ours[info.source]
    error("ruin: " .. message, level)
end

--- What to say of an element that isn't there.
local function missing(e)
    return type(e.asked) == "table" and ("there's no %s"):format(tostring(e.asked))
        or e.by_id and ("no element has the id `%s`"):format(e.asked)
        or e.asked and ("there's no element here: `%s` found none"):format(e.asked)
        or "this is no element"
end

local function is_element(e)
    return getmetatable(e) == Element
end

--- What the members in ruin_native.lua call.
local h = {}

--- The page, for a call about this element.
function h.raw(e)
    if not is_element(e) then
        raise "call it on an element, with a colon: element:remove()"
    elseif e.node == K.RUIN_NO_NODE then
        raise(missing(e))
    elseif not e.page.doc then
        raise "the element's page was freed"
    end
    return e.page.doc
end

--- `raw`, for a call whose answer may look like a failure: `answered` says which it was.
function h.ask(e)
    local doc = h.raw(e)
    C.ruin_clear_last_error()
    return doc
end

function h.answered()
    if C.ruin_last_status() ~= K.RUIN_OK then
        raise(text(C.ruin_last_error()))
    end
end

function h.worked(status)
    if status ~= K.RUIN_OK then
        raise(text(C.ruin_last_error()))
    end
end

function h.changed(change)
    if change == K.RUIN_CHANGE_FAILED then
        raise(text(C.ruin_last_error()))
    end
    return change == K.RUIN_CHANGED
end

--- What member `from` found.
function h.at(e, node, from)
    return element(e.page, node, from)
end

function h.text(s, none)
    if none and s.ptr == nil then
        return nil
    end
    return text(s)
end

local function mistaken(name, wanted, got)
    raise(("`%s` is a %s, not a %s"):format(name, wanted, type(got)):gsub("a nil$", "nil"):gsub(" a element", " an element"))
end

function h.check(value, name, wanted)
    if type(value) ~= wanted then
        mistaken(name, wanted, value)
    end
end

--- A string, or a number as one.
function h.string(s, name, none)
    if type(s) == "number" then
        return tostring(s)
    elseif type(s) ~= "string" and not (s == nil and none) then
        mistaken(name, "string", s)
    end
    return s
end

function h.view(s)
    return s and view(s) or Str()
end

--- A struct, or a table that has its fields.
function h.struct(value, name, of, none)
    if type(value) == "table" then
        return ffi.new(of, value)
    elseif type(value) ~= "cdata" and not (value == nil and none) then
        mistaken(name, "table", value)
    end
    return value
end

--- The number of another element in a call. One that the call can go without may be nil, or not there, but not when it was
--- looked up by its `id`: a misspelled one isn't left out in silence.
function h.other(e, other, name, none)
    if other == nil and none then
        return K.RUIN_NO_NODE
    elseif not is_element(other) then
        mistaken(name, "element", other)
    elseif other.node == K.RUIN_NO_NODE and (other.by_id or not none) then
        raise(missing(other))
    elseif other.node ~= K.RUIN_NO_NODE and other.page ~= e.page then
        raise(("`%s` is an element of another page"):format(name))
    end
    return other.node
end

local get, set, method = K.elements(C, h)

function get:exists()
    return self.node ~= K.RUIN_NO_NODE and self.page.doc ~= nil and C.ruin_document_contains(self.page.doc, self.node)
end

function get:id()
    return self:attribute "id"
end

local function inside(e, texts)
    local found, at = {}, e.first_child
    while at.node ~= K.RUIN_NO_NODE do
        if texts or at.tag ~= "" then
            found[#found + 1] = at
        end
        at = at.next_sibling
    end
    return found
end

function get:children()
    return inside(self, false)
end

function get:child_nodes()
    return inside(self, true)
end

--- Makes an element `tag` with `attributes`, puts it into this one before its child `before` (after its last when that's
--- left out), and returns it: `list:add_element("li", { class = "row" })`. An attribute that's `true` is there without a value,
--- as `disabled` is, and one that's `false` isn't. Nothing is parsed. In C: `ruin_document_create_element`.
---@param tag string
---@param attributes? table<string, string|number|boolean>
---@param before? ruin.Element
---@return ruin.Element
function method:add_element(tag, attributes, before)
    tag = h.string(tag, "tag", false)
    if attributes ~= nil and (type(attributes) ~= "table" or is_element(attributes)) then
        mistaken("attributes", "table", attributes)
    end
    -- By name, so that the page is the same each time.
    local names, values = {}, {}
    for name, value in pairs(attributes or {}) do
        if type(name) ~= "string" then
            raise "`attributes` has a name for each value: { class = \"row\" }"
        elseif value ~= false then
            names[#names + 1] = name
            values[name] = value == true and "" or h.string(value, name, false)
        end
    end
    table.sort(names)
    local attrs = ffi.new("RuinAttr[?]", math.max(#names, 1))
    for i, name in ipairs(names) do
        attrs[i - 1].name, attrs[i - 1].value = view(name), view(values[name])
    end
    local node = C.ruin_document_create_element(
        h.ask(self), self.node, h.other(self, before, "before", true), view(tag), attrs, #names)
    h.answered()
    return h.at(self, node, "add_element")
end

--- Parses `html`, puts what it makes into this element before its child `before` (after its last when that's left out), and
--- returns that: the elements and pieces of text that aren't in another of them. What's wrong with the markup is in
--- `page:diagnostics()`. In C: `ruin_document_insert_html`.
---@param html string
---@param before? ruin.Element
---@return ruin.Element[]
function method:add_html(html, before)
    html = h.string(html, "html", false)
    local first, count = ffi.new "RuinNode[1]", ffi.new "size_t[1]"
    h.worked(C.ruin_document_insert_html(
        h.raw(self), self.node, h.other(self, before, "before", true), view(html), first, 1, count))
    -- They're one after another, so the first leads to the rest.
    local made = {}
    for i = 1, tonumber(count[0]) do
        made[i] = i == 1 and h.at(self, first[0], "add_html") or made[i - 1].next_sibling
    end
    return made
end

function Element:__index(name)
    local read = get[name]
    if read then
        return read(self)
    end
    return method[name] or raise(("an element has no `%s`"):format(tostring(name)))
end

function Element:__newindex(name, value)
    local write = set[name]
    if write then
        write(self, value)
    elseif get[name] or method[name] then
        raise(("an element's `%s` can't be set"):format(name))
    else
        raise(("an element has no `%s`"):format(tostring(name)))
    end
end

--- Whether both are the same element of the same page. All that aren't there are the same.
function Element.__eq(a, b)
    return a.node == b.node and (a.node == K.RUIN_NO_NODE or a.page == b.page)
end

--- Its tag and its `id`, for a log: `button#play`. This is never an error.
function Element:__tostring()
    if self.node == K.RUIN_NO_NODE then
        return missing(self)
    elseif not self.page.doc then
        return "an element of a page that was freed"
    elseif not self.exists then
        return "an element that was removed"
    end
    local tag, id = self.tag, nil
    if tag == "" then
        return ("%q"):format(self.text)
    end
    id = self.id
    return id and tag .. "#" .. id or tag
end

--- An element by its name, to keep in a variable: see `ruin.ref`.
---@class ruin.ElementRef
---@field id string its `id`, or its list's
---@field key string? the key of a row
---@operator eq(ruin.ElementRef): boolean
local ElementRef = {}
ElementRef.__index = ElementRef

--- A name for an element, to keep in a variable. It's found again when the page was loaded again, or the element was taken
--- away and made anew:
---
---     local play = ruin.ref "play"
---     local potion = ruin.ref("shop", "potion") -- the row with that key in the list #shop
---
---     page:element(play).text = "Resume"
---     if page:element(potion).exists then ... end
---
--- With a `key`, it's the row whose `data-key` that is: `{{for item in shop key item.name}}<li>` in `<ul id="shop">`.
--- It remembers which element it found, so finding that again costs little. For something that may be any element, keep the element
--- itself: it's that one alone, and nothing once it's gone.
---@param id string
---@param key? string|number
---@return ruin.ElementRef
function ruin.ref(id, key)
    id = h.string(id, "id", false)
    if type(key) == "number" then
        -- As a page writes it: 7, where Lua's own may be 7.0.
        key = key == math.floor(key) and ("%.0f"):format(key) or tostring(key)
    elseif key ~= nil then
        key = h.string(key, "key", false)
    end
    return setmetatable({ id = id, key = key, last = K.RUIN_NO_NODE }, ElementRef)
end

function ElementRef.__eq(a, b)
    return a.id == b.id and a.key == b.key
end

--- What it names, for a log: `#play`, or ``row `potion` in the list `shop` ``.
function ElementRef:__tostring()
    return self.key and ("row `%s` in the list `%s`"):format(self.key, self.id) or "#" .. self.id
end

--- The element whose `id` is `id`, the one that a `ruin.ref` names, or the one with a number that the C API gave:
--- `page:element "play".text = "Go"`. When there's none, its `exists` is false, and anything else asked of it is an error that says
--- what was looked for.
---@param id string|ruin.ElementRef|ffi.cdata*
---@return ruin.Element
function Page:element(id)
    if not self.doc then
        raise "the page was freed"
    elseif type(id) == "cdata" then
        return element(self, id)
    elseif getmetatable(id) == ElementRef then
        id.last = C.ruin_document_find(self.doc, view(id.id), id.key and view(id.key) or Str(), id.last)
        return element(self, id.last, id.key and id or id.id, true)
    end
    id = h.string(id, "id", false)
    return element(self, C.ruin_document_element(self.doc, view(id)), id, true)
end

--- The page's `<body>`.
---@return ruin.Element
function Page:body()
    if not self.doc then
        raise "the page was freed"
    end
    return element(self, C.ruin_document_body(self.doc), "body")
end

--- The text inside an element: `page:element(id).text`.
---@param id string
---@return string
function Page:text(id)
    return self:element(id).text
end

--- Where an element is, in the target's pixels: left, top, width and height.
---@param id string
---@return number x, number y, number width, number height
function Page:rect(id)
    local r = self:element(id).rect
    return r.x, r.y, r.width, r.height
end

---------------------------------------------------------------------------------------------------------- shapes

--- What the page drew when it was last updated, as shapes: each letter, box, border and vector path, from the first
--- drawn to the last, as it is at this moment of its transitions. Each is a `RuinShape`, which `ruin.h` describes.
---@return ffi.cdata*[] shapes
function Page:shapes()
    local count = ffi.new "size_t[1]"
    local all = C.ruin_document_shapes(self.doc, count)
    local shapes = {}
    for i = 1, tonumber(count[0]) do
        shapes[i] = ffi.new("RuinShape", all[i - 1])
    end
    return shapes
end

---@class ruin.Outline
---@field stroke number the width of the line drawn along the contours, or 0 when they're filled
---@field even_odd boolean whether only what they wind around an odd number of times is inside
---@field [integer] ruin.Contour

---@class ruin.Contour
---@field closed boolean
---@field [integer] number x and y of where it starts, then of each cubic curve's two middle points and its end

--- The curves around a shape, by its place in the last `page:shapes()`. Shapes with the same `key` have the same ones.
---@param shape integer
---@return ruin.Outline
function Page:outline(shape)
    local from = ffi.new "RuinShapeOutline"
    if C.ruin_document_shape_outline(self.doc, shape - 1, from) ~= K.RUIN_OK then
        fail()
    end
    local outline = { stroke = from.stroke, even_odd = from.even_odd }
    for i = 1, tonumber(from.contour_count) do
        local c = from.contours[i - 1]
        local contour = { closed = c.closed }
        for p = c.first, c.first + c.count - 1 do
            contour[#contour + 1] = from.points[p].x
            contour[#contour + 1] = from.points[p].y
        end
        outline[i] = contour
    end
    return outline
end

---@class ruin.Solid
---@field places number[] x, y and z of each corner: x and y in the outline's own units, z from 0 at the back to 1 at the front
---@field normals number[] which way the surface faces at each, x, y and z
---@field triangles integer[] three corners a triangle, counted from 1, counterclockwise seen from outside when y goes up

--- An outline (`page:outline`) with thickness, as triangles for a mesh. Its front's edge slopes in by `bevel`, in the
--- outline's own units, and by less in corners too tight for that. It takes up to a few milliseconds for a hundred
--- curves and longer for more: keep it by its shape's `key`, or make it on a thread of its own, since it needs no page. An
--- outline with far more in it than a letter or an icon has no triangles.
---@param outline ruin.Outline
---@param bevel number
---@return ruin.Solid
function ruin.solid(outline, bevel)
    local count = 0
    for _, contour in ipairs(outline) do
        count = count + #contour / 2
    end
    local contours, points = ffi.new("RuinContour[?]", #outline), ffi.new("RuinShapePoint[?]", count)
    local first = 0
    for i, contour in ipairs(outline) do
        contours[i - 1] = { first, #contour / 2, contour.closed }
        for p = 1, #contour, 2 do
            points[first] = { contour[p], contour[p + 1] }
            first = first + 1
        end
    end
    local from = ffi.new("RuinShapeOutline", contours, #outline, points, count, outline.stroke, outline.even_odd)
    local made = ffi.new "RuinSolid"
    if C.ruin_shape_outline_solid(from, bevel, made) ~= K.RUIN_OK then
        fail()
    end
    local solid = { places = {}, normals = {}, triangles = {} }
    for i = 0, tonumber(made.corner_count) - 1 do
        local corner = made.corners[i]
        for axis = 0, 2 do
            solid.places[i * 3 + axis + 1] = corner.place[axis]
            solid.normals[i * 3 + axis + 1] = corner.normal[axis]
        end
    end
    for i = 0, tonumber(made.index_count) - 1 do
        solid.triangles[i + 1] = made.indices[i] + 1
    end
    C.ruin_solid_free(made)
    return solid
end

------------------------------------------------------------------------------------------------------------- input
-- Each returns whether the page took it, so that the game under it doesn't: a click on a button, a key for a field.

local BUTTONS = { K.RUIN_BUTTON_PRIMARY, K.RUIN_BUTTON_SECONDARY, K.RUIN_BUTTON_MIDDLE }

--- The mouse is at (`x`, `y`), in the target's pixels.
---@return boolean taken
function Page:mouse_moved(x, y)
    return C.ruin_document_pointer_move(self.doc, x, y).taken
end

--- A mouse button went down: 1 is the left one (when left out), 2 the right and 3 the middle one. Any other is ignored.
---@param button? integer
---@return boolean taken
function Page:mouse_pressed(x, y, button)
    local which = BUTTONS[button or 1]
    return which ~= nil and C.ruin_document_pointer_down(self.doc, x, y, which).taken
end

--- A mouse button came up, numbered as `mouse_pressed`'s are.
---@param button? integer
---@return boolean taken
function Page:mouse_released(x, y, button)
    local which = BUTTONS[button or 1]
    return which ~= nil and C.ruin_document_pointer_up(self.doc, x, y, which).taken
end

--- The mouse left the window.
function Page:mouse_left()
    C.ruin_document_pointer_leave(self.doc)
end

--- The wheel turned this many notches: a positive `dy` scrolls down.
---@return boolean taken
function Page:wheel(dx, dy)
    return C.ruin_document_wheel_lines(self.doc, dx, dy).taken
end

--- Presses and releases the left button in the middle of an element.
---@param id string
---@return boolean taken
function Page:click(id)
    local x, y, w, h = self:rect(id)
    x, y = x + w / 2, y + h / 2
    self:mouse_moved(x, y)
    local taken = self:mouse_pressed(x, y)
    self:mouse_released(x, y)
    return taken
end

local presses = { up = K.RUIN_PRESS_UP, down = K.RUIN_PRESS_DOWN, held = K.RUIN_PRESS_HELD }

local function pressed(press)
    return presses[press] or error(('ruin: a press is "down", "up" or "held", not %s'):format(tostring(press)), 3)
end

--- A key went down or up. `key` is what it means, as a browser names it: "a", "Enter", "ArrowLeft", "Tab". What it
--- types comes after it, with `type`. `press` is "down", "up", or "held" when the system's key repeat sends it again.
--- `options` has its place on the keyboard as `code` ("KeyA"), and `ruin.K.RUIN_MOD_SHIFT` and the rest, added up, as
--- `mods`.
---@param key string
---@param press "down" | "up" | "held"
---@param options? { code?: string, mods?: integer }
---@return boolean taken
function Page:key(key, press, options)
    options = options or {}
    local code = options.code or key
    return C.ruin_document_key(self.doc, view(key), view(code), pressed(press), options.mods or 0).taken
end

--- Text typed into the field that has the focus.
---@param typed string
---@return boolean taken
function Page:type(typed)
    return C.ruin_document_text(self.doc, view(typed)).taken
end

--- A gamepad's button went down or up, by its number on the standard layout: 0 is the bottom face button.
---@param index integer
---@param press "down" | "up"
---@return boolean taken
function Page:pad_button(index, press)
    return C.ruin_document_pad_button(self.doc, index, pressed(press)).taken
end

--- Presses the element whose `accesskey` this key is, wherever the focus is: `<button accesskey="m pad:select">` is
--- pressed with M. `key` does this with a key nothing else on the page had a use for. When several pages are on the screen,
--- send a key to the one that has the keyboard, and what that one doesn't take here, to each of the others.
---@param key string
---@param options? { code?: string, mods?: integer }
---@return boolean taken
function Page:access_key(key, options)
    options = options or {}
    return C.ruin_document_access_key(self.doc, view(key), view(options.code or key), options.mods or 0).taken
end

--- `access_key` for a gamepad's button that went down.
---@param index integer
---@return boolean taken
function Page:access_pad_button(index)
    return C.ruin_document_access_pad_button(self.doc, index).taken
end

local TAKES = { shown = 0, everywhere = 1, nothing = 2 }

--- Sets what the page keeps of its input from what's behind it: the pointer where the page shows something (as it is
--- until you say), everywhere on it as a window does, or nothing, for a page that only watches.
---@param takes "shown" | "everywhere" | "nothing"
function Page:set_takes(takes)
    local n = TAKES[takes] or error("a page takes `shown`, `everywhere` or `nothing`, not `" .. tostring(takes) .. "`", 2)
    check(C.ruin_document_set_takes(self.doc, n) ~= 0)
end

--- Whether the page has the pointer at this place, or lets it by to what's behind it.
---@return boolean
function Page:covers(x, y)
    return C.ruin_document_covers(self.doc, x, y)
end

--- A gamepad's stick moved, -1 to 1: axes 0 and 1 are the left stick's.
---@return boolean taken
function Page:pad_axis(index, value)
    return C.ruin_document_pad_axis(self.doc, index, value).taken
end

--- A finger is at this place on a touch surface that isn't the screen, such as a TV remote's: from its middle, right and
--- down positive, 1 at half its shorter side. Tell each move, and then `swipe_end`.
---@return boolean taken
function Page:swipe(x, y)
    return C.ruin_document_swipe(self.doc, x, y).taken
end

--- The finger is off the touch surface: a flick goes on by itself.
---@return boolean taken
function Page:swipe_end()
    return C.ruin_document_swipe_end(self.doc).taken
end

---------------------------------------------------------------------------------------------------------- drawing

---@class ruin.Image
---@field width integer
---@field height integer
---@field size integer how many bytes `pixels` has: four for each pixel
---@field pixels ffi.cdata* RGBA, a byte each, not premultiplied, rows from the top; there for as long as the image is held
local Image = {}
Image.__index = Image

--- The pixels as a Lua string.
---@return string
function Image:bytes()
    return ffi.string(self.pixels, self.size)
end

--- Draws the page as it was last updated, with Ruin's own renderer, on the CPU.
---@return ruin.Image
function Page:draw()
    local image = ffi.gc(ffi.new "RuinImage", C.ruin_image_free)
    if C.ruin_document_render_cpu(self.doc, image) ~= K.RUIN_OK then
        fail()
    end
    return setmetatable({
        width = image.width,
        height = image.height,
        size = tonumber(image.len),
        pixels = image.pixels,
        image = image, -- what frees the pixels
    }, Image)
end

-- Compiled code can't make a call that calls back into Lua, and these call the page's functions.
jit.off(Page.bind)
jit.off(Page.update)

return ruin
