An app opens in Apple's simulators with wgpu 31, where it closed as it started. Ruin draws on the CPU there until wgpu's
own fix is released, so `Renderer::Gpu` finds no GPU in a simulator. iPhones and iPads draw on their GPUs as before.
