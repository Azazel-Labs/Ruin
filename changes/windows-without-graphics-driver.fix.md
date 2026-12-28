On a Windows PC without a graphics driver, `ruin playground`, `ruin render --gpu` and programs that use
`ruin::gpu::headless_device` or `headless_renderer` no longer crash. Direct3D offers WARP there, the CPU standing in
for a GPU, whose shader compiler can't take Ruin's shaders: the playground now draws on the CPU, and the two functions
return `None` unless `WGPU_ADAPTER_NAME` names it (`"basic render"`). A `ruin::gpu::Renderer` made on WARP says on
standard error to use the CPU renderer instead.
