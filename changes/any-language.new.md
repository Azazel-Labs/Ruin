**Ruin works from Lua, and from any language you make a wrapper for.** [Lua](docs/lua.md) shows a plain table on a page
and calls your functions from it, in LuaJIT and LÖVE. For any other language, `ruin.abi.json` describes the whole C API
for a program to read: what each pointer holds, how long it lasts, who frees it and what a failure returns.
[A guide](docs/other-languages.md) says how to make a wrapper from it.
