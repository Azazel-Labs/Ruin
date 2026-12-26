
// Godot's bindings for the shader of Ruin's 3D views (ruin::render::VIEW3D_SHADER, which comes before this file).
// RenderingDevice has no dynamic offsets, so the cameras and places a frame draws with are in one storage buffer, and each
// draw says which is its own in the immediate (push constant) data. build.rs has the shader read `placements[draw.placement]`
// where it says `cam`, and turns its clip space, y up, into RenderingDevice's.

struct Draw {
    placement: u32,
    pad0: u32,
    pad1: u32,
    pad2: u32,
}

@group(0) @binding(0) var<storage, read> placements: array<Camera>;

var<immediate> draw: Draw;
