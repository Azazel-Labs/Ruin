-- The counter: the same program whichever way `ruin` was made.
local ruin = require(arg[1])
local page = ruin.page(io.open("trial/counter.html"):read "*a")
page.count = 0
page:on("add", function(step) page.count = page.count + step end)

page:update(320, 200)
local before = page:draw()
page:click "add"
page:update(320, 200)
page:click "add"
page:update(320, 200)
local after = page:draw()
assert(page.count == 2, page.count)
assert(#after.pixels == 320 * 200 * 4 and before.pixels ~= after.pixels)
print("raises", select(2, pcall(function() page.later = 1 end)))

local function time(what, n, f)
    local best = math.huge
    for _ = 1, 7 do
        local t = os.clock()
        for i = 1, n do f(i) end
        best = math.min(best, (os.clock() - t) / n)
    end
    print(("| %s | %s | %.2f |"):format(arg[2], what, best * 1e6))
end
time("smallest call", 100000, function() return page:event_count() end)
time("set a value", 100000, function(i) page.count = i end)
time("frame, a number changed", 2000, function(i) page.count = i; page:update(320, 200) end)
time("frame, drawn", 200, function(i) page.count = i; page:update(320, 200); page:draw() end)
