A page's letters are drawn on several threads the first time it's shown, where there are enough of them, so a page full
of text shows sooner. They're the same letters, pixel for pixel. The threads are rayon's by default, as for layout; give a
renderer your engine's own with `RenderCore::set_jobs` or `gpu::Renderer::set_jobs`. In C, a page's letters are drawn on
the threads its document was given.
