A window comes back when its GPU is lost, as when the driver crashes or is updated, instead of freezing. It opens the GPU
again at once, or draws the page on the CPU until the GPU is back. An app with textures of its own makes them again on
the device `AppFrame::gpu` then gives. One with canvases does so when `Canvases::gpu_lost` is called, and returns true;
without that, the page stays on the CPU.
