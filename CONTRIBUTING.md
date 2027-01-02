# Contributing to Ruin

Thanks for looking. Bug reports, small fixes and large ideas are all welcome.

- **Found a bug?** [Report it](https://github.com/Azazel-Labs/Ruin/issues/new?template=bug.yml) with the smallest page
  or code that shows it. That's as useful as a fix.
- **Tried Ruin somewhere?** [Rate it](https://github.com/Azazel-Labs/Ruin/issues/new?template=rating.yml). It takes a
  minute.
- **Want to add something, or a dependency?** Ask first, in an issue or on [Discord](https://discord.gg/utUp8xXV9e).
  Ruin supports the part of CSS that runs fast, so some features are left out on purpose:
  [docs/design.md](docs/design.md) says which and why.
- **Found a security problem?** Please [report it privately](SECURITY.md).

## Making a change

You need [Rust](https://rustup.rs); `rust-toolchain.toml` picks the version. Fork the repository, branch from `main`,
and try your change in a window or the playground:

```sh
cargo run -p ruin --features cli --release -- view examples/input.html
cargo run -p ruin --features cli --release -- playground
```

[A map of the code](docs/code-map.md) says where things are, and what the words in it mean.

### The SDKs

The samples for phones, watches, consoles, small chips and game engines need their platform's SDK. Only the ones you want
to run: Ruin itself needs none.

```sh
cargo xtask sdks                                    # what each needs, and what's on this machine; it changes nothing
cargo xtask sdks install android godot --to FOLDER  # get what's missing for these two; with no names, for all
cargo xtask sdks update                             # newer versions of the older ones
```

It says what it will download and how much room that takes before it does, and remembers the folder. Unity, Unreal Engine,
Xcode and the Playdate's installers are the vendor's own, so it says where to get them. `cargo xtask` finds Android's tools
in the folder by itself. For the samples' own scripts, `eval "$(cargo xtask sdks env)"` tells a shell where the rest are
(`cargo xtask help` has PowerShell's). The nightly installs from the same list,
[`xtask/src/sdks/list.rs`](xtask/src/sdks/list.rs).

### Checking it

Before you open a pull request:

```sh
cargo fmt --all
cargo clippy -p ruin --all-targets --features wgpu,im -- -D warnings
cargo test -p ruin --features wgpu,im --test gpu_smoke   # one page with every feature on it, on the CPU and the GPU
```

Add the tests of the crate you changed, such as `cargo test -p ruin-layout`. CI checks the rest on your pull request:
other systems, the web build, the C API, and the layout test pages. The whole suite takes longer and runs before each release.

A few things CI or a review will ask for:

- A fix comes with a test that fails without it, and a new feature with a tile in the smoke test's page.
- Ruin tells people about anything it doesn't support, with a fix where there's one. Nothing is ignored silently.
- The CPU and GPU renderers draw the same picture, so a change to one's math is a change to both.
- No new `unsafe` code outside the C API, and no Rust file over 1500 lines.
- Code that's temporary, or a shortcut you know of, says so: `// DEBT(until winit 0.31 is out): what the shortcut is`.
- A change that people using Ruin would notice adds a short note in [`changes/`](changes/README.md), which becomes its line in the
  [changelog](CHANGELOG.md). If it breaks code that uses Ruin, the note says what to do instead.

[AGENTS.md](AGENTS.md) has all the rules, for people and coding agents alike.

### Correcting a translation

The README's translations in [`docs/i18n`](docs/i18n) were made by a machine, so a native speaker's corrections are very welcome.
Edit the words of the page for your language and open a pull request: later updates keep what you wrote, for as long as
the English it translates stays the same.

## Commits and credit

Write a commit's subject as a sentence about what changed for someone using Ruin. Using AI tools is fine: you answer
for the change, so it goes under your name alone, with no lines crediting a tool.

Ruin is [MIT-0](LICENSE), and what you contribute is too.

## When it ships

Once it's merged, your change waits on main for the next release, which starts when the maintainer says so. It goes through
two more rounds of checks by itself, and out as a new version on GitHub and crates.io. [RELEASING.md](RELEASING.md) has the details.
