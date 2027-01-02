- Breaking: `MediaScreen`, which is `Screen` in ruin-css, gains `high_dynamic_range`. Code that writes out every field adds `..MediaScreen::default()`.
- Breaking: the window's `Options` gains `hdr`. Code that writes out every field adds `..Options::default()`.
- Breaking: a color of `color()` that's brighter than white, such as `color(srgb 2 1 0)`, has channels past 1 in its `Color`, where it was gamut mapped to white. Ordinary renderers clip each channel, as browsers do; code of yours that reads a `Color` does the same with `.min(1.0)`.
- Breaking: `TextureWrite` gains `light`, whether a picture's texture is of half floats, which it is only in a core that keeps light. A pattern that names every field takes `..`.
- Breaking: `Format` gains `Bc6h`. A match on it needs one arm more: a backend that reads blocks makes a texture of BC6H's unsigned half floats (`RUIN_TEXEL_BC6H` from C, for a core that `ruin_core_set_reads_blocks` says reads blocks).
- Breaking: `RUIN_ABI_VERSION` is 28: a core that reads blocks can hand over a picture of a new kind of texel, `RUIN_TEXEL_BC6H`. Build against the new `ruin.h`.

<!-- upgrade: none, a compiler finds it -->
