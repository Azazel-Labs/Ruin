-- Ruin for Lua, over what UniFFI writes.
local app = require "ruin_app"
local ruin = {}

local function wrap(v)
    if type(v) == "boolean" then return {tag = "Bool", value = v} end
    return {tag = type(v) == "string" and "Text" or "Number", value = v}
end

local Page = {}
function Page:on(name, f)
    self.raw:on(name, app.Handler.from_impl({call = function(_, args)
        for i, a in ipairs(args) do args[i] = a.value end
        f((table.unpack or unpack)(args))
    end}))
end
function Page:update(w, h) self.raw:update(w, h) end
function Page:click(id) self.raw:click(id) end
function Page:draw() return self.raw:draw() end
function Page:event_count() return self.raw:event_count() end

function ruin.page(html)
    local raw = app.Page.new(html)
    return setmetatable({raw = raw}, {
        __index = function(_, k)
            if Page[k] then return Page[k] end
            local v = raw:get(k)
            return v and v.value
        end,
        __newindex = function(_, k, v) raw:set(k, wrap(v)) end,
    })
end
return ruin
