//! The records the shaders look up (clips, gradient stops, transforms, and the rest of each instance), in textures: for a
//! device whose shaders read no storage buffers, as WebGL 2's and OpenGL ES 3.0's don't. Everything else is drawn as ever:
//! the shader reads the same bytes from another place ([`in_textures`]).

use ruin_css::sort::Starts as _;
use std::ops::Range;

use crate::gpu::release::Retired;
use crate::gpu::texture_desc;
use crate::gpu::uploads::Uploads;
use crate::render::{Buffer, RenderCore};

/// The buffers that are textures there, in the order of their bindings.
pub(crate) const RECORDS: [Buffer; 4] = [Buffer::Clips, Buffer::Stops, Buffer::Xforms, Buffer::Colds];

/// The texels in a row, and a texel's bytes (records_in_textures.wgsl).
const WIDTH: u32 = 1024;
const TEXEL: usize = 16;
const ROW: usize = WIDTH as usize * TEXEL;

/// The bytes between two changes in a row that are sent again rather than sent apart: a copy takes longer to ask for than
/// this many bytes to send.
const GAP: usize = 1024;

/// The accessors that read the records, and the bindings they read, as paint_wgpu.wgsl and world_wgpu.wgsl write them,
/// and as they are for textures. With them what else WebGL 2 is without: a uniform block of any size but a multiple of 16
/// bytes (as [`crate::render::GLOBALS_SIZE`] is already), and `pack4x8unorm`.
const IN_PLACE: [(&str, &str); 10] = [
    ("return pack4x8unorm(", "return pack_color("),
    (
        "    tracks: u32,\n}",
        "    tracks: u32,\n    pad: u32,\n    pad2: vec2<u32>,\n}",
    ),
    ("var<storage, read> clips: array<Clip>;", "var clips: texture_2d<u32>;"),
    ("var<storage, read> stops: array<Stop>;", "var stops: texture_2d<u32>;"),
    (
        "var<storage, read> xforms: array<Xform>;",
        "var xforms: texture_2d<u32>;",
    ),
    ("var<storage, read> colds: array<Cold>;", "var colds: texture_2d<u32>;"),
    ("return clips[i];", "return clip_at(i);"),
    ("return stops[i];", "return stop_at(i);"),
    ("return xforms[i];", "return xform_at(i);"),
    ("return colds[i];", "return cold_at(i);"),
];

/// Whether the records are in textures on `device`: one made for fewer storage buffers than the shaders have
/// ([`crate::gpu::wanted_limits`]).
pub(crate) fn needed(device: &wgpu::Device) -> bool {
    (device.limits().max_storage_buffers_per_shader_stage as usize) < RECORDS.len()
}

/// The paint or the scene shader `wgsl`, reading its records from textures.
pub(crate) fn in_textures(wgsl: &str) -> String {
    let mut out = wgsl.to_owned();
    for (buffer, texture) in IN_PLACE {
        out = out.replacen(buffer, texture, 1);
    }
    out + include_str!("../render/records_in_textures.wgsl")
}

/// What binds the records of one of [`RECORDS`] at `binding`.
pub(crate) fn layout(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Uint,
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    }
}

/// The records' textures, by [`RECORDS`].
pub(crate) struct Records {
    kept: [Kept; 4],
}

struct Kept {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    /// What the texture holds, or will once what's staged is copied: a write of part of a texel takes the rest from here.
    bytes: Vec<u8>,
    /// What changed since it was last staged, in bytes.
    dirty: Vec<Range<usize>>,
}

impl Kept {
    fn new(device: &wgpu::Device, buffer: Buffer, capacity: u64) -> Kept {
        let rows = Kept::rows(device, capacity);
        let label = match buffer {
            Buffer::Clips => "ruin clips",
            Buffer::Stops => "ruin stops",
            Buffer::Xforms => "ruin transforms",
            _ => "ruin cold records",
        };
        let texture = device.create_texture(&texture_desc(
            label,
            (WIDTH, rows),
            wgpu::TextureFormat::Rgba32Uint,
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        ));
        Kept {
            view: texture.create_view(&wgpu::TextureViewDescriptor::default()),
            texture,
            bytes: vec![0; rows as usize * ROW],
            dirty: Vec::new(),
        }
    }

    /// The rows a texture for `capacity` bytes has on `device`. Past its biggest texture there's no room: what's there
    /// isn't drawn.
    fn rows(device: &wgpu::Device, capacity: u64) -> u32 {
        let rows = (capacity as usize).div_ceil(ROW).max(1) as u32;
        rows.min(device.limits().max_texture_dimension_2d)
    }
}

impl Records {
    /// The textures for `core`'s records, where they aren't in buffers ([`needed`]).
    pub(crate) fn where_needed(device: &wgpu::Device, core: &RenderCore) -> Option<Records> {
        needed(device).then(|| Records {
            kept: RECORDS.map(|b| Kept::new(device, b, core.capacity(b))),
        })
    }

    /// Makes the textures again whose buffers `core` made bigger or smaller, which it then writes whole. Returns whether
    /// any was, so that they must be bound again.
    pub(crate) fn fit(&mut self, device: &wgpu::Device, core: &RenderCore, retired: &mut Retired) -> bool {
        let mut grew = false;
        for (b, kept) in RECORDS.into_iter().zip(&mut self.kept) {
            let new = Kept::rows(device, core.capacity(b));
            if new != kept.texture.height() {
                let old = std::mem::replace(kept, Kept::new(device, b, core.capacity(b)));
                retired.texture(old.texture);
                grew = true;
            }
        }
        grew
    }

    /// Stages the core's writes of records.
    pub(crate) fn write(&mut self, core: &RenderCore, uploads: &mut Uploads) {
        for w in core.writes() {
            let Some(at) = RECORDS.iter().position(|b| *b == w.buffer) else {
                continue;
            };
            let kept = &mut self.kept[at];
            let start = (w.offset as usize).min(kept.bytes.len());
            let end = (start + w.data.len()).min(kept.bytes.len());
            kept.bytes[start..end].copy_from_slice(&w.data[..end - start]);
            if start < end {
                kept.dirty.push(start..end);
            }
        }
        for kept in &mut self.kept {
            for piece in pieces(&mut kept.dirty) {
                uploads.write_texels(
                    &kept.texture,
                    &kept.bytes[piece.bytes],
                    TEXEL as u32,
                    piece.at,
                    piece.size,
                );
            }
        }
    }

    /// The view of `buffer`'s texture.
    pub(crate) fn view(&self, buffer: Buffer) -> &wgpu::TextureView {
        let at = RECORDS.iter().position(|b| *b == buffer);
        &self.kept[at.expect("one of the records")].view
    }

    /// The textures, to count or destroy.
    pub(crate) fn textures(&self) -> impl Iterator<Item = &wgpu::Texture> {
        self.kept.iter().map(|k| &k.texture)
    }
}

/// A rectangle of texels to send: where it starts, how big it is, and its bytes, row after row.
#[derive(Debug, PartialEq)]
struct Piece {
    at: (u32, u32),
    size: (u32, u32),
    bytes: Range<usize>,
}

/// The rectangles that cover the bytes in `dirty`, which is empty after: part of a row, or whole rows.
fn pieces(dirty: &mut Vec<Range<usize>>) -> Vec<Piece> {
    let mut pieces: Vec<Piece> = Vec::new();
    dirty.order_by_start();
    let mut push = |r: Range<usize>| {
        let (first, last) = (r.start / ROW, (r.end - 1) / ROW);
        let bytes = match first == last {
            true => r.start / TEXEL * TEXEL..r.end.next_multiple_of(TEXEL),
            false => first * ROW..(last + 1) * ROW,
        };
        let rows = last - first + 1;
        pieces.push(Piece {
            at: ((bytes.start % ROW / TEXEL) as u32, first as u32),
            size: ((bytes.len() / rows / TEXEL) as u32, rows as u32),
            bytes,
        });
    };
    let mut run: Option<Range<usize>> = None;
    for r in dirty.drain(..) {
        match &mut run {
            Some(run) if r.start <= run.end + GAP => run.end = run.end.max(r.end),
            _ => {
                if let Some(done) = run.replace(r) {
                    push(done);
                }
            }
        }
    }
    if let Some(done) = run {
        push(done);
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_record_is_read_from_a_texture() {
        for wgsl in [crate::render::SHADER, crate::render::WORLD_SHADER] {
            for (buffer, _) in IN_PLACE {
                assert_eq!(wgsl.matches(buffer).count(), 1, "{buffer}");
            }
            let changed = in_textures(wgsl);
            assert!(!changed.contains("var<storage"));
        }
    }

    #[test]
    fn changes_are_sent_by_the_texel_or_the_row() {
        // The time alone, four bytes in the middle of a texel.
        let piece = |at, size, bytes| Piece { at, size, bytes };
        let one = |r: Range<usize>| pieces(&mut vec![r]);
        assert_eq!(one(24..28), [piece((1, 0), (1, 1), 16..32)]);
        // Near one another, whatever their order, they go together; far apart, by themselves.
        let far = 5 * ROW + 64;
        assert_eq!(
            pieces(&mut vec![far..far + 64, 128..192, 0..64]),
            [piece((0, 0), (12, 1), 0..192), piece((4, 5), (4, 1), far..far + 64)]
        );
        // Over more than a row: all of each.
        assert_eq!(one(ROW - 64..ROW + 64), [piece((0, 0), (WIDTH, 2), 0..2 * ROW)]);
        assert_eq!(pieces(&mut Vec::new()), []);
    }
}
