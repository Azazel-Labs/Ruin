**Ruin draws with WebGL 2 in browsers without WebGPU.** The web build picks WebGPU, then WebGL 2, then the CPU, so more
phones, Macs and Linux computers draw with their graphics card. Build `ruin-web` a second time with its feature `webgl`,
as `ruin_webgl`, and put it beside the first: only browsers that need it download it, in place of the first. It's about
0.8 MB more for them, 6.0 MB compressed where the first is 5.2. On Windows, and where a browser draws WebGL in software,
the CPU still draws, as that's quicker there.

`ruin::gpu` draws on devices whose shaders read fewer than four storage buffers: ask for a device with
`ruin::gpu::wanted_limits(&adapter)`.

`Cargo.lock` gains `wgpu-core-deps-wasm`, a part of wgpu. Only a web build with the feature `webgl` compiles it.
