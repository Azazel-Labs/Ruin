# Ruin's integration kit

What a C or C++ program needs to use [Ruin](https://github.com/Azazel-Labs/Ruin), but for the library itself: that comes
in a package, built for one platform by whoever has the tools for it. The two are made from the same commit of Ruin,
and the program needs neither Rust nor Ruin's repository.

| | |
|---|---|
| `include/ruin.h` | The C API |
| `include/ruin_kit.h` | `ruin_kit_check()`, to call before anything else |
| `include/ruin_by_name.hpp` | For an engine in C++ that knows its classes' members: a page finds its values and handlers in the game's own object, by name. `samples/by_name.cpp` is one |
| `include/ruin_element.hpp` | For C++17: an element of a page as a value with everything on it, `ruin::element(doc, "play").set_text("Go")`. `samples/element.cpp` uses it |
| `include/ruin.abi.json` | The C API as data, to generate bindings from |
| `shaders/` | The shaders' math in HLSL, for an engine that compiles shaders ahead |
| `cmake/RuinPackage.cmake` | `ruin_add_package`, which checks a package and links it |
| `samples/` | Programs that check that it works |
| `unreal/` | A project for Unreal Engine 5.8, with a plugin in C++ alone. Copy `Plugins/RuinKit` into yours |
| `ruin-kit.json` | Which Ruin this is |

To build and run the samples with a package:

```sh
cmake -S samples -B build -DRUIN_PACKAGE=path/to/package -DRUIN_PLATFORM=windows-x86_64
cmake --build build --config Release
ctest --test-dir build -C Release --output-on-failure
```

`RUIN_PLATFORM` is what the package's `ruin-package.json` calls its platform. A new package goes in the place of the old
one, and nothing else changes. In Unreal, packages go in the project's `RuinPackages` folder. [Ruin on a console](https://github.com/Azazel-Labs/Ruin/blob/main/docs/consoles.md) has the
rest: what Ruin needs of a platform, how a package is made, and what its manifest says.
