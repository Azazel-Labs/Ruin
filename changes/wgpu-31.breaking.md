Breaking: `ruin::gpu` takes wgpu 31's devices. An app whose engine still makes them with wgpu 30, as Bevy 0.20 does,
turns on `wgpu-30` in place of `wgpu`. The features `precompiled` and `precompiled-linear` no longer turn on `wgpu`:
name it, or `window` or `wgpu-30`, beside them.
