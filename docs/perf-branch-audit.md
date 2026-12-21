# Performance branch audit

## Experiments not adopted: 2026-12-21

- Drawing an element's background gradient layers as one instance, each layer blended over the one below in the shader: in the page shader it slowed character 1.46x, music 1.26x and hud 1.13x (hud merged nothing, so the page shader's extra code alone cost that); in the whole shader only, character 1.85x and achievements 1.19x (local interleaved A/B, a loaded machine). The upper bound (dropping the body's glow layers outright) was 0.78x on character. Merging only has a chance with a small pipeline of its own; the prototype is kept outside the repository.

## Release integration: 2026-12-12

The remaining native-list worktree was clean and its tip `59bb7c65` is an ancestor of main. The validated
pre-rebase backup `7c18c437` has an identical tree; the earlier backup is its ancestor. Those worktree and
backup branches have been removed. The original main backup was also an ancestor of main.

The last three performance experiments were reviewed against the current renderer:

| Branch | Final decision | Evidence |
| --- | --- | --- |
| `perf/fitglyphs` | Integrated as `9bc4cbd4` | First-build glyph/run/node reservations return unused room, while later rebuilds retain capacity. The regression checks a clipped long list's retained glyph capacity and compares scrolling/resizing with fresh frames. No timing improvement is claimed. |
| `perf/decor-memo` | Archived, not adopted | The old key covers only style/box geometry. Current `box_decor` also reads node-specific backdrop state and child seam underlays, and returns radius/seam metadata. Copying its old command memo would not preserve that contract. A future cache needs explicit dependency tracking and cloud evidence. |
| `perf/stage-room` | Archived, not adopted | Rounding every large staging allocation up to another 256KiB chunk increases retained GPU staging memory. It may help gradually growing uploads, but no cloud result establishes the tradeoff; current large atlas uploads already bypass retained staging. |

Before cleanup, all refs and their complete history were saved and verified in
`../_workspace/ruin-c-api-review/release-integration-20261212/ruin-before.bundle`.
The unadopted experiment commits remain recoverable from that bundle; no active branch is needed to preserve them.

## Original audit: 2026-12-11

Audited all 27 local `perf/*` branches (no `pref/*` branches), plus the roadmap and three file-split
worktrees. Removed 24 obsolete perf branches and four integrated task branches/worktrees. Main is the only
remaining worktree. No remote branches were deleted.

Three experiments remained at that audit: `perf/decor-memo`, `perf/fitglyphs` and `perf/stage-room`.
Their final decisions are recorded above; any timing comparison belongs on CI.

The decisions below use commit ancestry, patch equivalence, and source comparisons. In particular, the old
leaf-cache prototype's affected files exactly match the integrated implementation; the other packing changes
differ only by the subsequent Rust representation annotation or lint cleanup. The plain-decoration fast path
was integrated with an additional border-image correctness fix.

| Branch | Previous tip | Decision | Evidence / remaining work |
|---|---|---|---|
| `perf/alloc-trace` | `554ba672` | Remove diagnostic | Allocation tracing explicitly marked never to be merged; no production feature. |
| `perf/answers` | `39c35c3e` | Remove superseded branch | Compact leaf answers are patch-equivalent to main; its glyph-buffer experiment is retained by the newer perf/fitglyphs variant. |
| `perf/decor-memo` | `5efd5ba2` | Keep | Unmerged decoration memo; needs revalidation with the expanded animation and seam commands. |
| `perf/fitglyphs` | `51ec0578` | Keep newer variant | Retargeted to 84cd139e from mem-fitglyphs3: trims only after the first build. Older variants trimmed on repeated builds; their history is archived. |
| `perf/hunt3` | `70d9f8b9` | Remove integrated | Every branch-only commit is patch-equivalent to main (git cherry). |
| `perf/hunt4` | `0680c1dd` | Remove integrated | Every branch-only commit is patch-equivalent to main (git cherry). |
| `perf/hunt5` | `6a639035` | Remove integrated | Every branch-only commit is patch-equivalent to main (git cherry). |
| `perf/leafcache` | `1160f5f7` | Remove integrated | Affected layout files at 1160f5f7 exactly match integrated 4862a52e. mem variant adds only temporary comparison CI. |
| `perf/mem-answers` | `3edbde41` | Remove superseded wrapper | Temporary memory-comparison workflow; useful glyph trimming retained at perf/fitglyphs, compact leaf answers already integrated. |
| `perf/mem-atom-niche` | `597cdca3` | Remove diagnostic | Underlying paint/packing changes integrated as d9c8784, c9208dae and 2b669b20, with border-image correctness or lint fixes; remaining atom/node changes are patch-equivalent. Wrapper is temporary CI. |
| `perf/mem-fitglyphs` | `017a763c` | Remove superseded wrapper | Temporary memory-comparison workflow; useful glyph trimming retained at perf/fitglyphs, compact leaf answers already integrated. |
| `perf/mem-fitglyphs2` | `51badbdc` | Remove superseded wrapper | Temporary memory-comparison workflow; useful glyph trimming retained at perf/fitglyphs, compact leaf answers already integrated. |
| `perf/mem-fitglyphs3` | `386a407c` | Remove superseded wrapper | Temporary memory-comparison workflow; useful glyph trimming retained at perf/fitglyphs, compact leaf answers already integrated. |
| `perf/mem-flow-key` | `99f26e1d` | Remove diagnostic | Underlying paint/packing changes integrated as d9c8784, c9208dae and 2b669b20, with border-image correctness or lint fixes; remaining atom/node changes are patch-equivalent. Wrapper is temporary CI. |
| `perf/mem-leaf-pack` | `7149d13f` | Remove diagnostic | Underlying paint/packing changes integrated as d9c8784, c9208dae and 2b669b20, with border-image correctness or lint fixes; remaining atom/node changes are patch-equivalent. Wrapper is temporary CI. |
| `perf/mem-leafcache` | `a7f185f7` | Remove integrated | Affected layout files at 1160f5f7 exactly match integrated 4862a52e. mem variant adds only temporary comparison CI. |
| `perf/mem-node-pack` | `c4c4d3a5` | Remove diagnostic | Underlying paint/packing changes integrated as d9c8784, c9208dae and 2b669b20, with border-image correctness or lint fixes; remaining atom/node changes are patch-equivalent. Wrapper is temporary CI. |
| `perf/prof-dwarf` | `3c54e811` | Remove diagnostic | Temporary DWARF profiling workflow; underlying production commits are patch-equivalent to main. |
| `perf/prof-hunt` | `5b5b003f` | Remove diagnostic | Temporary DWARF profiling workflow; underlying production commits are patch-equivalent to main. |
| `perf/prof-hunt2` | `e8c08953` | Remove diagnostic | Temporary DWARF profiling workflow; underlying production commits are patch-equivalent to main. |
| `perf/prof-share` | `cb36a955` | Remove diagnostic | Temporary DWARF profiling workflow; underlying production commits are patch-equivalent to main. |
| `perf/recolor` | `2422996a` | Remove integrated | Every branch-only commit is patch-equivalent to main (git cherry). |
| `perf/recycle-ref` | `aafc95ee` | Remove integrated | Every branch-only commit is patch-equivalent to main (git cherry). |
| `perf/share-set` | `7098879f` | Remove integrated | Every branch-only commit is patch-equivalent to main (git cherry). |
| `perf/spinners` | `d96c1285` | Remove integrated | Every branch-only commit is patch-equivalent to main (git cherry). |
| `perf/stage-direct` | `bb689e84` | Remove integrated | Every branch-only commit is patch-equivalent to main (git cherry). |
| `perf/stage-room` | `7bbc4913` | Keep | Unmerged native staging allocation growth. Current uploads.rs still requests the exact padded size; evaluate retention and CI timing before integration. |
| `roadmap-next` | `25d7c6ea` | Remove integrated | Tip 25d7c6ea is an ancestor of main; worktree was clean. |
| `worktree-agent-a56039a1be503361b` | `b3a975fe` | Remove integrated | Refactor commit is patch-equivalent to main; worktree was clean. |
| `worktree-agent-a56b4af17a279be92` | `087c1467` | Remove integrated | Refactor commit is patch-equivalent to main; worktree was clean. |
| `worktree-agent-a86aa543557f34afa` | `299a5a03` | Remove integrated | All 15 changed/untracked refactor files match f87e308 after newline normalization; archived before removing the dirty worktree. |

## Recovery

Before cleanup, all refs and their full history were saved to a verified Git bundle outside the repository:
`../_workspace/ruin-c-api-review/branch-cleanup-2026-12-11/before-cleanup.bundle`.
That folder also contains the branch inventory, cleanup results, worktree inventory, and a ZIP of the 15
already-integrated files in the dirty refactor worktree. A removed branch can be recovered without changing
main, for example:

```sh
git fetch ../_workspace/ruin-c-api-review/branch-cleanup-2026-12-11/before-cleanup.bundle refs/heads/perf/alloc-trace:refs/heads/recovered/alloc-trace
```
