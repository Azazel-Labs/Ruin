**One call keeps a page drawn on your own wgpu device.** `ruin::gpu::Renderer::update` updates the document, uploads
what changed and says whether there's a new frame to draw. `Damage` and a scaled display list no longer need following
by hand, and the guide's sample is the whole of it.
