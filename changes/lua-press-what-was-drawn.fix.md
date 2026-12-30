In Lua, a press reaches the item that was drawn even if your list has changed since: `buy(item)` gets that table, `buy(row)` the place it has now, and nothing is called for an item that's gone.
