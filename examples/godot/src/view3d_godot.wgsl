
// Godot's bindings for the shader of Ruin's 3D views (ruin::render::VIEW3D_SHADER, which comes before this file).
// RenderingDevice has no dynamic offsets, so the cameras and places a frame draws with are in one storage buffer, and each
// draw says which is its own in the immediate (push constant) data. build.rs has the shader read `placements[draw.placement]`
// where it says `cam`, and turns its clip space, y up, into RenderingDevice's.
//
// A flat shape's vertex has ten attributes, and RenderingDevice takes a buffer for each. Its Direct3D 12 driver has room
// for eight, and writes the rest over its own memory. So they're read from storage.

struct Draw {
    placement: u32,
    // The first of `flats` that the draw's indices count from.
    first: u32,
    pad0: u32,
    pad1: u32,
}

@group(0) @binding(0) var<storage, read> placements: array<Camera>;
@group(0) @binding(1) var<storage, read> flats: array<FlatIn>;

var<immediate> draw: Draw;

@vertex
fn vs_stored_flat(@builtin(vertex_index) i: u32) -> Flat {
    return flat(flats[draw.first + i], false);
}

@vertex
fn vs_stored_hidden(@builtin(vertex_index) i: u32) -> Flat {
    return flat(flats[draw.first + i], true);
}

// Where solids end, into depth alone.
@fragment
fn fs_far() {}
