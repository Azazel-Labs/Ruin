A page keeps its text, icons and shapes however many it has: the GPU renderer's atlas grows a layer at a time, up to
64 MB, without moving what's drawn, and shrinks again after a big page. An ordinary page's atlas still takes 4 MB on
Direct3D 12 and Vulkan, and takes 8 MB on Macs, iPhones, in browsers and on OpenGL.
