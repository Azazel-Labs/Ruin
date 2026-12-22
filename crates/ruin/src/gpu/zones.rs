//! A timed frame's spans as GPU zones in Tracy, beside the CPU's (feature `tracy-lan`, which `tracy` turns on): each
//! by the name its debug group has, inside one for the frame. A zone is begun and ended as its work is recorded, and
//! given its times when they're read back. Without the feature, [`Zones`] and [`FrameZones`] hold nothing and do
//! nothing.

#[cfg(feature = "tracy-lan")]
pub(crate) use on::{FrameZones, Zones};

#[cfg(not(feature = "tracy-lan"))]
pub(crate) use off::{FrameZones, Zones};

#[cfg(not(feature = "tracy-lan"))]
mod off {
    use crate::gpu::GpuPass;

    pub(crate) struct Zones;

    #[derive(Default)]
    pub(crate) struct FrameZones {}

    impl Zones {
        pub(crate) fn new(_: &wgpu::Device, _: &wgpu::Queue) -> Zones {
            Zones
        }

        #[inline(always)]
        pub(crate) fn begin(&self, _: GpuPass, _: &str) {}

        #[inline(always)]
        pub(crate) fn end(&self) {}

        #[inline(always)]
        pub(crate) fn finish(&self) -> FrameZones {
            FrameZones {}
        }

        #[inline(always)]
        pub(crate) fn upload(&self, _: FrameZones, _: &[(u64, u64)]) {}
    }
}

#[cfg(feature = "tracy-lan")]
mod on {
    use std::cell::{Cell, RefCell};
    use std::time::Instant;

    use tracy_client::{Client, GpuContext, GpuContextType, GpuSpan};

    use crate::gpu::GpuPass;

    /// The times a new context's clock is read, for the read that took the least time.
    const READS: usize = 8;

    /// A renderer's timeline in Tracy, and the zones of the frame it's recording.
    pub(crate) struct Zones {
        /// `None` when Tracy has no room for another (255 in a process) or the GPU's clock couldn't be read.
        context: Option<GpuContext>,
        frame: RefCell<FrameZones>,
        /// The last time given to Tracy, in ticks: its zones' times never go back.
        last: Cell<u64>,
    }

    /// The zones of a frame recorded, waiting for their times.
    #[derive(Default)]
    pub(crate) struct FrameZones {
        /// The whole frame's, and how many spans were recorded before it (3D views' solids).
        whole: Option<(usize, GpuSpan)>,
        spans: Vec<GpuSpan>,
    }

    impl Zones {
        pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Zones {
            profiling::scope!("ruin read GPU clock");
            let period = queue.get_timestamp_period();
            let now = clock(device, queue, period);
            let context = now.and_then(|now| {
                let kind = match device.adapter_info().backend {
                    wgpu::Backend::Vulkan => GpuContextType::Vulkan,
                    wgpu::Backend::Dx12 => GpuContextType::Direct3D12,
                    wgpu::Backend::Gl => GpuContextType::OpenGL,
                    _ => GpuContextType::Invalid,
                };
                Client::start()
                    .new_gpu_context(Some("ruin"), kind, now as i64, period)
                    .ok()
            });
            Zones {
                context,
                frame: RefCell::default(),
                last: Cell::new(now.unwrap_or(0)),
            }
        }

        /// Begins the frame's next zone, `what` called `name`, ending the last.
        pub(crate) fn begin(&self, what: GpuPass, name: &str) {
            let Some(context) = &self.context else { return };
            self.end();
            let zone = |name: &str, kind| context.span_alloc(name, kind, file!(), line!()).ok();
            let mut frame = self.frame.borrow_mut();
            let kind = match what {
                GpuPass::Target(0) => "frame target",
                GpuPass::Target(_) => "layer target",
                GpuPass::Backdrop(_) => "backdrop",
                GpuPass::Uploads => "uploads",
                GpuPass::BackdropCopy(_) => "backdrop copy",
                GpuPass::Canvas(_) => "canvas",
                GpuPass::KeptCopy => "kept copy",
                GpuPass::Solids => "3D solids",
            };
            if what != GpuPass::Solids && frame.whole.is_none() {
                frame.whole = zone("ruin frame", "frame").map(|z| (frame.spans.len(), z));
            }
            // Tracy out of queries (tens of thousands waiting): the frame's zones and spans no longer match, and
            // `upload` gives those there are no time.
            frame.spans.extend(zone(name, kind));
        }

        /// Ends the zone begun last, if it hasn't ended.
        pub(crate) fn end(&self) {
            if let Some(zone) = self.frame.borrow_mut().spans.last_mut() {
                zone.end_zone();
            }
        }

        /// Ends the frame, whose zones wait for [`Zones::upload`].
        pub(crate) fn finish(&self) -> FrameZones {
            self.end();
            let mut frame = self.frame.take();
            if let Some((_, whole)) = &mut frame.whole {
                whole.end_zone();
            }
            frame
        }

        /// Gives a frame's zones their starts and ends, in ticks. Tracy waits for every zone's, so those of a frame
        /// that has none (it was never submitted, or had more spans than there was room to time) take no time.
        pub(crate) fn upload(&self, frame: FrameZones, times: &[(u64, u64)]) {
            let FrameZones { mut whole, spans } = frame;
            let timed = times.len() == spans.len();
            for (i, zone) in spans.iter().enumerate() {
                let (begin, end) = match timed {
                    true => times[i],
                    false => (0, 0),
                };
                let begin = begin.max(self.last.get());
                let end = end.max(begin);
                if let Some((first, whole)) = &whole
                    && *first == i
                {
                    whole.upload_timestamp_start(begin as i64);
                }
                zone.upload_timestamp_start(begin as i64);
                zone.upload_timestamp_end(end as i64);
                self.last.set(end);
            }
            if let Some((first, whole)) = whole.take() {
                let last = self.last.get() as i64;
                if first >= spans.len() {
                    whole.upload_timestamp_start(last);
                }
                whole.upload_timestamp_end(last);
            }
        }
    }

    /// The GPU's clock now, in ticks of `period` nanoseconds: read a few times, waiting for each, and taken from
    /// the quickest read, as if the GPU wrote it halfway through.
    fn clock(device: &wgpu::Device, queue: &wgpu::Queue, period: f32) -> Option<u64> {
        let queries = device.create_query_set(&wgpu::QuerySetDescriptor {
            label: Some("ruin GPU clock"),
            ty: wgpu::QueryType::Timestamp,
            count: 2,
        });
        let buffer = |label, usage| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: 2 * u64::from(wgpu::QUERY_SIZE),
                usage,
                mapped_at_creation: false,
            })
        };
        let resolve = buffer(
            "ruin GPU clock resolve",
            wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
        );
        let read = buffer(
            "ruin GPU clock read-back",
            wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        );
        let mut best: Option<(std::time::Duration, Instant, u64)> = None;
        for _ in 0..READS {
            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("ruin GPU clock"),
            });
            drop(encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("ruin GPU clock"),
                timestamp_writes: Some(wgpu::ComputePassTimestampWrites {
                    query_set: &queries,
                    beginning_of_pass_write_index: Some(0),
                    end_of_pass_write_index: Some(1),
                }),
            }));
            encoder.resolve_query_set(&queries, 0..2, &resolve, 0);
            encoder.copy_buffer_to_buffer(&resolve, 0, &read, 0, read.size());
            let commands = encoder.finish();
            let start = Instant::now();
            queue.submit([commands]);
            read.slice(..).map_async(wgpu::MapMode::Read, |_| {});
            device.poll(wgpu::PollType::wait_indefinitely()).ok()?;
            let took = start.elapsed();
            let ticks = {
                let view = read.slice(..).get_mapped_range().ok()?;
                u64::from_le_bytes(view[8..16].try_into().ok()?)
            };
            read.unmap();
            if ticks > 0 && best.is_none_or(|(least, ..)| took < least) {
                best = Some((took, start + took / 2, ticks));
            }
        }
        let (_, at, ticks) = best?;
        Some(ticks + (at.elapsed().as_nanos() as f64 / f64::from(period)) as u64)
    }
}
