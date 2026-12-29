**In Lua, an element of a page has everything on it:** `page:element("shop").children`, `row.text = "Potion"`,
`row:set_class("new", true)`, `list:add_element("li", { class = "row" })`. A misspelled `id` or name is an error at your line that
says what was looked for. [Elements in Lua](docs/lua.md#elements)
