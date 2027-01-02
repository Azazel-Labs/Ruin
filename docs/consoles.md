# Ruin on a console

A game studio that's licensed for a console can bring Ruin to it without changing Ruin: the library, its header and its
shaders are public, and what belongs to the console (its compiler, its SDK, its graphics API) stays with the studio.
This page says what Ruin needs of a platform, how to find out whether one has it, and what's known of each.

## What's known of each console

| Platform | Compiles | Links | Runs | Draws |
|---|---|---|---|---|
| PlayStation 5 | unverified | unverified | unverified | unverified |
| Nintendo Switch 2 | unverified | unverified | unverified | unverified |
| Xbox Series X and S | unverified | unverified | unverified | unverified |

Nobody has told us of a run on any of them, and nothing here says that one works. We have no console SDK, and couldn't
publish what we learned with one. A row changes when a studio says what it saw and that it may be said: what ran, with which
version of Ruin, and which of the four it shows. A library that links hasn't run, and one that runs hasn't drawn.

What's tested is the same library, header and programs on desktops, from [the kit and a package](#the-kit-and-the-package)
in a folder with no Rust:

| Desktop | Compiles, links and runs | Draws on the CPU | Draws on a GPU | When |
|---|---|---|---|---|
| Linux, x86-64 | yes | yes | not tried | Each change to Ruin |
| Windows, x86-64 | yes | yes | yes, Unreal Engine 5.8 with Direct3D 12 | Nightly; the GPU by hand |
| Windows, ARM64 | yes | yes | not tried | Nightly |
| Linux, ARM64 | yes | yes | not tried | Nightly |
| macOS, Apple's chips | yes | yes | not tried | Nightly |

"Draws" means that each frame was compared with Ruin's own drawing: the text, clips and opacity, then a change of text, a
frame where nothing changed, another size, and everything again after the GPU's memory is lost. On a GPU it's also filters,
an effect, a texture of the game's and an atlas that has to grow. This is about Ruin from a package: Ruin as a Rust library
is tested on far more ([README](../README.md)).

## The library to build

`cargo build -p ruin-capi --release --no-default-features --features api` makes the lean C library. It has every function
in the header (`api`), but no thread pool, asks the system nothing about its screens or its user, and leaves out the
font for formulas and what finds the words of Thai, Lao, Khmer and Burmese. With `--features api,threads`, `screen`,
`settings`, `math` or `word-breaks` each comes back, and `emoji` builds in Google's emoji font (5 MB), whose license,
`NotoColorEmoji-OFL.txt` in the package, ships with the game. Only the static library, with nothing for a dynamic one to
link:

```sh
cargo rustc -p ruin-capi --release --no-default-features --features api --crate-type staticlib
```

It has to be compiled for the console, with a Rust compiler and standard library that know it. Rust has no public target
for these consoles, so that part is the studio's, with what the console's maker or another licensee gives it. Don't link a
library built for desktop Windows or for ARM Linux instead: that it links says nothing about whether it may ship or will
run.

## The kit and the package

A game that uses Ruin needs neither Rust nor this repository. It gets two folders:

- **The kit** is public and the same for every platform: the header, the shaders, CMake rules, samples and a project for
  [Unreal Engine](#in-unreal-engine).
- **A package** is the library built for one platform, and a manifest that says which. The studio makes it, keeps it as
  private as its console's terms ask, and gives it to whoever builds the game.

`cargo xtask kit` makes the first, in `target/ruin-kit-VERSION`. Whoever has built the library makes the second:

```sh
cargo xtask package --library path/to/libruin_capi.a --platform NAME --configuration shipping \
    --system-library NAME --to path/to/package
```

`NAME` is the studio's own word for the platform, and the system libraries are those that rustc lists for its target with
`--print native-static-libs`. `cargo xtask package` alone builds one for the computer you're on, to try it all without a
console. It always bears this computer's name: Ruin never calls a desktop's library a console's.

The game's CMake then has these lines, and a new package needs none of them changed:

```cmake
include(path/to/ruin-kit/cmake/RuinPackage.cmake)
ruin_add_package(ruin PACKAGE path/to/package PLATFORM NAME CONFIGURATION shipping)
target_link_libraries(game PRIVATE ruin)
```

Before anything compiles, it stops and says why when there's no package, when its version, C API, platform,
configuration, header or shaders aren't those asked for, when a feature that the game needs is missing, when the library
isn't the file that the manifest is about, or when a panic in it would end the game. It never falls back on another
library. As it starts, the game calls `ruin_kit_check()` (`ruin_kit.h`), which asks the library itself the same about its
C API and shaders, and returns what's wrong.

To try a package, build and run the kit's samples with it. `menu.cpp` is a whole small menu: two players with gamepads, one
of which is pulled out and put back, typing, a pause, another size and a lost GPU.

```sh
cmake -S path/to/ruin-kit/samples -B build -DRUIN_PACKAGE=path/to/package -DRUIN_PLATFORM=NAME -DRUIN_CONFIGURATION=shipping
cmake --build build --config Release
ctest --test-dir build -C Release --output-on-failure
```

### The manifest

A build that isn't CMake reads `ruin-package.json` itself, and compares it with the kit's `ruin-kit.json`:

| Name | Is |
|---|---|
| `format` | 1, this format. Compare it first |
| `ruin`, `abi` | Ruin's version, and the header's `RUIN_ABI_VERSION`. The kit has both too, and they have to be equal |
| `commit` | The commit it was made from, for people |
| `interface` | The header and each shader, with its SHA-256. The kit has the same list, and it has to be equal |
| `platform`, `configuration` | What the library was built for, in the studio's words. The game names what it wants, and they have to be equal |
| `library`, `library_sha256` | The static library, as a path inside the package, and its SHA-256 |
| `system_libraries`, `link_options` | What the game links beside it |
| `target` | The system and processor that Rust built it for, as the library itself says (`ruin_build` in the C API) |
| `features` | The features it has, as the library itself says |
| `panic` | `unwind`, as the library itself says. No package is made of another (see [Rules](#rules)) |

It names no path outside the package, and nothing in it is a command.

## In Unreal Engine

The kit's `unreal` folder is a project for Unreal Engine 5.8 whose plugin, `RuinKit`, draws Ruin on Unreal's own GPU code
and is C++ alone. It's another plugin than [the one written in Rust](../examples/unreal/README.md), and has the same
renderer, so a project takes one or the other.

1. Copy `unreal/Plugins/RuinKit` into your project's `Plugins`, and add `RuinKit` to your module's dependencies.
2. Put each package in a folder of its own in your project's `RuinPackages`, or in the folder that the environment
   variable `RUIN_PACKAGES` names. Keep that folder out of public repositories.
3. Build as ever. The plugin takes the package whose `platform` is what `Target.Platform` says in Unreal's build scripts,
   so that's the `NAME` to make it with. This computer's own (`windows-x86_64`) goes with the desktop target it's for, the editor included.
4. Its configuration is the target's own (`Development`, `Shipping`) or, where there's none, `shipping` or `release`. A
   Shipping target takes no other, and stops when there's neither.

A page needs a few lines, and a new package needs none of them changed:

```cpp
TSharedPtr<FRuinPage> Page = FRuinPage::FromMemory(Html, [](const FString& Name, TArray<uint8>& Bytes) { return FindMine(Name, Bytes); });
Page->Bind(this);
GEngine->GameViewport->AddViewportWidgetContent(SNew(SRuinPage).Page(Page));
```

`Bind` is all that joins the page to the game: `{{gold}}` shows this object's `UPROPERTY() int32 Gold`, and
`on:activated="{{buy(row)}}"` calls its `UFUNCTION() void Buy(int32 Row)`. A Blueprint's variables, functions and events
are found the same way, as [the other plugin finds them](../examples/unreal/README.md#your-class-is-the-page). A game that
would rather do it by hand has `SetText`, `SetClass`, and `OnActivated`, which says which player pressed what.

`Page->Cook()` gives the page as bytes to keep, which `FromMemory(Html, Files, Cooked)` opens it from without parsing it
([pages cooked for a build](guide.md#pages-cooked-for-a-build)). Call it where the game's own content is built, with the
package for that computer that was made from the same Ruin.

`FRuinPage` (`RuinPage.h`) lives on the game thread and copies each frame's changes for the render thread, which draws
them. `SRuinPage` hands it Slate's input, each user as a player of their own. For a console's own keyboard, ask
`IsTyping` and give what the player wrote to `CommitField`. It doesn't show pages in the 3D world yet, as the plugin in
Rust does.

The sample is a menu for two players, made by hand. To see whether Unreal draws Ruin right on a platform, run it with
`-RuinSelftest -RuinReport=<file>`: it uses the menu as they would, buys in a shop whose page is bound to an object, draws clips, layers, filters, an effect, a texture of
the game's and an atlas that has to grow, compares each frame with Ruin's own CPU renderer, writes what held and what
didn't, and quits with 0 or 1. It works in a Shipping build too.

## What it needs of the platform

Always, for any page:

| Service | For | On Windows |
|---|---|---|
| Memory | Everything. Rust's standard allocator, which can ask for alignment | `HeapAlloc`, `HeapReAlloc`, `HeapFree` |
| Atomics, of 8 to 64 bits | Shared fonts and pictures | instructions |
| Locks that sleep | The same. Never waited on with one thread | `WaitOnAddress`, `WakeByAddressSingle`, `WakeByAddressAll` |
| Thread-local storage, with destructors | The last error, and Rust's own panic count | `FlsAlloc`, `FlsSetValue`, `FlsFree` |
| Random bytes | The seeds of Rust's hash tables, once a thread | `ProcessPrng` |
| Unwinding | Turning a bug in Ruin into `RUIN_ERROR_PANIC` | `RtlVirtualUnwind`, `__CxxFrameHandler3` |
| Math on floats | Layout, curves and color | the C runtime: `sinf`, `powf`, `cbrtf` and the like |

Only when you ask for it:

| Service | For | When |
|---|---|---|
| Threads | Splitting big work | The feature `threads`. Without it, your own workers do it: [`ruin_jobs_new`](jobs.md) |
| Files | `ruin_document_open`, installed fonts, saved captures | You call `ruin_document_open`, `ruin_document_set_system_fonts`, `ruin_document_save_frame_capture` or `ruin_document_save_perf_overlay` |
| A clock | Measuring updates | `ruin_document_set_update_timing`, or the perf overlay. What moves on a page goes by `ruin_document_set_time` |
| Environment variables | Where the perf overlay saves, and which desktop a page's `ruin:native` style should look like on Linux | Its Save button is pressed, or a page on Linux links that style |
| A console to print to | The message of a panic, on standard error | There's a bug in Ruin; `ruin_last_error` has the message too |

Rust's standard library brings the code for files, threads and printing whether Ruin calls it or not, so a linker asks for
those functions even in a program that never uses them. On desktop Windows the lean library imports 59 functions of the
system. Compiled one at a time against the part of Microsoft's public Windows SDK that's open to games
(`WINAPI_FAMILY_GAMES`), 52 are there. Seven aren't, all of them Rust's standard library's:

- `GetConsoleMode`, `GetConsoleOutputCP` and `WriteConsoleW`, which print to a console window;
- `NtReadFile`, `NtWriteFile` and `RtlNtStatusToDosError`, which read and write files;
- `ProcessPrng`, for the random bytes above. No public header declares it, nor the two `Nt` functions.

A standard library made for the platform has its own answer to each. If yours doesn't, they're the ones to look at first.

## Rules

- **Panics unwind.** Build Ruin with `panic = "unwind"`, Rust's default. A bug then fails the call it happened in and
  leaves that one document or core unusable, and the game goes on. With `panic = "abort"` it would end the game. No panic
  and no C++ exception may cross the boundary: a callback of yours mustn't throw into Ruin.
- **Who allocates, frees.** What you give Ruin is copied before the call returns. What Ruin gives you is freed by the
  function its documentation names (`ruin_document_free`, `ruin_image_free`), never by your own `free`.
- **One thread at a time.** A document or core may move between threads, but only one may use it at once.
  [Frame handoff](frames.md) draws on another.
- **Check the version first.** Call `ruin_kit_check()` before anything else, or compare `ruin_abi_version()` with the
  header's `RUIN_ABI_VERSION` yourself. When they differ, make nothing.

## The first thing to run

[`examples/c/first.c`](../examples/c/first.c) asks for only the first table. Its page, style sheet, font and picture are
in the program, and it draws on the CPU, so it needs no files, window, GPU or threads. It checks the version, hands over
the page's files, draws two moments of an animation, looks at the pixels and frees everything. One picture is missing on
purpose, and has to be reported. Where there's no `main` or nowhere to print, compile it with `-DRUIN_FIRST_NO_MAIN`, call
`ruin_first(&why)` and show `why` however you can.

Once it returns 0, go on to [`examples/c/main.c`](../examples/c/main.c), which drives a page and shows what a GPU backend
does, and [`examples/c/jobs.c`](../examples/c/jobs.c), which gives Ruin the game's own workers and shows that a panic is
caught.

CI runs all three with the lean library on Linux, and checks that `main.c` starts no thread and `first.c` opens no file. Then it
uses the kit with a package of that library where there's no Rust, and the nightly does so on the other desktops.

## A studio's own checks, in order

Each asks a little more of the platform than the one before, so the first that fails says where to look.

1. Build the library with your compiler, and make a package of it.
2. Link `first.c` with it. What the linker can't find is a service from [the tables above](#what-it-needs-of-the-platform).
3. Run `first.c` on the console: memory, thread-local storage and math work, and the pixels are right.
4. Run `main.c`, then `jobs.c` with your own threads. At its end that one makes Ruin panic, on purpose: when the program
   goes on, unwinding works. Then `menu.cpp`.
5. Draw with your renderer, and compare with `ruin_document_render_cpu`, as `menu.cpp` does. In Unreal, that's
   `-RuinSelftest`.
6. Look at the linked game's imports and its map file, with the platform's own tools, for anything it doesn't allow.
7. Only then the game's own pages, and how long they take.
