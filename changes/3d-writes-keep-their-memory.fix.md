A 3D view that changes each frame, as one with a handle being dragged does, sends its shapes to the GPU through memory that Ruin
keeps, rather than new memory for each write, which now and then held a frame up.
