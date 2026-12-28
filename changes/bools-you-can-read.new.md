A call says what it means: `doc.focus_next(user, Toward::Previous)`, not `doc.focus_next(user, true)`. Functions that
took a bool that only their documentation explained take an enum, in Rust and in C. From a bool you have, most of them
come with `when`: `ui.tool("Play", Selected::when(playing))`. `Modifiers` has `SHIFT`, `CTRL`, `ALT`, `META` and
`ALT_GRAPH`, joined with `|`.
