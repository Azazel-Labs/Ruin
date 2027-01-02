# Ruin project guidance

Ruin is a UI system written in HTML and CSS conventions for agents to author. [`docs/design.md`](docs/design.md)
has the plan, the subset and the milestones; read it before changing what Ruin supports.
[`docs/code-map.md`](docs/code-map.md) says where things are in the code and what its words mean (patch, splice, slide,
resize, redraw); when you add a word like those, add it there.

## Keep the subset honest

- **Only what runs fast.** Add a CSS feature when it can be computed, laid out and painted without a slow path. If
  it can't, it goes in `UNSUPPORTED` (in `crates/ruin-css/src/style/props/table.rs`) with a reason.
- **Nothing is silently ignored.** Anything Ruin doesn't use is a diagnostic with a code, a span and, where there's
  one, a fix: unknown and invalid input is an error, planned features are warnings naming their milestone, and
  unsupported ones are warnings saying why. When support changes, update the property and element tables (which
  `ruin spec` prints), "What it supports" in docs/guide.md, and the subset in design.md. The README stays a
  short showcase: it links to the compatibility report instead of listing support.
- **Where Ruin supports a property, it means what CSS means.** Differences from browsers go in the Status section
  of design.md until they're fixed.
- **The web's standards say what's right.** That's web-platform-tests, the tests browser makers share, and the
  specification's text where no test exists: not what one browser does. `ruin-conform --wpt` runs them (see the
  Conformance section of docs/guide.md), and the nightly fails when a listed one stops passing. What Ruin tells people is
  how many of these it passes, out of how many: never that it matches a browser.
- **Layout has a quicker check.** `conform/` also lays out pages that a browser measured and compares every box. A change
  that makes a listed case fail breaks `cargo test`; when a change makes more pass, run
  `cargo run -p ruin-conform --release -- --bless` and commit `conform/passing.txt` with it.
- **[`llms.txt`](llms.txt) is for agents that use Ruin,** as this file is for those that work on it. A new engine
  integration, or a chapter of the guide they'd need, gets a line there. `scripts/llms.py` checks its links, commands and
  features in CI; Pages publishes it, and the crate carries a copy.
- **The README is in 22 languages,** and only the English one has to be right: change README.md and leave the rest.
  `docs/i18n` has the translations, each a whole README as of the date at its top. `scripts/readme_languages.py` brings
  them up to date, once a day: it compares the English letter for letter, asks for the paragraphs that are new, keeps
  the others (people's corrections too), and copies the code, pictures and links.
- **The examples check clean.** `ruin::document`'s tests open every `examples/*.html` and fail on any diagnostic, and the
  nightly renders them.

## Code

- The dependencies are glyphux-gpu, pixelsmelt (`ruin::image`'s reader of every image file and decoder of blocks, over png, zune-jpeg, image-webp,
  fdeflate and ruzstd: a kind of file Ruin should read is added there), png and image-webp themselves (what the `ruin` command and a terminal write), wgpu (the newest,
  and with the feature `wgpu-30` the one Bevy has: what differs between them is behind `cfg(feature = "wgpu")`), bytemuck, winit (the host), jni (the window on
  Android alone, which has it through winit), objc2 with objc2-ui-kit and objc2-quartz-core (in the tree through wgpu), and clipboard-rs (the window on iOS alone), windows and objc2-app-kit (`ruin::settings` on Windows and macOS, for the window and feature `settings`; in the tree through wgpu and arboard; on Linux Ruin speaks D-Bus itself, `settings/portal.rs`), smallvec (`ruin::flow`'s grids), brotli-decompressor (WOFF2 fonts), unicode-segmentation (where characters end, `ruin_css::grapheme`; in the tree through winit), unicode-bidi (which way a letter reads; in the tree through glyphux-gpu), rayon-core
  (`ruin::jobs`' default pool, feature `threads`), warpforge without its default features (`wide!`: the CPU renderer's loops over pixels compiled for AVX2 too, and picked at run time; that alone, with no dependencies), rune (the language of `.rnx` files, feature `rnx`), ureq (the browser component's web fetcher, feature `web`), gilrs (gamepads in the window, feature `gamepads`), accesskit with accesskit_winit (screen readers, feature
  `access`), profiling (the markers in Ruin's stages, nothing without a profiler), tracy-client (Tracy's GPU zones,
  feature `tracy`), softbuffer (the CPU's pixels into a window) with raw-window-handle (feature `surface`), termina and signal-hook (a terminal's modes and signals, feature `terminal`), and drm, input, libseat, xkbcommon and rustix (Linux with no window system, feature
  `linux-console-kms`), arboard (the window's clipboard on computers) and windows-sys (`ruin::screen`, feature `screen`).
  `ruin-macros` has proc-macro2, quote and syn, and `ruin-precompiled` has naga and wgpu-hal. katex-rs is the samples'
  alone (the notebook's LaTeX): the `ruin` command and `ruin-web` have it, the library never does. uniffi, under the MPL-2.0, is `ruin-app`'s alone (the app API for Python and other
  languages). Ask before adding another: CI's `dependencies` job fails on a known security hole or a license
  [`deny.toml`](deny.toml) doesn't allow. Work split across threads goes through
  `ruin::jobs::split`, and its results are applied in order, so the frame is the same on one thread or many: test
  it on a pool of several threads against a fresh frame. `ruin::flow`, the box layout, is Ruin's own: it began as a copy of taffy and keeps
  taffy's MIT license and notice (`crates/ruin-layout/src/flow/LICENSE`).
- `crates/ruin/src/render/paint.wgsl` ports the coverage math of `crates/ruin-paint/src/paint/cpu.rs` and `cpu/`: change them
  together. `ruin::gpu`'s parity test renders every example and a page of every item kind both ways and fails
  when they differ by more than rounding (`RUIN_PARITY_IMAGES=1` keeps the images).
- **CI runs the smoke test; the whole suite runs on each release, and nightly.** `cargo test -p ruin --features wgpu,im,bind --test gpu_smoke`
  opens `crates/ruin/tests/gpu/smoke/everything.html`, a tile for each feature that states its own size, place, colors
  or ink, drives it (hover, click, type, Tab, wheel), and draws it on the CPU and GPU: red anywhere fails. A new feature
  gets a tile there, one that shows red when the feature breaks. On a Windows PC without a graphics driver, run
  `python scripts/warp.py` once, or the GPU half is skipped. `nightly.yml` runs `cargo test --workspace` on Linux
  and Windows (x86-64 and ARM), the tests of the crates with code for Macs on Apple's chips, and renders every example; run
  it by hand before a release that touches much. **Everything that needs a Mac is in its job `mac`,** as GitHub has few of
  them, or `ios`. An Intel Mac compiles nothing: it runs a smoke test that `mac` built.
- **Ruin compiles for the platforms CI can't run it on.** CI's `platforms` job checks Ruin and its C API, without the
  GPU's code and with it, for macOS, iOS, Android, Windows on ARM, musl and RISC-V Linux and FreeBSD, all from Linux.
  The nightly's `musl` job runs the tests that need no GPU, and its `library` job links the C library with iOS's,
  Android's and RISC-V's own tools. A new dependency has to build for them, or be left out where it can't
  (`arboard` on phones).
- **ARM without a GPU.** CI's `arm` job tests `ruin` with `window-software` and no GPU code on 64-bit ARM Linux, as an
  embedded device runs it, and lays out the pages in `conform/` there. The nightly's `arm32` job does the same on 32-bit
  ARM, where a pointer is 4 bytes: a test of a type's size holds for 64-bit alone.
- **The web build draws.** CI's `web` job opens the playground in headless Chrome (`scripts/web-draws.mjs`) and fails
  when a sample's canvas shows nothing.
- **The web build takes input.** The same job uses the playground by touch, mouse and keyboard
  (`scripts/web-input.mjs`; `--switch` as the GPU takes over from the CPU). What a browser's event does there
  gets a check in it: Ruin's own tests start after the page's JavaScript. An iPhone opens its keyboard only for a text
  box focused in the tap's own event.
- **Screen readers read the web build.** `scripts/web-access.mjs`, in the same job, looks for the page Ruin draws in Chrome's
  own accessibility tree, and does what a reader does. A role, state or action new to the tree gets a line in it.
- **Unity's and Unreal's drawing is checked with neither engine.** After a change to what either draws with, or to the render
  core or shaders they share, run `python examples/unity/offline/run.py` and `python examples/unreal/offline/run.py`, a minute or
  two each; the nightly's `stand-ins` job does. When the package or plugin uses more of its engine, add that to the stand-in.
- The workspace lints forbid `unsafe`. `ruin` denies it, and only two places allow it, item by item: `ruin::screen` (a
  display's own report of its size, through Windows) and `ruin::gpu::stand_in` (the one call that loads a newer WARP, by its
  full path alone); `ruin-capi` is the C boundary. Each block says why it's sound.
  `ruin-precompiled`, optional and tiny, has the one other: the call that hands wgpu a shader its own build script
  compiled, which wgpu can't check. It does that and nothing else, takes no compiled code from a caller, and allows only
  the wgpu releases it has been tested with: let a new one in once `cargo test -p ruin --features precompiled-linear
  --test gpu precompiled` passes with it on Windows. No other `unsafe` goes there.
  `crates/ruin-capi/include/ruin.h` is generated from that crate's sources: after changing its public items, run
  `cargo run -p ruin-capi-gen` and commit what it writes: the header, `ruin.abi.json` beside it, and the C# and Lua
  bindings made of that (a test and CI fail when one is stale). When it says that a function needs a note, such as
  which way a pointer goes, add the `#[cfg_attr(abi, ...)]` it names (`crates/ruin-capi/gen/src/notes.rs`): don't guess.
- **Users add one crate, `ruin`.** It has a module for each stage (`crates/ruin/src/<module>`, with its unit
  tests; some have more in `tests/<module>`, and examples in `examples/<module>`), and features add
  what not everyone needs: `wgpu` the GPU renderer, `window` the window, `im`, `widgets` and the rest the front ends, `cli` the `ruin` command (its binary,
  `src/bin/ruin`). With no features, nothing GPU- or window-specific is compiled: engines with renderers of their
  own read the display list or frame deltas, or draw the render core. Every feature must build on its own (CI
  checks each). So that an edit compiles less, the stages under the document are crates of their own that
  `ruin` re-exports at the same paths: `ruin-css` has `dom`, `style` and `hash`; `ruin-layout`, over it, has `flow`,
  `fx` (all but `fx::gpu`), `jobs`, `layout` and `text`; `ruin-paint`, over both, has `epaper`, `image` and `paint`. What another crate needs from one but users don't is
  `#[doc(hidden)] pub`. `ruin-macros` holds the procedural macros, as a proc-macro crate can't be part
  of the crate it serves, and checks what it's given with `ruin-css`. `ruin-precompiled` holds the shaders compiled
  ahead for Direct3D 12, apart so that nothing else has its `unsafe`. `ruin-emoji`, unpublished, is Google's emoji font for the
  engine integrations. The C API, `ruin-app`, the web renderer, conformance and the
  bench depend on `ruin` alone, as a user would.
- **The GPU renderer is a core and backends.** `ruin::render` holds everything that doesn't call a GPU API: records,
  builds and patches, atlas packing, passes, the shader. `ruin::gpu` only grows buffers and textures, copies the
  core's writes and replays its passes. New GPU work goes in the core unless it is a GPU call, so every backend
  gets it; nothing in `ruin::render` may name wgpu.
- **Pages are cooked ahead** (`ruin_css::cook`, "Cooked pages" in design.md), so a type that a parsed sheet is made of is
  listed in `cook/types.rs`: Ruin doesn't compile until a new variant or field is there too. When
  `ruins_own_sheets_are_cooked` fails, run `cargo xtask own-sheets` and commit `cook/own.bin`; after a merge conflict in
  it, take either side and do the same.
- **Every way of writing Ruin has every control.** Immediate mode, `ruin::widgets`, `ui!` and C are built side by side, and
  taken through the same clicks and keys, by the tests in `crates/ruin-capi/src/parity`. A new control or function goes
  in its list, with a reason for each way that lacks it. They fail until it does, and when the page, what a screen
  reader hears or a value differs. `RUIN_PARITY_WRITE=1 cargo test -p ruin-capi parity` writes design.md's table from it.
- **Nothing listens until it's asked to, and a test listens at 127.0.0.1 alone.** On any other address, `0.0.0.0` too, Windows
  asks about its firewall on the screen of whoever runs it, again for each new build. What only a network can show is
  tested in CI (`a_network_link_is_heard_at_both_kinds_of_address`).
- **Incremental paths match a fresh frame.** `ruin::document`'s tests apply changes to a live document and compare
  `Document::update`'s frame with `Document::frame`'s after each one; the GPU parity test does the same for
  patched instances. A new mutation, cache or in-place update gets the same kind of test.
- **No Rust file over 1500 lines, and no function in the crates over 200.** Split a long file into modules by what its parts
  do, and move a big test block to its own `tests.rs`. Split a long function into its steps, each a function that says what
  it does (`Document::update_with` and `document/update/` are an example). `scripts/long-files.py` checks this in CI; the
  functions that were longer when the limit came in are listed in `scripts/long-files.txt` and may only shrink. One with a
  line or two for each property or command goes there as a `table`.
- **A setter returns `Change`, and a bool can be read at the call.** `lint/README.md` has these rules for the public API in
  Rust and C, and `scripts/lint.py` checks them in CI; functions that broke one when it came in are listed in
  `scripts/lint-old.txt`, which may only shrink.
- **The SDKs samples need are in one list,** `xtask/src/sdks/list.rs`, with their versions, addresses and checksums:
  `cargo xtask sdks` checks and installs from it, and so does the nightly. A sample for a new platform or engine gets an
  entry (the platform in `platforms.rs`), and its nightly job installs with `cargo xtask sdks install` rather than an
  address of its own.
- **A shortcut says that it's one.** When you write code that's temporary, or take a shortcut you know of (a workaround for
  someone else's bug, a case left out, a check let through, a stand-in), say so there and then in a comment of its own:
  `// DEBT(until winit 0.31 is out): the sample opens its window itself.` In the parentheses is what has to happen before it can
  go, which someone can check: a version, an issue, a feature, not "later". After them is what the shortcut is, for someone who
  reads it in a list. Use it instead of TODO, FIXME and HACK, and take it out with the shortcut. In Rust, C and
  C++, `scripts/lint.py` checks the form. It's not for what CSS Ruin
  doesn't support, which has its diagnostics, nor for a limit that's meant to stay: a plain comment says that.
  `python scripts/debt.py` lists them all with their age, beside skipped tests and silenced warnings, and Pages publishes the
  list at https://azazel-labs.github.io/Ruin/tech-debt/ on each push to main.
- `bench/` is a workspace of its own: Dear ImGui and egui are its dependencies only, never the crates'. Its
  `--smoke` run prints allocations and bytes, which don't depend on the machine, so it's fine to run locally.
- Timing and profiling run on CI runners, never on a developer machine. GitHub's have no real graphics card, so
  their times don't settle a question about the GPU: the profiling PC's do, once it's on, for any branch pushed
  here (bench/history/README.md, "A machine of your own"). Never register a self-hosted runner with this repository,
  which is public.
- **One PC of ours runs the hopper's quick Linux checks,** each in a virtual machine that is deleted after it (the runner
  group `ruin-builder`). `ci.yml` says which and when, and without the repository variable `RUIN_BUILDER` they all run at
  GitHub. Never send it a pull request's job, one with a secret or write access, or one that builds or publishes what
  others download.
- Ruin's stages are marked with `profiling::scope!("ruin ...")` (docs/profiling.md). A new stage, or a slow path one can
  fall into, gets one, but not what runs for every box or glyph. `ruin-css` has none, as
  `ruin-macros` runs it too: mark where it's called.

## Releases

Work is checked in to the `hopper`, main moves up to what passes there, and commits release themselves from main through
`stabilize`, to GitHub and crates.io ([RELEASING.md](RELEASING.md)). So:

- **Work on a branch under `dev/`, and check each finished piece in by itself** with `python scripts/hopper.py`, once the
  checks of what you touched pass on your computer. It rebases, pushes to the hopper, and waits until the piece is on main
  (10 to 30 minutes: run it in the background). Don't wait for the hopper to be green, don't gather a bundle, and don't
  run CI on your branch first.
- **When it says that your change was taken off,** fix it on the same branch with a commit on top, and run it again.
- **Never push to `main` or `stabilize`,** which only the Gauntlet workflow moves, never force the hopper, and never change
  the repository's rules to get past them.
- **A change that someone using Ruin would notice brings a note,** `changes/what-changed.KIND.md`, with KIND
  `breaking`, `new` or `fix` ([changes/README.md](changes/README.md)). The version and the changelog are made of the
  notes: edit neither.
- A `breaking` note says what `ruin upgrade` does about it, or why it can't, in an `<!-- upgrade: ... -->` line, and
  `python scripts/changes.py --rules` gives that to the command.
- A `breaking` note names what breaks in backticks and says what to do instead. CI fails when the API breaks and no
  note names it, or the C API breaks and `RUIN_ABI_VERSION` (`crates/ruin-capi/src/lib.rs`) stays.
- **A release starts only on the maintainer's go,** which is for one commit and one release. Never run `python
  scripts/gauntlet.py go` without their word for that very release, and quote it.
- **When a release fails a check or its review, check in a fix,** with a test that would have caught it. It goes on with
  those fixes alone once they're on main and someone names them: `python scripts/gauntlet.py fixed COMMIT...`.
- Run CI or the Nightly on your branch only for what they alone would see, such as a change for macOS or a device: each run
  takes machines that the release under way waits for.

## Commits

- Write the subject as a sentence about what changed for someone using Ruin, not which files moved.
- Formatting-only commits go in `.git-blame-ignore-revs`.
- Don't add AI attribution to commits or PR descriptions.
