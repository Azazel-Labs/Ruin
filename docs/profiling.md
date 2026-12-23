# Profiling Ruin

Ruin marks its work for profilers: each stage on the CPU (reading a page, styles, layout, text, paint, building and
patching draws, uploads, recording and presenting a frame), and, in [Tracy](https://github.com/wolfpld/tracy), each
pass on the GPU. In a game, they sit on the game's own timeline.

## Look at a page

```sh
cargo xtask tracy examples/map.html
```

This opens Tracy with the page beside it, built with the markers. The first run downloads the Tracy that Ruin's
markers talk to (0.14.0, about 16 MB, from its GitHub releases, its checksum checked) into `target/tracy`. What
follows the page goes to `ruin view`.

To record without opening the viewer, on a machine with no screen or for an agent to read:

```sh
cargo xtask tracy --capture map.tracy --seconds 5 examples/map.html
```

`cargo xtask tracy` alone opens the viewer for any program on this machine with Ruin's `tracy` feature on, now
or once one starts. The folder `cargo xtask tracy --fetch` prints also has `tracy-csvexport`, which writes a
capture's zones and their times as CSV.

## In your app

Turn on the feature, in the builds you profile:

```toml
[features]
profile = ["ruin/tracy"]
```

It compiles Tracy's client, which is C++, so it needs a C++ compiler, and it's for native builds. The program
listens for a viewer from its start and keeps what it records in memory until one connects: leave the feature out
of what you ship. The viewer has to be the client's version.

It listens on its own machine alone (127.0.0.1). To profile a program on another device, such as a handheld or a
phone, turn on `ruin/tracy-lan` in place of `ruin/tracy`, and give the viewer the device's address. That listens on
every network the device is on, so on Windows the firewall asks about each new build. `tracy` wins where both are on.

- **Your own zones.** Ruin's CPU markers come from the [`profiling`](https://docs.rs/profiling) crate. Add it to
  your app and `profiling::scope!("ai")` is on the same timeline. wgpu's markers come from it too, so its work
  shows under Ruin's.
- **Frames.** `ruin::window` marks a frame each time it presents. A game that presents its own frames marks them
  itself, with `profiling::finish_frame!()`.
- **The GPU.** Make the device with `ruin::gpu::timing_features(&adapter)` and call `Renderer::set_gpu_timing(&queue,
  true)`, and each frame's passes are zones in a GPU timeline called "ruin", named as RenderDoc shows them
  ("target 2: layer, blur (512x256)"). Work inside a canvas is one zone, whoever drew it. `ruin::window` turns
  this on by itself in a build with the feature. Passes the GPU ran side by side are shown one after the other.
  The GPU's clock is matched to the CPU's once, when timing is turned on: in a capture of many minutes the two can
  drift apart, which the drift setting for the GPU timeline in Tracy's options corrects.

Zones are named "ruin ..." so they're easy to find among a game's. A few say more in their text: "ruin restyle" has
how many elements it started from.

## Other profilers

The CPU markers go to any profiler the `profiling` crate supports, with no feature of Ruin's. For
[Superluminal](https://superluminal.eu):

```toml
profiling = { version = "1", features = ["profile-with-superluminal"] }
```

puffin, optick and `tracing` have features of the same kind. The crate takes one profiler at a time, so leave
Ruin's `tracy` off with these. GPU zones are Tracy's alone; anything else can read the same times from
`Renderer::gpu_frame_time`.

## Without a profiler

The markers are macros that expand to nothing when no profiler is on. The cost is one small dependency, which wgpu
already has.

## In a shipped game

The markers need a profiler and a build with them. A game that wants its frames' times, its costliest elements and
why it was last built again in front of a tester, in its own window and in any build, shows
[the perf overlay](perf-overlay.md). Its frames save as a recording the inspector steps through.
