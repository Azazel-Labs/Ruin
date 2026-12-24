# Ruin in 64 KB: a size experiment

Not part of Ruin and not meant to merge. It measures how big Ruin's code is, and what's left when a page is compiled
ahead of time. `run.sh` does all of it on Linux; `.github/workflows/size-64k.yml` runs it.

- `probes`: programs that use Ruin as it is.
- `bake`: runs on the build machine. Uses all of Ruin to parse `page.html` and compute its styles, and writes them,
  and the outlines of the letters it may show, as tables. Also draws the page with Ruin, to compare with.
- `tiny`: runs on the device, with no standard library. Ruin's own block and flexbox layout (copied from
  `crates/ruin/src/flow` by `run.sh`), a small painter, and the tables.
- `shim`: the few parts of `std` the layout code uses.
