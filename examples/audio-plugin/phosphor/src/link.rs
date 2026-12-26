//! What the audio thread tells the window: the sound itself, and how many voices make it. The audio thread only ever
//! stores numbers here, and never waits, allocates or wakes anyone.

use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// How many samples are kept: a twelfth of a second at 48 kHz.
const KEPT: usize = 4096;

pub struct Link {
    /// The last samples, `f32`s as bits, round and round.
    samples: Box<[AtomicU32; KEPT]>,
    /// Where the next one goes, counted from the start.
    next: AtomicU32,
    rate: AtomicU32,
    sounding: AtomicU32,
    /// The filter's cutoff as the newest note has it, or 0.
    cutoff: AtomicU32,
}

impl Default for Link {
    fn default() -> Link {
        Link {
            samples: Box::new([const { AtomicU32::new(0) }; KEPT]),
            next: AtomicU32::new(0),
            rate: AtomicU32::new(48_000f32.to_bits()),
            sounding: AtomicU32::new(0),
            cutoff: AtomicU32::new(0),
        }
    }
}

impl Link {
    pub fn set_sample_rate(&self, rate: f32) {
        self.rate.store(rate.to_bits(), Relaxed);
    }

    pub fn push(&self, sample: f32) {
        let next = self.next.load(Relaxed);
        self.samples[next as usize % KEPT].store(sample.to_bits(), Relaxed);
        self.next.store(next.wrapping_add(1), Relaxed);
    }

    pub fn set_sounding(&self, voices: usize, cutoff: Option<f32>) {
        self.sounding.store(voices as u32, Relaxed);
        self.cutoff.store(cutoff.unwrap_or(0.0).to_bits(), Relaxed);
    }

    pub fn sample_rate(&self) -> f32 {
        f32::from_bits(self.rate.load(Relaxed))
    }

    pub fn sounding(&self) -> usize {
        self.sounding.load(Relaxed) as usize
    }

    pub fn cutoff(&self) -> Option<f32> {
        Some(f32::from_bits(self.cutoff.load(Relaxed))).filter(|c| *c > 0.0)
    }

    /// Copies the last samples to `to`, oldest first. The audio thread may be writing the newest meanwhile: a picture
    /// may have a sample of the next block in it, which nobody sees.
    pub fn last(&self, to: &mut [f32]) {
        let next = self.next.load(Relaxed) as usize;
        let from = next.wrapping_sub(to.len());
        for (i, sample) in to.iter_mut().enumerate() {
            *sample = f32::from_bits(self.samples[from.wrapping_add(i) % KEPT].load(Relaxed));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_samples_come_oldest_first() {
        let link = Link::default();
        for i in 0..KEPT * 2 + 10 {
            link.push(i as f32);
        }
        let mut last = [0.0; 3];
        link.last(&mut last);
        assert_eq!(last, [8199.0, 8200.0, 8201.0]);
    }
}
