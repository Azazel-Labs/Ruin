-- Plays a list of steps in MAME: `check.py` writes them, a line each, into the file that PLAY names.
--   wait SECONDS
--   key PORT MASK        presses a key for a moment
--   down PORT MASK       and holds it, until `up`
--   put ADDRESS FILE     puts a file into memory
--   call ADDRESS         runs what's there, as if the program had called it
--   screen FILE          writes the screen, a byte a pixel: 1 for black
--   expect FILE N SECONDS  waits for the screen to be the Nth picture in a file, and says how long that was after
--                        the last key went down. A picture is a bit a pixel, from the left, 1 for black
--   film FOLDER          saves what's on the screen there from now on, 20 pictures a second
--   save ADDRESS BYTES FILE  writes memory to a file
--   high ADDRESS BYTES   says how many bytes at the end of these aren't zero: how much of a stack was used
local machine = manager.machine
local cpu = machine.devices[":maincpu"]
local memory = cpu.spaces["program"]
local screen = machine.screens[":screen"] or machine.screens:at(1)

local function field(port, mask)
  return machine.ioport.ports[port]:field(tonumber(mask))
end

-- The colors of the calculator's display, or near them.
local INK, PAPER = "\x20\x28\x20", "\xb4\xc4\xa4"

-- Whether a pixel is black, from its red, green and blue: the screen's black and white are shades of gray and green.
local function black(r, g, b)
  return r + g + b < 380
end

-- What's on the screen, as `expect` compares it.
local function shown()
  local pixels = screen:pixels()
  local out = {}
  for i = 1, #pixels, 32 do
    local byte = 0
    for bit = 0, 7 do
      local at = i + bit * 4
      byte = byte << 1 | (black(pixels:byte(at, at + 2)) and 1 or 0)
    end
    out[#out + 1] = string.char(byte)
  end
  return table.concat(out)
end

-- The folder that `film` names, how many pictures are in it, and when the first was taken.
local film, frames, since = nil, 0, 0
local function filmed()
  if not film or machine.time:as_double() < since + frames / 20 then
    return
  end
  local out = {}
  for byte in shown():gmatch(".") do
    for bit = 7, 0, -1 do
      out[#out + 1] = byte:byte() >> bit & 1 == 1 and INK or PAPER
    end
  end
  local file = assert(io.open(string.format("%s/%05d.ppm", film, frames), "wb"))
  file:write(string.format("P6 %d %d 255\n", screen.width, screen.height), table.concat(out))
  file:close()
  frames = frames + 1
end
emu.register_periodic(filmed)

-- When the last key went down.
local pressed = 0
local steps = {}
for line in io.lines(os.getenv("PLAY")) do
  steps[#steps + 1] = line
end
for _, line in ipairs(steps) do
  local words = {}
  for word in line:gmatch("%S+") do
    words[#words + 1] = word
  end
  local what, a, b = words[1], words[2], words[3]
  if what == "wait" then
    emu.wait(tonumber(a))
  elseif what == "key" then
    -- Long enough after the last one was let go.
    emu.wait(math.max(0, pressed + 0.24 - machine.time:as_double()))
    pressed = machine.time:as_double()
    field(a, b):set_value(1)
    emu.wait(0.12)
    field(a, b):clear_value()
  elseif what == "down" then
    field(a, b):set_value(1)
  elseif what == "up" then
    field(a, b):clear_value()
  elseif what == "put" then
    local file = assert(io.open(b, "rb"))
    local bytes, at = file:read("a"), tonumber(a)
    file:close()
    for i = 1, #bytes do
      memory:write_u8(at + i - 1, bytes:byte(i))
    end
  elseif what == "call" then
    local sp = cpu.state["SP"].value - 4
    memory:write_u32(sp, cpu.state["CURPC"].value)
    cpu.state["SP"].value = sp
    cpu.state["CURPC"].value = tonumber(a)
  elseif what == "screen" then
    local out = {}
    for y = 0, screen.height - 1 do
      for x = 0, screen.width - 1 do
        local c = screen:pixel(x, y)
        out[#out + 1] = string.char(black(c >> 16 & 0xff, c >> 8 & 0xff, c & 0xff) and 1 or 0)
      end
    end
    local file = assert(io.open(a, "wb"))
    file:write(string.format("%d %d\n", screen.width, screen.height), table.concat(out))
    file:close()
  elseif what == "expect" then
    local size = screen.width * screen.height // 8
    local file = assert(io.open(a, "rb"))
    file:seek("set", tonumber(b) * size)
    local picture = file:read(size)
    file:close()
    local took
    repeat
      emu.wait(0.01)
      took = machine.time:as_double() - pressed
    until shown() == picture or took > tonumber(words[4])
    if shown() == picture then
      print(string.format("shown %d %.2f", b, took))
    else
      print("never shown " .. b)
      local wrong = assert(io.open("wrong.raw", "wb"))
      wrong:write(shown())
      wrong:close()
      break
    end
  elseif what == "film" then
    film, since = a, machine.time:as_double()
  elseif what == "save" then
    local file = assert(io.open(words[4], "wb"))
    for i = 0, tonumber(b) - 1 do
      file:write(string.char(memory:read_u8(tonumber(a) + i)))
    end
    file:close()
  elseif what == "high" then
    local from, size = tonumber(a), tonumber(b)
    local i = 0
    while i < size and memory:read_u8(from + i) == 0 do
      i = i + 1
    end
    print("used", size - i)
  elseif what == "watch" then
    for _ = 1, tonumber(a) do
      emu.wait(tonumber(b))
      io.write(string.format("%x/%x ", cpu.state["CURPC"].value, cpu.state["USP"].value))
    end
    print("")
  elseif what == "done" then
    print("done")
  elseif what == "state" then
    local names = {}
    for name, item in pairs(cpu.state) do
      names[#names + 1] = name .. "=" .. string.format("%x", item.value)
    end
    table.sort(names)
    print(table.concat(names, " "))
  end
end
machine:exit()
