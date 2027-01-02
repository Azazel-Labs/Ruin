# Ruin from another language

Ruin has a C API, and almost every language can call C. What a language needs is the declarations: about 500
functions, with their structs and constants, in its own words. Don't type them out, and don't parse the header. They're all in one JSON
file, [`ruin.abi.json`](../crates/ruin-capi/include/ruin.abi.json), made for a program to read.

Ruin's own bindings for [C#](csharp.md), [Lua](lua.md) and [Swift](swift.md) are written from that file and nothing else, so it has what a
wrapper needs.

For an app rather than an engine, there may be less to do. [`ruin-app`](../crates/ruin-app) is a small API of pages, values
and a window, and [UniFFI](https://mozilla.github.io/uniffi-rs/) writes a wrapper of it for Swift, Kotlin and Ruby as it does
for [Python](python.md#how-its-made):

```sh
cargo build --release -p ruin-app
cargo run -p ruin-app --features bindgen --bin ruin-app-bindgen -- \
  generate target/release/libruin_app.so --language swift --out-dir out
```

A page can outlive your language as the program ends, with functions of yours that it then can't give back. Call `ending()` last
thing, as Python's does from `atexit`, and it keeps them.

The rest of this page is about the whole C API. To make a new way of *writing* pages over it, see
[A way of your own to write Ruin](front-ends.md).

- [Making a wrapper](#making-a-wrapper)
- [What's in the file](#whats-in-the-file)
- [Types](#types)
- [Parameters, results and fields](#parameters-results-and-fields)
- [An element type](#an-element-type)
- [Rules that hold everywhere](#rules-that-hold-everywhere)
- [When the C API changes](#when-the-c-api-changes)

## Making a wrapper

A wrapper that's good to use has two layers.

1. **The declarations, generated.** Every function, struct and constant under its C name. Write a small generator that
   loops over the JSON: Ruin's for Lua is [about 250 lines](../crates/ruin-capi/gen/src/lua.rs). Generate it again for each
   release, and never edit what it writes.
2. **A small layer by hand**, in the language's own style. It turns a failure into an exception, frees handles when the
   language is done with them, and takes the language's own strings, lists and functions.
   [`ruin.lua`](../crates/ruin-capi/bindings/lua/ruin.lua) does all of that for a page.

Start the second layer small. These calls are enough for a page that shows your program's values, takes clicks and is
drawn:

| Step | Calls |
|---|---|
| Check the library | `ruin_abi_version` |
| Open a page | `ruin_document_from_html` or `ruin_document_open`, and `ruin_document_free` |
| Name what it shows and calls | `ruin_model_new`, `ruin_model_set`, `ruin_model_set_list`, `ruin_model_handler`, `ruin_model_bind`, `ruin_model_free` |
| Each frame, pass on the input | `ruin_document_pointer_move`, `_down` and `_up`, `ruin_document_key`, `ruin_document_text` |
| Then bring it up to date | `ruin_model_take_events`, `ruin_model_next_call`, `ruin_model_set`, `ruin_model_flush`, `ruin_document_update` |
| Draw it | `ruin_document_render_cpu` and `ruin_image_free`, or your own renderer: [engines.md](engines.md) |
| Say what went wrong | `ruin_last_error` |

[Values in markup](binding.md) explains the model's part. The shop there is a good first test, as Ruin has it in
[C](../examples/c/binding.c), [Lua](../examples/lua/shop.lua) and [Rust](../crates/ruin/examples/bind/shop.rs) to compare with.

Two tests catch most mistakes in a generator: that the library exports every function you declare, and that every struct
has the size and offsets the JSON gives.

## What's in the file

```json
{
 "format": 1,
 "abi_version": 26,
 "library": "ruin_capi",
 "features": [{"name": "browser", "symbol": "RUIN_FEATURE_BROWSER"}, ...],
 "modules": [{"name": "document", "docs": "...", "items": [...]}, ...]
}
```

- `format` is the version of the file's own layout. It goes up when a generator written for the last one would misread
  the file. A new key isn't a new format, so ignore keys you don't know, and stop at a `format` you don't know.
- `abi_version` is the C API's, `RUIN_ABI_VERSION`.
- A module with a `feature` is only in a library built with that Cargo feature. A normal library has the rest.
- A module with a `default_feature` can be left out of a library: `im`, say, is immediate mode. A normal library has it.
  [`cargo xtask wrappers`](wrappers.md) writes this file for a library with only the features an app names: it has only
  their modules, and `built_with` lists the features.
- `docs` anywhere is Markdown, the text of `ruin.h`'s comments.

Each item has a `kind`, a `name` and `docs`:

| `kind` | What it is | Its keys |
|---|---|---|
| `function` | A function the library exports | `params`, `returns` (left out when it returns nothing); [`element`](#an-element-type), when it's about one element of a page |
| `struct` | A struct with C's layout | `fields`, `size` and `align` for 64-bit and 32-bit targets; `free`, the function that frees what one holds |
| `handle` | A type only used through a pointer | `free`, the function that frees one, or `scoped`: true, when it's valid only in the callback that's given it; `threads` |
| `callback` | A function pointer's type | `params`, `returns`; `from`, `called` and `threads` |
| `constant` | A number | `type`, `value` (`"max"` is the largest its type holds) |
| `enum` | An integer that's one of `constants` | `type`; `in_c`: whether C has a type of the name |
| `flags` | An integer whose `constants` are or'ed together | the same |
| `alias` | Another name for an integer | `type` |

An `enum` or `flags` whose `in_c` is false is a group of constants that C passes as a plain number. A parameter's `type`
is then the number's, and its `values` names the group, so your language can still give it a type of its own.

A handle's `threads` is `one_at_a_time` (any thread, but never two at once), `owner` (only the thread that made it) or
`any`.

A callback's `from` is `host` for one you write, or `ruin` for one Ruin gives you to call. `called` says how long to keep
it: `during` the call it's given to, `later`, until what it was given to is freed, or `once`. `threads` is `caller`
when it's called on the thread that's calling Ruin, or `any`.

## Types

A `type` is a name or an object:

| `type` | In C |
|---|---|
| `"u8"` to `"u64"`, `"i8"` to `"i64"`, `"f32"`, `"f64"` | `uint8_t` and so on, `float`, `double` |
| `"usize"` | `size_t` |
| `"bool"` | `bool`, one byte |
| `"char"`, `"void"` | only behind a pointer |
| `"RuinRect"` | the item of that name |
| `{"pointer": "u8", "const": true}` | `const uint8_t *`; `const` is left out when it isn't |
| `{"array": "f32", "length": 4}` | `float[4]`, in a struct |

## Parameters, results and fields

The type alone doesn't say what a pointer is for, so each one also has:

- **`is`**: what it holds.

  | `is` | Meaning |
  |---|---|
  | `string` | UTF-8 text: a pointer with a `count`, or a `RuinStr`, which has both |
  | `c_string` | Text that ends at a NUL byte, with no length |
  | `array` | `count` elements |
  | `value` | One element |
  | `handle` | A handle |
  | `callback` | A function pointer |
  | `data` | Your own pointer, handed back to your callback untouched |
  | `host` | Another pointer of yours, such as a window |
  | `count` | How long the parameters or fields in `of` are |
  | `status` | A `RuinStatus`, as a result |

- **`count`**: how many elements: another parameter's or field's name, or a product such as `"row_count * field_count"`.
  In a wrapper, take a list and work the count out.
- **`direction`** of a pointer: `in`, `out` (Ruin writes it) or `inout`. Where there's a `total`, it names the parameter or
  result that says how many there were, when that can be more than fit.
- **`null`**: what a null pointer means. A `RuinNode` has it too, as `none`, where `RUIN_NO_NODE` is an answer: there's no
  element to put the new one before, say.

  | `null` | Meaning |
  |---|---|
  | `refused` | The call fails with `RUIN_ERROR_NULL` |
  | `empty` | The same as an empty string or list |
  | `none` | There isn't one: the docs say what that does |
  | `skipped` | An `out` pointer whose value you don't want |
  | `ignored` | The call does nothing, as freeing null does |
  | `never` | Ruin never gives your callback a null here |

- **`values`**: the `enum` or `flags` that a plain number is one of.
- **`free`**: a returned handle is yours, and this function frees it. Without it, it belongs to another handle.
  **`free_before`** names the parameter it must be freed before: a model goes before its document.
- **`valid`**: how long what a returned pointer points to lasts. `{"until": "next_call", "on": "doc"}` is until the next call
  with the same `doc`, so copy it out at once. The others are `freed` (the handle is), `next_failure` and `unloaded` (it's a
  part of the library).
- **`failure`**, on a result: what it returns when it fails. `null` is a null pointer, and `"zero"` a struct of zeros. A few
  say it in words. A `status` has none, as anything but `RUIN_OK` is a failure, and nor does a function that can't fail.
- **`offset`**, on a field: where it is, for 64-bit and 32-bit targets.

## An element type

A page's element is a number in C, a `RuinNode`, and more than 70 functions are about one. Written as they are, that's
`ruin_document_text_content(doc, node)`. In a language with objects people expect `play.text`, and the description says
enough to generate it:

```json
{"kind": "function", "name": "ruin_document_text_content", "element": {"param": "node", "get": "text"}, ...}
{"kind": "function", "name": "ruin_document_set_text", "element": {"param": "node", "set": "text"}, ...}
{"kind": "function", "name": "ruin_document_insert_html", "element": {"param": "parent", "method": "add_html"}, ...}
```

- **`param`** is the parameter that's the element itself. Leave it and the document out of the member's parameters.
- **`get`**, **`set`** or **`method`** is which kind of member it is, and its name in `snake_case`: write it your language's way.
  A `set` has a `get` of the same name, in this module or another. Besides the element, a `get` takes nothing but `out` parameters, so it can be a property.
- Another `RuinNode` parameter is another element, and a `RuinNode` that comes back is one too. With `"null": "none"` the
  parameter can be left out.
- A `user` parameter is who acts, for a page that several people use at once: `1` unless there are more.
- An `out` parameter is what the member returns.

The type itself holds the document and the number. Keep these in the part you write by hand:

- **An element that isn't there says what was looked for.** Keep the id with the number that `ruin_document_element`
  gave, and name it when the element is used, not when it's looked up.
- **A failure can look like an answer.** `ruin_document_checked` returns `false` for both. Call `ruin_clear_last_error` before
  such a getter and look at `ruin_last_status` after it.
- **`ruin_document_contains`** says whether an element is still in the page.
- **A name that can be kept.** An element's number is nothing once the page was loaded again. Make a second type, of an `id` and maybe the
  key of a row, that calls `ruin_document_find` each time it's used, with the number it got the last time: that costs no search while
  the element is still there.

[`element.rs`](../crates/ruin-capi/gen/src/element.rs) reads the members from the description, for every language: what each
takes, what it gives, and how it says that it failed. Each language's part only writes them down:

| | Made from the description | By hand |
|---|---|---|
| C# | [`csharp/element.rs`](../crates/ruin-capi/gen/src/csharp/element.rs) | [`Element.cs`](../crates/ruin-capi/bindings/csharp/Element.cs) |
| Lua | [`lua/element.rs`](../crates/ruin-capi/gen/src/lua/element.rs) | [`ruin.lua`](../crates/ruin-capi/bindings/lua/ruin.lua) |
| C++ | [`cpp.rs`](../crates/ruin-capi/gen/src/cpp.rs) | [`cpp.hpp`](../crates/ruin-capi/gen/src/cpp.hpp), which goes into the same header |
| Swift | [`swift.rs`](../crates/ruin-capi/gen/src/swift.rs) | [`swift.swift`](../crates/ruin-capi/gen/src/swift.swift), which goes into the same file |

Python doesn't go through the C API: its [`Element`](../crates/ruin-app/src/element.rs) is part of `ruin-app`, which Kotlin and Ruby have too. It's one
type for both, a name that's looked up each time it's used.

## Rules that hold everywhere

- **Strings are UTF-8**, and a `RuinStr` both ways: a pointer and a length in bytes, by value. A length of `RUIN_NUL` means
  that the text ends at its first NUL byte.
- **Errors:** `ruin_last_error` has a message for the last failure on this thread, and `ruin_last_status` its status. A call
  that works doesn't clear them, so look at them only after a call fails.
- **A failure can look like an answer.** `false` or 0 may be either. Where it matters, the function's docs say which.
- **Nothing unwinds into your language**, and nothing of yours may unwind into Ruin. Catch your exceptions inside your
  callbacks: `ruin_answer_fail` reports one.
- **Keep a callback alive** for as long as `called` says. A garbage collector doesn't know that Ruin has it.

## When the C API changes

`cargo run -p ruin-capi-gen` writes `ruin.h`, `ruin.abi.json` and Ruin's own bindings from the Rust sources in
`crates/ruin-capi/src`, and CI fails when a committed one is out of date.

What C's types don't say comes from a note beside the function:

```rust
#[unsafe(no_mangle)]
#[cfg_attr(abi, count(values = row_count * field_count))]
pub unsafe extern "C" fn ruin_model_set_list(
```

The compiler skips it, and the generator reads it. When neither the type nor a note says what a wrapper has to know, the
generator stops and names the note to add. [`notes.rs`](../crates/ruin-capi/gen/src/notes.rs) lists them all.
