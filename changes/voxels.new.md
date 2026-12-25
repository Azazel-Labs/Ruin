**Voxel terrain that can be dug.** A 3D view can draw ground made of voxels (`Voxels`, drawn with `d.voxels`), its surface found by marching cubes: hills, caves and overhangs, smooth and lit. `dig`, `build` and `smooth` change it, and only the part that changed is made again and sent to the GPU, so it can be dug as the pointer moves. `Voxels::hit` finds where a ray meets it. The new [Voxels sample](https://azazel-labs.github.io/Ruin/#voxels.html) is an island to dig up.

- `Document::ray3d` gives the ray under a point of a 3D view: what a click is on where there's no shape to pick.
- `Mesh::matte` lights a mesh with no highlight, for earth, cloth and plaster.

<!-- allow: web crate -->
