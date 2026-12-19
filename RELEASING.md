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

## crates.io

Two crates are published together, at the one version: `ruin`, the one to depend on, and
`ruin-macros`, its procedural macros, which can't be part of it. ruin depends on ruin-macros by path and version.
The rest of the workspace (the C API, the web renderer, conformance) is `publish = false`. The Release
workflow's crates job publishes both beside the GitHub release, with `python scripts/publish.py` and the repository's
`CARGO_REGISTRY_TOKEN` secret; a version already on crates.io is skipped, so rerunning the workflow publishes only
what's missing. `python scripts/publish.py --dry-run` packs them and builds them as crates.io will, publishing
nothing.

A published crate holds only its own folder, and both compile files from outside theirs: ruin-macros compiles
ruin's markup and CSS readers so its macros read a sheet as ruin will, and the `ruin` command builds in the
playground's pages from `examples/`. The script packs each crate, adds copies of those files in a folder outside
the checkout, and publishes from there; the repository never holds the copies.
