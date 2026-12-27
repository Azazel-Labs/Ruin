A window on a phone whose OpenGL driver has no storage buffers in vertex shaders, as Arm's Mali drivers don't, draws the
page on the CPU. The app closed as it opened there, where the phone has no Vulkan.
