-- Ruin for LuaJIT, over the C API's own declarations.
local ffi = require "ffi"
local K = require "ruin_native"
local C = ffi.load(os.getenv "RUIN_CAPI_LIB")
local ruin = {}

local function text(s) return s.len > 0 and ffi.string(s.ptr, s.len) or "" end
local function check(status) if status ~= 0 then error(text(C.ruin_last_error()), 3) end end
local function str(s) return ffi.new("RuinStr", s, #s) end
local function wrap(v)
    local out = ffi.new "RuinModelValue"
    if type(v) == "boolean" then out.kind, out.boolean = K.RUIN_VALUE_BOOL, v
    elseif type(v) == "string" then out.kind, out.text = K.RUIN_VALUE_STRING, str(v)
    else out.kind, out.number = K.RUIN_VALUE_NUMBER, v end
    return out
end
local function read(v)
    if v.kind == K.RUIN_VALUE_BOOL then return v.boolean end
    if v.kind == K.RUIN_VALUE_NUMBER then return v.number end
    return text(v.text)
end

local Page = {}
function Page:on(name, f)
    check(C.ruin_model_handler(self.model, str(name), debug.getinfo(f, "u").nparams))
    self.handlers[name] = f
end
function Page:update(w, h)
    if not self.bound then
        rawset(self, "bound", true)
        check(C.ruin_model_bind(self.model, self.doc, 0))
    end
    check(C.ruin_model_flush(self.model, self.doc))
    if C.ruin_document_update(self.doc, w, h, 1) == K.RUIN_DAMAGE_ERROR then error(text(C.ruin_last_error()), 2) end
end
function Page:click(id)
    local r = ffi.new "RuinRect"
    check(C.ruin_document_element_rect(self.doc, C.ruin_document_element(self.doc, id, #id), r))
    local x, y = r.x + r.width / 2, r.y + r.height / 2
    C.ruin_document_pointer_move(self.doc, x, y)
    C.ruin_document_pointer_down(self.doc, x, y, K.RUIN_BUTTON_PRIMARY)
    C.ruin_document_pointer_up(self.doc, x, y, K.RUIN_BUTTON_PRIMARY)
    check(C.ruin_model_take_events(self.model, self.doc))
    local call = ffi.new "RuinCall"
    while C.ruin_model_next_call(self.model, call) do
        local args = {}
        for i = 1, tonumber(call.arg_count) do args[i] = read(call.args[i - 1]) end
        self.handlers[text(call.name)](unpack(args))
    end
end
function Page:draw()
    local image = ffi.new "RuinImage"
    check(C.ruin_document_render_cpu(self.doc, image))
    local drawn = {width = image.width, height = image.height, pixels = ffi.string(image.pixels, image.len)}
    C.ruin_image_free(image)
    return drawn
end
function Page:event_count() return tonumber(C.ruin_document_event_count(self.doc)) end

function ruin.page(html)
    local doc = ffi.gc(C.ruin_document_from_html(html, #html), C.ruin_document_free)
    local model = C.ruin_model_new(doc)
    return setmetatable({doc = doc, model = ffi.gc(model, C.ruin_model_free), handlers = {}, bound = false}, {
        __index = function(_, k)
            if Page[k] then return Page[k] end
            local out = ffi.new "RuinModelValue"
            if C.ruin_model_get(model, str(k), out) == 0 then return read(out) end
        end,
        __newindex = function(_, k, v) check(C.ruin_model_set(model, str(k), wrap(v))) end,
    })
end
return ruin
