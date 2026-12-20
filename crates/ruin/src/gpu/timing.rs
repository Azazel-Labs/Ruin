//! Frame times on the GPU: a timestamp at the start and end of each of a frame's render passes, resolved into a
//! buffer that's mapped when its frame is done, and read a frame or a few later, without waiting for the GPU.

use std::cell::RefCell;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering, fence};

use crate::gpu::Renderer;

/// The read-back buffers a renderer keeps: a frame is timed while one is free, so a GPU this many frames behind
/// leaves frames untimed rather than stalling them.
const SLOTS: usize = 4;
/// The most render passes a frame can time: the largest query set holds this many pairs of timestamps.
const MAX_PASSES: u32 = wgpu::QUERY_SET_MAX_QUERIES / 2;
/// The passes timed at first, grown to what a frame turns out to need.
const FIRST_PASSES: u32 = 8;
/// Bytes a pass's two timestamps take.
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
    /// The passes timed in the frame it holds, and which frame it was.
    passes: Vec<GpuPass>,
    frame: u64,
}

/// What a render pass a frame times draws: see [`GpuFrameTime`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuPass {
    /// Target `t` ([`ruin::render::RenderCore::targets`] index `t - 1`, or the frame's own target for 0): the
    /// passes drawn into it, up to a backdrop or a canvas that breaks it, or all of them.
    Target(usize),
    /// Pass `i` ([`ruin::render::RenderCore::passes`]) of a backdrop filter, drawn into its own texture; a
    /// backdrop's copy pass is cleared in one where the copy doesn't fill it.
    Backdrop(usize),
}

/// A frame's time on the GPU, pass by pass: see [`Renderer::gpu_frame_time`].
#[derive(Clone, Debug, PartialEq)]
pub struct GpuFrameTime {
    /// Which frame it was, counted over the frames timed.
    pub frame: u64,
    /// From the first pass's start to the last one's end, in milliseconds.
    pub ms: f64,
    /// Each render pass in the order they were recorded, and its time from start to end.
    pub passes: Vec<(GpuPass, f64)>,
}

/// Times a renderer's frames on the GPU (see [`Renderer::set_gpu_timing`]).
pub(crate) struct GpuTimer {
    queries: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    /// The passes `queries` has room for.
    capacity: u32,
    slots: Vec<Slot>,
    /// The slot the frame being drawn reads back into, if it's timed.
    current: Option<usize>,
    /// The render passes the frame being drawn has begun.
    passes: RefCell<Vec<GpuPass>>,
    frames: u64,
    /// Nanoseconds a timestamp tick.
    period: f64,
    /// The newest frame read back.
    last: Option<GpuFrameTime>,
}

impl GpuTimer {
    fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> GpuTimer {
        let (queries, resolve) = queries(device, FIRST_PASSES);
        GpuTimer {
            queries,
            resolve,
            capacity: FIRST_PASSES,
            slots: Vec::new(),
            current: None,
            passes: RefCell::new(Vec::new()),
            frames: 0,
            period: f64::from(queue.get_timestamp_period()),
            last: None,
        }
    }

    /// Starts a frame: it's timed if a read-back buffer is free.
    pub(crate) fn begin_frame(&mut self, device: &wgpu::Device) {
        self.collect();
        self.passes.borrow_mut().clear();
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
                    frame: 0,
                });
                Some(self.slots.len() - 1)
            }
            None => None,
        };
    }

    /// Where the next render pass of the frame, drawing `what`, writes its timestamps, if the frame is timed and
    /// has room.
    pub(crate) fn pass_writes(&self, what: GpuPass) -> Option<wgpu::RenderPassTimestampWrites<'_>> {
        self.current?;
        let mut passes = self.passes.borrow_mut();
        let n = passes.len() as u32;
        passes.push(what);
        (n < self.capacity).then(|| wgpu::RenderPassTimestampWrites {
            query_set: &self.queries,
            beginning_of_pass_write_index: Some(2 * n),
            end_of_pass_write_index: Some(2 * n + 1),
        })
    }

    /// Ends the frame: resolves its timestamps into its read-back buffer, mapped once the encoder's work is done.
    /// A frame with more passes than there was room for isn't timed, and the next have room for it.
    pub(crate) fn end_frame(&mut self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder) {
        let Some(i) = self.current.take() else { return };
        let n = self.passes.borrow().len() as u32;
        if n == 0 {
            return;
        }
        if n > self.capacity {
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
        slot.passes.clone_from(&self.passes.borrow());
        slot.frame = self.frames;
        self.frames += 1;
        let state = slot.state.clone();
        encoder.map_buffer_on_submit(&slot.buffer, wgpu::MapMode::Read, ..bytes, move |r| {
            state.store(if r.is_ok() { MAPPED } else { FAILED }, Ordering::Release);
        });
    }

    /// Reads the buffers whose frames are done, and frees them.
    pub(crate) fn collect(&mut self) {
        for slot in &mut self.slots {
            match slot.state.load(Ordering::Acquire) {
                MAPPED => {
                    let bytes = slot.passes.len() as u64 * PAIR;
                    if let Ok(view) = slot.buffer.slice(..bytes).get_mapped_range()
                        && self.last.as_ref().is_none_or(|l| l.frame < slot.frame)
                    {
                        let ms = |ticks: u64| ticks as f64 * self.period / 1e6;
                        let stamps = view.as_chunks::<16>().0.iter().map(|c| {
                            let (begin, end) = c.split_at(8);
                            let stamp = |b: &[u8]| u64::from_le_bytes(b.try_into().expect("8 bytes"));
                            ms(stamp(end).saturating_sub(stamp(begin)))
                        });
                        self.last = Some(GpuFrameTime {
                            frame: slot.frame,
                            ms: ms(span(&view)),
                            passes: slot.passes.iter().copied().zip(stamps).collect(),
                        });
                    }
                    slot.buffer.unmap();
                    slot.state.store(IDLE, Ordering::Release);
                }
                FAILED => slot.state.store(IDLE, Ordering::Release),
                // The encoder it was recorded into was dropped unsubmitted, and the mapping with it.
                WAITING if Arc::strong_count(&slot.state) == 1 => {
                    fence(Ordering::Acquire);
                    if slot.state.load(Ordering::Acquire) == WAITING {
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

/// The ticks from the first pass's start to the last one's end, of the pairs of timestamps in `bytes`.
fn span(bytes: &[u8]) -> u64 {
    let mut stamps = bytes.as_chunks::<8>().0.iter().map(|c| u64::from_le_bytes(*c));
    let (mut first, mut last) = (u64::MAX, 0);
    while let (Some(begin), Some(end)) = (stamps.next(), stamps.next()) {
        first = first.min(begin);
        last = last.max(end);
    }
    last.saturating_sub(first)
}

/// A query set with room for `passes` passes' timestamps, and the buffer it's resolved into.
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

impl Renderer {
    /// Times each frame [`Renderer::render`] draws on the GPU when `on`, if the device was made with
    /// [`wgpu::Features::TIMESTAMP_QUERY`]; returns whether it does. A frame's time runs from the start of its
    /// first render pass to the end of its last, filters' and backdrops' passes and the copies between them
    /// included; uploads recorded before the passes and passes a host records after Ruin's last are not. It's
    /// read back without waiting: see [`Renderer::gpu_time`]. Without the feature, frames are drawn as before
    /// and there's no time; a host can time from submitting to [`wgpu::Queue::on_submitted_work_done`] instead,
    /// which takes in the work queued before it.
    pub fn set_gpu_timing(&mut self, queue: &wgpu::Queue, on: bool) -> bool {
        let on = on && self.device.features().contains(wgpu::Features::TIMESTAMP_QUERY);
        match (on, &self.timer) {
            (true, None) => self.timer = Some(GpuTimer::new(&self.device, queue)),
            (false, _) => self.timer = None,
            (true, Some(_)) => {}
        }
        on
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
    /// its render passes' times: what a backdrop's blur takes, say. Passes run one after another on most GPUs,
    /// so their times add up to about the frame's.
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
        assert_eq!(super::span(&bytes), 300);
        assert_eq!(super::span(&[]), 0);
    }
}
