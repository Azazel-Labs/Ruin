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

## The stable line

main releases often, on GitHub only: whoever builds from main or a tag gets each change the day it lands.
crates.io gets a stable line, for projects that want to upgrade on purpose:

- **Once a month, a minor release.** Early each month, main's next version is the stable one: raise it with
  `scripts/bump.sh minor`, and give its CHANGELOG section an `### Upgrading from X.Y` part, where X.Y is the
  stable minor before it. That part tells someone on the last stable release what to change, as steps: what was
  renamed, which enum gained a variant to match on, what to call instead. `python scripts/upgrading.py` drafts it
  from every `- Breaking:` line since the newest version on crates.io. A section with an Upgrading part is what
  makes a release go to crates.io; a minor sent there without one fails the Release workflow's check.
- **Between them, fixes only.** A fix the stable release needs goes on main first, then onto its branch,
  `stable/X.Y`, which starts at the release's tag the first time it needs one:

  ```sh
  git push origin vX.Y.0:refs/heads/stable/X.Y   # once
  git switch stable/X.Y && git cherry-pick <fix>
  scripts/bump.sh patch                          # X.Y.1, then X.Y.2...
  # add the "## X.Y.1" section to CHANGELOG.md: the fixes, and nothing that changes the API
  git commit -am "Release X.Y.1" && git push
  ```

  CI and Auto release run on `stable/*` branches as on main, and a branch's releases go to crates.io too.
  Nothing new goes on a stable branch: no features, no API changes, no new warnings.

Mark each breaking change in its version's section as `- Breaking: ...` when it lands, so the month's upgrade
notes can be gathered from them.

## crates.io

Five crates are published together, at the one version: `ruin`, the one to depend on; `ruin-css`, its markup and CSS
readers, `ruin-layout`, its layout, text and effects, and `ruin-paint`, its display lists, CPU renderer and images, crates of their own so that ruin compiles in parts; and `ruin-macros`, its procedural macros, which can't be
part of it. They depend on each other by path and version, and are published in the order `scripts/publish.py` lists.
The rest of the workspace (the C API, the web renderer, conformance) is `publish = false`. The Release
workflow's crates job publishes them, with `python scripts/publish.py` and the repository's `CARGO_REGISTRY_TOKEN`
secret, for the stable line's releases only (below); a version already on crates.io is skipped, so rerunning the
workflow publishes only what's missing. `python scripts/publish.py --dry-run` packs them and builds them as crates.io will, publishing
nothing.

A published crate holds only its own folder, and some compile files from outside theirs: ruin-macros compiles
ruin's reader of a scene's styles so its macros read one as ruin will, and the `ruin` command builds in the
playground's pages from `examples/`. The script packs each crate, adds copies of those files in a folder outside
the checkout, and publishes from there; the repository never holds the copies.
