-- Another way to write Ruin's pages, made outside Ruin: Lua with HTML and CSS in it, as TSX is TypeScript with HTML in
-- it. README.md shows how it's written. It's built on Ruin's public C API alone, and is meant to be read and changed for
-- a language of your own; docs/front-ends.md goes through it.
--
--     local ui = require("luax").open("examples/luax/shop.luax", game)
--     ui:update(400, 300) -- once a frame, after the frame's input, which `ui.page` takes

local ffi = require "ffi"
local compile = require "compile"
local ruin = require "ruin"
local C, K = ruin.C, ruin.K

local luax = {}

------------------------------------------------------------------------------------------------------- elements

-- What a handler is for, by the event that Ruin tells of.
local EVENTS = {
    [K.RUIN_EVENT_ACTIVATED] = "onclick",
    [K.RUIN_EVENT_EDITED] = "oninput",
    [K.RUIN_EVENT_SUBMITTED] = "onsubmit",
    [K.RUIN_EVENT_FOCUSED] = "onfocus",
}
local HANDLERS = {}
for _, name in pairs(EVENTS) do
    HANDLERS[name] = true
end

--- The function that a file's elements call, `__e` in what compile.lua writes: an element as a table, or what its
--- component returns.
local function element_of(file)
    return function(tag, line, column, attrs, children)
        if type(tag) == "string" then
            return { tag = tag, attrs = attrs, children = children, line = line, column = column }
        end
        if type(tag) ~= "function" then
            error(("%s:%d:%d: this component is a %s, not a function"):format(file, line, column, type(tag)), 0)
        end
        local props = { children = children }
        for i = 1, attrs.n, 2 do
            props[attrs[i]] = attrs[i + 1]
        end
        local made = tag(props)
        if type(made) == "table" and made.tag and made.key == nil then
            made.key = props.key
        end
        return made
    end
end

------------------------------------------------------------------------------------------------- telling Ruin

local str = ruin.str
local said = ffi.new "RuinElement"
local room = 16
local attrs = ffi.new("RuinAttr[?]", room)

local function text(s)
    return s.len > 0 and ffi.string(s.ptr, s.len) or ""
end

local function failed()
    error("ruin: " .. text(C.ruin_last_error()), 0)
end

local function wrong(ui, e, message)
    error(("%s:%d:%d: %s"):format(ui.file, e.line, e.column, message), 0)
end

local tell

--- Tells Ruin what's in an element: texts, numbers, elements, and lists of them.
local function tell_all(ui, inside, parent)
    for i = 1, #inside do
        local child = inside[i]
        local kind = type(child)
        if kind == "string" or kind == "number" then
            child = tostring(child)
            if C.ruin_reconciler_text(ui.reconciler, ui.page.doc, str(child)) == K.RUIN_NO_NODE then
                failed()
            end
        elseif kind == "table" and child.tag then
            tell(ui, child)
        elseif kind == "table" then
            tell_all(ui, child, parent)
        elseif child then -- `{open and <p>…</p>}` is false when it's closed
            wrong(ui, parent, ("a %s can't be shown in `<%s>`"):format(kind, parent.tag))
        end
    end
end

function tell(ui, e)
    if e.tag == "" then
        return tell_all(ui, e.children, e)
    end
    local given, key, value, handlers = e.attrs, e.key, nil, nil
    if given.n > room * 2 then
        room = given.n
        attrs = ffi.new("RuinAttr[?]", room)
    end
    -- Ruin copies the strings during the call. Until then something in Lua has to hold those made here.
    local count, held = 0, {}
    for i = 1, given.n, 2 do
        local name, v = given[i], given[i + 1]
        if HANDLERS[name] then
            if v then
                handlers = handlers or {}
                handlers[name] = v
            end
        elseif name:find "^on" then
            wrong(ui, e, ("there's no `%s`: a handler is onclick, oninput, onsubmit or onfocus"):format(name))
        elseif name == "key" then
            key = v
        elseif v ~= nil and v ~= false then
            v = v == true and "" or tostring(v)
            held[#held + 1] = v
            local a = attrs[count]
            a.name.ptr, a.name.len, a.value.ptr, a.value.len = name, #name, v, #v
            count = count + 1
            if name == "value" then
                value = v
            end
        end
    end
    key = key ~= nil and tostring(key) or ""
    said.tag.ptr, said.tag.len = e.tag, #e.tag
    said.key.ptr, said.key.len = key, #key
    said.attrs, said.attr_count = attrs, count
    said.site.file, said.site.line, said.site.column = ui.file, e.line, e.column
    local node = C.ruin_reconciler_open(ui.reconciler, ui.page.doc, said)
    if node == K.RUIN_NO_NODE then
        failed()
    end
    if handlers then
        ui.handlers[tostring(node)] = handlers
    end
    tell_all(ui, e.children, e)
    C.ruin_reconciler_close(ui.reconciler, ui.page.doc)
    -- A field shows what the game says, and not what was typed since.
    if value and e.tag == "input" and text(C.ruin_document_value(ui.page.doc, node)) ~= value then
        C.ruin_document_set_value(ui.page.doc, node, str(value))
    end
end

--------------------------------------------------------------------------------------------------------- a page

---@class luax.Ui
---@field page ruin.Page the page, for input and drawing
---@field state table what the file's function is given
---@field failure string? what went wrong in the file's code, while the page shows what it last did right
local Ui = {}
Ui.__index = Ui

--- Runs `f`, and keeps what goes wrong in it.
local function try(ui, f, ...)
    local ok, e = pcall(f, ...)
    if not ok then
        ui.failure = tostring(e)
    end
    return ok, e
end

--- Opens a luax file. It returns a function that's given `state` and returns the page.
---@param path string
---@param state table
---@return luax.Ui
function luax.open(path, state)
    local page = ruin.page "<body></body>"
    local ui = setmetatable({ page = page, file = path, state = state, handlers = {} }, Ui)
    ui.reconciler = C.ruin_reconciler_new(page.doc, K.RUIN_NO_NODE)
    C.ruin_document_set_event_log(page.doc, true)
    -- Lua finalizes what's newest first, so this goes before its page.
    ui.alive = newproxy(true)
    local reconciler = ui.reconciler
    getmetatable(ui.alive).__gc = function()
        if reconciler then
            C.ruin_reconciler_free(reconciler)
        end
        reconciler = nil
    end
    ui:reload()
    return ui
end

--- Reads the file again, if it was changed. The page's elements stay the ones they were, with their focus, scroll offsets
--- and typed text, as the new code is matched with what the old one built. Code that doesn't compile is a `failure`, and
--- the old goes on.
---@return boolean changed
function Ui:reload()
    local f = assert(io.open(self.file, "rb"))
    local source = f:read "*a"
    f:close()
    if source == self.source then
        return false
    end
    self.source, self.broken = source, nil
    local ok, e = pcall(function()
        local lua, css = compile(source, self.file)
        local view = assert(loadstring(lua, "@" .. self.file))(element_of(self.file))
        if type(view) ~= "function" then
            error(self.file .. ": the file has to return a function that returns the page", 0)
        end
        return { view = view, css = css }
    end)
    if ok then
        self.view = e.view
        -- For the errors that Ruin writes: they show the line they're about.
        C.ruin_document_set_source_text(self.page.doc, str(self.file), str(source))
        C.ruin_document_set_stylesheet(self.page.doc, str(self.file), str(e.css))
    else
        self.broken = tostring(e)
    end
    return true
end

--- Calls the handlers of what the user did, those of the element it was done to and then those around it.
local function dispatch(ui)
    local doc, event = ui.page.doc, ffi.new "RuinEvent"
    for i = 0, tonumber(C.ruin_document_event_count(doc)) - 1 do
        C.ruin_document_event(doc, i, event, ffi.sizeof(event))
        local name, node = EVENTS[event.kind], event.node
        while name and node ~= K.RUIN_NO_NODE do
            local f = ui.handlers[tostring(node)]
            if f and f[name] then
                try(ui, f[name], text(C.ruin_document_value(doc, event.node)))
            end
            node = C.ruin_document_parent(doc, node)
        end
    end
end

--- Calls the handlers for the input since the last time, builds the page from the state as it is now, and lays it out:
--- once a frame. Building the same page again changes nothing.
---@param width integer
---@param height integer
---@param scale? number
---@return boolean changed whether it looks different, and needs drawing again
function Ui:update(width, height, scale)
    self.failure = nil
    dispatch(self)
    if self.view then
        local doc, reconciler = self.page.doc, self.reconciler
        -- All of the author's code has run before the page is touched: if it fails, the page stays as it was.
        local ok, built = try(self, self.view, self.state)
        if ok and C.ruin_reconciler_begin(reconciler, doc) == K.RUIN_OK then
            self.handlers = {}
            local root = { tag = "body", line = 1, column = 1 }
            if try(self, tell_all, self, { built }, root) then
                C.ruin_reconciler_end(reconciler, doc)
            else
                C.ruin_reconciler_cancel(reconciler, doc)
            end
        end
    end
    return self.page:update(width, height, scale)
end

--- What's wrong, with the author's own lines: in the file's code, in how its elements were put together, and in its HTML
--- and CSS. Empty when nothing is.
---@return string
function Ui:problems()
    local all = {}
    for _, problem in ipairs { self.broken or "", self.failure or "" } do
        if problem ~= "" then
            all[#all + 1] = problem .. "\n"
        end
    end
    all[#all + 1] = text(C.ruin_reconciler_diagnostics(self.reconciler, self.page.doc))
    all[#all + 1] = self.page:diagnostics()
    return table.concat(all)
end

return luax
