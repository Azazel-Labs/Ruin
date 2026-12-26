# Ruin in Lua

Two samples for LuaJIT. Both show [the shop](../binding/shop.html), whose values are in a plain Lua table.
[docs/lua.md](../../docs/lua.md) explains the code.

Run them from the repository's root, after building Ruin's library:

```sh
cargo build --release -p ruin-capi
```

- [shop.lua](shop.lua) buys the lamp, checks what the page says and ends. It needs [LuaJIT](https://luajit.org):

  ```sh
  RUIN_CAPI_LIB=target/release/libruin_capi.so luajit examples/lua/shop.lua
  ```

- [love/](love/main.lua) is the shop in a window, under a [LÖVE](https://love2d.org) 11 game's own drawing. Click Buy, or
  press Tab and Enter:

  ```sh
  RUIN_CAPI_LIB=$PWD/target/release/libruin_capi.so love examples/lua/love
  ```

On Windows the library is `target/release/ruin_capi.dll`, and on macOS `target/release/libruin_capi.dylib`. CI runs both
samples on Linux.
