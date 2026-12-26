- Breaking: the C ABI is 22. The mask atlas is a texture array: `RuinAtlasWrite` has a `layer`,
  `ruin_core_atlas_layers` says how many there are, and `RuinAtlasStats` has `layers` and `max_layers`. When only the
  number of layers grew, a host makes a bigger array and copies the old layers over (docs/engines.md).
- Breaking: in Rust, `AtlasWrite` has a `layer`, and `AtlasStats` has `layers` and `max_layers`. A renderer of your own
  writes each `AtlasWrite` to its layer. `ATLAS_BUDGET` is 64 MiB, and was 16.
