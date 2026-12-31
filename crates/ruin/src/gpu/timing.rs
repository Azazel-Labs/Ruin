//! Frame times on the GPU: a timestamp at the start and end of each of a frame's render passes (and, where the
//! device can write them between passes, of its copies and canvases), resolved into a buffer that's mapped when
//! its frame is done, and read a frame or a few later, without waiting for the GPU.

use crate::{Change, SetError};
use ruin_css::sort::Sort as _;
use std::cell::RefCell;
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering, fence};

use crate::paint::NodeId;

use crate::gpu::Renderer;
use crate::gpu::zones::{FrameZones, Zones};

/// The read-back buffers a renderer keeps: a frame is timed while one is free, so a GPU this many frames behind
/// leaves frames untimed rather than stalling them.
const SLOTS: usize = 4;
/// The most spans a frame can time: the largest query set holds this many pairs of timestamps.
const MAX_PASSES: u32 = wgpu::QUERY_SET_MAX_QUERIES / 2;
/// The spans timed at first, grown to what a frame turns out to need.
const FIRST_PASSES: u32 = 8;
/// Bytes a span's two timestamps take.
const PAIR: u64 = 2 * wgpu::QUERY_SIZE as u64;

/// A read-back buffer's state.
const IDLE: u8 = 0;
/// Recorded into an encoder, to be mapped once its work is done.
const WAITING: u8 = 1;
const MAPPED: u8 = 2;
const FAILED: u8 = 3;

struct Slot {
    buffer: wgpu::Buffer,
    /// Shared with the callback of the mapping it waits for.
    state: Arc<AtomicU8>,
    /// The spans timed in the frame it holds, their names, and which frame it was.
    passes: Vec<GpuPass>,
    names: Vec<String>,
    frame: u64,
    zones: FrameZones,
}

/// What a span of GPU work a frame times is: see [`GpuFrameTime`]. Each is a debug group of the same name in a
/// frame debugger (RenderDoc, PIX, Xcode), which shows the draws inside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum GpuPass {
    /// Target `t` ([`ruin::render::RenderCore::targets`] index `t - 1`, or the frame's own target for 0): the
    /// passes drawn into it, up to a backdrop or a canvas that breaks it, or all of them.
    Target(usize),
    /// Pass `i` ([`ruin::render::RenderCore::passes`]) of a backdrop filter, drawn into its own texture; a
    /// backdrop's copy pass is cleared in one where the copy doesn't fill it.
    Backdrop(usize),
    /// The copies of what changed since the last frame into the GPU's buffers and atlases, recorded before the
    /// passes. Timed only on devices with [`wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS`].
    Uploads,
    /// Backdrop `k`'s copy of what's under it. Timed only with encoder timestamps, as [`GpuPass::Uploads`].
    BackdropCopy(usize),
    /// What the host drew in a canvas, the element: its own passes, between Ruin's. Timed only with encoder
    /// timestamps, as [`GpuPass::Uploads`].
    Canvas(NodeId),
    /// The frame kept from render to render ([`Renderer::set_retained`]) copied into the target. Timed only with
    /// encoder timestamps, as [`GpuPass::Uploads`].
    KeptCopy,
    /// A 3D view drawn into its image. It's drawn when the page is prepared or patched, in work submitted apart
    /// from the frame's, so it's not part of the frame's [`GpuFrameTime::ms`].
    View3d,
}

/// A frame's time on the GPU, span by span: see [`Renderer::gpu_frame_time`].
#[derive(Clone, Debug, PartialEq)]
pub struct GpuFrameTime {
    /// Which frame it was, counted over the frames timed.
    pub frame: u64,
    /// From the first span's start to the last one's end, in milliseconds ([`GpuPass::View3d`] aside).
    pub ms: f64,
    /// Each span in the order they were recorded, and its time from start to end.
    pub passes: Vec<(GpuPass, f64)>,
    /// Each span's name, in the order of `passes`: what its debug group in a frame debugger is called
    /// ("target 2: layer, blur (512x256)").
    pub names: Vec<String>,
}

impl fmt::Display for GpuFrameTime {
    /// The frame's time, then one line a span: its time, its share of the frame and its name.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "GPU frame {}: {:.3} ms", self.frame, self.ms)?;
        for (i, &(_, ms)) in self.passes.iter().enumerate() {
            let share = if self.ms > 0.0 { ms / self.ms * 100.0 } else { 0.0 };
            let name = self.names.get(i).map_or("", String::as_str);
            write!(f, "\n  {ms:>8.3} ms {share:>5.1}%  {name}")?;
        }
        Ok(())
    }
}

/// Times a renderer's frames on the GPU (see [`Renderer::set_gpu_timing`]).
pub(crate) struct GpuTimer {
    queries: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    /// The spans `queries` has room for.
    capacity: u32,
    slots: Vec<Slot>,
    /// Whether a frame was begun and not ended yet, and the slot it reads back into, if it's timed.
    open: bool,
    current: Option<usize>,
    /// The spans the frame being drawn has begun, and their names.
    passes: RefCell<(Vec<GpuPass>, Vec<String>)>,
    frames: u64,
    /// Nanoseconds a timestamp tick.
    period: f64,
    /// Whether timestamps can be written between passes ([`wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS`]).
    inside_encoders: bool,
    /// The newest frame read back.
    last: Option<GpuFrameTime>,
    /// The spans as a profiler's zones (feature `tracy`).
    zones: Zones,
}

impl GpuTimer {
    fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> GpuTimer {
        let (queries, resolve) = queries(device, FIRST_PASSES);
        GpuTimer {
            queries,
            resolve,
            capacity: FIRST_PASSES,
            slots: Vec::new(),
            open: false,
            current: None,
            passes: RefCell::new((Vec::new(), Vec::new())),
            frames: 0,
            period: f64::from(queue.get_timestamp_period()),
            inside_encoders: device
                .features()
                .contains(wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS),
            last: None,
            zones: Zones::new(device, queue),
        }
    }

    /// Starts a frame, unless one is begun: it's timed if a read-back buffer is free. Work recorded before the
    /// frame is drawn (a 3D view, when the page is prepared) begins it too.
    pub(crate) fn begin_frame(&mut self, device: &wgpu::Device) {
        if self.open {
            return;
        }
        self.open = true;
        self.collect();
        let mut passes = self.passes.borrow_mut();
        passes.0.clear();
        passes.1.clear();
        let size = u64::from(self.capacity) * PAIR;
        self.current = match self.slots.iter().position(|s| s.state.load(Ordering::Acquire) == IDLE) {
            Some(i) => {
                if self.slots[i].buffer.size() < size {
                    self.slots[i].buffer = readback(device, size);
                }
                Some(i)
            }
            None if self.slots.len() < SLOTS => {
                self.slots.push(Slot {
                    buffer: readback(device, size),
                    state: Arc::new(AtomicU8::new(IDLE)),
                    passes: Vec::new(),
                    names: Vec::new(),
                    frame: 0,
                    zones: FrameZones::default(),
                });
                Some(self.slots.len() - 1)
            }
            None => None,
        };
    }

    /// The next span of the frame, `what` called `name`: the index of its pair of timestamps, if the frame is
    /// timed and has room.
    fn next(&self, what: GpuPass, name: &str) -> Option<u32> {
        self.current?;
        let mut passes = self.passes.borrow_mut();
        let n = passes.0.len() as u32;
        passes.0.push(what);
        passes.1.push(name.to_owned());
        self.zones.begin(what, name);
        (n < self.capacity).then_some(n)
    }

    /// Where the next render pass of the frame, drawing `what` (called `name`), writes its timestamps, if the
    /// frame is timed and has room.
    pub(crate) fn pass_writes(&self, what: GpuPass, name: &str) -> Option<wgpu::RenderPassTimestampWrites<'_>> {
        let n = self.next(what, name)?;
        Some(wgpu::RenderPassTimestampWrites {
            query_set: &self.queries,
            beginning_of_pass_write_index: Some(2 * n),
            end_of_pass_write_index: Some(2 * n + 1),
        })
    }

    /// Starts timing `what` (called `name`), work recorded into `encoder` between render passes, where the device
    /// can write timestamps there: returns what [`GpuTimer::end_span`] takes to end it.
    pub(crate) fn begin_span(&self, encoder: &mut wgpu::CommandEncoder, what: GpuPass, name: &str) -> Option<u32> {
        if !self.inside_encoders {
            return None;
        }
        let n = self.next(what, name)?;
        encoder.write_timestamp(&self.queries, 2 * n);
        Some(n)
    }

    /// Ends a span [`GpuTimer::begin_span`] began.
    pub(crate) fn end_span(&self, encoder: &mut wgpu::CommandEncoder, span: Option<u32>) {
        if let Some(n) = span {
            encoder.write_timestamp(&self.queries, 2 * n + 1);
            self.zones.end();
        }
    }

    /// Ends the frame: resolves its timestamps into its read-back buffer, mapped once the encoder's work is done.
    /// A frame with more spans than there was room for isn't timed, and the next have room for it.
    pub(crate) fn end_frame(&mut self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder) {
        self.open = false;
        let Some(i) = self.current.take() else { return };
        let zones = self.zones.finish();
        let passes = self.passes.borrow();
        let n = passes.0.len() as u32;
        if n == 0 {
            return;
        }
        if n > self.capacity {
            drop(passes);
            self.zones.upload(zones, &[]);
            if self.capacity < MAX_PASSES {
                self.capacity = n.next_power_of_two().min(MAX_PASSES);
                (self.queries, self.resolve) = queries(device, self.capacity);
            }
            return;
        }
        let bytes = u64::from(n) * PAIR;
        encoder.resolve_query_set(&self.queries, 0..2 * n, &self.resolve, 0);
        let slot = &mut self.slots[i];
        encoder.copy_buffer_to_buffer(&self.resolve, 0, &slot.buffer, 0, bytes);
        slot.state.store(WAITING, Ordering::Release);
        slot.passes.clone_from(&passes.0);
        slot.names.clone_from(&passes.1);
        slot.frame = self.frames;
        slot.zones = zones;
        self.frames += 1;
        let state = slot.state.clone();
        encoder.map_buffer_on_submit(&slot.buffer, wgpu::MapMode::Read, ..bytes, move |r| {
            state.store(if r.is_ok() { MAPPED } else { FAILED }, Ordering::Release);
        });
    }

    /// Reads the buffers whose frames are done, and frees them.
    pub(crate) fn collect(&mut self) {
        // Oldest first: a profiler takes times in order.
        let mut order: [usize; SLOTS] = std::array::from_fn(|i| i);
        order.order_by_key(|&i| self.slots.get(i).map_or(u64::MAX, |s| s.frame));
        for i in order {
            let Some(slot) = self.slots.get_mut(i) else { continue };
            match slot.state.load(Ordering::Acquire) {
                MAPPED => {
                    let bytes = slot.passes.len() as u64 * PAIR;
                    let pairs = match slot.buffer.slice(..bytes).get_mapped_range() {
                        Ok(view) => stamps(&view),
                        Err(_) => Vec::new(),
                    };
                    self.zones.upload(std::mem::take(&mut slot.zones), &pairs);
                    if pairs.iter().any(|&(begin, _)| begin != 0)
                        && self.last.as_ref().is_none_or(|l| l.frame < slot.frame)
                    {
                        let ms = |ticks: u64| ticks as f64 * self.period / 1e6;
                        let in_frame = pairs
                            .iter()
                            .zip(&slot.passes)
                            .filter(|(_, what)| **what != GpuPass::View3d)
                            .map(|(pair, _)| *pair);
                        self.last = Some(GpuFrameTime {
                            frame: slot.frame,
                            ms: ms(span(in_frame)),
                            passes: (slot.passes.iter().copied())
                                .zip(pairs.iter().map(|&(begin, end)| ms(end.saturating_sub(begin))))
                                .collect(),
                            names: slot.names.clone(),
                        });
                    }
                    slot.buffer.unmap();
                    slot.state.store(IDLE, Ordering::Release);
                }
                FAILED => {
                    self.zones.upload(std::mem::take(&mut slot.zones), &[]);
                    slot.state.store(IDLE, Ordering::Release);
                }
                // The encoder it was recorded into was dropped unsubmitted, and the mapping with it.
                WAITING if Arc::strong_count(&slot.state) == 1 => {
                    fence(Ordering::Acquire);
                    if slot.state.load(Ordering::Acquire) == WAITING {
                        self.zones.upload(std::mem::take(&mut slot.zones), &[]);
                        slot.state.store(IDLE, Ordering::Release);
                    }
                }
                _ => {}
            }
        }
    }

    /// The newest frame's time, in milliseconds.
    pub(crate) fn last_ms(&self) -> Option<f64> {
        self.last.as_ref().map(|l| l.ms)
    }
}

/// The pairs of timestamps in `bytes`: each span's start and end. A driver may leave one of a pair at 0 (Intel's does in
/// a device's first frames): that span's time isn't known, so both are 0.
fn stamps(bytes: &[u8]) -> Vec<(u64, u64)> {
    let stamp = |b: &[u8]| u64::from_le_bytes(b.try_into().expect("8 bytes"));
    (bytes.as_chunks::<16>().0.iter())
        .map(|c| (stamp(&c[..8]), stamp(&c[8..])))
        .map(|(begin, end)| if begin == 0 || end == 0 { (0, 0) } else { (begin, end) })
        .collect()
}

/// The ticks from the first span's start to the last one's end, of those whose time is known.
fn span(pairs: impl IntoIterator<Item = (u64, u64)>) -> u64 {
    let (mut first, mut last) = (u64::MAX, 0);
    for (begin, end) in pairs.into_iter().filter(|&(begin, _)| begin != 0) {
        first = first.min(begin);
        last = last.max(end);
    }
    last.saturating_sub(first)
}

/// A query set with room for `passes` spans' timestamps, and the buffer it's resolved into.
fn queries(device: &wgpu::Device, passes: u32) -> (wgpu::QuerySet, wgpu::Buffer) {
    let set = device.create_query_set(&wgpu::QuerySetDescriptor {
        label: Some("ruin gpu timing"),
        ty: wgpu::QueryType::Timestamp,
        count: 2 * passes,
    });
    let resolve = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("ruin gpu timing resolve"),
        size: u64::from(passes) * PAIR,
        usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    (set, resolve)
}

fn readback(device: &wgpu::Device, size: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("ruin gpu timing read-back"),
        size,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// The features a host asks for when it makes its device, of those `adapter` has, to time frames with
/// [`Renderer::set_gpu_timing`]: timestamps at render passes' starts and ends, and between passes where they can
/// be written there (which times uploads, copies and canvases too). Asking for them costs nothing until timing is
/// turned on.
pub fn timing_features(adapter: &wgpu::Adapter) -> wgpu::Features {
    adapter.features() & (wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS)
}

impl Renderer {
    /// Times each frame [`Renderer::render`] draws on the GPU when `on`, if the device was made with
    /// [`wgpu::Features::TIMESTAMP_QUERY`] (see [`timing_features`]); returns whether it does. A frame's time runs
    /// from the start of its first render pass to the end of its last, filters' and backdrops' passes and the
    /// copies between them included; with [`wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS`] too, it starts at
    /// the uploads recorded before the passes and times them, the copies and what the host draws in canvases as
    /// spans of their own. Passes a host records after Ruin's last are not timed. It's read back without
    /// waiting: see [`Renderer::gpu_time`]. Off, nothing is timed and no query is written. Without the feature,
    /// frames are drawn as before and there's no time; a host can time from submitting to
    /// [`wgpu::Queue::on_submitted_work_done`] instead, which takes in the work queued before it.
    ///
    /// Built with feature `tracy`, a frame's spans are GPU zones in Tracy too, named as they are here, so turn this
    /// on to see them. Turning it on then waits for the GPU a few times, to line its clock up with the CPU's.
    pub fn set_gpu_timing(&mut self, queue: &wgpu::Queue, on: bool) -> Change {
        if on && !self.device.features().contains(wgpu::Features::TIMESTAMP_QUERY) {
            self.timer = None;
            return Change::Failed(SetError::NotTaken);
        }
        let change = Change::when(self.timer.is_some() != on);
        if change.changed() {
            self.timer = on.then(|| GpuTimer::new(&self.device, queue));
        }
        change
    }

    /// What the GPU took to draw the newest frame read back so far, in milliseconds, with
    /// [`Renderer::set_gpu_timing`] on: a frame's time is ready once the GPU has done it and the device was
    /// polled (this polls it, without waiting), usually a frame or two after it was drawn. A frame drawn while the
    /// GPU is several frames behind isn't timed. The encoder a frame was drawn into has to be submitted for its
    /// time to come.
    pub fn gpu_time(&mut self) -> Option<f64> {
        let timer = self.timer.as_mut()?;
        let _ = self.device.poll(wgpu::PollType::Poll);
        timer.collect();
        timer.last_ms()
    }

    /// [`Renderer::gpu_time`] with which frame it was (to tell a new time from the last one again) and each of
    /// its spans' times and names: what a backdrop's blur takes, say. Passes run one after another on most GPUs,
    /// so their times add up to about the frame's. Its `Display` is a table, one line a span.
    pub fn gpu_frame_time(&mut self) -> Option<GpuFrameTime> {
        let timer = self.timer.as_mut()?;
        let _ = self.device.poll(wgpu::PollType::Poll);
        timer.collect();
        timer.last.clone()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_frame_spans_its_first_start_to_its_last_end() {
        let bytes: Vec<u8> = [100u64, 150, 160, 400, 120, 300]
            .iter()
            .flat_map(|t| t.to_le_bytes())
            .collect();
        let pairs = super::stamps(&bytes);
        assert_eq!(pairs, [(100, 150), (160, 400), (120, 300)]);
        assert_eq!(super::span(pairs), 300);
        assert_eq!(super::span([]), 0);
    }

    #[test]
    fn a_timestamp_the_driver_left_out_counts_for_nothing() {
        let bytes: Vec<u8> = [0u64, 150, 160, 400, 120, 0]
            .iter()
            .flat_map(|t| t.to_le_bytes())
            .collect();
        let pairs = super::stamps(&bytes);
        assert_eq!(pairs, [(0, 0), (160, 400), (0, 0)]);
        assert_eq!(super::span(pairs), 240);
    }
}
