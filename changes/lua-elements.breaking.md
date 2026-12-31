Breaking: in Lua, `page:element` returns an element with everything on it, where it returned a number. For a function of the C API
write `page:element("menu").node`, and to compare it with a number the C API gave, `page:element(node) == page:element "menu"`:
LuaJIT calls a number and an element different, without an error. For an `id` that isn't in the page, `page:element` itself
is no error anymore: the first use of the element is, and `page:element("menu").exists` asks.

<!-- upgrade: none, only running the game shows what `page:element` is given to -->
