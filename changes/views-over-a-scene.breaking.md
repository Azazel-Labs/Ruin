Breaking: `SHADERS` in `ruin::render::shaders` has 8 shader sets, where it had 7: the new one is for 3D views over a game's own
scene. Code that writes its length out, as in `[ShaderSet; 7]`, needs the new one, or `SHADERS.len()`.

<!-- upgrade: none, a compiler finds it, in a renderer of someone's own -->
