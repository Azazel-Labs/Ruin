`ruin::gpu::Renderer::with_blend_in_background` makes a renderer that blends in linear light without waiting for its
shaders, as `Renderer::new_in_background` does for one that blends in sRGB.
