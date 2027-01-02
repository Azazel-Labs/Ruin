//! A page's draw data, kept up to date by a `RenderCore` and sent to `URuinViewBase` a frame at a time.

use std::collections::{HashMap, HashSet};
use std::ops::Range;

use ruin::image::Format;
use ruin::render::{Buffer, PassItem, Passes3d, RenderCore, Shading};
use ruin::{Damage, DisplayList, Document, ListChange, ScaledList};

use crate::ViewBase;

/// The largest texture side the core may ask for: what Direct3D 12 and Vulkan hardware all take.
const MAX_TEXTURE: u32 = 8192;

/// A pass item's kind, as `FRuinFrame::Passes` holds it (`RuinItem` in RuinRenderer.h).
const ITEM_INSTANCES: u32 = 0;
const ITEM_LAYER: u32 = 1;
const ITEM_MASKED: u32 = 2;
const ITEM_HOST: u32 = 3;
const ITEM_EFFECT: u32 = 4;
const ITEM_BACKDROP: u32 = 5;
const ITEM_TEXTURED: u32 = 6;
/// Above an item's kind, the part of the shader that draws it ([`part_of`]).
const ITEM_PART: u32 = 8;
/// A pass header's flags: drawn at all, and drawn late (at a backdrop, not with its target).
const PASS_COMPOSITED: u32 = 1;
const PASS_LATE: u32 = 2;
/// A masked item whose mask drew nothing.
const NO_PASS: u32 = u32::MAX;

/// A render core and the display list it draws, in pixels, with the scale it was made at.
pub struct Surface {
    pub core: RenderCore,
    list: ScaledList,
    /// The page's 3D views, which the graphics card draws.
    views: Passes3d,
    /// The keys of the game's own textures that the page draws ([`crate::textures`]).
    pub game: HashSet<u64>,
    /// Bytes sent to the GPU, ever, and by the last frame.
    pub uploaded: u64,
    pub last_upload: u64,
}

impl Default for Surface {
    fn default() -> Self {
        Surface::new()
    }
}

impl Surface {
    pub fn new() -> Surface {
        let mut core = RenderCore::new(MAX_TEXTURE);
        // A panel in the world covers much of the view, and draws with only the part of the shader each run needs. A
        // page over the screen draws with all of it, its runs joined again.
        core.set_page_parts(true);
        core.set_plain_run(u64::MAX);
        Surface {
            core,
            list: ScaledList::new(),
            views: Passes3d::new(),
            game: HashSet::new(),
            uploaded: 0,
            last_upload: 0,
        }
    }

    /// The layers of the atlas of masks.
    pub fn atlas_layers(&self) -> u32 {
        self.core.atlas_layers()
    }

    /// Brings the core up to date with the document's frame, after the update that returned `damage`, for a
    /// target `size` pixels big at `scale` pixels per CSS pixel. It patches or splices what the damage says
    /// changed, and builds everything again only when it must (the first frame, a new scale, a rebuilt page).
    pub fn follow(&mut self, doc: &mut Document, damage: Damage, scale: f32, size: (u32, u32)) {
        if self.core.view() != Some((size, (0.0, 0.0))) {
            self.core.set_view(size, (0.0, 0.0));
        }
        if let Some((frame, engine)) = doc.current_with_engine() {
            // A core a budget change emptied is built again whole.
            if !self.core.is_prepared() {
                self.list.forget();
            }
            match self.list.update(&frame.display_list, &damage, scale) {
                ListChange::Time(t) => _ = self.core.set_time(t),
                ListChange::Patch(list, ranges) => {
                    self.core.patch(list, ranges, engine);
                }
                ListChange::Splice(list, edit) => {
                    self.core.splice(list, edit, engine);
                }
                ListChange::Full(list) => self.core.prepare(list, engine),
            }
            doc.note_render(self.core.last_update().note());
        }
        doc.give_back_damage(damage);
    }

    /// The display list drawn, in pixels.
    pub fn list(&self) -> Option<&DisplayList> {
        self.list.get().map(|(l, _)| l)
    }

    /// Sends the core's frame to `base` to draw into `slot`'s render target, `size` pixels big: what to grow,
    /// what changed, and the passes. Clears the core's writes.
    pub fn send(&mut self, base: &impl ViewBase, slot: i32, size: (u32, u32)) {
        let core = &self.core;
        let capacities: Vec<u32> = Buffer::ALL
            .iter()
            .map(|&b| core.capacity(b).min(u64::from(u32::MAX)) as u32)
            .collect();
        let targets: Vec<u32> = core.targets().iter().flat_map(|&(w, h)| [w, h]).collect();
        base.begin_frame(
            slot,
            size.0 as i32,
            size.1 as i32,
            &capacities,
            core.atlas_size() as i32,
            core.atlas_layers() as i32,
            core.image_atlas_size() as i32,
            &targets,
        );
        let mut bytes = 0u64;
        for w in core.atlas_writes() {
            let layer = w.layer as i32;
            base.write_texels(
                false,
                layer,
                w.x as i32,
                w.y as i32,
                w.width as i32,
                w.height as i32,
                w.pixels,
            );
            bytes += w.pixels.len() as u64;
        }
        for w in core.image_writes() {
            base.write_texels(
                true,
                0,
                w.x as i32,
                w.y as i32,
                w.width as i32,
                w.height as i32,
                w.pixels,
            );
            bytes += w.pixels.len() as u64;
        }
        base.drop_pictures(core.texture_drops());
        // The graphics card draws the 3D views' pictures, so none of those has pixels to send.
        bytes += send_views(&mut self.views, core, &self.game, base);
        for w in core.texture_writes() {
            if self.views.passes().iter().any(|view| view.texture == w.id) {
                continue;
            }
            let key = w.key.filter(|key| self.game.contains(key));
            let pixels = if key.is_none() { w.bytes() } else { Default::default() };
            // A texture of blocks has whole ones.
            let whole = |side: u32| {
                if w.format.is_some() {
                    side.next_multiple_of(4)
                } else {
                    side
                }
            };
            base.write_picture(
                w.id,
                whole(w.width) as i32,
                whole(w.height) as i32,
                w.format.map_or(0, block_format),
                key.unwrap_or(0),
                &pixels,
            );
            bytes += pixels.len() as u64;
        }
        let writes: Vec<(usize, u64, &[u8])> = core
            .writes()
            .map(|w| (buffer_index(w.buffer), w.offset, w.data))
            .collect();
        for (buffer, offset, data) in merge_writes(&writes) {
            base.write_buffer(buffer as i32, offset as u32, &data);
            bytes += data.len() as u64;
        }
        base.set_passes(&encode_passes(core));
        base.submit_frame();
        self.core.clear_writes();
        self.views.clear();
        self.uploaded += bytes;
        self.last_upload = bytes;
    }
}

/// Sends `base` the 3D views that changed, all but those that are pictures of the game's, and what's new in their buffers:
/// how many bytes that is.
fn send_views(views: &mut Passes3d, core: &RenderCore, game: &HashSet<u64>, base: &impl ViewBase) -> u64 {
    let drawn = core
        .texture_writes()
        .filter(|w| w.key.is_none_or(|key| !game.contains(&key)));
    views.update(core, drawn);
    // Copies into one buffer may run in any order, as those of the page's own buffers may.
    let writes: Vec<(usize, u64, &[u8])> = views.writes().map(|w| (w.buffer as usize, w.offset, w.bytes)).collect();
    let made: HashMap<u32, (u64, bool)> = views.writes().map(|w| (w.buffer, (w.size, w.index))).collect();
    let mut bytes = 0;
    for (buffer, offset, data) in merge_writes(&writes) {
        let buffer = buffer as u32;
        let (size, index) = made[&buffer];
        base.write_view_buffer(buffer, size as u32, index, offset as u32, &data);
        bytes += data.len() as u64;
    }
    base.set_views(views.drops(), views.uniforms().as_flattened(), &encode_views(views));
    bytes
}

/// The views to draw, as `FRuinViewFrame::Passes` takes them: for each `picture, width, height, samples, draw count, count
/// of those that say where its solids end`, then ten numbers a draw, `pipeline, uniforms, vertices' buffer and byte, instances' buffer (or 0), byte and count, indices'
/// buffer, first and count`: all of the first, then the others.
pub fn encode_views(views: &Passes3d) -> Vec<u32> {
    let mut out = Vec::new();
    for view in views.passes() {
        let calls = &views.calls()[view.calls.clone()];
        let ends = views.far_calls(view);
        out.extend([view.texture, view.size.0, view.size.1, view.samples]);
        out.extend([calls.len() as u32, ends.len() as u32]);
        for c in calls.iter().chain(ends) {
            let (instances, from) = c.instances.unwrap_or_default();
            out.extend([
                c.pipeline as u32,
                c.uniforms,
                c.vertices.0,
                c.vertices.1 as u32,
                instances,
                from as u32,
                c.instance_count,
                c.indices,
                c.first_index,
                c.index_count,
            ]);
        }
    }
    out
}

/// A block format's number, as `URuinViewBase::WritePicture` takes it: BC1 to BC7 by theirs.
fn block_format(format: Format) -> i32 {
    match format {
        Format::Bc1 | Format::Bc1Opaque => 1,
        Format::Bc2 => 2,
        Format::Bc3 => 3,
        Format::Bc4 => 4,
        Format::Bc5 => 5,
        Format::Bc6h => 6,
        Format::Bc7 => 7,
    }
}

/// A buffer's number in the contract.
fn buffer_index(buffer: Buffer) -> usize {
    Buffer::ALL.iter().position(|&b| b == buffer).unwrap_or(0)
}

/// The writes `(buffer, offset, bytes)`, in order, as writes that don't overlap: the bytes of a later write win
/// where it covers an earlier one, as the core's order says they must. Writes that touch or overlap in a buffer
/// become one; the result is sorted by buffer, then offset. (Unreal's render graph may run copies to one buffer
/// in any order, so the frame it gets has no overlaps to order.)
pub fn merge_writes(writes: &[(usize, u64, &[u8])]) -> Vec<(usize, u64, Vec<u8>)> {
    let mut order: Vec<usize> = (0..writes.len()).collect();
    order.sort_by_key(|&i| (writes[i].0, writes[i].1));
    // Spans of touching or overlapping writes, by buffer: (buffer, range).
    let mut spans: Vec<(usize, Range<u64>)> = Vec::new();
    for &i in &order {
        let (b, at, data) = writes[i];
        if data.is_empty() {
            continue;
        }
        let end = at + data.len() as u64;
        match spans.last_mut() {
            Some((sb, r)) if *sb == b && at <= r.end => r.end = r.end.max(end),
            _ => spans.push((b, at..end)),
        }
    }
    let mut out: Vec<(usize, u64, Vec<u8>)> = spans
        .iter()
        .map(|(b, r)| (*b, r.start, vec![0; (r.end - r.start) as usize]))
        .collect();
    // Then every write, in its order, into its span: later ones over earlier ones.
    for &(b, at, data) in writes {
        if data.is_empty() {
            continue;
        }
        let span = spans.partition_point(|(sb, r)| (*sb, r.start) <= (b, at)) - 1;
        let (_, start, bytes) = &mut out[span];
        let from = (at - *start) as usize;
        bytes[from..from + data.len()].copy_from_slice(data);
    }
    out
}

/// The part of the paint shader that draws a run (`RUIN_PART` in RuinPaint.usf): 0 for all of it.
fn part_of(shading: Shading) -> u32 {
    match shading {
        Shading::Boxes => 1,
        Shading::Gradients => 2,
        Shading::Pictures => 3,
        Shading::Path => 4,
        Shading::Plain => 5,
        Shading::PlainGradients => 6,
        _ => 0,
    }
}

/// The core's passes, as `FRuinFrame::Passes` takes them: the count, then for each pass `flags (composited 1,
/// late 2), target, offset x, offset y, width, height, item count` and four numbers per item, `kind, a, b, c`.
/// Instances are cut into runs that one part of the shader draws, `kind >> 8` ([`part_of`]).
/// Then the backdrops the items name: their count, and eleven numbers each, `copies (0 or 1), x, y, width, height`
/// of the target to copy, `copy pass, x, y` where it goes, the late passes, `first, end`, and for a page in the scene the
/// transform its copy pass's pixels are found in the view through, or NO_PASS.
/// Finally the effect count and seven words each: instance first/end, globals byte offset, scissor x/y/width/height.
/// An effect item indexes this table, or NO_PASS when no shapes are visible.
/// Then canvas count and eighteen words each: node low/high, target width/height, float bits of origin(2),
/// rect(4), radii(4), then scissor x/y/width/height. A host item indexes this table or NO_PASS when not visible.
pub fn encode_passes(core: &RenderCore) -> Vec<u32> {
    let passes = core.passes();
    let mut out = vec![passes.len() as u32];
    let mut backdrops: Vec<[u32; 11]> = Vec::new();
    let mut effects: Vec<[u32; 7]> = Vec::new();
    let mut canvases: Vec<[u32; 18]> = Vec::new();
    let mut runs = Vec::new();
    for (i, p) in passes.iter().enumerate() {
        let (offset, size) = if i == 0 {
            ([0, 0], core.pass_frame(0).1)
        } else {
            (p.offset, p.size())
        };
        let mut items: Vec<(PassItem, u32)> = Vec::new();
        let in_world = i == 0 && core.in_world();
        let cut = |r, runs: &mut Vec<_>| match in_world {
            true => core.world_runs(r, runs),
            false => core.runs(r, runs),
        };
        for item in core.whole_draw_items(i) {
            match item {
                PassItem::Instances(r) => {
                    cut(r, &mut runs);
                    items.extend(runs.drain(..).map(|(r, s)| (PassItem::Instances(r), part_of(s))));
                }
                PassItem::Textured(id, r) => {
                    cut(r, &mut runs);
                    items.extend(runs.drain(..).map(|(r, s)| (PassItem::Textured(id, r), part_of(s))));
                }
                item => items.push((item, 0)),
            }
        }
        out.extend([
            if i == 0 || p.composited { PASS_COMPOSITED } else { 0 } | if p.late { PASS_LATE } else { 0 },
            if i == 0 { 0 } else { p.target as u32 },
            offset[0],
            offset[1],
            size.0,
            size.1,
            items.len() as u32,
        ]);
        for (item, part) in items {
            out.extend(match item {
                PassItem::Instances(r) => [ITEM_INSTANCES | part << ITEM_PART, r.start, r.end, 0],
                PassItem::Textured(id, r) => [ITEM_TEXTURED | part << ITEM_PART, r.start, r.end, id],
                // Only `RenderCore::draw_items` trims draws; these are whole.
                PassItem::Trimmed(..) => unreachable!("these items have no trimmed draws"),
                PassItem::Layer(pass, first) => [ITEM_LAYER, pass as u32, first, 0],
                PassItem::Masked(pass, mask, first) => {
                    [ITEM_MASKED, pass as u32, mask.map_or(NO_PASS, |m| m as u32), first]
                }
                PassItem::Host(index) => {
                    let entry = core.host_place(i, index).map_or(NO_PASS, |place| {
                        let bits = place.node.to_bits();
                        let mut data = [0; 18];
                        data[..4].copy_from_slice(&[
                            bits as u32,
                            (bits >> 32) as u32,
                            place.target_size.0,
                            place.target_size.1,
                        ]);
                        data[4..6].copy_from_slice(&[place.origin.0.to_bits(), place.origin.1.to_bits()]);
                        data[6..10].copy_from_slice(&place.rect.map(f32::to_bits));
                        data[10..14].copy_from_slice(&place.radii.map(f32::to_bits));
                        data[14..18].copy_from_slice(&place.scissor);
                        canvases.push(data);
                        canvases.len() as u32 - 1
                    });
                    [ITEM_HOST, entry, 0, 0]
                }
                PassItem::Effect(index) => {
                    let entry = core.effect_place(i, index).map_or(NO_PASS, |place| {
                        let [x, y, w, h] = place.scissor;
                        effects.push([
                            place.instances.start,
                            place.instances.end,
                            place.globals as u32,
                            x,
                            y,
                            w,
                            h,
                        ]);
                        effects.len() as u32 - 1
                    });
                    [ITEM_EFFECT, entry, 0, 0]
                }
                PassItem::Backdrop(index) => {
                    let late = core.backdrop_passes(index);
                    let copy_pass = late.start.checked_sub(1).map_or(NO_PASS, |c| c as u32);
                    let entry = match core.backdrop_copy(i, index) {
                        Some(c) => [
                            1,
                            c.src[0],
                            c.src[1],
                            c.src[2],
                            c.src[3],
                            c.pass as u32,
                            c.dst[0],
                            c.dst[1],
                        ],
                        None => [0, 0, 0, 0, 0, copy_pass, 0, 0],
                    };
                    let through = match i {
                        0 => core.backdrop_in_world(index).map_or(NO_PASS, |(_, xform)| xform),
                        _ => NO_PASS,
                    };
                    let [a, b, c, d, e, f, g, h] = entry;
                    let (first, end) = (late.start as u32, late.end as u32);
                    backdrops.push([a, b, c, d, e, f, g, h, first, end, through]);
                    [ITEM_BACKDROP, backdrops.len() as u32 - 1, 0, 0]
                }
            });
        }
    }
    out.push(backdrops.len() as u32);
    out.extend(backdrops.into_iter().flatten());
    out.push(effects.len() as u32);
    out.extend(effects.into_iter().flatten());
    out.push(canvases.len() as u32);
    out.extend(canvases.into_iter().flatten());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What writes leave in buffer `b`, `len` bytes of it, applied one after another.
    fn apply(writes: &[(usize, u64, Vec<u8>)], b: usize, len: usize) -> Vec<u8> {
        let mut buf = vec![0u8; len];
        for (wb, at, data) in writes {
            if *wb == b {
                buf[*at as usize..*at as usize + data.len()].copy_from_slice(data);
            }
        }
        buf
    }

    #[test]
    fn merged_writes_leave_what_the_writes_in_order_leave() {
        let a = [1u8; 16];
        let b = [2u8; 8];
        let c = [3u8; 4];
        let d = [4u8; 12];
        let e = [5u8; 4];
        let writes: Vec<(usize, u64, &[u8])> = vec![
            (6, 0, &a),  // root globals...
            (2, 64, &d), // another buffer, between them
            (6, 4, &b),  // ...covered in part by later globals
            (6, 16, &c), // touching the first
            (6, 40, &e), // apart
            (2, 60, &c), // overlapping the other buffer's write from before
            (6, 8, &c),  // inside the second, later
        ];
        let merged = merge_writes(&writes);
        let owned: Vec<(usize, u64, Vec<u8>)> = writes.iter().map(|&(b, o, d)| (b, o, d.to_vec())).collect();
        for buffer in [2, 6] {
            assert_eq!(apply(&merged, buffer, 96), apply(&owned, buffer, 96), "buffer {buffer}");
        }
        // No two merged writes overlap or touch in a buffer.
        for pair in merged.windows(2) {
            let (b0, at0, d0) = &pair[0];
            let (b1, at1, _) = &pair[1];
            assert!(b0 < b1 || (b0 == b1 && (at0 + d0.len() as u64) < *at1), "{pair:?}");
        }
        assert_eq!(merged.iter().filter(|w| w.0 == 6).count(), 2);
        assert_eq!(merged.iter().filter(|w| w.0 == 2).count(), 1);
    }

    #[test]
    fn a_core_s_real_writes_merge_to_the_same_bytes() {
        let mut doc = Document::from_html(
            "t.html",
            r#"<body style="margin:0"><div style="isolation:isolate;opacity:.5;background:red;width:40px;height:30px"></div>
            <p>Text</p></body>"#,
        );
        let damage = doc.update(ruin::Viewport {
            width: 120.0,
            height: 80.0,
            auto_height: false,
        });
        let mut surface = Surface::new();
        surface.follow(&mut doc, damage, 1.0, (120, 80));
        let core = &surface.core;
        let writes: Vec<(usize, u64, &[u8])> = core
            .writes()
            .map(|w| (buffer_index(w.buffer), w.offset, w.data))
            .collect();
        assert!(!writes.is_empty());
        let merged = merge_writes(&writes);
        let owned: Vec<(usize, u64, Vec<u8>)> = writes.iter().map(|&(b, o, d)| (b, o, d.to_vec())).collect();
        for (i, &b) in Buffer::ALL.iter().enumerate() {
            let len = core.capacity(b) as usize;
            assert_eq!(apply(&merged, i, len), apply(&owned, i, len), "buffer {i}");
        }
        let passes = encode_passes(core);
        assert!(passes[0] >= 2, "a layer pass for the opacity: {passes:?}");
        assert_eq!(&passes[1..7], &[1, 0, 0, 0, 120, 80]);
    }

    #[test]
    fn backdrops_are_encoded_with_their_copy_and_late_passes() {
        let mut doc = Document::from_html(
            "glass.html",
            r#"<html><body style="margin: 0; background: linear-gradient(#f00, #00f)">
            <div style="position: absolute; left: 20px; top: 10px; width: 60px; height: 40px;
                        backdrop-filter: blur(3px)"></div></body></html>"#,
        );
        let damage = doc.update(ruin::Viewport {
            width: 120.0,
            height: 80.0,
            auto_height: false,
        });
        let mut surface = Surface::new();
        surface.follow(&mut doc, damage, 1.0, (120, 80));
        let core = &surface.core;
        let encoded = encode_passes(core);
        // Walk the passes to the backdrop table.
        let mut at = 1;
        let mut late = Vec::new();
        let mut items = Vec::new();
        for i in 0..encoded[0] as usize {
            if encoded[at] & PASS_LATE != 0 {
                late.push(i as u32);
            }
            let count = encoded[at + 6] as usize;
            at += 7;
            items.extend(encoded[at..at + count * 4].chunks(4).map(|c| (i, c.to_vec())));
            at += count * 4;
        }
        let (pass, item) = items
            .iter()
            .find(|(_, c)| c[0] == ITEM_BACKDROP)
            .expect("a backdrop item");
        assert_eq!(encoded[at], 1, "one backdrop");
        let entry = &encoded[at + 1..at + 12];
        assert_eq!(at + 14, encoded.len());
        assert_eq!(encoded[at + 13], 0, "no canvases");
        assert_eq!(encoded[at + 12], 0, "no effects");
        assert_eq!(entry[10], NO_PASS, "it's no panel in a scene");
        assert_eq!(item[1], 0);
        let copy = core.backdrop_copy(*pass, 0).expect("it copies");
        assert_eq!(entry[0], 1);
        assert_eq!(&entry[1..5], &copy.src);
        assert_eq!(entry[5], copy.pass as u32);
        assert_eq!(&entry[6..8], &copy.dst);
        assert_eq!(entry[8]..entry[9], copy.passes.start as u32..copy.passes.end as u32);
        // The copy and the filter passes after it are late, and nothing else.
        assert_eq!(late, (copy.pass as u32..entry[9]).collect::<Vec<_>>());
    }
}
