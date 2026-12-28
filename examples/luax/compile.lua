-- Lua with HTML and CSS in it, made into plain Lua: an element, where Lua has a value, becomes a call.
--
--     return <button class="buy" onclick={buy}>Buy {item.name}</button>
--     return __e("button",1,8,{"class","buy","onclick",(buy)},{"Buy ",(item.name)})
--
-- Each piece stays on the line it was written on, so Lua's own errors name the author's line, and each call is given the
-- line and column of its element, for Ruin's. The file's `<style>`s become one style sheet, where each rule is where it
-- was in the file.

local BEFORE_A_VALUE = {}
for word in ("and do else elseif if in not or repeat return then until while"):gmatch "%a+" do
    BEFORE_A_VALUE[word] = true
end
-- Elements that hold nothing, and need no end tag.
local EMPTY = { br = true, hr = true, img = true, input = true, wbr = true }
local ENTITIES = { amp = "&", lt = "<", gt = ">", quot = '"', apos = "'", nbsp = "\194\160" }

---@param source string the file's text
---@param file string its name, for errors
---@return string lua what to give `loadstring`; its chunk is called with the function that makes an element
---@return string css
return function(source, file)
    local at = 1
    local out, out_line = { "local __e=...;" }, 1
    local styles, styled = {}, 1

    -- Where byte `i` is: its line, and its column in characters, both from 1.
    local lines = { 1 }
    for i in source:gmatch "()\n" do
        lines[#lines + 1] = i + 1
    end
    local function place(i)
        local low, high = 1, #lines
        while low < high do
            local middle = math.ceil((low + high) / 2)
            if lines[middle] <= i then low = middle else high = middle - 1 end
        end
        local _, characters = source:sub(lines[low], i - 1):gsub("[^\128-\191]", "")
        return low, characters + 1
    end

    local function fail(i, message)
        local line, column = place(i)
        error(("%s:%d:%d: %s"):format(file, line, column, message), 0)
    end

    --- Writes code that comes from byte `i`, on its line.
    local function put(code, i)
        local line = place(i)
        if out_line < line then
            out[#out + 1] = ("\n"):rep(line - out_line)
            out_line = line
        end
        out[#out + 1] = code
        out_line = out_line + select(2, code:gsub("\n", ""))
    end

    --- What `pattern` finds where we are, which is then passed.
    local function take(pattern)
        local from, to, found = source:find("^" .. pattern, at)
        if from then
            at = to + 1
            return found or source:sub(from, to)
        end
    end

    local element

    --- Copies Lua, with the elements in it, to the `}` that ends it, or to the end of the file. Returns whether there was
    --- any.
    local function lua(opened)
        local depth, any = 0, false
        -- Whether a value comes next, where `<` starts an element and doesn't compare.
        local value = true
        while at <= #source do
            local from = at
            if take "%s+" then
                put(source:sub(from, at - 1), from)
            elseif source:find("^%-%-", at) or source:find("^%[=*%[", at) then
                local comment = take "%-%-"
                local level = take "%[(=*)%["
                if level then
                    local _, to = source:find("]" .. level .. "]", at, true)
                    at = (to or fail(from, "this never ends")) + 1
                else
                    take "[^\n]*"
                end
                put(source:sub(from, at - 1), from)
                if not comment then
                    any, value = true, false
                end
            elseif source:find("^[\"']", at) then
                local quote = take "."
                while not take(quote) do
                    if not (take "\\." or take "[^\\\n]") then
                        fail(from, "this text never ends")
                    end
                end
                put(source:sub(from, at - 1), from)
                any, value = true, false
            elseif value and source:find("^<[%a>]", at) then
                element()
                any, value = true, false
            else
                local word = take "[%a_][%w_]*" or take "%d[%w_.]*" or take "."
                if word == "}" and depth == 0 and opened then
                    return any
                elseif word == "{" then
                    depth = depth + 1
                elseif word == "}" then
                    depth = depth - 1
                end
                put(word, from)
                any = true
                value = BEFORE_A_VALUE[word] or word:find "^[^%w_%)%]}]" ~= nil
            end
        end
        if opened then
            fail(opened, "this `{` is never closed")
        end
    end

    --- Writes what's between `{` and `}` as one value. False when there's nothing.
    local function braces(before)
        local from = at
        at = at + 1
        local kept, line = #out, out_line
        put(before .. "(", from)
        if lua(from) then
            put(")", at - 1)
            return true
        end
        for i = #out, kept + 1, -1 do
            out[i] = nil
        end
        out_line = line
        return false
    end

    local function plain(text, from)
        return (text:gsub("()&(%w+);", function(i, name)
            return ENTITIES[name] or fail(from + i - 1, ("`&%s;` isn't a character luax knows"):format(name))
        end))
    end

    --- Text among elements. As in JSX, a line's indentation and the line breaks around it aren't part of it.
    local function text(from, written)
        local parts, count = {}, 0
        for i, line, ending in written:gmatch "()([^\n]*)(\n?)" do
            local first, last = i == 1, ending == ""
            line = line:gsub("\r$", "")
            if not last then line = line:gsub("%s+$", "") end
            local indent = first and "" or line:match "^%s*"
            if #line > #indent then
                count = count + 1
                parts[count] = plain(line:sub(#indent + 1), from + i - 1 + #indent)
            end
            if last then break end
        end
        if count > 0 then
            local start = from + #written:match "^%s*"
            put(("%q,"):format(table.concat(parts, " ")):gsub("\\\n", "\\n"), math.min(start, at - 1))
        end
    end

    --- The rules of a `<style>`, at their own places in a sheet as long as the file.
    local function style(from)
        local to = source:find("</style>", at, true) or fail(from, "this `<style>` is never closed")
        styles[#styles + 1] = source:sub(styled, at - 1):gsub("[\128-\191]", ""):gsub("[^\n]", " ")
        styles[#styles + 1] = source:sub(at, to - 1)
        styled, at = to, to + #"</style>"
        put("false", from)
    end

    function element()
        local from = at
        at = at + 1
        local name = take "[%a][%w_.%-]*" or ""
        if name == "style" and take "%s*>" then
            return style(from)
        end
        local line, column = place(from)
        -- As in JSX, a component is a variable whose name has a capital or a dot, and `<>` holds elements without one.
        local component = name:find "^%u" or name:find("%.")
        put(("__e(%s,%d,%d,{"):format(component and name or ("%q"):format(name), line, column), from)
        local count, closed = 0, false
        while true do
            take "%s+"
            local start = at
            if take "/>" then
                closed = true
                break
            elseif take ">" then
                break
            end
            local attr = take "[%a_][%w_:%-]*"
                or fail(math.min(start, #source), ("this isn't an attribute of `<%s>`"):format(name))
            -- Numbered, as a value may be nil.
            put(("[%d]=%q,"):format(count + 1, attr), start)
            local set = ("[%d]="):format(count + 2)
            if take "%s*=%s*" then
                local value_at = at
                local quote = take "[\"']"
                if quote then
                    local value = take("([^" .. quote .. "]*)" .. quote) or fail(value_at, "this value never ends")
                    put(set .. ("%q"):format(plain(value, value_at + 1)):gsub("\\\n", "\\n"), value_at)
                elseif source:sub(at, at) ~= "{" then
                    fail(at, ('give `%s` a value as "text" or {lua}'):format(attr))
                elseif not braces(set) then
                    fail(value_at, ("`%s` is given nothing"):format(attr))
                end
            else
                put(set .. "true", start)
            end
            put(",", at - 1)
            count = count + 2
        end
        put(("n=%d},{"):format(count), at - 1)
        while not (closed or EMPTY[name]) do
            local start = at
            if source:find("^</", at) then
                local ending = take "</%s*([%w_.%-]*)%s*>"
                if ending ~= name then
                    fail(start, ("`</%s>` doesn't close the `<%s>` of line %d"):format(ending or "", name, line))
                end
                break
            elseif source:find("^{", at) then
                if braces "" then put(",", at - 1) end
            elseif source:find("^<", at) then
                element()
                put(",", at - 1)
            else
                local written = take "[^<{]+" or fail(from, ("this `<%s>` is never closed"):format(name))
                text(start, written)
            end
        end
        put("})", at - 1)
    end

    lua()
    return table.concat(out), table.concat(styles)
end
