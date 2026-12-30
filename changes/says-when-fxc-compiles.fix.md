On Direct3D 12, `ruin::gpu::Renderer::new` and `with_blend` say so before they wait for FXC, the old shader compiler
Windows has, which can take minutes: the message names the feature `precompiled` and `Renderer::new_in_background`,
which avoid the wait.
