A window draws the page on the CPU where the only graphics driver is an OpenGL one without storage buffers in vertex
shaders, as Arm's are on phones without Vulkan. Making Ruin's shaders fails there, which would end the app as it opens.
It hasn't been tried on such a phone yet.
