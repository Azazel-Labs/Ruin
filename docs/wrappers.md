# A library with only what your app needs

Ruin's C library has everything: a page, immediate mode, values in markup, 3D views, and drawing with your own GPU code. An
app that shows one page and draws it on the CPU needs little of that. Say what it needs, and `cargo xtask wrappers` builds
a library with that alone, and writes the C header and the wrappers that go with it: what isn't in the library isn't
declared either, so nothing can call it by mistake.

This is for an app that calls Ruin from another language. A Rust app picks [the crate's features](guide.md#from-rust) in
its own `Cargo.toml`.

- [One file, one command](#one-file-one-command)
- [The features](#the-features)
- [Extras](#extras): `mvvm`, a page that follows a C# view model
- [Keeping it up to date](#keeping-it-up-to-date)
- [Another language](#another-language)
- [Adding to it](#adding-to-it), for whoever works on Ruin

## One file, one command

Put a `ruin.toml` beside your app's project:

```toml
features = ["bind", "math"]

[csharp]
extras = ["mvvm"]

[lua]
```

Then, in a checkout of Ruin:

```sh
cargo xtask wrappers ../my-app/ruin.toml
```

It writes a folder, `ruin`, beside the file:

| | |
|---|---|
| `lib/` | The shared library for this computer: `ruin_capi.dll`, `libruin_capi.so` or `libruin_capi.dylib` |
| `include/ruin.h` | The C header |
| `include/ruin_element.hpp` | [An element of a page in C++](guide.md#elements-in-c) |
| `ruin.abi.json` | The same as data, to make [a wrapper for another language](other-languages.md) of |
| `csharp/` | With `[csharp]`: the declarations, `Ruin.cs` and what goes with the features, the extras, and `Ruin.csproj` |
| `lua/` | With `[lua]`: the declarations, and with `bind`, [`ruin.lua`](lua.md) |
| `swift/` | With `[swift]`: [a Swift package](swift.md) of the C API and an element of a page |

All of `ruin.toml` can be left out:

| | | When it's left out |
|---|---|---|
| `features` | What the library has | The default ones: all below but `browser`, `code-editor`, `emoji`, `inspector` and `tracy` |
| `to` | The folder to write, from the file's own | `ruin` |
| `[csharp]`, `[lua]`, `[swift]` | A language to write wrappers for | Only the header and `ruin.abi.json` |
| `extras` | In a language's table, its [extras](#extras) | None |

A C# project refers to the one it wrote, which puts the library beside the program too:

```xml
<ProjectReference Include="ruin/csharp/Ruin.csproj" />
```

[examples/csharp](../examples/csharp/README.md) is a whole app that does this. Python isn't made of the C library:
[its package](python.md) has one of its own.

## The features

`cargo xtask wrappers` without a file lists them, with the extras. A page, its input and events, its style, effects, and
drawing it on the CPU are always there. These add functions:

| Feature | What it adds |
|---|---|
| `bind` | Values, lists and functions that markup reads and calls: `ruin_model_*`, `Model` in C#, and all of `ruin.lua` |
| `im` | Immediate mode, a UI built from code every frame: `ruin_im_*` and `ruin_ui_*`. It turns on `components` |
| `gpu` | Drawing with your own GPU code: `ruin_core_*`, the shaders, and `ruin_image_compare` to test it |
| `views3d` | 3D views in a page: `ruin_view3d_*`, `View3D` in C#. Most programs that have them want `gpu` too |
| `components` | The look of Ruin's own buttons, fields and windows, for markup that uses their classes |
| `browser` | Experimental: web pages written for browsers |
| `code-editor` | Experimental: an editor for code with VS Code's keys, languages and themes: `ruin_code_*` and `ruin_ui_code_editor`, and its suggestions: `ruin_document_set_code_suggesting`, `ruin_document_take_suggestions_wanted` and `ruin_document_suggest`. What's wrong with the text and what you know about it are in `ruin_document_set_code_problems`, `ruin_document_set_code_answers`, `ruin_document_take_code_question` and the `ruin_document_answer_code_*` functions. It turns on `im` |

`api` is the first five together. These change what the same functions do:

| Feature | What it adds |
|---|---|
| `math` | Formulas, with the font for them |
| `screen` | `ruin_screen_density_for_window` measures a window's screen |
| `threads` | Big updates use several threads |
| `emoji` | Google's emoji in every page (5 MB). Its license goes with your app: it's put beside the library |
| `inspector` | The inspector, for development |
| `tracy`, `tracy-lan` | Marks for the profiler: [profiling.md](profiling.md) |

How big the library is on Windows, 64-bit, with each alone, built in December 2026:

| `features` | Size | Functions |
|---|---|---|
| `[]` | 13.2 MB | 231 |
| `["bind"]` | 13.5 MB | 255 |
| `["views3d"]` | 13.6 MB | 299 |
| `["im"]` | 13.9 MB | 313 |
| `["gpu"]` | 14.3 MB | 306 |
| left out, for the default ones | 16.3 MB | 480 |

So most of the library is the page itself, and leaving everything else out makes it a fifth smaller. The bigger gain is an
API with only what the app uses.

## Extras

An extra is something a language does well that the others don't have. It's a file more, over the same library.

### `mvvm`, for C#

It needs `bind`. `Model.Of(page, shop)`, which needs no extra, [finds what the page names in any object](csharp.md#by-name). A
C# app often has its state in **view models**: classes that say when a property changes, through
`INotifyPropertyChanged`. With this a page follows one:

```csharp
using var model = Model.Follow(page, shop);

// Each frame, after the input and before the update:
model.TakeEvents();
model.Flush();
```

`shop` is any object. The page reads its public properties by their names with a small first letter, so `Gold` is
`{gold}`:

| In the view model | In the page |
|---|---|
| `string`, a number, `bool` or an enum | `{gold}`. An enum is its name |
| the same, with a public setter | `value="{name}"`: what's typed is set on the property |
| `ObservableCollection<Item>` or another collection | `{for item in shop}`, with the item's own properties: `{item.price}` |
| another object | `{hero.name}` |
| `ICommand` | `on:activated="{buy(i)}"` executes `Buy`, if it can be executed |

- A command that has a type, such as the MVVM Toolkit's `RelayCommand<int>`, takes one argument. Any other takes none.
- What isn't a property, such as a function, is named with `Follow`'s last argument:
  `m => m.Function("money", 1, args => $"{args[0]} g")`.
- A property's type decides what can be typed: an `int` has no 1.5, so it stays as it was, and so does what was typed.
- A property may change on any thread. The page shows it at the next `Flush`. A collection may change only on the thread
  the page is used on, as in WPF.
- A property that holds something else, a `DateTime` say, isn't named. A page that names it is told so by `Follow`, which
  throws. Give the page a `string` of it.
- It finds the properties by reflection. A trimmed app has to keep them, and so does one built with IL2CPP.
- Dispose of the model to stop following. Until then the view model has a reference to it.

## Keeping it up to date

Run the command again after a change to `ruin.toml`, and after taking a newer Ruin. What the last run wrote and this one
doesn't is deleted, and nothing else in the folder is touched.

```sh
cargo xtask wrappers ../my-app/ruin.toml --check
```

`--check` writes nothing. It fails when a file isn't what the command would write, or when the library there was built with
other features: for an app that keeps the folder in its repository, and wants its CI to say when it's old.
`--no-library` writes the text without building the library, which is what takes the time.

The library is for the computer that builds it. For another, build it with the same features, and put it with your app
yourself:

```sh
cargo rustc -p ruin-capi --release --no-default-features --features bind,math --crate-type cdylib --target TARGET
```

A game for a console takes [a package](consoles.md) instead, whose header has every function.

## Another language

Leave out the languages and take `ruin/ruin.abi.json`. It has only what your library has, and `built_with` says which
features those were. Everything else is as [other-languages.md](other-languages.md) says.

## Adding to it

The features control the C functions, and the C functions control the wrappers. There's no other list.

- **A feature** is a line in `[features]` of [ruin-capi's `Cargo.toml`](../crates/ruin-capi/Cargo.toml), with a comment that
  says what it is, and `#[cfg(feature = "name")]` on the modules it has in
  [`lib.rs`](../crates/ruin-capi/src/lib.rs). One that's on by default is declared in the committed `ruin.h` like the rest.
  One that isn't is there inside `#ifdef RUIN_FEATURE_NAME`.
- **A file for a language, or an extra,** goes in `crates/ruin-capi/bindings` and in `LANGUAGES` in
  [`app.rs`](../crates/ruin-capi/gen/src/app.rs), with the feature it needs.
- **A language** is a generator of its declarations beside [`lua.rs`](../crates/ruin-capi/gen/src/lua.rs), which is about 200
  lines, and an entry there.
