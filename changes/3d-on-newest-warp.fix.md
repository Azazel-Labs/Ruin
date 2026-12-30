3D views now draw on WARP 1.0.21 to 1.0.23, Microsoft's software renderer, with Direct3D's older shader compiler (FXC),
wgpu's default. Direct3D dropped the device there, as those versions fail at a shader that returns early where depth is
tested.
