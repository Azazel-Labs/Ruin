# Ruin's lint rules

Rules for how Ruin's functions read where they're called, and for how its comments mark a shortcut.
[ast-grep](https://ast-grep.github.io) checks them on the code's syntax tree, which
[tree-sitter](https://tree-sitter.github.io) reads, for the Rust code and the C code alike. CI fails when new code breaks
one.

```
python -m pip install ast-grep-cli==0.51.4
python scripts/lint.py
```

An editor with ast-grep's extension marks them as you type, as `sgconfig.yml` is at the repository's root.

## The rules

**A setter says what it did.** A public `set_...` method in Rust returns `Change`: it changed what it set, it was so already,
or it failed. Every setter answers the same way, so a caller learns it once.

```rust
match mixer.set_volume(60) {
    Change::Changed => redraw(),
    Change::Unchanged => {}
    Change::Failed(why) => eprintln!("{why}"),
}
```

A setter that can't tell whether anything changed, because what it takes can't be compared, says `Changed`. In C a setter
returns `RuinChange`: `RUIN_CHANGED`, `RUIN_UNCHANGED`, or `RUIN_CHANGE_FAILED`, which is 0, with the reason in
`ruin_last_error`.

**A bool parameter can be read at the call.** `focus_next(user, true)` doesn't say what's true, and
`focus_next(user, Toward::Previous)` does, so a parameter like that is an enum. A bool is fine where the function's name says
what it turns on or off: as the last parameter and the only bool of a `set_`, `show_` or `enable_` function, such
as `set_visible(true)` or `set_class(node, "open", true)`, or as the one parameter of a builder's method, such as
`.closable(true)`. For a caller that has a bool, `ruin_css::when!(Hex: Rgba else Rgb)` gives an enum of two
`Hex::when(alpha)`.

The rules look at public functions in `crates/` and `plugins/`, at `ruin.h`, and at the examples in C. C++ and C# aren't
looked at for these two: engines have styles of their own there. Nor is what's inside the libraries, such as
`crates/ruin-css/src/style`: `pub` there is for Ruin's other crates.

**A shortcut says when it can go.** A comment that marks one is written
`DEBT(until what has to happen first): what the shortcut is`, on one line or with the part in parentheses running on into the
next, and TODO, FIXME, HACK and XXX aren't used. `scripts/debt.py` lists them all. This one looks at the comments of all the
Rust, C and C++ code; only `crates/ruin-layout/src/flow`, which began as a copy of Taffy, keeps its TODOs.

```rust
// DEBT(until winit 0.31 is out): asks the window for its size twice.
```

## Old breaches

`scripts/lint-old.txt` lists the functions that broke a rule when it came in. No line may be added. When a function keeps
the rule, `python scripts/lint.py --update` takes its line out.

## Adding a rule

Put it in `lint/rules/NAME.yml`, with code that keeps it and code that breaks it in `lint/tests/NAME-test.yml`. In a rule about
functions, capture the function's name as `$NAME`, which is how the list of old breaches knows it.
