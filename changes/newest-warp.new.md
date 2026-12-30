On a Windows PC without a graphics driver, the GPU renderer can draw on the newer WARP that Microsoft ships apart from
Windows, which doesn't crash on Ruin's shaders as the one in Windows does. Put `d3d10warp.dll` of the NuGet package
`Microsoft.Direct3D.WARP`, 1.0.23 or newer, in a folder `WARP` beside your program, or its full path in the environment
variable `RUIN_WARP`: `ruin::gpu::headless_device`, `ruin render --gpu` and the playground then use it. Ruin's CPU renderer
still draws on such a PC by itself, without any extra file.
