# An engine's side of 3D views

How an engine with a GPU renderer of its own draws Ruin's 3D views, knowing Ruin by its C API alone. [`src/gpu.rs`](src/gpu.rs)
is what an engine adds: buffers by id, eight pipelines, and a render pass a view. The steps are those of `ruin.h`'s "3D views
on the backend's GPU". [`src/main.rs`](src/main.rs) draws a village with ground to dig, frame after frame, and checks each
picture against the one the C API draws on the CPU.

```sh
cargo run --manifest-path examples/backend3d/Cargo.toml            # checks, and prints what each frame sent
cargo run --manifest-path examples/backend3d/Cargo.toml -- out-dir # writes the pictures there too
```

It uses wgpu, which any GPU will do for (Mesa's lavapipe too). Without one it says so and passes.
