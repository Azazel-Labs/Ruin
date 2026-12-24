# Releasing Ruin

The `[workspace.package]` version in Cargo.toml is the one source of truth, and every crate shares it. After CI
passes on a push to `main`, the
[Auto release workflow](https://github.com/Azazel-Labs/Ruin/actions/workflows/auto-release.yml) reads it: if no
`vX.Y.Z` tag has that version yet, it tags the commit and releases it; otherwise it does nothing. So to release,
raise the version and push:

```sh
scripts/bump.sh minor          # or patch, major, or an exact version such as 1.0.0-rc.1
# add the "## 0.2.0 — …" section to CHANGELOG.md
git commit -am "Release 0.2.0"
git push
```

`scripts/bump.sh` sets the version in Cargo.toml, moves the version on the crates' path dependencies with it, and
updates Cargo.lock. Leave the version alone to let changes collect; they go out with the next version pushed.
Nothing is committed back to `main`, and if CI fails nothing is tagged: the next push that passes releases the
version then. A version behind the newest tag fails the workflow rather than releasing.

## What a release has

The [Release workflow](https://github.com/Azazel-Labs/Ruin/actions/workflows/release.yml) checks that the tag's
version matches Cargo.toml and has a CHANGELOG.md section, then publishes the GitHub release with that section as
the notes. No built copies are attached: Ruin is used from source. To retry, use **Actions → Release → Run
workflow** with the existing tag; a version already released isn't touched, so a fix needs a new version.

CHANGELOG.md holds the versions since 0.200. When it grows long, move a hundred versions to a file like
[docs/changelog-0.1-0.199.md](docs/changelog-0.1-0.199.md), whose links are relative to `docs/`, and add it to the end
of CHANGELOG.md.

## Releasing every night

For now, while Ruin changes this much, the work that's ready goes out once a night, to GitHub and crates.io alike:

- **One bundle a night.** The day's finished work is gathered on a branch, its version raised with
  `scripts/bump.sh minor` (or `patch` for fixes alone) and its CHANGELOG section written. A night with nothing new
  releases nothing.
- **The whole suite first.** Push the bundle as a branch and run CI and the Nightly on it (**Actions → Nightly → Run
  workflow**). When both pass, push that same commit to main: Auto release tags it, and since the Nightly passed on
  that commit, the Release workflow publishes it to crates.io as well as GitHub. A release pushed without one is
  GitHub's only until a Nightly passes on its commit: the scheduled one does it then.
- **A Mac GitHub didn't have isn't a failure.** When every job that didn't pass was dropped by GitHub (no runner free, or
  one that hung), the Nightly retry workflow runs those jobs again, once. A test that failed is left for someone to look at.
- Mark each breaking change in its version's section as `- Breaking: ...` when it lands. `python
  scripts/upgrading.py` gathers them since the newest version on crates.io, for a release that wants an
  `### Upgrading from X.Y` part.
- **CI checks that.** Its `breaking` job (`scripts/breaking.py`) compares the crates' public API with the newest version
  on crates.io, and fails a release that breaks something its `- Breaking:` lines don't name in backticks, or a patch
  that breaks anything. It sees what the compiler would: a change in what something does is yours to mention.

A fix an older release needs can still go out from a branch of its own, `stable/X.Y`, cut at the release's tag:

```sh
git push origin vX.Y.0:refs/heads/stable/X.Y   # once
git switch stable/X.Y && git cherry-pick <fix>
scripts/bump.sh patch                          # X.Y.1, then X.Y.2...
# add the "## X.Y.1" section to CHANGELOG.md: the fixes, and nothing that changes the API
git commit -am "Release X.Y.1" && git push
```

CI and Auto release run on `stable/*` branches as on main, and a branch's releases go to crates.io too.

## crates.io

Six crates are published together, at the one version: `ruin`, the one to depend on; `ruin-css`, its markup and CSS
readers, `ruin-layout`, its layout, text and effects, and `ruin-paint`, its display lists, CPU renderer and images, crates of their own so that ruin compiles in parts; `ruin-macros`, its procedural macros, which can't be
part of it; and `ruin-precompiled`, its shaders compiled ahead for Direct3D 12, which keeps their one `unsafe` call out of
the rest. They depend on each other by path and version, and are published in the order `scripts/publish.py` lists.
The rest of the workspace (the C API, the web renderer, conformance) is `publish = false`. The Release workflow's crates
job publishes them, with `python scripts/publish.py` and the repository's `CARGO_REGISTRY_TOKEN` secret, for a release
whose commit the Nightly passed on and a `stable/X.Y` branch's (above), and the scheduled Nightly publishes a release
tagged at the commit it passed on, if its release didn't; a version already on crates.io is skipped, so rerunning the
workflow publishes only what's missing. `python scripts/publish.py --dry-run` packs them and builds them as crates.io
will, publishing nothing.

Each crate has a readme, its page on crates.io: ruin's is the repository's README, whose relative links and pictures
the script points at the repository at the release's tag, and the others' say to depend on ruin. A crate without one
stops the script, and so the Nightly's `package` job.

The crates leave out what a build from crates.io doesn't use: their tests (each crate's `exclude`), and the visual
novel's 4 MB of pictures, which the script empties from the `ruin` command's `PICTURES` (that command says where to find
them). Each crate has a size limit, `LIMIT` in the script, which the dry run checks.

A published crate holds only its own folder, and some compile files from outside theirs: ruin-macros compiles
ruin's reader of a scene's styles so its macros read one as ruin will, ruin-precompiled's build script compiles
ruin's shaders, and the `ruin` command builds in the
playground's pages from `examples/`. The script packs each crate, adds copies of those files in a folder outside
the checkout, and publishes from there; the repository never holds the copies.
